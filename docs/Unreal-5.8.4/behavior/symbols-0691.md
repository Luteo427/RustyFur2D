# Записи 690001–691000

[По модулям](README.md) · [Предыдущий том](symbols-0690.md) · [Следующий том](symbols-0692.md)

<a id="sym-690001"></a>

## Metasound::FPolyRegistry::Unregister

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 18 · function

```
void Metasound::FPolyRegistry::Unregister(const FPolyTypeInfo & Info)
```

Передаёт управление Map.Remove с аргументами Info.TypeName. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Map.Remove(Info.TypeName)
```

<a id="sym-690002"></a>

## Metasound::FPolyRegistry::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 23 · function

```
const FPolyTypeInfo * Metasound::FPolyRegistry::Find(const FName Type) const
```

Возвращает результат Map.Find с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Map.Find(Type)
```

<a id="sym-690003"></a>

## Metasound::FPolyRegistry::GetAllRegisteredTypes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 28 · function

```
void Metasound::FPolyRegistry::GetAllRegisteredTypes(TArray<FPolyTypeInfo> & Out) const
```

Передаёт управление Map.GenerateValueArray с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Map.GenerateValueArray(Out)
```

<a id="sym-690004"></a>

## Metasound::IsChildOfByName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 33 · function

```
bool Metasound::IsChildOfByName(const FName InDataType,const FName InPotentialBase)
```

AST с фрагментами · строки 33–52

```
35 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const FPolyRegistry
36 Записывает в & Reg значение FPolyRegistry::Get()
37 Цикл — for (FName i = InDataType; i != NAME_None; )
39   Если (i == InPotentialBase)
41     Возвращает true
43   Объявляет — const FPolyTypeInfo* Info = Reg.Find(i);
44   Если (!Info || !Info->bIsPolymorphic)
46     Возвращает false
48   Записывает в i значение Info->BaseTypeName
50 Возвращает false
51 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-690005"></a>

## Metasound::IsCastable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 54 · function

```
bool Metasound::IsCastable(const FName InType,const FName InPotentialBase)
```

AST с фрагментами · строки 54–59

```
56 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS return IsChildOfByName(InType, InPotentialBase);
58 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-690006"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetasoundProfiling,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-690007"></a>

## Metasound::Profiling::Init

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 26 · function

```
void Metasound::Profiling::Init()
```

AST · строки 26–73

```
28 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("au.Metasound.Profiling.AddNodes"), TEXT("Adds the specified node class name(s) to the list of metasound nodes that will be profiled and visible in Insights."), FConsoleCommandWithArgsDelegate::CreateLambda([](const TArray<FString>& Args) { for (const FString& NodeName : Args) { ProfilingNodeFilter.AddUnique(NodeName); } }), ECVF_Default )
40 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("au.Metasound.Profiling.ListNodes"), TEXT("Lists the node class names that will be profiled and visible in Insights."), FConsoleCommandDelegate::CreateLambda([]() { UE_LOGF(LogMetasoundProfiling, Display, "Metasound profiling limited to nodes with these names:"); for (const FString& NodeName : ProfilingNodeFilter) { UE_LOGF(LogMetasoundProfiling, Display, "    %ls", *NodeName); } }), ECVF_Default )
53 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("au.Metasound.Profiling.RemoveNodes"), TEXT("Removes the specified node class name(s) (or ALL if no names are provided) from the list of node types that will be profiled and visible in Insights."), FConsoleCommandWithArgsDelegate::CreateLambda([](const TArray<FString>& Args) { if (Args.Num() == 0) { ProfilingNodeFilter.Empty(); } else { for (const FString& NodeName : Args) { ProfilingNodeFilter.Remove(NodeName); } } }), ECVF_Default )
```

<a id="sym-690008"></a>

## Metasound::Profiling::Init::__anon4ce8d8c30102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 32 · function

```
Metasound::Profiling::Init::__anon4ce8d8c30102(const TArray<FString>& Args)
```

Лямбда AST · строки 32–37

```
31 Захват лямбды — []
33 Перебор — for (const FString& NodeName : Args)
35   Вызывает ProfilingNodeFilter.AddUnique(NodeName)
```

<a id="sym-690009"></a>

## Metasound::Profiling::Init::__anon4ce8d8c30202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 44 · function

```
Metasound::Profiling::Init::__anon4ce8d8c30202()
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — []
45 Вызывает UE_LOGF(LogMetasoundProfiling, Display, "Metasound profiling limited to nodes with these names:")
46 Перебор — for (const FString& NodeName : ProfilingNodeFilter)
48   Вызывает UE_LOGF(LogMetasoundProfiling, Display, "    %ls", *NodeName)
```

<a id="sym-690010"></a>

## Metasound::Profiling::Init::__anon4ce8d8c30302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 57 · function

```
Metasound::Profiling::Init::__anon4ce8d8c30302(const TArray<FString>& Args)
```

Лямбда AST · строки 57–69

```
56 Захват лямбды — []
58 Если (Args.Num() == 0)
60   Вызывает ProfilingNodeFilter.Empty()
62 Иначе
64   Перебор — for (const FString& NodeName : Args)
66     Вызывает ProfilingNodeFilter.Remove(NodeName)
```

<a id="sym-690011"></a>

## Metasound::Profiling::OperatorShouldBeProfiled

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 75 · function

```
bool Metasound::Profiling::OperatorShouldBeProfiled(const FNodeClassMetadata & NodeMetadata)
```

AST · строки 75–78

```
77 Возвращает ProfilingNodeFilter.IsEmpty() || ProfilingNodeFilter.Contains(NodeMetadata.ClassName.GetName().ToString())
```

<a id="sym-690012"></a>

## Metasound::Profiling::ProfileAllGraphs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 80 · function

```
bool Metasound::Profiling::ProfileAllGraphs()
```

Результат определяет оператор != для левого операнда ProfileAllEnabled и правого операнда 0.

AST · строки 80–83

```
82 Возвращает ProfileAllEnabled != 0
```

<a id="sym-690013"></a>

## Metasound::FProfilingOperator::SetAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 89 · function

```
void Metasound::FProfilingOperator::SetAssetMetaData(const ThreadLocalDebug::FAssetMetaData & InAssetMetaData)
```

Выполняет присваивание AssetMetaData из InAssetMetaData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в AssetMetaData значение InAssetMetaData
```

<a id="sym-690014"></a>

## Metasound::FProfilingOperator::StaticReset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 95 · function

```
void Metasound::FProfilingOperator::StaticReset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 95–101

```
97 Объявляет — FProfilingOperator* DerivedOperator = static_cast<FProfilingOperator*>(InOperator);
98 Вызывает check(nullptr != DerivedOperator && DerivedOperator->ResetFunction)
99 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_FAST(DerivedOperator->InsightsResetEventSpecId, *DerivedOperator->InsightsResetEventName)
100 Вызывает DerivedOperator->ResetFunction(DerivedOperator->Operator.Get(), InParams)
```

<a id="sym-690015"></a>

## Metasound::FProfilingOperator::StaticExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 103 · function

```
void Metasound::FProfilingOperator::StaticExecute(IOperator * InOperator)
```

AST · строки 103–115

```
105 Объявляет — FProfilingOperator* DerivedOperator = static_cast<FProfilingOperator*>(InOperator);
106 Вызывает check(nullptr != DerivedOperator && DerivedOperator->ExecuteFunction)
107 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_FAST(DerivedOperator->InsightsExecuteEventSpecId, *DerivedOperator->InsightsExecuteEventName)
109 Ветка препроцессора — #if UE_METASOUND_DEBUG_ENABLED
110   Объявляет — const ThreadLocalDebug::FAssetMetaData& AssetMetaData = DerivedOperator->AssetMetaData;
111   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(AssetMetaData.ClassName, AssetMetaData.AssetName, AssetMetaData.AssetPath)
114 Вызывает DerivedOperator->ExecuteFunction(DerivedOperator->Operator.Get())
```

<a id="sym-690016"></a>

## Metasound::FProfilingOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.cpp, строка 117 · function

```
void Metasound::FProfilingOperator::StaticPostExecute(IOperator * InOperator)
```

AST · строки 117–123

```
119 Объявляет — FProfilingOperator* DerivedOperator = static_cast<FProfilingOperator*>(InOperator);
120 Вызывает check(nullptr != DerivedOperator && DerivedOperator->PostExecuteFunction)
121 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_FAST(DerivedOperator->InsightsPostExecuteEventSpecId, *DerivedOperator->InsightsPostExecuteEventName)
122 Вызывает DerivedOperator->PostExecuteFunction(DerivedOperator->Operator.Get())
```

<a id="sym-690017"></a>

## Metasound::Profiling::Init

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 14 · prototype

```
void Metasound::Profiling::Init()
```

[Разбор связанной реализации](symbols-0691.md#sym-690007)

<a id="sym-690018"></a>

## Metasound::Profiling::OperatorShouldBeProfiled

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 15 · prototype

```
bool Metasound::Profiling::OperatorShouldBeProfiled(const FNodeClassMetadata & NodeMetadata)
```

[Разбор связанной реализации](symbols-0691.md#sym-690011)

<a id="sym-690019"></a>

## Metasound::Profiling::ProfileAllGraphs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 16 · prototype

```
bool Metasound::Profiling::ProfileAllGraphs()
```

[Разбор связанной реализации](symbols-0691.md#sym-690012)

<a id="sym-690020"></a>

## Metasound::FProfilingOperator::FProfilingOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 23 · function

```
Metasound::FProfilingOperator::FProfilingOperator(TUniquePtr<IOperator> && WrappedOperator,const INode * Node)
```

AST · строки 23–48

```
25 Инициализирует — : Operator(MoveTemp(WrappedOperator)) , ResetFunction(Operator->GetResetFunction()) , ExecuteFunction(Operator->GetExecuteFunction()) , PostExecuteFunction(Operator->GetPostExecuteFunction()) , InsightsResetEventSpecId(0) , InsightsExecuteEventSpecId(0) , InsightsPostExecuteEventSpecId(0)
33 Вызывает check(Operator)
34 Объявляет — const FNodeClassMetadata& NodeMetadata = Node->GetMetadata();
35 Объявляет — FName BaseEventName = NodeMetadata.ClassName.GetName();
36 Если (BaseEventName.IsNone())
38   Записывает в BaseEventName значение Node->GetInstanceName()
41 Вызывает BaseEventName.AppendString(InsightsResetEventName)
42 Записывает в InsightsExecuteEventName значение InsightsResetEventName
43 Записывает в InsightsPostExecuteEventName значение InsightsResetEventName
45 Вызывает InsightsResetEventName.Append(TEXT("_RESET"))
46 Вызывает InsightsExecuteEventName.Append(TEXT("_EXECUTE"))
47 Вызывает InsightsPostExecuteEventName.Append(TEXT("_POSTEXECUTE"))
```

<a id="sym-690021"></a>

## Metasound::FProfilingOperator::SetAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 51 · prototype

```
void Metasound::FProfilingOperator::SetAssetMetaData(const ThreadLocalDebug::FAssetMetaData & InAssetMetaData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690013)

<a id="sym-690022"></a>

## Metasound::FProfilingOperator::~FProfilingOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 54 · prototype

```
Metasound::FProfilingOperator::~FProfilingOperator()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690023"></a>

## Metasound::FProfilingOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 56 · function

```
void Metasound::FProfilingOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

Передаёт управление Operator->BindInputs с аргументами InVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Operator->BindInputs(InVertexData)
```

<a id="sym-690024"></a>

## Metasound::FProfilingOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 61 · function

```
void Metasound::FProfilingOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление Operator->BindOutputs с аргументами InVertexData. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Operator->BindOutputs(InVertexData)
```

<a id="sym-690025"></a>

## Metasound::FProfilingOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 66 · function

```
FResetFunction Metasound::FProfilingOperator::GetResetFunction()
```

AST · строки 66–73

```
68 Если (!ResetFunction)
70   Возвращает nullptr
72 Возвращает &StaticReset
```

<a id="sym-690026"></a>

## Metasound::FProfilingOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 74 · function

```
FExecuteFunction Metasound::FProfilingOperator::GetExecuteFunction()
```

AST · строки 74–81

```
76 Если (!ExecuteFunction)
78   Возвращает nullptr
80 Возвращает &StaticExecute
```

<a id="sym-690027"></a>

## Metasound::FProfilingOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 82 · function

```
FPostExecuteFunction Metasound::FProfilingOperator::GetPostExecuteFunction()
```

AST · строки 82–89

```
84 Если (!PostExecuteFunction)
86   Возвращает nullptr
88 Возвращает &StaticPostExecute
```

<a id="sym-690028"></a>

## Metasound::FProfilingOperator::StaticReset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 91 · prototype

```
void Metasound::FProfilingOperator::StaticReset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0691.md#sym-690014)

<a id="sym-690029"></a>

## Metasound::FProfilingOperator::StaticExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 92 · prototype

```
void Metasound::FProfilingOperator::StaticExecute(IOperator * InOperator)
```

[Разбор связанной реализации](symbols-0691.md#sym-690015)

<a id="sym-690030"></a>

## Metasound::FProfilingOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundProfilingOperator.h, строка 93 · prototype

```
void Metasound::FProfilingOperator::StaticPostExecute(IOperator * InOperator)
```

[Разбор связанной реализации](symbols-0691.md#sym-690016)

<a id="sym-690031"></a>

## Metasound::FRebindableGraphOperator::FRebindableGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 18 · function

```
Metasound::FRebindableGraphOperator::FRebindableGraphOperator(const FOperatorSettings & InOperatorSettings)
```

AST · строки 18–21

```
19 Инициализирует — : GraphOperatorData(InOperatorSettings)
20 Пустое тело функции.
```

<a id="sym-690032"></a>

## Metasound::FRebindableGraphOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 24 · function

```
void Metasound::FRebindableGraphOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 24–29

```
26 Объявляет — using namespace DynamicGraph;
28 Вызывает RebindGraphInputs(InOutVertexData, GraphOperatorData)
```

<a id="sym-690033"></a>

## Metasound::FRebindableGraphOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 31 · function

```
void Metasound::FRebindableGraphOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 31–36

```
33 Объявляет — using namespace DynamicGraph;
35 Вызывает RebindGraphOutputs(InOutVertexData, GraphOperatorData)
```

<a id="sym-690034"></a>

## Metasound::FRebindableGraphOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 38 · function

```
void Metasound::FRebindableGraphOperator::Execute()
```

AST · строки 38–46

```
40 Объявляет — using namespace DynamicGraph;
42 Перебор — for (FExecuteEntry& Entry : GraphOperatorData.ExecuteTable)
44   Вызывает Entry.Execute()
```

<a id="sym-690035"></a>

## Metasound::FRebindableGraphOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 48 · function

```
void Metasound::FRebindableGraphOperator::PostExecute()
```

AST · строки 48–58

```
50 Объявляет — using namespace DynamicGraph;
54 Перебор — for (FPostExecuteEntry& Entry : ReverseIterate(GraphOperatorData.PostExecuteTable))
56   Вызывает Entry.PostExecute()
```

<a id="sym-690036"></a>

## Metasound::FRebindableGraphOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 60 · function

```
void Metasound::FRebindableGraphOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 60–68

```
62 Объявляет — using namespace DynamicGraph;
64 Перебор — for (FResetEntry& Entry : GraphOperatorData.ResetTable)
66   Вызывает Entry.Reset(InParams)
```

<a id="sym-690037"></a>

## Metasound::FRebindableGraphOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 70 · function

```
IOperator::FPostExecuteFunction Metasound::FRebindableGraphOperator::GetPostExecuteFunction()
```

Применяет унарный оператор & к StaticPostExecute и возвращает результат.

AST · строки 70–73

```
72 Возвращает &StaticPostExecute
```

<a id="sym-690038"></a>

## Metasound::FRebindableGraphOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 75 · function

```
void Metasound::FRebindableGraphOperator::StaticPostExecute(IOperator * InOperator)
```

AST · строки 75–79

```
77 Вызывает check(InOperator)
78 Вызывает static_cast<FRebindableGraphOperator*>(InOperator)->PostExecute()
```

<a id="sym-690039"></a>

## Metasound::FRebindableGraphOperator::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.cpp, строка 81 · function

```
DynamicGraph::FDynamicGraphOperatorData & Metasound::FRebindableGraphOperator::GetDynamicGraphOperatorData()
```

Границы Ctags · строки 81–84

```
83 Возвращает GraphOperatorData
```

<a id="sym-690040"></a>

## Metasound::FRebindableGraphOperator::FRebindableGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 20 · prototype

```
Metasound::FRebindableGraphOperator::FRebindableGraphOperator(const FOperatorSettings & InOperatorSettigns)
```

[Разбор связанной реализации](symbols-0691.md#sym-690031)

<a id="sym-690041"></a>

## Metasound::FRebindableGraphOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 23 · prototype

```
void Metasound::FRebindableGraphOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690032)

Комментарий исходника

```
Bind the graph's interface data references to FVertexInterfaceData.
```

<a id="sym-690042"></a>

## Metasound::FRebindableGraphOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 24 · prototype

```
void Metasound::FRebindableGraphOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0691.md#sym-690033)

<a id="sym-690043"></a>

## Metasound::FRebindableGraphOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 26 · prototype

```
void Metasound::FRebindableGraphOperator::Execute()
```

[Разбор связанной реализации](symbols-0691.md#sym-690034)

<a id="sym-690044"></a>

## Metasound::FRebindableGraphOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 27 · prototype

```
void Metasound::FRebindableGraphOperator::PostExecute()
```

[Разбор связанной реализации](symbols-0691.md#sym-690035)

<a id="sym-690045"></a>

## Metasound::FRebindableGraphOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 28 · prototype

```
void Metasound::FRebindableGraphOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0691.md#sym-690036)

<a id="sym-690046"></a>

## Metasound::FRebindableGraphOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 30 · prototype

```
IOperator::FPostExecuteFunction Metasound::FRebindableGraphOperator::GetPostExecuteFunction()
```

[Разбор связанной реализации](symbols-0691.md#sym-690037)

<a id="sym-690047"></a>

## Metasound::FRebindableGraphOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 33 · prototype

```
void Metasound::FRebindableGraphOperator::StaticPostExecute(IOperator * InOperator)
```

[Разбор связанной реализации](symbols-0691.md#sym-690038)

<a id="sym-690048"></a>

## Metasound::FRebindableGraphOperator::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRebindableGraphOperator.h, строка 36 · prototype

```
DynamicGraph::FDynamicGraphOperatorData & Metasound::FRebindableGraphOperator::GetDynamicGraphOperatorData()
```

[Разбор связанной реализации](symbols-0691.md#sym-690039)

Комментарий исходника

```
Interface for FOperatorBuilder to access internal data structure.
```

<a id="sym-690049"></a>

## Metasound::FGraphRenderCost::FGraphRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 16 · function

```
Metasound::FGraphRenderCost::FGraphRenderCost(EPrivateToken InToken)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-690050"></a>

## Metasound::FGraphRenderCost::MakeGraphRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 20 · function

```
TSharedRef<FGraphRenderCost> Metasound::FGraphRenderCost::MakeGraphRenderCost()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FGraphRenderCost>(PrivateToken)
```

<a id="sym-690051"></a>

## Metasound::FGraphRenderCost::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 25 · function

```
FNodeRenderCost Metasound::FGraphRenderCost::AddNode(const FGuid & InNodeInstanceID,const FMetasoundEnvironment & InEnv)
```

AST · строки 25–33

```
27 Объявляет — int32 NodeIndex = NodeCosts.Num();
28 Вызывает NodeCosts.Add(0.f)
30 Вызывает AddNodeHierarchy(InNodeInstanceID, InEnv)
32 Возвращает FNodeRenderCost(NodeIndex, AsShared())
```

<a id="sym-690052"></a>

## Metasound::FGraphRenderCost::ResetNodeRenderCosts

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 35 · function

```
void Metasound::FGraphRenderCost::ResetNodeRenderCosts()
```

AST · строки 35–41

```
37 Если (NodeCosts.Num() > 0)
39   Вызывает FMemory::Memzero(NodeCosts.GetData(), sizeof(float) * NodeCosts.Num())
```

<a id="sym-690053"></a>

## Metasound::FGraphRenderCost::SetNodeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 43 · function

```
void Metasound::FGraphRenderCost::SetNodeRenderCost(int32 InNodeIndex,float InRenderCost)
```

AST · строки 43–46

```
45 Записывает в NodeCosts[InNodeIndex] значение InRenderCost
```

<a id="sym-690054"></a>

## Metasound::FGraphRenderCost::ComputeGraphRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 48 · function

```
float Metasound::FGraphRenderCost::ComputeGraphRenderCost() const
```

AST · строки 48–53

```
50 Объявляет — float Cost = 0.f;
51 Вызывает Audio::ArraySum(NodeCosts, Cost)
52 Возвращает Cost
```

<a id="sym-690055"></a>

## Metasound::FGraphRenderCost::AddNodeHierarchy

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 56 · function

```
void Metasound::FGraphRenderCost::AddNodeHierarchy(const FGuid & InNodeInstanceID,const FMetasoundEnvironment & InEnv)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_METASOUNDRENDERCOST_TRACK_NODE_HIERARCHY
```

AST · строки 56–66

```
59 Объявляет — TArray<FGuid> NodeHierarchy;
60 Если (InEnv.Contains<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy))
62   Записывает в NodeHierarchy значение InEnv.GetValue<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy)
64 Вызывает NodeHierarchy.Add(InNodeInstanceID)
65 Вызывает NodeHierarchies.Add(MoveTemp(NodeHierarchy))
```

<a id="sym-690056"></a>

## Metasound::FGraphRenderCost::AddNodeHierarchy

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 68 · function

```
void Metasound::FGraphRenderCost::AddNodeHierarchy(const FGuid & InNodeInstanceID,const FMetasoundEnvironment & InEnv)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_METASOUNDRENDERCOST_TRACK_NODE_HIERARCHY → #else
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-690057"></a>

## Metasound::FNodeRenderCost::FNodeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 73 · function

```
Metasound::FNodeRenderCost::FNodeRenderCost(int32 InNodeIndex,TSharedRef<FGraphRenderCost> InGraphRenderCost)
```

AST · строки 73–77

```
74 Инициализирует — : NodeIndex(InNodeIndex) , GraphRenderCost(MoveTemp(InGraphRenderCost))
76 Пустое тело функции.
```

<a id="sym-690058"></a>

## Metasound::FNodeRenderCost::SetRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundRenderCost.cpp, строка 79 · function

```
void Metasound::FNodeRenderCost::SetRenderCost(float InCost)
```

AST · строки 79–86

```
81 Если (GraphRenderCost.IsValid())
84   Вызывает GraphRenderCost->SetNodeRenderCost(NodeIndex, InCost)
```

<a id="sym-690059"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::SetActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 18 · prototype

```
void Metasound::ThreadLocalDebug::FDebugInfo::SetActiveNode(const INode * InNode)
```

[Разбор связанной реализации](symbols-0691.md#sym-690065)

Комментарий исходника

```
Set the active node for the debug info.
```

<a id="sym-690060"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::SetCurrentAsset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 21 · prototype

```
void Metasound::ThreadLocalDebug::FDebugInfo::SetCurrentAsset(FName Class,FName Name,FName Path)
```

[Разбор связанной реализации](symbols-0691.md#sym-690066)

Комментарий исходника

```
set the current asset scope
```

<a id="sym-690061"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetCurrentAsset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 22 · prototype

```
const FAssetMetaData & Metasound::ThreadLocalDebug::FDebugInfo::GetCurrentAsset() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690067)

<a id="sym-690062"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 25 · prototype

```
const INode * Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNode() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690068)

Комментарий исходника

```
Return the active node.
```

<a id="sym-690063"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNodeClassNameAndVersion

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 28 · prototype

```
const TCHAR * Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNodeClassNameAndVersion() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690069)

Комментарий исходника

```
Returns the class name and version string for the active node in the current thread.
```

<a id="sym-690064"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetFullNodeAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 30 · prototype

```
FAssetMetaData Metasound::ThreadLocalDebug::FDebugInfo::GetFullNodeAssetMetaData() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690070)

<a id="sym-690065"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::SetActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 45 · function

```
void Metasound::ThreadLocalDebug::FDebugInfo::SetActiveNode(const INode * InNode)
```

AST · строки 45–57

```
47 Записывает в ActiveNode значение InNode
48 Если (ActiveNode)
50   Объявляет — const FNodeClassMetadata& Metadata = ActiveNode->GetMetadata();
51   Записывает в NodeClassNameAndVersion значение FString::Format(TEXT("{0} v{1}.{2}"), {Metadata.ClassName.ToString(), Metadata.MajorVersion, Metadata.MinorVersion})
53 Иначе
55   Записывает в NodeClassNameAndVersion значение TEXT("[No Active Debug Node Set]")
```

<a id="sym-690066"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::SetCurrentAsset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 59 · function

```
void Metasound::ThreadLocalDebug::FDebugInfo::SetCurrentAsset(FName Class,FName Name,FName Path)
```

AST · строки 59–64

```
61 Записывает в AssetMetaData.ClassName значение Class
62 Записывает в AssetMetaData.AssetName значение Name
63 Записывает в AssetMetaData.AssetPath значение Path
```

<a id="sym-690067"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetCurrentAsset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 66 · function

```
const FAssetMetaData & Metasound::ThreadLocalDebug::FDebugInfo::GetCurrentAsset() const
```

Границы Ctags · строки 66–69

```
68 Возвращает AssetMetaData
```

<a id="sym-690068"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 71 · function

```
const INode * Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNode() const
```

AST · строки 71–74

```
73 Возвращает ActiveNode
```

<a id="sym-690069"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNodeClassNameAndVersion

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 76 · function

```
const TCHAR * Metasound::ThreadLocalDebug::FDebugInfo::GetActiveNodeClassNameAndVersion() const
```

AST · строки 76–83

```
78 Если (ActiveNode)
80   Возвращает *NodeClassNameAndVersion
82 Возвращает TEXT("")
```

<a id="sym-690070"></a>

## Metasound::ThreadLocalDebug::FDebugInfo::GetFullNodeAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 85 · function

```
FAssetMetaData Metasound::ThreadLocalDebug::FDebugInfo::GetFullNodeAssetMetaData() const
```

AST · строки 85–101

```
87 Если (nullptr == ActiveNode)
89   Возвращает { .ClassName = AssetMetaData.ClassName, .AssetName = AssetMetaData.AssetName, .AssetPath = AssetMetaData.AssetName }
96 Возвращает { .ClassName = AssetMetaData.ClassName, .AssetName = AssetMetaData.AssetName, .AssetPath = FName(AssetMetaData.AssetName.ToString() + '/' + ActiveNode->GetMetadata().ClassName.ToString()) }
```

<a id="sym-690071"></a>

## Metasound::ThreadLocalDebug::GetActiveNodeClassNameAndVersionOnThisThread

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 103 · function

```
const TCHAR * Metasound::ThreadLocalDebug::GetActiveNodeClassNameAndVersionOnThisThread()
```

Возвращает результат ThreadLocalDebugPrivate::DebugInfoOnThisThread.GetActiveNodeClassNameAndVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ThreadLocalDebugPrivate::DebugInfoOnThisThread.GetActiveNodeClassNameAndVersion()
```

<a id="sym-690072"></a>

## Metasound::ThreadLocalDebug::SetAssetScopeForThisThread

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 108 · function

```
void Metasound::ThreadLocalDebug::SetAssetScopeForThisThread(FName Class,FName Name,FName Path)
```

Передаёт управление ThreadLocalDebugPrivate::DebugInfoOnThisThread.SetCurrentAsset с аргументами Class, Name, Path. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает ThreadLocalDebugPrivate::DebugInfoOnThisThread.SetCurrentAsset(Class, Name, Path)
```

<a id="sym-690073"></a>

## Metasound::ThreadLocalDebug::GetDebugInfoOnThisThread

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 113 · function

```
FDebugInfo * Metasound::ThreadLocalDebug::GetDebugInfoOnThisThread()
```

Применяет унарный оператор & к ThreadLocalDebugPrivate::DebugInfoOnThisThread и возвращает результат.

AST · строки 113–116

```
115 Возвращает &ThreadLocalDebugPrivate::DebugInfoOnThisThread
```

<a id="sym-690074"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 118 · function

```
Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode(FDebugInfo * InDebugInfo,const INode * InNode)
```

AST · строки 118–127

```
119 Инициализирует — : DebugInfo(InDebugInfo)
121 Если (DebugInfo)
123   Записывает в PriorNode значение DebugInfo->GetActiveNode()
124   Вызывает DebugInfo->SetActiveNode(InNode)
125   Вызывает UpdateAssetMetaData()
```

<a id="sym-690075"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::~FScopeDebugActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 129 · function

```
Metasound::ThreadLocalDebug::FScopeDebugActiveNode::~FScopeDebugActiveNode()
```

AST · строки 129–135

```
131 Если (DebugInfo)
133   Вызывает DebugInfo->SetActiveNode(PriorNode)
```

<a id="sym-690076"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::UpdateAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundThreadLocalDebug.cpp, строка 137 · function

```
void Metasound::ThreadLocalDebug::FScopeDebugActiveNode::UpdateAssetMetaData()
```

AST · строки 137–143

```
139 Если (DebugInfo)
141   Записывает в AssetMetaData значение DebugInfo->GetFullNodeAssetMetaData()
```

<a id="sym-690077"></a>

## Metasound::VariableNames::GetVariableNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVariableNodes.cpp, строка 43 · function

```
FNodeClassName Metasound::VariableNames::GetVariableNodeClassName(const FName & InDataTypeName)
```

AST · строки 43–47

```
45 Объявляет — static const FName NodeNamespace = "InitVariable";
46 Возвращает FNodeClassName{NodeNamespace, InDataTypeName, ""}
```

<a id="sym-690078"></a>

## Metasound::VariableNames::GetVariableMutatorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVariableNodes.cpp, строка 49 · function

```
FNodeClassName Metasound::VariableNames::GetVariableMutatorNodeClassName(const FName & InDataTypeName)
```

AST · строки 49–53

```
51 Объявляет — static const FName NodeNamespace = "VariableMutator";
52 Возвращает FNodeClassName{NodeNamespace, InDataTypeName, ""}
```

<a id="sym-690079"></a>

## Metasound::VariableNames::GetVariableDeferredAccessorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVariableNodes.cpp, строка 55 · function

```
FNodeClassName Metasound::VariableNames::GetVariableDeferredAccessorNodeClassName(const FName & InDataTypeName)
```

AST · строки 55–59

```
57 Объявляет — static const FName NodeNamespace = "VariableDeferredAccessor";
58 Возвращает FNodeClassName{NodeNamespace, InDataTypeName, ""}
```

<a id="sym-690080"></a>

## Metasound::VariableNames::GetVariableAccessorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVariableNodes.cpp, строка 61 · function

```
FNodeClassName Metasound::VariableNames::GetVariableAccessorNodeClassName(const FName & InDataTypeName)
```

AST · строки 61–65

```
63 Объявляет — static const FName NodeNamespace = "VariableAccessor";
64 Возвращает FNodeClassName{NodeNamespace, InDataTypeName, ""}
```

<a id="sym-690081"></a>

## Metasound::MetasoundVariableNodesPrivate::IsSupportedVertexData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVariableNodes.cpp, строка 71 · function

```
bool Metasound::MetasoundVariableNodesPrivate::IsSupportedVertexData(const IDataReference & InCurrentVariableRef,const FInputVertexInterfaceData & InNew)
```

AST · строки 71–92

```
73 Объявляет — using namespace VariableNames;
74 Ветка препроцессора — #if DO_CHECK
78   Объявляет — FDataReferenceID CurrentID = GetDataReferenceID(InCurrentVariableRef);
79   Объявляет — FDataReferenceID NewID = nullptr;
81   Если (const FAnyDataReference* InNewVar = InNew.FindDataReference(METASOUND_GET_PARAM_NAME(InputVariable)))
83     Записывает в NewID значение GetDataReferenceID(*InNewVar)
87   Возвращает (NewID == nullptr) || (NewID == CurrentID)
88   Ветка препроцессора — #else
89     Возвращает true
```

<a id="sym-690082"></a>

## Metasound::VertexPrivate::CastToSubInterfaceInstancePositionChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 20 · function

```
uint16 Metasound::VertexPrivate::CastToSubInterfaceInstancePositionChecked(ArgType InArg)
```

AST · строки 20–25

```
22 Операция — static_assert(std::is_integral_v<ArgType>, "ArgType must be integral type");
23 Вызывает checkf((InArg <= SubInterface::MaxInstancePosition) && (InArg >= SubInterface::MinInstancePosition), TEXT("SubInterface instance position (%d) out of range [%d, %d]"), (int32)InArg, SubInterface::MinInstancePosition, SubInterface::MaxInstancePosition)
24 Возвращает static_cast<uint16>(InArg)
```

<a id="sym-690083"></a>

## Metasound::VertexPrivate::FEqualSubInterfaceName::FEqualSubInterfaceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 32 · function

```
Metasound::VertexPrivate::FEqualSubInterfaceName::FEqualSubInterfaceName(const FName & InName)
```

AST · строки 32–35

```
33 Инициализирует — : NameRef(InName)
34 Пустое тело функции.
```

<a id="sym-690084"></a>

## Metasound::VertexPrivate::FEqualSubInterfaceName::operator ()

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 37 · function

```
bool Metasound::VertexPrivate::FEqualSubInterfaceName::operator ()(const FSubInterfaceLayout & InOther) const
```

Результат определяет оператор == для левого операнда NameRef и правого операнда InOther.SubInterfaceName.

AST · строки 37–40

```
39 Возвращает NameRef == InOther.SubInterfaceName
```

<a id="sym-690085"></a>

## Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::FInputVertexInterfaceDeclarationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 43 · function

```
Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::FInputVertexInterfaceDeclarationBuilder(TArray<FInputDataVertex> & OutVertices)
```

AST · строки 43–46

```
44 Инициализирует — : Vertices(OutVertices)
45 Пустое тело функции.
```

<a id="sym-690086"></a>

## Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 49 · function

```
void Metasound::VertexPrivate::FInputVertexInterfaceDeclarationBuilder::Add(FInputDataVertex && InVertex)
```

AST · строки 49–56

```
51 Операция — using FEqualVertexName = VertexPrivate::TEqualVertexName<FInputDataVertex>;
53 Вызывает checkf(!Vertices.ContainsByPredicate(FEqualVertexName(InVertex.VertexName)), TEXT("Duplicate vertex name %s. Vertex names must be unique"), *InVertex.VertexName.ToString())
55 Вызывает Vertices.Emplace(MoveTemp(InVertex))
```

<a id="sym-690087"></a>

## Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::FOutputVertexInterfaceDeclarationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 58 · function

```
Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::FOutputVertexInterfaceDeclarationBuilder(TArray<FOutputDataVertex> & OutVertices)
```

AST · строки 58–61

```
59 Инициализирует — : Vertices(OutVertices)
60 Пустое тело функции.
```

<a id="sym-690088"></a>

## Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 63 · function

```
void Metasound::VertexPrivate::FOutputVertexInterfaceDeclarationBuilder::Add(FOutputDataVertex && InVertex)
```

AST · строки 63–70

```
65 Операция — using FEqualVertexName = VertexPrivate::TEqualVertexName<FOutputDataVertex>;
67 Вызывает checkf(!Vertices.ContainsByPredicate(FEqualVertexName(InVertex.VertexName)), TEXT("Duplicate vertex name %s. Vertex names must be unique"), *InVertex.VertexName.ToString())
69 Вызывает Vertices.Emplace(MoveTemp(InVertex))
```

<a id="sym-690089"></a>

## Metasound::VertexPrivate::FEnvironmentDeclarationBuilder::FEnvironmentDeclarationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 72 · function

```
Metasound::VertexPrivate::FEnvironmentDeclarationBuilder::FEnvironmentDeclarationBuilder(TArray<FEnvironmentVertex> & OutVertices)
```

AST · строки 72–75

```
73 Инициализирует — : Vertices(OutVertices)
74 Пустое тело функции.
```

<a id="sym-690090"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::TInterfaceConfigurationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 83 · function

```
Metasound::VertexPrivate::TInterfaceConfigurationBuilder::TInterfaceConfigurationBuilder(TArray<VertexType> & OutVertices,TArray<FSubInterfaceLayout> & OutSubInterfaceLayouts)
```

AST · строки 83–87

```
84 Инициализирует — : Vertices(OutVertices) , SubInterfaces(OutSubInterfaceLayouts)
86 Пустое тело функции.
```

<a id="sym-690091"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::~TInterfaceConfigurationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 89 · prototype

```
Metasound::VertexPrivate::TInterfaceConfigurationBuilder::~TInterfaceConfigurationBuilder()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690092"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::Build

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 123 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::Build(const FBuildParams & InBuildParams)
```

AST · строки 123–148

```
126 Записывает в Vertices значение InBuildParams.ClassVertices
130 Если (InBuildParams.SubInterfaceSchema)
132   Вызывает InitializeSubInterfaceLayouts(InBuildParams.VertexDirection, *InBuildParams.SubInterfaceSchema)
137 Если (InBuildParams.VariantSchema && InBuildParams.VariantSelectionsMap)
139   Вызывает ApplyVariantConfigurations(InBuildParams.VertexDirection, *InBuildParams.VariantSchema, *InBuildParams.VariantSelectionsMap)
143 Если (InBuildParams.SubInterfaceSchema)
146   Вызывает BuildSubInterfaces(*InBuildParams.SubInterfaceSchema, InBuildParams.SubInterfaceCountsMap)
```

<a id="sym-690093"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::InitializeSubInterfaceLayouts

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 152 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::InitializeSubInterfaceLayouts(EVertexDirection InVertexDirection,const FSubInterfaceSchema & InSubInterfaceSchema)
```

AST · строки 152–178

```
154 Объявляет — TConstArrayView<FSubInterfaceClassLayout> ClassLayouts;
155 Выбор ветви — switch (InVertexDirection)
157   Ветка EVertexDirection::Input
158     Записывает в ClassLayouts значение InSubInterfaceSchema.InputSubInterfaceLayouts
159     Выходит из ближайшего цикла или switch — break;
160   Ветка EVertexDirection::Output
161     Записывает в ClassLayouts значение InSubInterfaceSchema.OutputSubInterfaceLayouts
162     Выходит из ближайшего цикла или switch — break;
163   Ветка default
166     Вызывает checkNoEntry()
174 Перебор — for (const FSubInterfaceClassLayout& ClassLayout : ClassLayouts)
176   Вызывает SubInterfaces.Add(FSubInterfaceLayout{ClassLayout.SubInterfaceName, {FSubInterfaceLayout::FInstance{ClassLayout.Begin, ClassLayout.End}}})
```

<a id="sym-690094"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::ApplyVariantConfigurations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 180 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::ApplyVariantConfigurations(EVertexDirection InVertexDirection,const FVariantSchema & InVariantSchema,const TMap<FName,FName> & InVariantSelections)
```

AST · строки 180–249

```
182 Цикл — for (int32 VariantIndex = 0; VariantIndex < InVariantSchema.Variants.Num(); VariantIndex++)
184   Объявляет — const FVariantDescription& VariantDescription = InVariantSchema.Variants[VariantIndex];
186   Объявляет — const FName* SelectedDataType = InVariantSelections.Find(VariantDescription.VariantName);
187   Если (!SelectedDataType)
190     Переходит к следующей итерации — continue;
195   Объявляет — const int32 DataTypeIndex = VariantDescription.DataTypes.IndexOfByKey(*SelectedDataType);
196   Если (INDEX_NONE == DataTypeIndex)
198     Вызывает UE_LOGF(LogMetaSound, Error, "Cannot configure variant %ls with data type %ls because it is not a supported data type of the variant", *VariantDescription.VariantName.ToString(), *SelectedDataType->ToString())
199     Переходит к следующей итерации — continue;
204   Перебор — for (const auto& VertexKeyIndexPair : InVariantSchema.VertexKeyToVariantIndex)
206     Если (VertexKeyIndexPair.Value == VariantIndex)
208       Если (VertexKeyIndexPair.Key.Direction == InVertexDirection)
210         Объявляет — auto HasSameVertexName = [&VertexKeyIndexPair](const VertexType& InVertex) { return InVertex.VertexName == VertexKeyIndexPair.Key.Name; };
214         Объявляет — VertexType* Vertex = Vertices.FindByPredicate(HasSameVertexName);
216         Если (nullptr == Vertex)
219           Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find vertex %ls when configuring variant %ls", *VertexKeyIndexPair.Key.Name.ToString(), *VariantDescription.VariantName.ToString())
220           Переходит к следующей итерации — continue;
222         Иначе
222           Если (Vertex->DataTypeName != GVariantDataTypeName)
225             Вызывает UE_LOGF(LogMetaSound, Error, "While attempting to configure variant vertex %ls, the vertex is already configured to datatype %ls when configuring variant %ls", *Vertex->VertexName.ToString(), *Vertex->DataTypeName.ToString(), *VariantDescription.VariantName.ToString())
226             Переходит к следующей итерации — continue;
230         Записывает в Vertex->DataTypeName значение *SelectedDataType
234         Если (std::is_base_of_v<FInputDataVertex, VertexType>)
236           Объявляет — const TArray<FLiteral, TInlineAllocator<2>>* DefaultLiterals = InVariantSchema.VariantLiterals.Find(Vertex->VertexName);
237           Если (nullptr != DefaultLiterals)
239             Если (DefaultLiterals->IsValidIndex(DataTypeIndex))
241               Вызывает Vertex->SetDefaultLiteral((*DefaultLiterals)[DataTypeIndex])
```

<a id="sym-690095"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::ApplyVariantConfigurations::__anon612b102b0102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 211 · function

```
Metasound::VertexPrivate::TInterfaceConfigurationBuilder::ApplyVariantConfigurations::__anon612b102b0102(const VertexType& InVertex)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [&VertexKeyIndexPair]
212 Возвращает InVertex.VertexName == VertexKeyIndexPair.Key.Name
```

<a id="sym-690096"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::BuildSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 251 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::BuildSubInterfaces(const FSubInterfaceSchema & InSubInterfaceSchema,const TMap<FName,uint32> * InSubInterfaceCounts)
```

AST · строки 251–297

```
253 Если (SubInterfaces.Num() == 0)
255   Завершает вызов без значения
258 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < SubInterfaces.Num(); LayoutIndex++)
260   Объявляет — FSubInterfaceLayout& Layout = SubInterfaces[LayoutIndex];
263   Объявляет — const FSubInterfaceDescription* Description = Algo::FindBy( InSubInterfaceSchema.SubInterfaces, Layout.SubInterfaceName, [](const FSubInterfaceDescription& InDesc) { return InDesc.SubInterfaceName; });
268   Если (ensureMsgf(Description, TEXT("Missing sub interface description %s"), *Layout.SubInterfaceName.ToString()))
271     Объявляет — uint32 Num = Description->NumDefault;
273     Если (InSubInterfaceCounts)
275       Если (const uint32* ConfiguredNum = InSubInterfaceCounts->Find(Layout.SubInterfaceName))
277         Записывает в Num значение FMath::Clamp(*ConfiguredNum, Description->Min, Description->Max)
282     Вызывает BuildSubInterfaceInstances(Layout, LayoutIndex, Num)
286 Ветка препроцессора — #if DO_CHECK
288   Цикл — for (int32 IndexA = 0; IndexA < Vertices.Num(); IndexA++)
290     Объявляет — const FVertexName& VertexNameA = Vertices[IndexA].VertexName;
291     Цикл — for (int32 IndexB = IndexA + 1; IndexB < Vertices.Num(); IndexB++)
293       Вызывает checkf(VertexNameA != Vertices[IndexB].VertexName, TEXT("Found duplicate names (%s) in interface"), *VertexNameA.ToString())
```

<a id="sym-690097"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::BuildSubInterfaces::__anon612b102b0202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 266 · function

```
Metasound::VertexPrivate::TInterfaceConfigurationBuilder::BuildSubInterfaces::__anon612b102b0202(const FSubInterfaceDescription& InDesc)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает InDesc.SubInterfaceName
```

<a id="sym-690098"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::BuildSubInterfaceInstances

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 300 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::BuildSubInterfaceInstances(FSubInterfaceLayout & InLayout,uint32 InLayoutIndex,uint32 InNum)
```

AST · строки 300–320

```
304 Вызывает check(InLayout.Instances.Num() == 1)
306 Если (InNum == 1)
309   Завершает вызов без значения
312 Если (InNum == 0)
314   Вызывает RemoveSubInterface(InLayout, InLayoutIndex)
316 Иначе
318   Вызывает SetNumSubInterfaces(InLayout, InLayoutIndex, InNum)
```

<a id="sym-690099"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::SetNumSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 322 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::SetNumSubInterfaces(FSubInterfaceLayout & InLayout,uint32 InLayoutIndex,uint32 InNum)
```

AST · строки 322–368

```
325 Вызывает check(InLayout.Instances.Num() == 1)
328 Объявляет — const int32 ProtoBegin = InLayout.Instances[0].Begin;
329 Объявляет — const int32 ProtoEnd = InLayout.Instances[0].End;
330 Объявляет — const int32 ProtoNum = ProtoEnd - ProtoBegin;
334 Объявляет — int32 NumToAdd = (InNum - 1) * ProtoNum;
335 Перебор — for (FSubInterfaceLayout& Layout : SubInterfaces)
337   Перебор — for (FSubInterfaceLayout::FInstance& Instance : Layout.Instances)
339     Если (Instance.Begin > ProtoBegin)
341       Обновляет Instance.Begin операцией += с NumToAdd
342       Обновляет Instance.End операцией += с NumToAdd
348 Объявляет — TArray<FSubInterfaceLayout::FInstance>& Instances = InLayout.Instances;
349 Вызывает Instances.Reserve(InNum)
350 Вызывает Instances.SetNum(InNum)
352 Если (InNum > 1)
354   Вызывает check((ProtoBegin + ProtoNum) <= Vertices.Num())
355   Объявляет — const TArray<VertexType> Prototype{Vertices.GetData() + ProtoBegin, ProtoNum};
357   Цикл — for (uint32 Cntr = 1; Cntr < InNum; Cntr++)
360     Объявляет — const uint32 InsertIndex = ProtoBegin + (Cntr * ProtoNum);
361     Записывает в Instances[Cntr].Begin значение InsertIndex
362     Записывает в Instances[Cntr].End значение InsertIndex + ProtoNum
365     Вызывает InsertSubInterfaceInstance(Prototype, InsertIndex, Cntr)
```

<a id="sym-690100"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::RemoveSubInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 370 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::RemoveSubInterface(FSubInterfaceLayout & InLayout,uint32 InLayoutIndex)
```

AST · строки 370–402

```
374 Вызывает check(InLayout.Instances.Num() == 1)
377 Объявляет — const int32 ProtoBegin = InLayout.Instances[0].Begin;
378 Объявляет — const int32 ProtoEnd = InLayout.Instances[0].End;
379 Объявляет — const int32 ProtoNum = ProtoEnd - ProtoBegin;
382 Вызывает InLayout.Instances.Empty()
384 Если (ProtoNum > 0)
387   Вызывает RemoveVerticesAt(ProtoBegin, ProtoNum)
390   Перебор — for (FSubInterfaceLayout& Layout : SubInterfaces)
392     Перебор — for (FSubInterfaceLayout::FInstance& Instance : Layout.Instances)
394       Если (Instance.Begin > ProtoBegin)
396         Обновляет Instance.Begin операцией -= с ProtoNum
397         Обновляет Instance.End операцией -= с ProtoNum
```

<a id="sym-690101"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::InsertSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 405 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::InsertSubInterfaceInstance(const TArray<VertexType> & InPrototype,uint32 InInsertPos,uint32 InSubInterfaceInstanceIndex)
```

AST · строки 405–428

```
407 Если (InPrototype.Num() > 0)
410   Вызывает check(InInsertPos <= static_cast<uint32>(Vertices.Num()))
413   Вызывает Vertices.Insert(InPrototype.GetData(), InPrototype.Num(), InInsertPos)
416   Объявляет — const uint32 NewEnd = InInsertPos + InPrototype.Num();
417   Цикл — for (uint32 VertexIndex = InInsertPos; VertexIndex < NewEnd; VertexIndex++)
419     Вызывает checkf( Vertices[VertexIndex].VertexName.GetNumber() == NAME_NO_NUMBER_INTERNAL, TEXT("Prototype vertex %s in sub interface cannot have a trailing number because it is in a sub interface."), *Vertices[VertexIndex].VertexName.ToString() )
425     Вызывает Vertices[VertexIndex].VertexName.SetNumber(1 + InSubInterfaceInstanceIndex)
```

<a id="sym-690102"></a>

## Metasound::VertexPrivate::TInterfaceConfigurationBuilder::RemoveVerticesAt

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 430 · function

```
void Metasound::VertexPrivate::TInterfaceConfigurationBuilder::RemoveVerticesAt(uint32 InVertexIndexBegin,uint32 InNum)
```

AST · строки 430–434

```
432 Вызывает check((InVertexIndexBegin + InNum) <= static_cast<unsigned>(Vertices.Num()))
433 Вызывает Vertices.RemoveAt(InVertexIndexBegin, InNum)
```

<a id="sym-690103"></a>

## Metasound::VertexPrivate::FInputInterfaceConfigurationBuilder::FInputInterfaceConfigurationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 445 · function

```
Metasound::VertexPrivate::FInputInterfaceConfigurationBuilder::FInputInterfaceConfigurationBuilder(FInputVertexInterface & InProto)
```

AST · строки 445–448

```
446 Инициализирует — : TInterfaceConfigurationBuilder<FInputDataVertex>(InProto.Vertices, InProto.SubInterfaces)
447 Пустое тело функции.
```

<a id="sym-690104"></a>

## Metasound::VertexPrivate::FOutputInterfaceConfigurationBuilder::FOutputInterfaceConfigurationBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 454 · function

```
Metasound::VertexPrivate::FOutputInterfaceConfigurationBuilder::FOutputInterfaceConfigurationBuilder(FOutputVertexInterface & InProto)
```

AST · строки 454–457

```
455 Инициализирует — : TInterfaceConfigurationBuilder<FOutputDataVertex>(InProto.Vertices, InProto.SubInterfaces)
456 Пустое тело функции.
```

<a id="sym-690105"></a>

## Metasound::VertexPrivate::ContainsSubInterfaceDescription

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 460 · function

```
bool Metasound::VertexPrivate::ContainsSubInterfaceDescription(const FClassInterfaceData & InClassInterfaceData,const FName & InName)
```

AST · строки 460–463

```
462 Возвращает Algo::AnyOf(InClassInterfaceData.SubInterfaces, [&InName](const FSubInterfaceDescription& InDesc) { return InDesc.SubInterfaceName == InName; })
```

<a id="sym-690106"></a>

## Metasound::VertexPrivate::ContainsSubInterfaceDescription::__anon612b102b0302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 462 · function

```
Metasound::VertexPrivate::ContainsSubInterfaceDescription::__anon612b102b0302(const FSubInterfaceDescription& InDesc)
```

Лямбда AST · строки 462–462

```
462 Захват лямбды — [&InName]
462 Возвращает InDesc.SubInterfaceName == InName
```

<a id="sym-690107"></a>

## Metasound::VertexPrivate::AssertSubInterfacesAreWellFormed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 465 · function

```
void Metasound::VertexPrivate::AssertSubInterfacesAreWellFormed(const FClassInterfaceData & InClassInterfaceData)
```

AST · строки 465–480

```
467 Ветка препроцессора — #if DO_CHECK
468   Перебор — for (const FSubInterfaceClassLayout& Layout : InClassInterfaceData.InputSubInterfaceLayouts)
470     Вызывает checkf(ContainsSubInterfaceDescription(InClassInterfaceData, Layout.SubInterfaceName), TEXT("Missing sub interface description for sub interface (%s)"), *Layout.SubInterfaceName.ToString())
471     Вызывает checkf(1 == Algo::CountBy(InClassInterfaceData.InputSubInterfaceLayouts, Layout.SubInterfaceName, [](const FSubInterfaceClassLayout& OtherLayout) { return OtherLayout.SubInterfaceName; }), TEXT("Sub interface names must be unique. Found duplicate (%s)"), *Layout.SubInterfaceName.ToString())
474   Перебор — for (const FSubInterfaceClassLayout& Layout : InClassInterfaceData.OutputSubInterfaceLayouts)
476     Вызывает checkf(ContainsSubInterfaceDescription(InClassInterfaceData, Layout.SubInterfaceName), TEXT("Missing sub interface description for sub interface (%s)"), *Layout.SubInterfaceName.ToString())
477     Вызывает checkf(1 == Algo::CountBy(InClassInterfaceData.OutputSubInterfaceLayouts, Layout.SubInterfaceName, [](const FSubInterfaceClassLayout& OtherLayout) { return OtherLayout.SubInterfaceName; }), TEXT("Sub interface names must be unique. Found duplicate (%s)"), *Layout.SubInterfaceName.ToString())
```

<a id="sym-690108"></a>

## Metasound::VertexPrivate::AssertSubInterfacesAreWellFormed::__anon612b102b0402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 471 · function

```
Metasound::VertexPrivate::AssertSubInterfacesAreWellFormed::__anon612b102b0402(const FSubInterfaceClassLayout& OtherLayout)
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — []
471 Возвращает OtherLayout.SubInterfaceName
```

<a id="sym-690109"></a>

## Metasound::VertexPrivate::AssertSubInterfacesAreWellFormed::__anon612b102b0502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 477 · function

```
Metasound::VertexPrivate::AssertSubInterfacesAreWellFormed::__anon612b102b0502(const FSubInterfaceClassLayout& OtherLayout)
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — []
477 Возвращает OtherLayout.SubInterfaceName
```

<a id="sym-690110"></a>

## Metasound::VertexPrivate::AssertVariantsAreWellFormed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 482 · function

```
void Metasound::VertexPrivate::AssertVariantsAreWellFormed(const FClassInterfaceData & InClassInterfaceData)
```

AST · строки 482–512

```
484 Ветка препроцессора — #if DO_CHECK
485   Перебор — for (const FVariantDescription& Variant : InClassInterfaceData.Variants)
487     Вызывает checkf(1 == Algo::CountBy(InClassInterfaceData.Variants, Variant.VariantName, [](const FVariantDescription& OtherVariant) { return OtherVariant.VariantName; }), TEXT("Variant names must be unique. Found duplicate (%s)"), *Variant.VariantName.ToString())
490   Перебор — for (const auto& Pair : InClassInterfaceData.VertexKeyToVariantIndex)
492     Вызывает checkf(Pair.Value < InClassInterfaceData.Variants.Num(), TEXT("Missing Variant for VariantVertex (%s)"), *Pair.Key.Name.ToString())
495   Перебор — for (const FInputDataVertex& Input : InClassInterfaceData.Inputs)
497     Если (Input.DataTypeName == GVariantDataTypeName)
499       Вызывает checkf(InClassInterfaceData.VariantLiterals.Contains(Input.VertexName), TEXT("Missing input defaults for input variant vertex (%s)"), *Input.VertexName.ToString())
500       Вызывает checkf(InClassInterfaceData.VertexKeyToVariantIndex.Contains(FVertexKey{Input.VertexName, EVertexDirection::Input}), TEXT("Missing variant for input variant vertex (%s)"), *Input.VertexName.ToString())
504   Перебор — for (const FOutputDataVertex& Output : InClassInterfaceData.Outputs)
506     Если (Output.DataTypeName == GVariantDataTypeName)
508       Вызывает checkf(InClassInterfaceData.VertexKeyToVariantIndex.Contains(FVertexKey{Output.VertexName, EVertexDirection::Output}), TEXT("Missing variant for output variant vertex (%s)"), *Output.VertexName.ToString())
```

<a id="sym-690111"></a>

## Metasound::VertexPrivate::AssertVariantsAreWellFormed::__anon612b102b0602

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 487 · function

```
Metasound::VertexPrivate::AssertVariantsAreWellFormed::__anon612b102b0602(const FVariantDescription& OtherVariant)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — []
487 Возвращает OtherVariant.VariantName
```

<a id="sym-690112"></a>

## Metasound::VertexPrivate::FBuildableInterface::GetClassInterfaceDataBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 514 · function

```
const VertexPrivate::FClassInterfaceDataBuilder & Metasound::VertexPrivate::FBuildableInterface::GetClassInterfaceDataBuilder() const
```

Границы Ctags · строки 514–517

```
516 Возвращает Builder
```

<a id="sym-690113"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 523 · function

```
bool Metasound::operator ==(const FInputDataVertex & InLHS,const FInputDataVertex & InRHS)
```

AST · строки 523–526

```
525 Возвращает (InLHS.VertexName == InRHS.VertexName) && (InLHS.DataTypeName == InRHS.DataTypeName)
```

<a id="sym-690114"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 528 · function

```
bool Metasound::operator !=(const FInputDataVertex & InLHS,const FInputDataVertex & InRHS)
```

AST · строки 528–531

```
530 Возвращает !(InLHS == InRHS)
```

<a id="sym-690115"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 533 · function

```
bool Metasound::operator <(const FInputDataVertex & InLHS,const FInputDataVertex & InRHS)
```

AST · строки 533–543

```
535 Если (InLHS.VertexName == InRHS.VertexName)
537   Возвращает InLHS.DataTypeName.FastLess(InRHS.DataTypeName)
539 Иначе
541   Возвращает InLHS.VertexName.FastLess(InRHS.VertexName)
```

<a id="sym-690116"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 545 · function

```
bool Metasound::operator ==(const FOutputDataVertex & InLHS,const FOutputDataVertex & InRHS)
```

AST · строки 545–548

```
547 Возвращает (InLHS.VertexName == InRHS.VertexName) && (InLHS.DataTypeName == InRHS.DataTypeName)
```

<a id="sym-690117"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 550 · function

```
bool Metasound::operator !=(const FOutputDataVertex & InLHS,const FOutputDataVertex & InRHS)
```

AST · строки 550–553

```
552 Возвращает !(InLHS == InRHS)
```

<a id="sym-690118"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 555 · function

```
bool Metasound::operator <(const FOutputDataVertex & InLHS,const FOutputDataVertex & InRHS)
```

AST · строки 555–565

```
557 Если (InLHS.VertexName == InRHS.VertexName)
559   Возвращает InLHS.DataTypeName.FastLess(InRHS.DataTypeName)
561 Иначе
563   Возвращает InLHS.VertexName.FastLess(InRHS.VertexName)
```

<a id="sym-690119"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 567 · function

```
bool Metasound::operator ==(const FEnvironmentVertex & InLHS,const FEnvironmentVertex & InRHS)
```

AST · строки 567–570

```
569 Возвращает (InLHS.VertexName == InRHS.VertexName)
```

<a id="sym-690120"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 572 · function

```
bool Metasound::operator !=(const FEnvironmentVertex & InLHS,const FEnvironmentVertex & InRHS)
```

AST · строки 572–575

```
574 Возвращает !(InLHS == InRHS)
```

<a id="sym-690121"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 577 · function

```
bool Metasound::operator <(const FEnvironmentVertex & InLHS,const FEnvironmentVertex & InRHS)
```

Возвращает результат InLHS.VertexName.FastLess с аргументами InRHS.VertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает InLHS.VertexName.FastLess(InRHS.VertexName)
```

<a id="sym-690122"></a>

## Metasound::FSubInterface::GetName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 582 · function

```
const FName Metasound::FSubInterface::GetName() const
```

AST · строки 582–585

```
584 Возвращает SubInterfaceName
```

<a id="sym-690123"></a>

## Metasound::FVariantVertex::FVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 589 · function

```
Metasound::FVariantVertex::FVariantVertex(const FVertexName & InVertexName,const FVertexName & InVariantName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

AST · строки 589–597

```
590 Инициализирует — : VertexName(InVertexName) , VariantName(InVariantName) #if WITH_EDITORONLY_DATA , Metadata(InMetadata) #endif // WITH_EDITORONLY_DATA , AccessType(InAccessType)
596 Пустое тело функции.
```

<a id="sym-690124"></a>

## Metasound::FVariantVertex::FVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 599 · function

```
Metasound::FVariantVertex::FVariantVertex(const FVertexName & InVertexName,const FName & InVariantName,const TArray<FName> & InDataTypeNames,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

AST · строки 599–608

```
600 Инициализирует — : VertexName(InVertexName) , VariantName(InVariantName) , DataTypeNames(InDataTypeNames) #if WITH_EDITORONLY_DATA , Metadata(InMetadata) #endif // WITH_EDITORONLY_DATA , AccessType(InAccessType)
607 Пустое тело функции.
```

<a id="sym-690125"></a>

## Metasound::FInputVariantVertex::FInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 610 · function

```
Metasound::FInputVariantVertex::FInputVariantVertex(const FVertexName & InVertexName,const FName & InVariantName,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType)
```

AST · строки 610–613

```
611 Инициализирует — : FVariantVertex(InVertexName, InVariantName, InMetadata, InAccessType)
612 Пустое тело функции.
```

<a id="sym-690126"></a>

## Metasound::FInputVariantVertex::FInputVariantVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 615 · function

```
Metasound::FInputVariantVertex::FInputVariantVertex(const FVertexName & InVertexName,const FName & InVariantName,const TArray<FName> & InDataTypeNames,const FDataVertexMetadata & InMetadata,EVertexAccessType InAccessType,const TArray<FLiteral> & InLiterals)
```

AST · строки 615–620

```
616 Инициализирует — : FVariantVertex(InVertexName, InVariantName, InDataTypeNames, InMetadata, InAccessType) , Literals(InLiterals)
619 Вызывает checkf(Literals.Num() == DataTypeNames.Num(), TEXT("Mismatch in number of default literals (%d) vs data types (%d). These must be equal"), Literals.Num(), DataTypeNames.Num())
```

<a id="sym-690127"></a>

## Metasound::VertexPrivate::FVariantSchema::FromClassInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 625 · function

```
FVariantSchema Metasound::VertexPrivate::FVariantSchema::FromClassInterfaceData(const VertexPrivate::FClassInterfaceData & InClassInterfaceData)
```

AST · строки 625–637

```
627 Объявляет — FVariantSchema Schema;
628 Записывает в Schema.VertexKeyToVariantIndex значение InClassInterfaceData.VertexKeyToVariantIndex
629 Записывает в Schema.Variants значение InClassInterfaceData.Variants
631 Вызывает Schema.VariantLiterals.Empty(InClassInterfaceData.VariantLiterals.Num())
632 Перебор — for (const auto& Pair : InClassInterfaceData.VariantLiterals)
634   Вызывает Schema.VariantLiterals.Add(Pair.Key, TArray<FLiteral, TInlineAllocator<2>>(Pair.Value))
636 Возвращает Schema
```

<a id="sym-690128"></a>

## Metasound::VertexPrivate::FSubInterfaceSchema::FromClassInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 639 · function

```
FSubInterfaceSchema Metasound::VertexPrivate::FSubInterfaceSchema::FromClassInterfaceData(const VertexPrivate::FClassInterfaceData & InClassInterfaceData)
```

AST · строки 639–646

```
641 Объявляет — FSubInterfaceSchema Schema;
642 Записывает в Schema.SubInterfaces значение InClassInterfaceData.SubInterfaces
643 Записывает в Schema.InputSubInterfaceLayouts значение InClassInterfaceData.InputSubInterfaceLayouts
644 Записывает в Schema.OutputSubInterfaceLayouts значение InClassInterfaceData.OutputSubInterfaceLayouts
645 Возвращает Schema
```

<a id="sym-690129"></a>

## Metasound::FInputVertexInterface::FInputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 649 · prototype

```
Metasound::FInputVertexInterface::FInputVertexInterface()
```

Явное объявление · строки 649–649

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690130"></a>

## Metasound::FInputVertexInterface::FInputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 651 · function

```
Metasound::FInputVertexInterface::FInputVertexInterface(TArray<FInputDataVertex> InVertices,TArray<VertexPrivate::FSubInterfaceLayout> InSubInterfaces)
```

AST · строки 651–655

```
652 Инициализирует — : TVertexInterfaceImpl<FInputDataVertex>(MoveTemp(InVertices)) , SubInterfaces(MoveTemp(InSubInterfaces))
654 Пустое тело функции.
```

<a id="sym-690131"></a>

## Metasound::FInputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 657 · function

```
void Metasound::FInputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TConstArrayView<FInputDataVertex>)> Callable) const
```

AST · строки 657–669

```
659 Объявляет — using namespace VertexPrivate;
661 Если (const FSubInterfaceLayout* Instances = FindSubInterfaceLayout(InSubInterfaceName))
663   Перебор — for (const FSubInterfaceLayout::FInstance& Instance : Instances->Instances)
665     Вызывает check(Vertices.IsValidIndex(Instance.Begin) && Vertices.IsValidIndex(Instance.End - 1))
666     Вызывает Callable(MakeConstArrayView<FInputDataVertex>(Vertices.GetData() + Instance.Begin, Instance.End - Instance.Begin))
```

<a id="sym-690132"></a>

## Metasound::FInputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 671 · function

```
void Metasound::FInputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TArrayView<FInputDataVertex>)> Callable)
```

AST · строки 671–683

```
673 Объявляет — using namespace VertexPrivate;
675 Если (const FSubInterfaceLayout* Instances = FindSubInterfaceLayout(InSubInterfaceName))
677   Перебор — for (const FSubInterfaceLayout::FInstance& Instance : Instances->Instances)
679     Вызывает check(Vertices.IsValidIndex(Instance.Begin) && Vertices.IsValidIndex(Instance.End - 1))
680     Вызывает Callable(MakeArrayView<FInputDataVertex>(Vertices.GetData() + Instance.Begin, Instance.End - Instance.Begin))
```

<a id="sym-690133"></a>

## Metasound::FInputVertexInterface::GetSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 685 · function

```
TConstArrayView<VertexPrivate::FSubInterfaceLayout> Metasound::FInputVertexInterface::GetSubInterfaces(const VertexPrivate::FPrivateAccessTag & InTag) const
```

AST · строки 685–688

```
687 Возвращает SubInterfaces
```

<a id="sym-690134"></a>

## Metasound::FInputVertexInterface::FindSubInterfaceLayout

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 690 · function

```
const VertexPrivate::FSubInterfaceLayout * Metasound::FInputVertexInterface::FindSubInterfaceLayout(const FName & InName) const
```

AST · строки 690–695

```
692 Объявляет — using namespace VertexPrivate;
694 Возвращает SubInterfaces.FindByPredicate(VertexPrivate::FEqualSubInterfaceName(InName))
```

<a id="sym-690135"></a>

## Metasound::FOutputVertexInterface::FOutputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 697 · prototype

```
Metasound::FOutputVertexInterface::FOutputVertexInterface()
```

Явное объявление · строки 697–697

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690136"></a>

## Metasound::FOutputVertexInterface::FOutputVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 699 · function

```
Metasound::FOutputVertexInterface::FOutputVertexInterface(TArray<FOutputDataVertex> InVertices,TArray<VertexPrivate::FSubInterfaceLayout> InSubInterfaces)
```

AST · строки 699–703

```
700 Инициализирует — : TVertexInterfaceImpl<FOutputDataVertex>(MoveTemp(InVertices)) , SubInterfaces(MoveTemp(InSubInterfaces))
702 Пустое тело функции.
```

<a id="sym-690137"></a>

## Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 705 · function

```
void Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TConstArrayView<FOutputDataVertex>)> Callable) const
```

AST · строки 705–717

```
707 Объявляет — using namespace VertexPrivate;
709 Если (const FSubInterfaceLayout* Instances = FindSubInterfaceLayout(InSubInterfaceName))
711   Перебор — for (const FSubInterfaceLayout::FInstance& Instance : Instances->Instances)
713     Вызывает check(Vertices.IsValidIndex(Instance.Begin) && Vertices.IsValidIndex(Instance.End - 1))
714     Вызывает Callable(MakeConstArrayView<FOutputDataVertex>(Vertices.GetData() + Instance.Begin, Instance.End - Instance.Begin))
```

<a id="sym-690138"></a>

## Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 719 · function

```
void Metasound::FOutputVertexInterface::ForEachSubInterfaceInstance(const FName & InSubInterfaceName,TFunctionRef<void (TArrayView<FOutputDataVertex>)> Callable)
```

AST · строки 719–731

```
721 Объявляет — using namespace VertexPrivate;
723 Если (const FSubInterfaceLayout* Instances = FindSubInterfaceLayout(InSubInterfaceName))
725   Перебор — for (const FSubInterfaceLayout::FInstance& Instance : Instances->Instances)
727     Вызывает check(Vertices.IsValidIndex(Instance.Begin) && Vertices.IsValidIndex(Instance.End - 1))
728     Вызывает Callable(MakeArrayView<FOutputDataVertex>(Vertices.GetData() + Instance.Begin, Instance.End - Instance.Begin))
```

<a id="sym-690139"></a>

## Metasound::FOutputVertexInterface::GetSubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 733 · function

```
TConstArrayView<VertexPrivate::FSubInterfaceLayout> Metasound::FOutputVertexInterface::GetSubInterfaces(const VertexPrivate::FPrivateAccessTag & InTag) const
```

AST · строки 733–736

```
735 Возвращает SubInterfaces
```

<a id="sym-690140"></a>

## Metasound::FOutputVertexInterface::FindSubInterfaceLayout

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 738 · function

```
const VertexPrivate::FSubInterfaceLayout * Metasound::FOutputVertexInterface::FindSubInterfaceLayout(const FName & InName) const
```

AST · строки 738–741

```
740 Возвращает SubInterfaces.FindByPredicate(VertexPrivate::FEqualSubInterfaceName(InName))
```

<a id="sym-690141"></a>

## Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 743 · function

```
Metasound::FEnvironmentVertexInterface::FEnvironmentVertexInterface(TArray<FEnvironmentVertex> InVertices)
```

AST · строки 743–746

```
744 Инициализирует — : TVertexInterfaceImpl<FEnvironmentVertex>(MoveTemp(InVertices))
745 Пустое тело функции.
```

<a id="sym-690142"></a>

## Metasound::FVertexInterface::FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 748 · prototype

```
Metasound::FVertexInterface::FVertexInterface()
```

Явное объявление · строки 748–748

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690143"></a>

## Metasound::FVertexInterface::FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 750 · function

```
Metasound::FVertexInterface::FVertexInterface(const FInputVertexInterface & InInputs,const FOutputVertexInterface & InOutputs)
```

AST · строки 750–754

```
751 Инициализирует — : InputInterface(InInputs) , OutputInterface(InOutputs)
753 Пустое тело функции.
```

<a id="sym-690144"></a>

## Metasound::FVertexInterface::FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 756 · function

```
Metasound::FVertexInterface::FVertexInterface(FInputVertexInterface InInputs,FOutputVertexInterface InOutputs,FEnvironmentVertexInterface InEnvironmentVariables)
```

AST · строки 756–761

```
757 Инициализирует — : InputInterface(MoveTemp(InInputs)) , OutputInterface(MoveTemp(InOutputs)) , EnvironmentInterface(MoveTemp(InEnvironmentVariables))
760 Пустое тело функции.
```

<a id="sym-690145"></a>

## Metasound::FVertexInterface::~FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 763 · prototype

```
Metasound::FVertexInterface::~FVertexInterface()
```

Явное объявление · строки 763–763

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690146"></a>

## Metasound::FVertexInterface::GetInputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 765 · function

```
const FInputVertexInterface & Metasound::FVertexInterface::GetInputInterface() const
```

Границы Ctags · строки 765–768

```
767 Возвращает InputInterface
```

<a id="sym-690147"></a>

## Metasound::FVertexInterface::GetInputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 770 · function

```
FInputVertexInterface & Metasound::FVertexInterface::GetInputInterface()
```

Границы Ctags · строки 770–773

```
772 Возвращает InputInterface
```

<a id="sym-690148"></a>

## Metasound::FVertexInterface::GetInputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 775 · function

```
const FInputDataVertex & Metasound::FVertexInterface::GetInputVertex(const FVertexName & InKey) const
```

Возвращает результат индексирования InputInterface значением InKey. Проверка допустимости индекса внутри оператора [] зависит от типа InputInterface.

Границы Ctags · строки 775–778

```
777 Возвращает InputInterface[InKey]
```

<a id="sym-690149"></a>

## Metasound::FVertexInterface::ContainsInputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 780 · function

```
bool Metasound::FVertexInterface::ContainsInputVertex(const FVertexName & InKey) const
```

Возвращает результат InputInterface.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает InputInterface.Contains(InKey)
```

<a id="sym-690150"></a>

## Metasound::FVertexInterface::GetOutputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 785 · function

```
const FOutputVertexInterface & Metasound::FVertexInterface::GetOutputInterface() const
```

Границы Ctags · строки 785–788

```
787 Возвращает OutputInterface
```

<a id="sym-690151"></a>

## Metasound::FVertexInterface::GetOutputInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 790 · function

```
FOutputVertexInterface & Metasound::FVertexInterface::GetOutputInterface()
```

Границы Ctags · строки 790–793

```
792 Возвращает OutputInterface
```

<a id="sym-690152"></a>

## Metasound::FVertexInterface::GetOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 795 · function

```
const FOutputDataVertex & Metasound::FVertexInterface::GetOutputVertex(const FVertexName & InName) const
```

Возвращает результат индексирования OutputInterface значением InName. Проверка допустимости индекса внутри оператора [] зависит от типа OutputInterface.

Границы Ctags · строки 795–798

```
797 Возвращает OutputInterface[InName]
```

<a id="sym-690153"></a>

## Metasound::FVertexInterface::ContainsOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 800 · function

```
bool Metasound::FVertexInterface::ContainsOutputVertex(const FVertexName & InName) const
```

Возвращает результат OutputInterface.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает OutputInterface.Contains(InName)
```

<a id="sym-690154"></a>

## Metasound::FVertexInterface::GetEnvironmentInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 805 · function

```
const FEnvironmentVertexInterface & Metasound::FVertexInterface::GetEnvironmentInterface() const
```

Границы Ctags · строки 805–808

```
807 Возвращает EnvironmentInterface
```

<a id="sym-690155"></a>

## Metasound::FVertexInterface::GetEnvironmentInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 810 · function

```
FEnvironmentVertexInterface & Metasound::FVertexInterface::GetEnvironmentInterface()
```

Границы Ctags · строки 810–813

```
812 Возвращает EnvironmentInterface
```

<a id="sym-690156"></a>

## Metasound::FVertexInterface::GetEnvironmentVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 815 · function

```
const FEnvironmentVertex & Metasound::FVertexInterface::GetEnvironmentVertex(const FVertexName & InKey) const
```

Возвращает результат индексирования EnvironmentInterface значением InKey. Проверка допустимости индекса внутри оператора [] зависит от типа EnvironmentInterface.

Границы Ctags · строки 815–818

```
817 Возвращает EnvironmentInterface[InKey]
```

<a id="sym-690157"></a>

## Metasound::FVertexInterface::ContainsEnvironmentVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 820 · function

```
bool Metasound::FVertexInterface::ContainsEnvironmentVertex(const FVertexName & InKey) const
```

Возвращает результат EnvironmentInterface.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–823

```
822 Возвращает EnvironmentInterface.Contains(InKey)
```

<a id="sym-690158"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 825 · function

```
bool Metasound::operator ==(const FVertexInterface & InLHS,const FVertexInterface & InRHS)
```

AST · строки 825–832

```
827 Объявляет — const bool bIsEqual = (InLHS.InputInterface == InRHS.InputInterface) && (InLHS.OutputInterface == InRHS.OutputInterface) && (InLHS.EnvironmentInterface == InRHS.EnvironmentInterface);
831 Возвращает bIsEqual
```

<a id="sym-690159"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 834 · function

```
bool Metasound::operator !=(const FVertexInterface & InLHS,const FVertexInterface & InRHS)
```

AST · строки 834–837

```
836 Возвращает !(InLHS == InRHS)
```

<a id="sym-690160"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 841 · function

```
Metasound::FClassInterface::FClassInterface(const FVertexInterface & InVertexInterface)
```

AST · строки 841–855

```
843 Перебор — for (const FInputDataVertex& Vertex : InVertexInterface.GetInputInterface())
845   Вызывает Inputs.Add(Vertex)
847 Перебор — for (const FOutputDataVertex& Vertex : InVertexInterface.GetOutputInterface())
849   Вызывает Outputs.Add(Vertex)
851 Перебор — for (const FEnvironmentVertex& Vertex : InVertexInterface.GetEnvironmentInterface())
853   Вызывает EnvironmentVariables.Add(Vertex)
```

<a id="sym-690161"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 857 · function

```
Metasound::FClassInterface::FClassInterface(const FClassInterface & Other)
```

AST · строки 857–864

```
858 Инициализирует — : VariantSchema(Other.VariantSchema ? MakeUnique<VertexPrivate::FVariantSchema>(*Other.VariantSchema) : nullptr) , SubInterfaceSchema(Other.SubInterfaceSchema ? MakeUnique<VertexPrivate::FSubInterfaceSchema>(*Other.SubInterfaceSchema) : nullptr) , Inputs(Other.Inputs) , Outputs(Other.Outputs) , EnvironmentVariables(Other.EnvironmentVariables)
863 Пустое тело функции.
```

<a id="sym-690162"></a>

## Metasound::FClassInterface::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 866 · function

```
FClassInterface & Metasound::FClassInterface::operator =(const FClassInterface & Other)
```

Границы Ctags · строки 866–877

```
868 Если (this != &Other)
870   Записывает в VariantSchema значение Other.VariantSchema ? MakeUnique<VertexPrivate::FVariantSchema>(*Other.VariantSchema) : nullptr
871   Записывает в SubInterfaceSchema значение Other.SubInterfaceSchema ? MakeUnique<VertexPrivate::FSubInterfaceSchema>(*Other.SubInterfaceSchema) : nullptr
872   Записывает в Inputs значение Other.Inputs
873   Записывает в Outputs значение Other.Outputs
874   Записывает в EnvironmentVariables значение Other.EnvironmentVariables
876 Возвращает *this
```

<a id="sym-690163"></a>

## Metasound::FClassInterface::operator FVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 879 · function

```
Metasound::FClassInterface::operator FVertexInterface() const
```

Возвращает результат CreateVertexInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 879–882

```
881 Возвращает CreateVertexInterface()
```

<a id="sym-690164"></a>

## Metasound::FClassInterface::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 884 · function

```
FVertexInterface Metasound::FClassInterface::CreateVertexInterface() const
```

AST · строки 884–916

```
886 Объявляет — using namespace VertexPrivate;
888 Объявляет — FVertexInterface Interface{ FInputVertexInterface{}, FOutputVertexInterface{}, FEnvironmentVertexInterface{EnvironmentVariables}};
894 Объявляет — FInputInterfaceConfigurationBuilder::FBuildParams Params { .VertexDirection = EVertexDirection::Input, .ClassVertices = Inputs, .VariantSchema = VariantSchema.Get(), .SubInterfaceSchema = SubInterfaceSchema.Get(), };
901 Вызывает FInputInterfaceConfigurationBuilder(Interface.GetInputInterface()).Build(Params)
905 Объявляет — FOutputInterfaceConfigurationBuilder::FBuildParams Params { .VertexDirection = EVertexDirection::Output, .ClassVertices = Outputs, .VariantSchema = VariantSchema.Get(), .SubInterfaceSchema = SubInterfaceSchema.Get(), };
912 Вызывает FOutputInterfaceConfigurationBuilder(Interface.GetOutputInterface()).Build(Params)
915 Возвращает Interface
```

<a id="sym-690165"></a>

## Metasound::FClassInterface::FClassInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 918 · function

```
Metasound::FClassInterface::FClassInterface(const VertexPrivate::FClassInterfaceData & InClassInterfaceData)
```

AST · строки 918–937

```
919 Инициализирует — : Inputs(InClassInterfaceData.Inputs) , Outputs(InClassInterfaceData.Outputs) , EnvironmentVariables(InClassInterfaceData.EnvironmentVariables)
923 Объявляет — using namespace VertexPrivate;
925 Вызывает AssertSubInterfacesAreWellFormed(InClassInterfaceData)
926 Вызывает AssertVariantsAreWellFormed(InClassInterfaceData)
928 Если (InClassInterfaceData.SubInterfaces.Num())
930   Записывает в SubInterfaceSchema значение MakeUnique<FSubInterfaceSchema>(FSubInterfaceSchema::FromClassInterfaceData(InClassInterfaceData))
933 Если (InClassInterfaceData.Variants.Num())
935   Записывает в VariantSchema значение MakeUnique<FVariantSchema>(FVariantSchema::FromClassInterfaceData(InClassInterfaceData))
```

<a id="sym-690166"></a>

## Metasound::FClassInterface::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 939 · function

```
FVertexInterface Metasound::FClassInterface::CreateVertexInterface(const TMap<FName,uint32> & InSubInterfaceCounts,const TMap<FName,FName> & InVariantSelections) const
```

AST · строки 939–981

```
941 Объявляет — using namespace VertexPrivate;
943 Объявляет — FVertexInterface Interface{ FInputVertexInterface{}, FOutputVertexInterface{}, FEnvironmentVertexInterface{EnvironmentVariables}};
950 Объявляет — FInputInterfaceConfigurationBuilder::FBuildParams Params { .VertexDirection = EVertexDirection::Input, .ClassVertices = Inputs, .VariantSchema = VariantSchema.Get(), .VariantSelectionsMap = &InVariantSelections, .SubInterfaceSchema = SubInterfaceSchema.Get(), .SubInterfaceCountsMap = &InSubInterfaceCounts };
961 Вызывает FInputInterfaceConfigurationBuilder(Interface.GetInputInterface()).Build(Params)
966 Объявляет — FOutputInterfaceConfigurationBuilder::FBuildParams Params { .VertexDirection = EVertexDirection::Output, .ClassVertices = Outputs, .VariantSchema = VariantSchema.Get(), .VariantSelectionsMap = &InVariantSelections, .SubInterfaceSchema = SubInterfaceSchema.Get(), .SubInterfaceCountsMap = &InSubInterfaceCounts };
977 Вызывает FOutputInterfaceConfigurationBuilder(Interface.GetOutputInterface()).Build(Params)
980 Возвращает Interface
```

<a id="sym-690167"></a>

## Metasound::FClassInterface::GetSubInterfaceDescriptions

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 983 · function

```
TConstArrayView<FSubInterfaceDescription> Metasound::FClassInterface::GetSubInterfaceDescriptions() const
```

AST · строки 983–990

```
985 Если (SubInterfaceSchema)
987   Возвращает SubInterfaceSchema->SubInterfaces
989 Возвращает {}
```

<a id="sym-690168"></a>

## Metasound::FClassInterface::GetVariantDescriptions

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 992 · function

```
TConstArrayView<FVariantDescription> Metasound::FClassInterface::GetVariantDescriptions() const
```

AST · строки 992–999

```
994 Если (VariantSchema)
996   Возвращает VariantSchema->Variants
998 Возвращает {}
```

<a id="sym-690169"></a>

## Metasound::FClassInterface::FindVariantDescriptionForInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1001 · function

```
const FVariantDescription * Metasound::FClassInterface::FindVariantDescriptionForInput(const FVertexName & InVertexName) const
```

AST · строки 1001–1011

```
1003 Если (VariantSchema)
1005   Если (const uint8* Idx = VariantSchema->VertexKeyToVariantIndex.Find(VertexPrivate::FVertexKey{InVertexName, VertexPrivate::EVertexDirection::Input}))
1007     Возвращает &VariantSchema->Variants[*Idx]
1010 Возвращает nullptr
```

<a id="sym-690170"></a>

## Metasound::FClassInterface::FindVariantDescriptionForOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1013 · function

```
const FVariantDescription * Metasound::FClassInterface::FindVariantDescriptionForOutput(const FVertexName & InVertexName) const
```

AST · строки 1013–1023

```
1015 Если (VariantSchema)
1017   Если (const uint8* Idx = VariantSchema->VertexKeyToVariantIndex.Find(VertexPrivate::FVertexKey{InVertexName, VertexPrivate::EVertexDirection::Output}))
1019     Возвращает &VariantSchema->Variants[*Idx]
1022 Возвращает nullptr
```

<a id="sym-690171"></a>

## Metasound::VertexPrivate::TAssertOnDuplicateName::TAssertOnDuplicateName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1030 · function

```
Metasound::VertexPrivate::TAssertOnDuplicateName::TAssertOnDuplicateName(const ElementType & InNewElement,const ArrayType & InArray,const TCHAR * InArrayTypeName)
```

AST · строки 1030–1037

```
1032 Объявляет — auto HasSameName = [&InNewElement](const ArrayType::ElementType& InElement) -> bool { return InElement.VertexName == InNewElement.VertexName; };
1036 Вызывает checkf(Algo::NoneOf<ArrayType>(InArray, HasSameName), TEXT("Cannot have duplicate %s with same name (%s)"), InArrayTypeName, *InNewElement.VertexName.ToString())
```

<a id="sym-690172"></a>

## Metasound::VertexPrivate::TAssertOnDuplicateName::TAssertOnDuplicateName::__anon612b102b0702

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1033 · function

```
bool Metasound::VertexPrivate::TAssertOnDuplicateName::TAssertOnDuplicateName::__anon612b102b0702(const ArrayType::ElementType& InElement)
```

Лямбда AST · строки 1033–1035

```
1032 Захват лямбды — [&InNewElement]
1034 Возвращает InElement.VertexName == InNewElement.VertexName
```

<a id="sym-690173"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::GetClassInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1040 · function

```
const FClassInterfaceData & Metasound::VertexPrivate::FClassInterfaceDataBuilder::GetClassInterfaceData() const
```

Границы Ctags · строки 1040–1043

```
1042 Возвращает ClassInterfaceData
```

<a id="sym-690174"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1045 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FInputDataVertex * InInputVertex)
```

AST · строки 1045–1050

```
1047 Вызывает check(InInputVertex)
1048 Операция — TAssertOnDuplicateName{*InInputVertex, ClassInterfaceData.Inputs, TEXT("inputs")}
1049 Вызывает ClassInterfaceData.Inputs.Add(*InInputVertex)
```

<a id="sym-690175"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1052 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FOutputDataVertex * InOutputVertex)
```

AST · строки 1052–1057

```
1054 Вызывает check(InOutputVertex)
1055 Операция — TAssertOnDuplicateName{*InOutputVertex, ClassInterfaceData.Outputs, TEXT("outputs")}
1056 Вызывает ClassInterfaceData.Outputs.Add(*InOutputVertex)
```

<a id="sym-690176"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1059 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FEnvironmentVertex * InEnvironmentVertex)
```

AST · строки 1059–1064

```
1061 Вызывает check(InEnvironmentVertex)
1062 Операция — TAssertOnDuplicateName{*InEnvironmentVertex, ClassInterfaceData.EnvironmentVariables, TEXT("environment variables")}
1063 Вызывает ClassInterfaceData.EnvironmentVariables.Add(*InEnvironmentVertex)
```

<a id="sym-690177"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1066 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FSubInterface * InSubInterface)
```

AST · строки 1066–1079

```
1068 Вызывает check(InSubInterface)
1070 Объявляет — const FClassInterfaceDataBuilder& SubInterfaceBuilder = InSubInterface->GetClassInterfaceDataBuilder();
1072 Вызывает checkf(!SubInterfaceBuilder.ContainsAnySubInterfaces(), TEXT("Cannot have a sub interface nested in a sub interface (%s)"), *InSubInterface->GetName().ToString())
1075 Вызывает AddSubInterfaceVertices(InSubInterface->GetName(), SubInterfaceBuilder.GetClassInterfaceData())
1078 Вызывает MergeSubInterfaceVariantData(SubInterfaceBuilder.GetClassInterfaceData())
```

<a id="sym-690178"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1081 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FSubInterfaceDescription * InSubInterfaceDescription)
```

AST · строки 1081–1087

```
1083 Вызывает check(InSubInterfaceDescription)
1084 Вызывает checkf(!ContainsSubInterfaceDescription(ClassInterfaceData, InSubInterfaceDescription->SubInterfaceName), TEXT("Sub interface descriptions must have unique names. Found duplicate name (%s)"), *InSubInterfaceDescription->SubInterfaceName.ToString())
1086 Вызывает ClassInterfaceData.SubInterfaces.Add(*InSubInterfaceDescription)
```

<a id="sym-690179"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1089 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FInputVariantVertex * InInputVariantVertex)
```

AST с фрагментами · строки 1089–1111

```
1091 Вызывает check(InInputVariantVertex)
1094 Операция — TAssertOnDuplicateName{*InInputVariantVertex, ClassInterfaceData.Inputs, TEXT("inputs")}
1096 Вызывает ClassInterfaceData.Inputs.Add(FInputDataVertex{ InInputVariantVertex->VertexName, GVariantDataTypeName, #if WITH_EDITORONLY_DATA InInputVariantVertex->Metadata, #else FDataVertexMetadata{}, #endif InInputVariantVertex->AccessType })
1108 Вызывает ClassInterfaceData.VariantLiterals.Emplace(InInputVariantVertex->VertexName, InInputVariantVertex->Literals)
1109 Объявляет — uint8 VariantIndex = FindOrAddVariant(*InInputVariantVertex);
1110 Вызывает ClassInterfaceData.VertexKeyToVariantIndex.Add(FVertexKey{InInputVariantVertex->VertexName, EVertexDirection::Input}, VariantIndex)
```

<a id="sym-690180"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1113 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::Add(const FOutputVariantVertex * InOutputVariantVertex)
```

AST с фрагментами · строки 1113–1132

```
1115 Вызывает check(InOutputVariantVertex)
1118 Операция — TAssertOnDuplicateName{*InOutputVariantVertex, ClassInterfaceData.Outputs, TEXT("outputs")}
1119 Вызывает ClassInterfaceData.Outputs.Add(FOutputDataVertex{ InOutputVariantVertex->VertexName, GVariantDataTypeName, #if WITH_EDITORONLY_DATA InOutputVariantVertex->Metadata, #else FDataVertexMetadata{}, #endif InOutputVariantVertex->AccessType})
1130 Объявляет — uint8 VariantIndex = FindOrAddVariant(*InOutputVariantVertex);
1131 Вызывает ClassInterfaceData.VertexKeyToVariantIndex.Add(FVertexKey{InOutputVariantVertex->VertexName, EVertexDirection::Output}, VariantIndex)
```

<a id="sym-690181"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::AddSubInterfaceVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1134 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::AddSubInterfaceVertices(const FName & InSubInterfaceName,const FClassInterfaceData & InSubInterfaceData)
```

AST · строки 1134–1166

```
1136 Если (InSubInterfaceData.Inputs.Num())
1138   Вызывает ClassInterfaceData.InputSubInterfaceLayouts.Add(FSubInterfaceClassLayout { .SubInterfaceName = InSubInterfaceName, .Begin = CastToSubInterfaceInstancePositionChecked(ClassInterfaceData.Inputs.Num()), .End = CastToSubInterfaceInstancePositionChecked(ClassInterfaceData.Inputs.Num() + InSubInterfaceData.Inputs.Num()) })
1145   Вызывает ClassInterfaceData.Inputs.Append(InSubInterfaceData.Inputs)
1149   Вызывает checkf(InSubInterfaceData.Outputs.Num() == 0, TEXT("FSubInterface declarations must only contain inputs Or outputs. Inputs AND outputs found in sub interface (%s)"), *InSubInterfaceName.ToString())
1152 Иначе
1152   Если (InSubInterfaceData.Outputs.Num())
1154     Вызывает ClassInterfaceData.OutputSubInterfaceLayouts.Add(FSubInterfaceClassLayout { .SubInterfaceName = InSubInterfaceName, .Begin = CastToSubInterfaceInstancePositionChecked(ClassInterfaceData.Outputs.Num()), .End = CastToSubInterfaceInstancePositionChecked(ClassInterfaceData.Outputs.Num() + InSubInterfaceData.Outputs.Num()) })
1161     Вызывает ClassInterfaceData.Outputs.Append(InSubInterfaceData.Outputs)
1164     Вызывает checkf(InSubInterfaceData.Inputs.Num() == 0, TEXT("FSubInterface declarations must only contain inputs Or outputs. Inputs AND outputs found in sub interface (%s)"), *InSubInterfaceName.ToString())
```

<a id="sym-690182"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::MergeSubInterfaceVariantData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1168 · function

```
void Metasound::VertexPrivate::FClassInterfaceDataBuilder::MergeSubInterfaceVariantData(const FClassInterfaceData & InSubInterfaceData)
```

AST · строки 1168–1203

```
1171 Объявляет — TSortedMap<uint8, uint8> SubInterfaceVariantRemap;
1172 Цикл — for (int32 VGIndex = 0; VGIndex < InSubInterfaceData.Variants.Num(); VGIndex++)
1174   Объявляет — const FVariantDescription& Variant = InSubInterfaceData.Variants[VGIndex];
1177   Объявляет — int32 NewIndex = IndexOfVariant(Variant.VariantName);
1178   Если (INDEX_NONE == NewIndex)
1180     Записывает в NewIndex значение ClassInterfaceData.Variants.Num()
1181     Вызывает checkf((NewIndex >= TNumericLimits<uint8>::Min()) && (NewIndex <= TNumericLimits<uint8>::Max()), TEXT("There are too many variants (%d). Last variant (%s)"), NewIndex, *Variant.VariantName.ToString())
1183     Вызывает ClassInterfaceData.Variants.Add(Variant)
1186   Иначе
1189     Объявляет — FVariantDescription& ExistingVariant = ClassInterfaceData.Variants[NewIndex];
1190     Вызывает checkf(ExistingVariant.DataTypes == Variant.DataTypes, TEXT("Cannot have inconsistent data types in variant (%s)"), *ExistingVariant.VariantName.ToString())
1194   Вызывает SubInterfaceVariantRemap.Add(static_cast<uint8>(VGIndex), static_cast<uint8>(NewIndex))
1197 Перебор — for (const TPair<FVertexKey, uint8>& KeyToVariant : InSubInterfaceData.VertexKeyToVariantIndex)
1199   Вызывает ClassInterfaceData.VertexKeyToVariantIndex.Add(KeyToVariant.Key, SubInterfaceVariantRemap[KeyToVariant.Value])
1202 Вызывает ClassInterfaceData.VariantLiterals.Append(InSubInterfaceData.VariantLiterals)
```

<a id="sym-690183"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::FindOrAddVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1205 · function

```
uint8 Metasound::VertexPrivate::FClassInterfaceDataBuilder::FindOrAddVariant(const FVariantVertex & InVariantVertex)
```

AST · строки 1205–1227

```
1207 Объявляет — int32 Index = IndexOfVariant(InVariantVertex.VariantName);
1208 Если (INDEX_NONE == Index)
1210   Записывает в Index значение ClassInterfaceData.Variants.Num()
1211   Вызывает ClassInterfaceData.Variants.Add( FVariantDescription { .VariantName=InVariantVertex.VariantName, .DataTypes=InVariantVertex.DataTypeNames } )
1220 Объявляет — FVariantDescription& Variant = ClassInterfaceData.Variants[Index];
1222 Вызывает checkf(Algo::Compare(Variant.DataTypes, InVariantVertex.DataTypeNames), TEXT("Cannot have inconsistent data types in variant (%s) on vertex (%s)"), *InVariantVertex.VariantName.ToString(), *InVariantVertex.VertexName.ToString())
1224 Вызывает checkf((Index >= TNumericLimits<uint8>::Min()) && (Index <= TNumericLimits<uint8>::Max()), TEXT("There are too many variants (%d). Last variant (%s)"), Index, *InVariantVertex.VariantName.ToString())
1226 Возвращает static_cast<uint8>(Index)
```

<a id="sym-690184"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::ContainsAnySubInterfaces

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1229 · function

```
bool Metasound::VertexPrivate::FClassInterfaceDataBuilder::ContainsAnySubInterfaces() const
```

AST · строки 1229–1234

```
1231 Возвращает !(ClassInterfaceData.SubInterfaces.IsEmpty() && ClassInterfaceData.InputSubInterfaceLayouts.IsEmpty() && ClassInterfaceData.OutputSubInterfaceLayouts.IsEmpty())
```

<a id="sym-690185"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::IndexOfVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1236 · function

```
int32 Metasound::VertexPrivate::FClassInterfaceDataBuilder::IndexOfVariant(const FName & InName) const
```

AST · строки 1236–1243

```
1238 Если (InName.IsNone())
1240   Возвращает INDEX_NONE
1242 Возвращает ClassInterfaceData.Variants.IndexOfByPredicate([&InName](const FVariantDescription& InVariant) { return InVariant.VariantName == InName; })
```

<a id="sym-690186"></a>

## Metasound::VertexPrivate::FClassInterfaceDataBuilder::IndexOfVariant::__anon612b102b0802

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1242 · function

```
Metasound::VertexPrivate::FClassInterfaceDataBuilder::IndexOfVariant::__anon612b102b0802(const FVariantDescription& InVariant)
```

Лямбда AST · строки 1242–1242

```
1242 Захват лямбды — [&InName]
1242 Возвращает InVariant.VariantName == InName
```

<a id="sym-690187"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertex.cpp, строка 1247 · function

```
FString LexToString(Metasound::EVertexAccessType InAccessType)
```

AST · строки 1247–1260

```
1249 Объявляет — using namespace Metasound;
1251 Выбор ветви — switch (InAccessType)
1253   Ветка EVertexAccessType::Value
1254     Возвращает TEXT("Value")
1256   Ветка EVertexAccessType::Reference
1257   Ветка default
1258     Возвращает TEXT("Reference")
```

<a id="sym-690188"></a>

## Metasound::VertexDataPrivate::CheckAccessTypeCompatibility

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 24 · function

```
void Metasound::VertexDataPrivate::CheckAccessTypeCompatibility(const FDataVertex & InDataVertex,const FAnyDataReference & InDataReference)
```

AST · строки 24–48

```
26 Объявляет — bool bIsCompatible = false;
27 Объявляет — const EDataReferenceAccessType ReferenceAccessType = InDataReference.GetAccessType();
29 Выбор ветви — switch (InDataVertex.AccessType)
31   Ветка EVertexAccessType::Reference
33     Записывает в bIsCompatible значение (EDataReferenceAccessType::Read == ReferenceAccessType) || (EDataReferenceAccessType::Write == ReferenceAccessType) || (EDataReferenceAccessType::Value == ReferenceAccessType)
34     Выходит из ближайшего цикла или switch — break;
36   Ветка EVertexAccessType::Value
38     Записывает в bIsCompatible значение EDataReferenceAccessType::Value == ReferenceAccessType
39     Выходит из ближайшего цикла или switch — break;
41   Ветка default
43     Вызывает checkNoEntry()
47 Вызывает checkf(bIsCompatible, TEXT("Vertex access type \"%s\" is incompatible with data access type \"%s\" on vertex \"%s\" on node \"%s\""), *LexToString(InDataVertex.AccessType), *LexToString(ReferenceAccessType), *InDataVertex.VertexName.ToString(), METASOUND_DEBUG_ACTIVE_NODE_NAME)
```

<a id="sym-690189"></a>

## Metasound::VertexDataPrivate::DataReferenceAccessTypeToVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 50 · function

```
EVertexAccessType Metasound::VertexDataPrivate::DataReferenceAccessTypeToVertexAccessType(EDataReferenceAccessType InReferenceAccessType)
```

AST · строки 50–64

```
52 Выбор ветви — switch (InReferenceAccessType)
54   Ветка EDataReferenceAccessType::Read
55   Ветка EDataReferenceAccessType::Write
56     Возвращает EVertexAccessType::Reference
58   Ветка EDataReferenceAccessType::Value
59     Возвращает EVertexAccessType::Value
61   Ветка default
62     Возвращает EVertexAccessType::Reference
```

<a id="sym-690190"></a>

## Metasound::VertexDataPrivate::FInputBinding::FInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 66 · function

```
Metasound::VertexDataPrivate::FInputBinding::FInputBinding(FInputDataVertex && InVertex)
```

AST · строки 66–69

```
67 Инициализирует — : Vertex(MoveTemp(InVertex))
68 Пустое тело функции.
```

<a id="sym-690191"></a>

## Metasound::VertexDataPrivate::FInputBinding::FInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 71 · function

```
Metasound::VertexDataPrivate::FInputBinding::FInputBinding(const FInputDataVertex & InVertex)
```

AST · строки 71–74

```
72 Инициализирует — : Vertex(InVertex)
73 Пустое тело функции.
```

<a id="sym-690192"></a>

## Metasound::VertexDataPrivate::FInputBinding::FInputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 76 · function

```
Metasound::VertexDataPrivate::FInputBinding::FInputBinding(const FVertexName & InVertexName,FAnyDataReference && InReference)
```

AST · строки 76–80

```
77 Инициализирует — : Vertex(InVertexName, InReference.GetDataTypeName(), FDataVertexMetadata{}, DataReferenceAccessTypeToVertexAccessType(InReference.GetAccessType()))
79 Вызывает Set(MoveTemp(InReference))
```

<a id="sym-690193"></a>

## Metasound::VertexDataPrivate::FInputBinding::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 82 · function

```
void Metasound::VertexDataPrivate::FInputBinding::Set(FAnyDataReference && InAnyDataReference)
```

AST · строки 82–87

```
84 Вызывает check(IsCastable(InAnyDataReference.GetDataTypeName(),Vertex.DataTypeName))
85 Вызывает Data.Emplace(MoveTemp(InAnyDataReference))
86 Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-690194"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 89 · function

```
const FInputDataVertex & Metasound::VertexDataPrivate::FInputBinding::GetVertex() const
```

Границы Ctags · строки 89–92

```
91 Возвращает Vertex
```

<a id="sym-690195"></a>

## Metasound::VertexDataPrivate::FInputBinding::SetDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 94 · function

```
void Metasound::VertexDataPrivate::FInputBinding::SetDefaultLiteral(const FLiteral & InLiteral)
```

Передаёт управление Vertex.SetDefaultLiteral с аргументами InLiteral. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Vertex.SetDefaultLiteral(InLiteral)
```

<a id="sym-690196"></a>

## Metasound::VertexDataPrivate::FInputBinding::IsBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 99 · function

```
bool Metasound::VertexDataPrivate::FInputBinding::IsBound() const
```

Возвращает результат Data.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Data.IsSet()
```

<a id="sym-690197"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 104 · function

```
EDataReferenceAccessType Metasound::VertexDataPrivate::FInputBinding::GetAccessType() const
```

AST · строки 104–111

```
106 Если (Data.IsSet())
108   Возвращает Data->GetAccessType()
110 Возвращает EDataReferenceAccessType::None
```

<a id="sym-690198"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 114 · function

```
const FAnyDataReference * Metasound::VertexDataPrivate::FInputBinding::GetDataReference() const
```

Возвращает результат Data.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Data.GetPtrOrNull()
```

<a id="sym-690199"></a>

## Metasound::VertexDataPrivate::FInputBinding::GetDataReferenceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 119 · function

```
FDataReferenceID Metasound::VertexDataPrivate::FInputBinding::GetDataReferenceID() const
```

AST · строки 119–126

```
121 Если (Data.IsSet())
123   Возвращает Metasound::GetDataReferenceID(*Data)
125 Возвращает nullptr
```

<a id="sym-690200"></a>

## Metasound::VertexDataPrivate::FInputBinding::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 129 · function

```
void Metasound::VertexDataPrivate::FInputBinding::Bind(FInputBinding & InBinding)
```

AST · строки 129–149

```
131 Вызывает check(IsCastable(InBinding.GetVertex().DataTypeName,Vertex.DataTypeName))
133 Если (Data.IsSet())
135   Если (InBinding.Data.IsSet())
137     Записывает в *InBinding.Data значение *Data
139   Иначе
141     Записывает в InBinding.Data значение Data
144 Иначе
144   Если (InBinding.Data.IsSet())
146     Записывает в Data значение InBinding.Data
147     Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-690201"></a>

## Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 151 · function

```
Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding(FOutputDataVertex && InVertex)
```

AST · строки 151–154

```
152 Инициализирует — : Vertex(MoveTemp(InVertex))
153 Пустое тело функции.
```

<a id="sym-690202"></a>

## Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 156 · function

```
Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding(const FOutputDataVertex & InVertex)
```

AST · строки 156–159

```
157 Инициализирует — : Vertex(InVertex)
158 Пустое тело функции.
```

<a id="sym-690203"></a>

## Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 161 · function

```
Metasound::VertexDataPrivate::FOutputBinding::FOutputBinding(const FVertexName & InVertexName,FAnyDataReference && InReference)
```

AST · строки 161–165

```
162 Инициализирует — : Vertex(InVertexName, InReference.GetDataTypeName(), FDataVertexMetadata{}, DataReferenceAccessTypeToVertexAccessType(InReference.GetAccessType()))
164 Вызывает Set(MoveTemp(InReference))
```

<a id="sym-690204"></a>

## Metasound::VertexDataPrivate::FOutputBinding::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 167 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::Set(FAnyDataReference && InAnyDataReference)
```

AST · строки 167–172

```
169 Вызывает check(IsCastable(InAnyDataReference.GetDataTypeName(),Vertex.DataTypeName))
170 Вызывает Data.Emplace(MoveTemp(InAnyDataReference))
171 Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-690205"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 174 · function

```
const FOutputDataVertex & Metasound::VertexDataPrivate::FOutputBinding::GetVertex() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Vertex
```

<a id="sym-690206"></a>

## Metasound::VertexDataPrivate::FOutputBinding::IsBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 179 · function

```
bool Metasound::VertexDataPrivate::FOutputBinding::IsBound() const
```

Возвращает результат Data.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает Data.IsSet()
```

<a id="sym-690207"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 184 · function

```
EDataReferenceAccessType Metasound::VertexDataPrivate::FOutputBinding::GetAccessType() const
```

AST · строки 184–191

```
186 Если (Data.IsSet())
188   Возвращает Data->GetAccessType()
190 Возвращает EDataReferenceAccessType::None
```

<a id="sym-690208"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 194 · function

```
const FAnyDataReference * Metasound::VertexDataPrivate::FOutputBinding::GetDataReference() const
```

Возвращает результат Data.GetPtrOrNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает Data.GetPtrOrNull()
```

<a id="sym-690209"></a>

## Metasound::VertexDataPrivate::FOutputBinding::GetDataReferenceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 199 · function

```
FDataReferenceID Metasound::VertexDataPrivate::FOutputBinding::GetDataReferenceID() const
```

AST · строки 199–206

```
201 Если (Data.IsSet())
203   Возвращает Metasound::GetDataReferenceID(*Data)
205 Возвращает nullptr
```

<a id="sym-690210"></a>

## Metasound::VertexDataPrivate::FOutputBinding::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 209 · function

```
void Metasound::VertexDataPrivate::FOutputBinding::Bind(FOutputBinding & InBinding)
```

AST · строки 209–218

```
211 Вызывает check(Vertex.DataTypeName == InBinding.GetVertex().DataTypeName)
213 Если (InBinding.Data.IsSet())
215   Записывает в Data значение InBinding.Data
216   Вызывает CheckAccessTypeCompatibility(Vertex, *Data)
```

<a id="sym-690211"></a>

## Metasound::VertexDataPrivate::EmplaceBindings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 221 · function

```
void Metasound::VertexDataPrivate::EmplaceBindings(TArray<TBindingType<VertexType>> & InArray,const TVertexInterfaceImpl<VertexType> & InVertexInterface)
```

AST · строки 221–227

```
223 Перебор — for (const VertexType& DataVertex : InVertexInterface)
225   Вызывает InArray.Emplace(DataVertex)
```

<a id="sym-690212"></a>

## Metasound::VertexDataPrivate::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 230 · function

```
BindingType * Metasound::VertexDataPrivate::Find(TArray<BindingType> & InBindings,const FVertexName & InVertexName)
```

AST · строки 230–237

```
232 Объявляет — auto IsVertexWithName = [&InVertexName](const BindingType& InBinding) { return InBinding.GetVertex().VertexName == InVertexName; };
236 Возвращает InBindings.FindByPredicate(IsVertexWithName)
```

<a id="sym-690213"></a>

## Metasound::VertexDataPrivate::Find::__anondf511fe50102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 233 · function

```
Metasound::VertexDataPrivate::Find::__anondf511fe50102(const BindingType& InBinding)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&InVertexName]
234 Возвращает InBinding.GetVertex().VertexName == InVertexName
```

<a id="sym-690214"></a>

## Metasound::VertexDataPrivate::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 240 · function

```
const BindingType * Metasound::VertexDataPrivate::Find(const TArray<BindingType> & InBindings,const FVertexName & InVertexName)
```

AST · строки 240–247

```
242 Объявляет — auto IsVertexWithName = [&InVertexName](const BindingType& InBinding) { return InBinding.GetVertex().VertexName == InVertexName; };
246 Возвращает InBindings.FindByPredicate(IsVertexWithName)
```

<a id="sym-690215"></a>

## Metasound::VertexDataPrivate::Find::__anondf511fe50202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 243 · function

```
Metasound::VertexDataPrivate::Find::__anondf511fe50202(const BindingType& InBinding)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [&InVertexName]
244 Возвращает InBinding.GetVertex().VertexName == InVertexName
```

<a id="sym-690216"></a>

## Metasound::VertexDataPrivate::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 250 · function

```
void Metasound::VertexDataPrivate::SetVertex(bool bIsVertexInterfaceFrozen,TArray<BindingType> & InBindings,const FVertexName & InVertexName,FAnyDataReference && InDataReference)
```

AST · строки 250–275

```
252 Если (BindingType* Binding = Find(InBindings, InVertexName))
254   Если (IsCastable( InDataReference.GetDataTypeName(), // Incoming ref. (dynamic reference). Binding->GetVertex().DataTypeName // Type of this pin. (must be derived from this or equal). ))
259     Вызывает Binding->Set(MoveTemp(InDataReference))
261   Иначе
263     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed bind vertex with name '%ls'. Supplied data type (%ls) does not match vertex data type (%ls)", *InVertexName.ToString(), *InDataReference.GetDataTypeName().ToString(), *Binding->GetVertex().DataTypeName.ToString())
266 Иначе
266   Если (!bIsVertexInterfaceFrozen)
268     Объявляет — BindingType NewBinding(InVertexName, MoveTemp(InDataReference));
269     Вызывает InBindings.Add(MoveTemp(NewBinding))
271   Иначе
273     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Failed to bind vertex data", *InVertexName.ToString())
```

<a id="sym-690217"></a>

## Metasound::VertexDataPrivate::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 278 · function

```
void Metasound::VertexDataPrivate::SetVertex(bool bIsVertexInterfaceFrozen,TArray<BindingType> & InBindings,const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

AST · строки 278–281

```
280 Вызывает SetVertex<BindingType>(bIsVertexInterfaceFrozen, InBindings, InVertexName, FAnyDataReference{InDataReference})
```

<a id="sym-690218"></a>

## Metasound::VertexDataPrivate::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 284 · function

```
void Metasound::VertexDataPrivate::Bind(bool bIsVertexInterfaceFrozen,TArray<BindingType> & InThisBindings,TArray<BindingType> & InOtherBindings)
```

AST · строки 284–310

```
286 Перебор — for (BindingType& OtherBinding : InOtherBindings)
288   Объявляет — const FVertexName& OtherVertexName = OtherBinding.GetVertex().VertexName;
289   Если (BindingType* ThisBinding = Find(InThisBindings, OtherVertexName))
291     Объявляет — const FName& OtherDataTypeName= OtherBinding.GetVertex().DataTypeName;
292     Если (IsCastable(OtherDataTypeName,ThisBinding->GetVertex().DataTypeName))
294       Вызывает ThisBinding->Bind(OtherBinding)
296     Иначе
298       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed bind vertex with name '%ls'. Supplied data type (%ls) does not match vertex data type (%ls)", *OtherVertexName.ToString(), *OtherDataTypeName.ToString(), *ThisBinding->GetVertex().DataTypeName.ToString())
301   Иначе
301     Если (!bIsVertexInterfaceFrozen)
303       Вызывает InThisBindings.Add(OtherBinding)
305     Иначе
307       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed find vertex with name '%ls'. Failed to bind vertex data", *OtherVertexName.ToString())
```

<a id="sym-690219"></a>

## Metasound::VertexDataPrivate::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 313 · function

```
void Metasound::VertexDataPrivate::Set(TArray<BindingType> & InBindings,const FDataReferenceCollection & InCollection)
```

AST · строки 313–324

```
315 Перебор — for (BindingType& Binding : InBindings)
317   Объявляет — const FDataVertex& Vertex = Binding.GetVertex();
319   Если (const FAnyDataReference* DataRef = InCollection.FindDataReference(Vertex.VertexName))
321     Вызывает Binding.Set(*DataRef)
```

<a id="sym-690220"></a>

## Metasound::VertexDataPrivate::IsVertexBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 327 · function

```
bool Metasound::VertexDataPrivate::IsVertexBound(const TArray<BindingType> & InBindings,const FVertexName & InVertexName)
```

AST · строки 327–334

```
329 Если (const BindingType* Binding = Find(InBindings, InVertexName))
331   Возвращает Binding->IsBound()
333 Возвращает false
```

<a id="sym-690221"></a>

## Metasound::VertexDataPrivate::AreAllVerticesBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 337 · function

```
bool Metasound::VertexDataPrivate::AreAllVerticesBound(const TArray<BindingType> & InBindings)
```

AST · строки 337–340

```
339 Возвращает Algo::AllOf(InBindings, [](const BindingType& Binding) { return Binding.IsBound(); })
```

<a id="sym-690222"></a>

## Metasound::VertexDataPrivate::AreAllVerticesBound::__anondf511fe50302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 339 · function

```
Metasound::VertexDataPrivate::AreAllVerticesBound::__anondf511fe50302(const BindingType& Binding)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — []
339 Возвращает Binding.IsBound()
```

<a id="sym-690223"></a>

## Metasound::VertexDataPrivate::GetVertexDataAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 343 · function

```
EDataReferenceAccessType Metasound::VertexDataPrivate::GetVertexDataAccessType(const TArray<BindingType> & InBindings,const FVertexName & InVertexName)
```

AST · строки 343–350

```
345 Если (const BindingType* Binding = Find(InBindings, InVertexName))
347   Возвращает Binding->GetAccessType()
349 Возвращает EDataReferenceAccessType::None
```

<a id="sym-690224"></a>

## Metasound::VertexDataPrivate::ToDataReferenceCollection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 353 · function

```
FDataReferenceCollection Metasound::VertexDataPrivate::ToDataReferenceCollection(const TArray<BindingType> & InBindings)
```

AST · строки 353–364

```
355 Объявляет — FDataReferenceCollection Collection;
356 Перебор — for (const BindingType& Binding : InBindings)
358   Если (const FAnyDataReference* Ref = Binding.GetDataReference())
360     Вызывает Collection.AddDataReference(Binding.GetVertex().VertexName, FAnyDataReference{*Ref})
363 Возвращает Collection
```

<a id="sym-690225"></a>

## Metasound::VertexDataPrivate::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 367 · function

```
const FAnyDataReference * Metasound::VertexDataPrivate::FindDataReference(const TArray<BindingType> & InBindings,const FVertexName & InVertexName)
```

AST · строки 367–374

```
369 Если (const BindingType* Binding = Find<BindingType>(InBindings, InVertexName))
371   Возвращает Binding->GetDataReference()
373 Возвращает nullptr
```

<a id="sym-690226"></a>

## Metasound::VertexDataPrivate::GetVertexInterfaceDataState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 377 · function

```
void Metasound::VertexDataPrivate::GetVertexInterfaceDataState(const TArray<BindingType> & InBindings,TArray<FVertexDataState> & OutState)
```

AST · строки 377–385

```
379 Вызывает OutState.Reset()
381 Перебор — for (const BindingType& InBinding : InBindings)
383   Вызывает OutState.Add(FVertexDataState{InBinding.GetVertex().VertexName, InBinding.GetDataReferenceID()})
```

<a id="sym-690227"></a>

## Metasound::VertexDataPrivate::CompareVertexInterfaceDataToPriorState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 388 · function

```
void Metasound::VertexDataPrivate::CompareVertexInterfaceDataToPriorState(const TArray<BindingType> & InBindings,const TArray<FVertexDataState> & InPriorState,TSortedVertexNameMap<FAnyDataReference> & OutUpdates)
```

AST · строки 388–412

```
390 Перебор — for (const BindingType& Binding : InBindings)
392   Если (const FAnyDataReference* CurrentReference = Binding.GetDataReference())
394     Объявляет — const FVertexDataState* OtherState = nullptr;
395     Объявляет — const FName& VertexName = Binding.GetVertex().VertexName;
397     Перебор — for (const FVertexDataState& State : InPriorState)
399       Если (State.VertexName == VertexName)
401         Записывает в OtherState значение &State
402         Выходит из ближайшего цикла или switch — break;
406     Если ((nullptr == OtherState) || (OtherState->ID != Binding.GetDataReferenceID()))
408       Вызывает OutUpdates.Add(Binding.GetVertex().VertexName, *CurrentReference)
```

<a id="sym-690228"></a>

## Metasound::VertexDataPrivate::ForEachSubInterfaceBindingImpl

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 416 · function

```
void Metasound::VertexDataPrivate::ForEachSubInterfaceBindingImpl(const VertexPrivate::FSubInterfaceLayout & InSubInterfaceLayout,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,BindingType &)> InApplyFunc,TArrayView<BindingType> InOutBindings)
```

AST · строки 416–459

```
418 Объявляет — using namespace VertexPrivate;
422 Если ((InExpectedNumSubInterfaceInstances != INDEX_NONE) && (InSubInterfaceLayout.Instances.Num() != InExpectedNumSubInterfaceInstances))
424   Вызывает UE_LOGF(LogMetaSound, Verbose, "Number of instances of sub interface '%ls' is %d, expected %d. This may result in unbound vertex data.", *InSubInterfaceLayout.SubInterfaceName.ToString(), InSubInterfaceLayout.Instances.Num(), InExpectedNumSubInterfaceInstances)
427 Если (InSubInterfaceLayout.Instances.Num() > 0)
432   Объявляет — const FSubInterfaceLayout::FInstance& FirstInstance = InSubInterfaceLayout.Instances[0];
433   Объявляет — TArrayView<BindingType> FirstSubInterface = InOutBindings.Slice(FirstInstance.Begin, FirstInstance.End - FirstInstance.Begin);
434   Объявляет — const uint32 Offset = FirstSubInterface.IndexOfByPredicate([&InVertexName](const BindingType& Binding) { return Binding.GetVertex().VertexName == InVertexName; });
436   Если (Offset != INDEX_NONE)
438     Объявляет — const TArray<FSubInterfaceLayout::FInstance>& Instances = InSubInterfaceLayout.Instances;
440     Объявляет — uint32 MaxSubInterfaceIndex = static_cast<uint32>(Instances.Num());
441     Если (INDEX_NONE != InExpectedNumSubInterfaceInstances)
443       Записывает в MaxSubInterfaceIndex значение FMath::Min(MaxSubInterfaceIndex, InExpectedNumSubInterfaceInstances)
446     Цикл — for (uint32 SubInterfaceIndex = 0; SubInterfaceIndex < MaxSubInterfaceIndex; SubInterfaceIndex++)
448       Объявляет — const FSubInterfaceLayout::FInstance& Instance = Instances[SubInterfaceIndex];
449       Объявляет — uint32 Pos = Instance.Begin + Offset;
450       Вызывает check(Pos < static_cast<uint32>(InOutBindings.Num()))
451       Вызывает InApplyFunc(SubInterfaceIndex, InOutBindings[Pos])
454   Иначе
456     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find vertex with name '%ls' in sub interface with name '%ls'.", *InVertexName.ToString(), *InSubInterfaceLayout.SubInterfaceName.ToString())
```

<a id="sym-690229"></a>

## Metasound::VertexDataPrivate::ForEachSubInterfaceBindingImpl::__anondf511fe50402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 434 · function

```
Metasound::VertexDataPrivate::ForEachSubInterfaceBindingImpl::__anondf511fe50402(const BindingType& Binding)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [&InVertexName]
434 Возвращает Binding.GetVertex().VertexName == InVertexName
```

<a id="sym-690230"></a>

## Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 462 · function

```
Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData()
```

AST · строки 462–465

```
463 Инициализирует — : bIsVertexInterfaceFrozen(false)
464 Пустое тело функции.
```

<a id="sym-690231"></a>

## Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 467 · function

```
Metasound::FInputVertexInterfaceData::FInputVertexInterfaceData(const FInputVertexInterface & InVertexInterface)
```

AST · строки 467–472

```
468 Инициализирует — : bIsVertexInterfaceFrozen(true) , SubInterfaces(InVertexInterface.GetSubInterfaces(VertexPrivate::FPrivateAccessTag{}))
471 Вызывает VertexDataPrivate::EmplaceBindings(Bindings, InVertexInterface)
```

<a id="sym-690232"></a>

## Metasound::FInputVertexInterfaceData::IsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 474 · function

```
bool Metasound::FInputVertexInterfaceData::IsVertexInterfaceFrozen() const
```

AST · строки 474–477

```
476 Возвращает bIsVertexInterfaceFrozen
```

<a id="sym-690233"></a>

## Metasound::FInputVertexInterfaceData::SetIsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 479 · function

```
void Metasound::FInputVertexInterfaceData::SetIsVertexInterfaceFrozen(bool bInFreezeVertices)
```

AST · строки 479–483

```
481 Записывает в bIsVertexInterfaceFrozen значение bInFreezeVertices
482 Вызывает checkf(bIsVertexInterfaceFrozen || SubInterfaces.Num() == 0, TEXT("Interfaces containing sub interfaces cannot be unfrozen"))
```

<a id="sym-690234"></a>

## Metasound::FInputVertexInterfaceData::Contains

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 485 · function

```
bool Metasound::FInputVertexInterfaceData::Contains(const FVertexName & InVertexName) const
```

AST · строки 485–488

```
487 Возвращает VertexDataPrivate::Find(Bindings, InVertexName) != nullptr
```

<a id="sym-690235"></a>

## Metasound::FInputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 490 · function

```
void Metasound::FInputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,const FAnyDataReference & InOutDataReference)
```

AST · строки 490–493

```
492 Вызывает BindVertex(InVertexName, const_cast<FAnyDataReference&>(InOutDataReference))
```

<a id="sym-690236"></a>

## Metasound::FInputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 495 · function

```
void Metasound::FInputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,FAnyDataReference & InOutDataReference)
```

AST · строки 495–509

```
497 Объявляет — using namespace VertexDataPrivate;
499 Объявляет — auto CreateBinding = [&]() { FInputDataVertex Vertex(InVertexName, InOutDataReference.GetDataTypeName(), FDataVertexMetadata{}, DataReferenceAccessTypeToVertexAccessType(InOutDataReference.GetAccessType())); return FInputBinding(Vertex); };
506 Объявляет — auto BindData = [&](FInputBinding& Binding) { Binding.Bind(InOutDataReference); };
508 Вызывает Apply(InVertexName, CreateBinding, BindData)
```

<a id="sym-690237"></a>

## Metasound::FInputVertexInterfaceData::BindVertex::__anondf511fe50502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 500 · function

```
Metasound::FInputVertexInterfaceData::BindVertex::__anondf511fe50502()
```

Лямбда AST · строки 500–504

```
499 Захват лямбды — [&]
501 Объявляет — FInputDataVertex Vertex(InVertexName, InOutDataReference.GetDataTypeName(), FDataVertexMetadata{}, DataReferenceAccessTypeToVertexAccessType(InOutDataReference.GetAccessType()));
503 Возвращает FInputBinding(Vertex)
```

<a id="sym-690238"></a>

## Metasound::FInputVertexInterfaceData::BindVertex::__anondf511fe50602

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 506 · function

```
Metasound::FInputVertexInterfaceData::BindVertex::__anondf511fe50602(FInputBinding& Binding)
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — [&]
506 Вызывает Binding.Bind(InOutDataReference)
```

<a id="sym-690239"></a>

## Metasound::FInputVertexInterfaceData::GetNumSubInterfaceInstances

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 511 · function

```
uint32 Metasound::FInputVertexInterfaceData::GetNumSubInterfaceInstances(const FName & InSubInterfaceName) const
```

AST · строки 511–520

```
513 Объявляет — using namespace VertexPrivate;
515 Если (const FSubInterfaceLayout* Layout = FindSubInterface(InSubInterfaceName))
517   Возвращает Layout->Instances.Num()
519 Возвращает 0
```

<a id="sym-690240"></a>

## Metasound::FInputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 522 · function

```
void Metasound::FInputVertexInterfaceData::Bind(const FInputVertexInterfaceData & InVertexData)
```

AST · строки 522–525

```
524 Вызывает Bind(const_cast<FInputVertexInterfaceData&>(InVertexData))
```

<a id="sym-690241"></a>

## Metasound::FInputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 527 · function

```
void Metasound::FInputVertexInterfaceData::Bind(FInputVertexInterfaceData & InVertexData)
```

AST · строки 527–530

```
529 Вызывает VertexDataPrivate::Bind(IsVertexInterfaceFrozen(), Bindings, InVertexData.Bindings)
```

<a id="sym-690242"></a>

## Metasound::FInputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 532 · function

```
void Metasound::FInputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,FAnyDataReference && InDataReference)
```

AST · строки 532–535

```
534 Вызывает VertexDataPrivate::SetVertex(IsVertexInterfaceFrozen(), Bindings, InVertexName, MoveTemp(InDataReference))
```

<a id="sym-690243"></a>

## Metasound::FInputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 537 · function

```
void Metasound::FInputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

AST · строки 537–540

```
539 Вызывает VertexDataPrivate::SetVertex(IsVertexInterfaceFrozen(), Bindings, InVertexName, InDataReference)
```

<a id="sym-690244"></a>

## Metasound::FInputVertexInterfaceData::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 542 · function

```
void Metasound::FInputVertexInterfaceData::Set(const FDataReferenceCollection & InCollection)
```

Передаёт управление VertexDataPrivate::Set с аргументами Bindings, InCollection. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает VertexDataPrivate::Set(Bindings, InCollection)
```

<a id="sym-690245"></a>

## Metasound::FInputVertexInterfaceData::ToDataReferenceCollection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 547 · function

```
FDataReferenceCollection Metasound::FInputVertexInterfaceData::ToDataReferenceCollection() const
```

Возвращает результат VertexDataPrivate::ToDataReferenceCollection с аргументами Bindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает VertexDataPrivate::ToDataReferenceCollection(Bindings)
```

<a id="sym-690246"></a>

## Metasound::FInputVertexInterfaceData::IsVertexBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 552 · function

```
bool Metasound::FInputVertexInterfaceData::IsVertexBound(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::IsVertexBound с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает VertexDataPrivate::IsVertexBound(Bindings, InVertexName)
```

<a id="sym-690247"></a>

## Metasound::FInputVertexInterfaceData::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 557 · function

```
const FInputDataVertex & Metasound::FInputVertexInterfaceData::GetVertex(const FVertexName & InVertexName) const
```

Границы Ctags · строки 557–560

```
559 Возвращает FindChecked(InVertexName)->GetVertex()
```

<a id="sym-690248"></a>

## Metasound::FInputVertexInterfaceData::AddVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 562 · function

```
void Metasound::FInputVertexInterfaceData::AddVertex(const FInputDataVertex & InVertex)
```

AST · строки 562–572

```
564 Если (IsVertexInterfaceFrozen())
566   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot add vertex with name '%ls'. Vertex interface is frozen", *InVertex.VertexName.ToString())
568 Иначе
570   Вызывает Bindings.Emplace(InVertex)
```

<a id="sym-690249"></a>

## Metasound::FInputVertexInterfaceData::RemoveVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 574 · function

```
void Metasound::FInputVertexInterfaceData::RemoveVertex(const FVertexName & InVertexName)
```

AST · строки 574–584

```
576 Если (IsVertexInterfaceFrozen())
578   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot remove vertex with name '%ls'. Vertex interface is frozen", *InVertexName.ToString())
580 Иначе
582   Вызывает Bindings.RemoveAll([&](const FInputBinding& Binding) { return InVertexName == Binding.GetVertex().VertexName; })
```

<a id="sym-690250"></a>

## Metasound::FInputVertexInterfaceData::RemoveVertex::__anondf511fe50702

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 582 · function

```
Metasound::FInputVertexInterfaceData::RemoveVertex::__anondf511fe50702(const FInputBinding& Binding)
```

Лямбда AST · строки 582–582

```
582 Захват лямбды — [&]
582 Возвращает InVertexName == Binding.GetVertex().VertexName
```

<a id="sym-690251"></a>

## Metasound::FInputVertexInterfaceData::SetDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 586 · function

```
void Metasound::FInputVertexInterfaceData::SetDefaultLiteral(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST · строки 586–596

```
588 Если (FInputBinding* Binding = Find(InVertexName))
590   Вызывает Binding->SetDefaultLiteral(InLiteral)
592 Иначе
594   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot set default literal. Failed to find input vertex with name '%ls'.", *InVertexName.ToString())
```

<a id="sym-690252"></a>

## Metasound::FInputVertexInterfaceData::GetVertexDataAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 598 · function

```
EDataReferenceAccessType Metasound::FInputVertexInterfaceData::GetVertexDataAccessType(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::GetVertexDataAccessType с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает VertexDataPrivate::GetVertexDataAccessType(Bindings, InVertexName)
```

<a id="sym-690253"></a>

## Metasound::FInputVertexInterfaceData::AreAllVerticesBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 603 · function

```
bool Metasound::FInputVertexInterfaceData::AreAllVerticesBound() const
```

Возвращает результат VertexDataPrivate::AreAllVerticesBound с аргументами Bindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает VertexDataPrivate::AreAllVerticesBound(Bindings)
```

<a id="sym-690254"></a>

## Metasound::FInputVertexInterfaceData::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 608 · function

```
const FAnyDataReference * Metasound::FInputVertexInterfaceData::FindDataReference(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::FindDataReference с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает VertexDataPrivate::FindDataReference(Bindings, InVertexName)
```

<a id="sym-690255"></a>

## Metasound::FInputVertexInterfaceData::FindSubInterfaceReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 613 · function

```
TArray<const FAnyDataReference * > Metasound::FInputVertexInterfaceData::FindSubInterfaceReferences(const FName & InSubInterfaceName,const FVertexName & InVertexName) const
```

AST · строки 613–624

```
615 Объявляет — TArray<const FAnyDataReference*> References;
616 Объявляет — auto GetRef = [&References](uint32 InIndex, const FInputBinding& InBinding) { check(References.Num() == InIndex); // This check will be false if the references array // is not being built in the correct order. References.Add(InBinding.GetDataReference()); };
622 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, INDEX_NONE, GetRef)
623 Возвращает References
```

<a id="sym-690256"></a>

## Metasound::FInputVertexInterfaceData::FindSubInterfaceReferences::__anondf511fe50802

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 617 · function

```
Metasound::FInputVertexInterfaceData::FindSubInterfaceReferences::__anondf511fe50802(uint32 InIndex, const FInputBinding& InBinding)
```

Лямбда AST · строки 617–621

```
616 Захват лямбды — [&References]
618 Вызывает check(References.Num() == InIndex)
620 Вызывает References.Add(InBinding.GetDataReference())
```

<a id="sym-690257"></a>

## Metasound::FInputVertexInterfaceData::Apply

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 626 · function

```
void Metasound::FInputVertexInterfaceData::Apply(const FVertexName & InVertexName,TFunctionRef<FInputBinding ()> InCreateFunc,TFunctionRef<void (FInputBinding &)> InBindFunc)
```

AST · строки 626–642

```
628 Если (FInputBinding* Binding = Find(InVertexName))
630   Вызывает InBindFunc(*Binding)
632 Иначе
632   Если (IsVertexInterfaceFrozen())
634     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find input vertex with name '%ls'.", *InVertexName.ToString())
636   Иначе
638     Объявляет — FInputBinding NewBinding = InCreateFunc();
639     Вызывает InBindFunc(NewBinding)
640     Вызывает Bindings.Add(MoveTemp(NewBinding))
```

<a id="sym-690258"></a>

## Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 644 · function

```
void Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,FInputBinding &)> InApplyFunc)
```

AST · строки 644–657

```
646 Объявляет — using namespace VertexPrivate;
647 Объявляет — using namespace VertexDataPrivate;
649 Если (const FSubInterfaceLayout* Layout = FindSubInterface(InSubInterfaceName))
651   Вызывает ForEachSubInterfaceBindingImpl<FInputBinding>(*Layout, InVertexName, InExpectedNumSubInterfaceInstances, InApplyFunc, Bindings)
653 Иначе
655   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find sub interface with name '%ls'.", *InSubInterfaceName.ToString())
```

<a id="sym-690259"></a>

## Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 659 · function

```
void Metasound::FInputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,const FInputBinding &)> InApplyFunc) const
```

AST · строки 659–672

```
661 Объявляет — using namespace VertexPrivate;
662 Объявляет — using namespace VertexDataPrivate;
664 Если (const FSubInterfaceLayout* Layout = FindSubInterface(InSubInterfaceName))
666   Вызывает ForEachSubInterfaceBindingImpl<const FInputBinding>(*Layout, InVertexName, InExpectedNumSubInterfaceInstances, InApplyFunc, Bindings)
668 Иначе
670   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find sub interface with name '%ls'.", *InSubInterfaceName.ToString())
```

<a id="sym-690260"></a>

## Metasound::FInputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 674 · function

```
FInputVertexInterfaceData::FInputBinding * Metasound::FInputVertexInterfaceData::Find(const FVertexName & InVertexName)
```

Возвращает результат VertexDataPrivate::Find с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает VertexDataPrivate::Find(Bindings, InVertexName)
```

<a id="sym-690261"></a>

## Metasound::FInputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 679 · function

```
const FInputVertexInterfaceData::FInputBinding * Metasound::FInputVertexInterfaceData::Find(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::Find с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает VertexDataPrivate::Find(Bindings, InVertexName)
```

<a id="sym-690262"></a>

## Metasound::FInputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 684 · function

```
FInputVertexInterfaceData::FInputBinding * Metasound::FInputVertexInterfaceData::FindChecked(const FVertexName & InVertexName)
```

AST · строки 684–689

```
686 Объявляет — FInputBinding* Binding = Find(InVertexName);
687 Вызывает checkf(nullptr != Binding, TEXT("Attempt to access vertex \"%s\" which does not exist on interface."), *InVertexName.ToString())
688 Возвращает Binding
```

<a id="sym-690263"></a>

## Metasound::FInputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 691 · function

```
const FInputVertexInterfaceData::FInputBinding * Metasound::FInputVertexInterfaceData::FindChecked(const FVertexName & InVertexName) const
```

AST · строки 691–696

```
693 Объявляет — const FInputBinding* Binding = Find(InVertexName);
694 Вызывает checkf(nullptr != Binding, TEXT("Attempt to access vertex \"%s\" which does not exist on interface."), *InVertexName.ToString())
695 Возвращает Binding
```

<a id="sym-690264"></a>

## Metasound::FInputVertexInterfaceData::FindSubInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 698 · function

```
const VertexPrivate::FSubInterfaceLayout * Metasound::FInputVertexInterfaceData::FindSubInterface(const FName & InSubInterfaceName) const
```

AST · строки 698–701

```
700 Возвращает SubInterfaces.FindByPredicate([&InSubInterfaceName](const VertexPrivate::FSubInterfaceLayout& InLayout) { return InLayout.SubInterfaceName == InSubInterfaceName; })
```

<a id="sym-690265"></a>

## Metasound::FInputVertexInterfaceData::FindSubInterface::__anondf511fe50902

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 700 · function

```
Metasound::FInputVertexInterfaceData::FindSubInterface::__anondf511fe50902(const VertexPrivate::FSubInterfaceLayout& InLayout)
```

Лямбда AST · строки 700–700

```
700 Захват лямбды — [&InSubInterfaceName]
700 Возвращает InLayout.SubInterfaceName == InSubInterfaceName
```

<a id="sym-690266"></a>

## Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 703 · function

```
Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData()
```

AST · строки 703–706

```
704 Инициализирует — : bIsVertexInterfaceFrozen(false)
705 Пустое тело функции.
```

<a id="sym-690267"></a>

## Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 708 · function

```
Metasound::FOutputVertexInterfaceData::FOutputVertexInterfaceData(const FOutputVertexInterface & InVertexInterface)
```

AST · строки 708–713

```
709 Инициализирует — : bIsVertexInterfaceFrozen(true) , SubInterfaces(InVertexInterface.GetSubInterfaces(VertexPrivate::FPrivateAccessTag{}))
712 Вызывает VertexDataPrivate::EmplaceBindings(Bindings, InVertexInterface)
```

<a id="sym-690268"></a>

## Metasound::FOutputVertexInterfaceData::IsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 715 · function

```
bool Metasound::FOutputVertexInterfaceData::IsVertexInterfaceFrozen() const
```

AST · строки 715–718

```
717 Возвращает bIsVertexInterfaceFrozen
```

<a id="sym-690269"></a>

## Metasound::FOutputVertexInterfaceData::SetIsVertexInterfaceFrozen

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 720 · function

```
void Metasound::FOutputVertexInterfaceData::SetIsVertexInterfaceFrozen(bool bInFreezeVertices)
```

AST · строки 720–724

```
722 Записывает в bIsVertexInterfaceFrozen значение bInFreezeVertices
723 Вызывает checkf(bIsVertexInterfaceFrozen || SubInterfaces.Num() == 0, TEXT("Interfaces containing sub interfaces cannot be unfrozen"))
```

<a id="sym-690270"></a>

## Metasound::FOutputVertexInterfaceData::Contains

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 726 · function

```
bool Metasound::FOutputVertexInterfaceData::Contains(const FVertexName & InVertexName) const
```

AST · строки 726–729

```
728 Возвращает VertexDataPrivate::Find(Bindings, InVertexName) != nullptr
```

<a id="sym-690271"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 731 · function

```
void Metasound::FOutputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,const FAnyDataReference & InOutDataReference)
```

AST · строки 731–734

```
733 Вызывает BindVertex(InVertexName, const_cast<FAnyDataReference&>(InOutDataReference))
```

<a id="sym-690272"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 736 · function

```
void Metasound::FOutputVertexInterfaceData::BindVertex(const FVertexName & InVertexName,FAnyDataReference & InOutDataReference)
```

AST · строки 736–749

```
738 Объявляет — using namespace VertexDataPrivate;
739 Объявляет — auto CreateBinding = [&]() { FOutputDataVertex Vertex(InVertexName, InOutDataReference.GetDataTypeName(), FDataVertexMetadata{}, DataReferenceAccessTypeToVertexAccessType(InOutDataReference.GetAccessType())); return FOutputBinding(Vertex); };
746 Объявляет — auto BindData = [&](FOutputBinding& Binding) { Binding.Bind(InOutDataReference); };
748 Вызывает Apply(InVertexName, CreateBinding, BindData)
```

<a id="sym-690273"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex::__anondf511fe50a02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 740 · function

```
Metasound::FOutputVertexInterfaceData::BindVertex::__anondf511fe50a02()
```

Лямбда AST · строки 740–744

```
739 Захват лямбды — [&]
741 Объявляет — FOutputDataVertex Vertex(InVertexName, InOutDataReference.GetDataTypeName(), FDataVertexMetadata{}, DataReferenceAccessTypeToVertexAccessType(InOutDataReference.GetAccessType()));
743 Возвращает FOutputBinding(Vertex)
```

<a id="sym-690274"></a>

## Metasound::FOutputVertexInterfaceData::BindVertex::__anondf511fe50b02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 746 · function

```
Metasound::FOutputVertexInterfaceData::BindVertex::__anondf511fe50b02(FOutputBinding& Binding)
```

Лямбда AST · строки 746–746

```
746 Захват лямбды — [&]
746 Вызывает Binding.Bind(InOutDataReference)
```

<a id="sym-690275"></a>

## Metasound::FOutputVertexInterfaceData::GetNumSubInterfaceInstances

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 751 · function

```
uint32 Metasound::FOutputVertexInterfaceData::GetNumSubInterfaceInstances(const FName & InSubInterfaceName) const
```

AST · строки 751–760

```
753 Объявляет — using namespace VertexPrivate;
755 Если (const FSubInterfaceLayout* Layout = FindSubInterface(InSubInterfaceName))
757   Возвращает Layout->Instances.Num()
759 Возвращает 0
```

<a id="sym-690276"></a>

## Metasound::FOutputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 762 · function

```
void Metasound::FOutputVertexInterfaceData::Bind(const FOutputVertexInterfaceData & InVertexData)
```

AST · строки 762–765

```
764 Вызывает Bind(const_cast<FOutputVertexInterfaceData&>(InVertexData))
```

<a id="sym-690277"></a>

## Metasound::FOutputVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 767 · function

```
void Metasound::FOutputVertexInterfaceData::Bind(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 767–770

```
769 Вызывает VertexDataPrivate::Bind(IsVertexInterfaceFrozen(), Bindings, InVertexData.Bindings)
```

<a id="sym-690278"></a>

## Metasound::FOutputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 772 · function

```
void Metasound::FOutputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,FAnyDataReference && InDataReference)
```

AST · строки 772–775

```
774 Вызывает VertexDataPrivate::SetVertex(IsVertexInterfaceFrozen(), Bindings, InVertexName, MoveTemp(InDataReference))
```

<a id="sym-690279"></a>

## Metasound::FOutputVertexInterfaceData::SetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 777 · function

```
void Metasound::FOutputVertexInterfaceData::SetVertex(const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

AST · строки 777–780

```
779 Вызывает VertexDataPrivate::SetVertex(IsVertexInterfaceFrozen(), Bindings, InVertexName, InDataReference)
```

<a id="sym-690280"></a>

## Metasound::FOutputVertexInterfaceData::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 782 · function

```
void Metasound::FOutputVertexInterfaceData::Set(const FDataReferenceCollection & InCollection)
```

Передаёт управление VertexDataPrivate::Set с аргументами Bindings, InCollection. Сам вызов записан как отдельная инструкция.

AST · строки 782–785

```
784 Вызывает VertexDataPrivate::Set(Bindings, InCollection)
```

<a id="sym-690281"></a>

## Metasound::FOutputVertexInterfaceData::ToDataReferenceCollection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 787 · function

```
FDataReferenceCollection Metasound::FOutputVertexInterfaceData::ToDataReferenceCollection() const
```

Возвращает результат VertexDataPrivate::ToDataReferenceCollection с аргументами Bindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает VertexDataPrivate::ToDataReferenceCollection(Bindings)
```

<a id="sym-690282"></a>

## Metasound::FOutputVertexInterfaceData::IsVertexBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 792 · function

```
bool Metasound::FOutputVertexInterfaceData::IsVertexBound(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::IsVertexBound с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает VertexDataPrivate::IsVertexBound(Bindings, InVertexName)
```

<a id="sym-690283"></a>

## Metasound::FOutputVertexInterfaceData::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 797 · function

```
const FOutputDataVertex & Metasound::FOutputVertexInterfaceData::GetVertex(const FVertexName & InVertexName) const
```

Границы Ctags · строки 797–800

```
799 Возвращает FindChecked(InVertexName)->GetVertex()
```

<a id="sym-690284"></a>

## Metasound::FOutputVertexInterfaceData::AddVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 802 · function

```
void Metasound::FOutputVertexInterfaceData::AddVertex(const FOutputDataVertex & InVertex)
```

AST · строки 802–812

```
804 Если (IsVertexInterfaceFrozen())
806   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot add vertex with name '%ls'. Vertex interface is frozen", *InVertex.VertexName.ToString())
808 Иначе
810   Вызывает Bindings.Emplace(InVertex)
```

<a id="sym-690285"></a>

## Metasound::FOutputVertexInterfaceData::RemoveVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 814 · function

```
void Metasound::FOutputVertexInterfaceData::RemoveVertex(const FVertexName & InVertexName)
```

AST · строки 814–824

```
816 Если (IsVertexInterfaceFrozen())
818   Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot remove vertex with name '%ls'. Vertex interface is frozen", *InVertexName.ToString())
820 Иначе
822   Вызывает Bindings.RemoveAll([&](const FOutputBinding& Binding) { return InVertexName == Binding.GetVertex().VertexName; })
```

<a id="sym-690286"></a>

## Metasound::FOutputVertexInterfaceData::RemoveVertex::__anondf511fe50c02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 822 · function

```
Metasound::FOutputVertexInterfaceData::RemoveVertex::__anondf511fe50c02(const FOutputBinding& Binding)
```

Лямбда AST · строки 822–822

```
822 Захват лямбды — [&]
822 Возвращает InVertexName == Binding.GetVertex().VertexName
```

<a id="sym-690287"></a>

## Metasound::FOutputVertexInterfaceData::GetVertexDataAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 826 · function

```
EDataReferenceAccessType Metasound::FOutputVertexInterfaceData::GetVertexDataAccessType(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::GetVertexDataAccessType с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает VertexDataPrivate::GetVertexDataAccessType(Bindings, InVertexName)
```

<a id="sym-690288"></a>

## Metasound::FOutputVertexInterfaceData::AreAllVerticesBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 831 · function

```
bool Metasound::FOutputVertexInterfaceData::AreAllVerticesBound() const
```

Возвращает результат VertexDataPrivate::AreAllVerticesBound с аргументами Bindings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает VertexDataPrivate::AreAllVerticesBound(Bindings)
```

<a id="sym-690289"></a>

## Metasound::FOutputVertexInterfaceData::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 836 · function

```
const FAnyDataReference * Metasound::FOutputVertexInterfaceData::FindDataReference(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::FindDataReference с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 836–839

```
838 Возвращает VertexDataPrivate::FindDataReference(Bindings, InVertexName)
```

<a id="sym-690290"></a>

## Metasound::FOutputVertexInterfaceData::FindSubInterfaceReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 841 · function

```
TArray<const FAnyDataReference * > Metasound::FOutputVertexInterfaceData::FindSubInterfaceReferences(const FName & InSubInterfaceName,const FVertexName & InVertexName) const
```

AST · строки 841–852

```
843 Объявляет — TArray<const FAnyDataReference*> References;
844 Объявляет — auto GetRef = [&References](uint32 InIndex, const FOutputBinding& InBinding) { check(References.Num() == InIndex); // This check will be false if the references array // is not being built in the correct order. References.Add(InBinding.GetDataReference()); };
850 Вызывает ForEachSubInterfaceBinding(InSubInterfaceName, InVertexName, INDEX_NONE, GetRef)
851 Возвращает References
```

<a id="sym-690291"></a>

## Metasound::FOutputVertexInterfaceData::FindSubInterfaceReferences::__anondf511fe50d02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 845 · function

```
Metasound::FOutputVertexInterfaceData::FindSubInterfaceReferences::__anondf511fe50d02(uint32 InIndex, const FOutputBinding& InBinding)
```

Лямбда AST · строки 845–849

```
844 Захват лямбды — [&References]
846 Вызывает check(References.Num() == InIndex)
848 Вызывает References.Add(InBinding.GetDataReference())
```

<a id="sym-690292"></a>

## Metasound::FOutputVertexInterfaceData::Apply

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 854 · function

```
void Metasound::FOutputVertexInterfaceData::Apply(const FVertexName & InVertexName,TFunctionRef<FOutputBinding ()> InCreateFunc,TFunctionRef<void (FOutputBinding &)> InBindFunc)
```

AST · строки 854–870

```
856 Если (FOutputBinding* Binding = Find(InVertexName))
858   Вызывает InBindFunc(*Binding)
860 Иначе
860   Если (!IsVertexInterfaceFrozen())
862     Объявляет — FOutputBinding NewBinding = InCreateFunc();
863     Вызывает InBindFunc(NewBinding)
864     Вызывает Bindings.Add(MoveTemp(NewBinding))
866   Иначе
868     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find output vertex with name '%ls'.", *InVertexName.ToString())
```

<a id="sym-690293"></a>

## Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 872 · function

```
void Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,FOutputBinding &)> InApplyFunc)
```

AST · строки 872–884

```
874 Объявляет — using namespace VertexPrivate;
876 Если (const FSubInterfaceLayout* Layout = FindSubInterface(InSubInterfaceName))
878   Вызывает ForEachSubInterfaceBindingImpl<FOutputBinding>(*Layout, InVertexName, InExpectedNumSubInterfaceInstances, InApplyFunc, Bindings)
880 Иначе
882   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find sub interface with name '%ls'.", *InSubInterfaceName.ToString())
```

<a id="sym-690294"></a>

## Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 886 · function

```
void Metasound::FOutputVertexInterfaceData::ForEachSubInterfaceBinding(const FName & InSubInterfaceName,const FVertexName & InVertexName,uint32 InExpectedNumSubInterfaceInstances,TFunctionRef<void (uint32,const FOutputBinding &)> InApplyFunc) const
```

AST · строки 886–898

```
888 Объявляет — using namespace VertexPrivate;
890 Если (const FSubInterfaceLayout* Layout = FindSubInterface(InSubInterfaceName))
892   Вызывает ForEachSubInterfaceBindingImpl<const FOutputBinding>(*Layout, InVertexName, InExpectedNumSubInterfaceInstances, InApplyFunc, Bindings)
894 Иначе
896   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find sub interface with name '%ls'.", *InSubInterfaceName.ToString())
```

<a id="sym-690295"></a>

## Metasound::FOutputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 900 · function

```
FOutputVertexInterfaceData::FOutputBinding * Metasound::FOutputVertexInterfaceData::Find(const FVertexName & InVertexName)
```

Возвращает результат VertexDataPrivate::Find с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–903

```
902 Возвращает VertexDataPrivate::Find(Bindings, InVertexName)
```

<a id="sym-690296"></a>

## Metasound::FOutputVertexInterfaceData::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 905 · function

```
const FOutputVertexInterfaceData::FOutputBinding * Metasound::FOutputVertexInterfaceData::Find(const FVertexName & InVertexName) const
```

Возвращает результат VertexDataPrivate::Find с аргументами Bindings, InVertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–908

```
907 Возвращает VertexDataPrivate::Find(Bindings, InVertexName)
```

<a id="sym-690297"></a>

## Metasound::FOutputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 910 · function

```
FOutputVertexInterfaceData::FOutputBinding * Metasound::FOutputVertexInterfaceData::FindChecked(const FVertexName & InVertexName)
```

AST · строки 910–915

```
912 Объявляет — FOutputBinding* Binding = Find(InVertexName);
913 Вызывает checkf(nullptr != Binding, TEXT("Attempt to access vertex \"%s\" which does not exist on interface."), *InVertexName.ToString())
914 Возвращает Binding
```

<a id="sym-690298"></a>

## Metasound::FOutputVertexInterfaceData::FindChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 917 · function

```
const FOutputVertexInterfaceData::FOutputBinding * Metasound::FOutputVertexInterfaceData::FindChecked(const FVertexName & InVertexName) const
```

AST · строки 917–922

```
919 Объявляет — const FOutputBinding* Binding = Find(InVertexName);
920 Вызывает checkf(nullptr != Binding, TEXT("Attempt to access vertex \"%s\" which does not exist on interface."), *InVertexName.ToString())
921 Возвращает Binding
```

<a id="sym-690299"></a>

## Metasound::FOutputVertexInterfaceData::FindSubInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 924 · function

```
const VertexPrivate::FSubInterfaceLayout * Metasound::FOutputVertexInterfaceData::FindSubInterface(const FName & InSubInterfaceName) const
```

AST · строки 924–927

```
926 Возвращает SubInterfaces.FindByPredicate([&InSubInterfaceName](const VertexPrivate::FSubInterfaceLayout& InLayout) { return InLayout.SubInterfaceName == InSubInterfaceName; })
```

<a id="sym-690300"></a>

## Metasound::FOutputVertexInterfaceData::FindSubInterface::__anondf511fe50e02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 926 · function

```
Metasound::FOutputVertexInterfaceData::FindSubInterface::__anondf511fe50e02(const VertexPrivate::FSubInterfaceLayout& InLayout)
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — [&InSubInterfaceName]
926 Возвращает InLayout.SubInterfaceName == InSubInterfaceName
```

<a id="sym-690301"></a>

## Metasound::FVertexInterfaceData::FVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 929 · function

```
Metasound::FVertexInterfaceData::FVertexInterfaceData(const FVertexInterface & InVertexInterface)
```

AST · строки 929–933

```
930 Инициализирует — : InputVertexInterfaceData(InVertexInterface.GetInputInterface()) , OutputVertexInterfaceData(InVertexInterface.GetOutputInterface())
932 Пустое тело функции.
```

<a id="sym-690302"></a>

## Metasound::FVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 935 · function

```
void Metasound::FVertexInterfaceData::Bind(const FVertexInterfaceData & InVertexData)
```

AST · строки 935–938

```
937 Вызывает Bind(const_cast<FVertexInterfaceData&>(InVertexData))
```

<a id="sym-690303"></a>

## Metasound::FVertexInterfaceData::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 940 · function

```
void Metasound::FVertexInterfaceData::Bind(FVertexInterfaceData & InVertexData)
```

AST · строки 940–944

```
942 Вызывает InputVertexInterfaceData.Bind(InVertexData.GetInputs())
943 Вызывает OutputVertexInterfaceData.Bind(InVertexData.GetOutputs())
```

<a id="sym-690304"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 946 · function

```
bool Metasound::operator <(const FVertexDataState & InLHS,const FVertexDataState & InRHS)
```

AST · строки 946–960

```
948 Если (InLHS.VertexName.FastLess(InRHS.VertexName))
950   Возвращает true
952 Иначе
952   Если (InRHS.VertexName.FastLess(InLHS.VertexName))
954     Возвращает false
956   Иначе
958     Возвращает InLHS.ID < InRHS.ID
```

<a id="sym-690305"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 962 · function

```
bool Metasound::operator ==(const FVertexDataState & InLHS,const FVertexDataState & InRHS)
```

AST · строки 962–965

```
964 Возвращает (InLHS.ID == InRHS.ID) && (InLHS.VertexName == InRHS.VertexName)
```

<a id="sym-690306"></a>

## Metasound::GetVertexInterfaceDataState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 967 · function

```
void Metasound::GetVertexInterfaceDataState(const FInputVertexInterfaceData & InVertexInterface,TArray<FVertexDataState> & OutState)
```

Передаёт управление VertexDataPrivate::GetVertexInterfaceDataState с аргументами InVertexInterface.Bindings, OutState. Сам вызов записан как отдельная инструкция.

AST · строки 967–970

```
969 Вызывает VertexDataPrivate::GetVertexInterfaceDataState(InVertexInterface.Bindings, OutState)
```

<a id="sym-690307"></a>

## Metasound::GetVertexInterfaceDataState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 972 · function

```
void Metasound::GetVertexInterfaceDataState(const FOutputVertexInterfaceData & InVertexInterface,TArray<FVertexDataState> & OutState)
```

Передаёт управление VertexDataPrivate::GetVertexInterfaceDataState с аргументами InVertexInterface.Bindings, OutState. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает VertexDataPrivate::GetVertexInterfaceDataState(InVertexInterface.Bindings, OutState)
```

<a id="sym-690308"></a>

## Metasound::CompareVertexInterfaceDataToPriorState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 977 · function

```
void Metasound::CompareVertexInterfaceDataToPriorState(const FInputVertexInterfaceData & InCurrentInterface,const TArray<FVertexDataState> & InPriorState,TSortedVertexNameMap<FAnyDataReference> & OutUpdates)
```

Передаёт управление VertexDataPrivate::CompareVertexInterfaceDataToPriorState с аргументами InCurrentInterface.Bindings, InPriorState, OutUpdates. Сам вызов записан как отдельная инструкция.

AST · строки 977–980

```
979 Вызывает VertexDataPrivate::CompareVertexInterfaceDataToPriorState(InCurrentInterface.Bindings, InPriorState, OutUpdates)
```

<a id="sym-690309"></a>

## Metasound::CompareVertexInterfaceDataToPriorState

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundVertexData.cpp, строка 982 · function

```
void Metasound::CompareVertexInterfaceDataToPriorState(const FOutputVertexInterfaceData & InCurrentInterface,const TArray<FVertexDataState> & InPriorState,TSortedVertexNameMap<FAnyDataReference> & OutUpdates)
```

Передаёт управление VertexDataPrivate::CompareVertexInterfaceDataToPriorState с аргументами InCurrentInterface.Bindings, InPriorState, OutUpdates. Сам вызов записан как отдельная инструкция.

AST · строки 982–985

```
984 Вызывает VertexDataPrivate::CompareVertexInterfaceDataToPriorState(InCurrentInterface.Bindings, InPriorState, OutUpdates)
```

<a id="sym-690310"></a>

## Metasound::FAudioBuffer::FAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 30 · function

```
Metasound::FAudioBuffer::FAudioBuffer(int32 InNumSamples)
```

AST · строки 30–38

```
32 Вызывает Buffer.AddZeroed(InNumSamples)
34 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
36   Записывает в InitialNum значение Buffer.Num()
```

<a id="sym-690311"></a>

## Metasound::FAudioBuffer::FAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 43 · function

```
Metasound::FAudioBuffer::FAudioBuffer(const FOperatorSettings & InSettings)
```

AST · строки 43–51

```
45 Вызывает Buffer.AddZeroed(InSettings.GetNumFramesPerBlock())
47 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
49   Записывает в InitialNum значение Buffer.Num()
```

<a id="sym-690312"></a>

## Metasound::FAudioBuffer::FAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 53 · function

```
Metasound::FAudioBuffer::FAudioBuffer()
```

AST · строки 53–59

```
55 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
57   Записывает в InitialNum значение Buffer.Num()
```

<a id="sym-690313"></a>

## Metasound::FAudioBuffer::GetData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 62 · function

```
const float * Metasound::FAudioBuffer::GetData() const
```

AST · строки 62–68

```
64 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
65   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
67 Возвращает Buffer.GetData()
```

<a id="sym-690314"></a>

## Metasound::FAudioBuffer::GetData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 71 · function

```
float * Metasound::FAudioBuffer::GetData()
```

AST · строки 71–77

```
73 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
74   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
76 Возвращает Buffer.GetData()
```

<a id="sym-690315"></a>

## Metasound::FAudioBuffer::Num

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 80 · function

```
int32 Metasound::FAudioBuffer::Num() const
```

AST · строки 80–86

```
82 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
83   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
85 Возвращает Buffer.Num()
```

<a id="sym-690316"></a>

## Metasound::FAudioBuffer::operator const Audio::FAlignedFloatBuffer&

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 89 · function

```
Metasound::FAudioBuffer::operator const Audio::FAlignedFloatBuffer&() const
```

Границы Ctags · строки 89–95

```
91 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
92   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
94 Возвращает Buffer
```

<a id="sym-690317"></a>

## Metasound::FAudioBuffer::operator Audio::FAlignedFloatBuffer&

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 101 · function

```
Metasound::FAudioBuffer::operator Audio::FAlignedFloatBuffer&()
```

Границы Ctags · строки 101–107

```
103 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
104   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
106 Возвращает Buffer
```

<a id="sym-690318"></a>

## Metasound::FAudioBuffer::operator TArrayView<const float>

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 110 · function

```
Metasound::FAudioBuffer::operator TArrayView<const float>() const
```

Границы Ctags · строки 110–116

```
112 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
113   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
115 Возвращает Buffer
```

<a id="sym-690319"></a>

## Metasound::FAudioBuffer::operator TArrayView<float>

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 122 · function

```
Metasound::FAudioBuffer::operator TArrayView<float>()
```

Границы Ctags · строки 122–128

```
124 Ветка препроцессора — #if METASOUNDGRAPHCORE_CHECKAUDIONUM
125   Вызывает UE_CLOGF(InitialNum != Buffer.Num(), LogMetaSound, Error, "MetaSound audio buffer size change detected.  Audio Buffers should not be resized.")
127 Возвращает Buffer
```

<a id="sym-690320"></a>

## Metasound::FAudioBuffer::Zero

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundAudioBuffer.h, строка 130 · function

```
void Metasound::FAudioBuffer::Zero()
```

AST · строки 130–136

```
132 Если (Buffer.Num() > 0)
134   Вызывает FMemory::Memset(Buffer.GetData(), 0, sizeof(float) * Buffer.Num())
```

<a id="sym-690321"></a>

## Metasound::FBasicNode::FBasicNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 20 · prototype

```
UE_API Metasound::FBasicNode::FBasicNode(const FNodeData & InNodeData,const TSharedRef<const FNodeClassMetadata> & InClassMetadata)
```

[Разбор связанной реализации](symbols-0690.md#sym-689467)

Комментарий исходника

```
Construct a basic node.

@param InNodeData - Information unique to this node instance. 
@param InClassMetadata - Shared object representing the node class.
```

<a id="sym-690322"></a>

## Metasound::FBasicNode::~FBasicNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 22 · prototype

```
Metasound::FBasicNode::~FBasicNode()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690323"></a>

## Metasound::FBasicNode::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 25 · prototype

```
UE_API const FName & Metasound::FBasicNode::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689468)

Комментарий исходника

```
Return the name of this specific instance of the node class.
```

<a id="sym-690324"></a>

## Metasound::FBasicNode::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 28 · prototype

```
UE_API const FGuid & Metasound::FBasicNode::GetInstanceID() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689469)

Комментарий исходника

```
Return the ID of this specific instance of the node class.
```

<a id="sym-690325"></a>

## Metasound::FBasicNode::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 31 · prototype

```
UE_API const FNodeClassMetadata & Metasound::FBasicNode::GetMetadata() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689470)

Комментарий исходника

```
Return metadata associated with this node.
```

<a id="sym-690326"></a>

## Metasound::FBasicNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 34 · prototype

```
UE_API const FVertexInterface & Metasound::FBasicNode::GetVertexInterface() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689471)

Комментарий исходника

```
Return the interface associated with this node instance.
```

<a id="sym-690327"></a>

## Metasound::FBasicNode::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 37 · prototype

```
UE_API void Metasound::FBasicNode::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689473)

Комментарий исходника

```
Set the default literal for an input vertex.
```

<a id="sym-690328"></a>

## Metasound::FBasicNode::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBasicNode.h, строка 40 · prototype

```
UE_API TSharedPtr<const IOperatorData> Metasound::FBasicNode::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689472)

Комментарий исходника

```
Return the configuration for this node.
```

<a id="sym-690329"></a>

## Metasound::FBuildErrorBase::FBuildErrorBase

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 24 · prototype

```
UE_API Metasound::FBuildErrorBase::FBuildErrorBase(const FName & InErrorType,const FText & InErrorDescription)
```

[Разбор связанной реализации](symbols-0690.md#sym-689474)

<a id="sym-690330"></a>

## Metasound::FBuildErrorBase::~FBuildErrorBase

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 26 · prototype

```
Metasound::FBuildErrorBase::~FBuildErrorBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690331"></a>

## Metasound::FBuildErrorBase::GetErrorType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 29 · prototype

```
UE_API const FName & Metasound::FBuildErrorBase::GetErrorType() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689475)

Комментарий исходника

```
Returns the type of error.
```

<a id="sym-690332"></a>

## Metasound::FBuildErrorBase::GetErrorDescription

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 32 · prototype

```
UE_API const FText & Metasound::FBuildErrorBase::GetErrorDescription() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689476)

Комментарий исходника

```
Returns a human readable error description.
```

<a id="sym-690333"></a>

## Metasound::FBuildErrorBase::GetInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 35 · prototype

```
UE_API const TArray<FInputDataDestination> & Metasound::FBuildErrorBase::GetInputDataDestinations() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689477)

Комментарий исходника

```
Returns an array of destinations associated with the error.
```

<a id="sym-690334"></a>

## Metasound::FBuildErrorBase::GetOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 38 · prototype

```
UE_API const TArray<FOutputDataSource> & Metasound::FBuildErrorBase::GetOutputDataSources() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689478)

Комментарий исходника

```
Returns an array of sources associated with the error.
```

<a id="sym-690335"></a>

## Metasound::FBuildErrorBase::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 41 · prototype

```
UE_API const TArray<FDataEdge> & Metasound::FBuildErrorBase::GetDataEdges() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689480)

Комментарий исходника

```
Returns an array of edges associated with the error.
```

<a id="sym-690336"></a>

## Metasound::FBuildErrorBase::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 44 · prototype

```
UE_API const TArray<const INode * > & Metasound::FBuildErrorBase::GetNodes() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689479)

Комментарий исходника

```
Returns an array of Nodes associated with the error.
```

<a id="sym-690337"></a>

## Metasound::FBuildErrorBase::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 49 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddInputDataDestination(const FInputDataDestination & InInputDataDestination)
```

[Разбор связанной реализации](symbols-0690.md#sym-689481)

Комментарий исходника

```
Add input destinations to be associated with error.
```

<a id="sym-690338"></a>

## Metasound::FBuildErrorBase::AddInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 50 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddInputDataDestinations(TArrayView<const FInputDataDestination> InInputDataDestinations)
```

[Разбор связанной реализации](symbols-0690.md#sym-689482)

<a id="sym-690339"></a>

## Metasound::FBuildErrorBase::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 53 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddOutputDataSource(const FOutputDataSource & InOutputDataSource)
```

[Разбор связанной реализации](symbols-0690.md#sym-689483)

Комментарий исходника

```
Add input destinations to be associated with error.
```

<a id="sym-690340"></a>

## Metasound::FBuildErrorBase::AddOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 54 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddOutputDataSources(TArrayView<const FOutputDataSource> InOutputDataSources)
```

[Разбор связанной реализации](symbols-0690.md#sym-689484)

<a id="sym-690341"></a>

## Metasound::FBuildErrorBase::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 57 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddDataEdge(const FDataEdge & InEdge)
```

[Разбор связанной реализации](symbols-0690.md#sym-689485)

Комментарий исходника

```
Add edges to be associated with error.
```

<a id="sym-690342"></a>

## Metasound::FBuildErrorBase::AddDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 58 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddDataEdges(TArrayView<const FDataEdge> InEdges)
```

[Разбор связанной реализации](symbols-0690.md#sym-689486)

<a id="sym-690343"></a>

## Metasound::FBuildErrorBase::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 61 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddNode(const INode & InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689487)

Комментарий исходника

```
Add nodes to be associated with error.
```

<a id="sym-690344"></a>

## Metasound::FBuildErrorBase::AddNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 62 · prototype

```
UE_API void Metasound::FBuildErrorBase::AddNodes(TArrayView<INode const * const> InNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689488)

<a id="sym-690345"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 85 · prototype

```
UE_API Metasound::FDanglingVertexError::FDanglingVertexError(const FInputDataDestination & InDest)
```

[Разбор связанной реализации](symbols-0690.md#sym-689490)

<a id="sym-690346"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 86 · prototype

```
UE_API Metasound::FDanglingVertexError::FDanglingVertexError(const FOutputDataSource & InSource)
```

[Разбор связанной реализации](symbols-0690.md#sym-689491)

<a id="sym-690347"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 87 · prototype

```
UE_API Metasound::FDanglingVertexError::FDanglingVertexError(const FDataEdge & InEdge)
```

[Разбор связанной реализации](symbols-0690.md#sym-689492)

<a id="sym-690348"></a>

## Metasound::FDanglingVertexError::~FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 89 · prototype

```
Metasound::FDanglingVertexError::~FDanglingVertexError()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690349"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 92 · prototype

```
UE_API Metasound::FDanglingVertexError::FDanglingVertexError()
```

[Разбор связанной реализации](symbols-0690.md#sym-689489)

<a id="sym-690350"></a>

## Metasound::FMissingVertexError::FMissingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 106 · prototype

```
UE_API Metasound::FMissingVertexError::FMissingVertexError(const FInputDataDestination & InDestination)
```

[Разбор связанной реализации](symbols-0690.md#sym-689493)

<a id="sym-690351"></a>

## Metasound::FMissingVertexError::FMissingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 107 · prototype

```
UE_API Metasound::FMissingVertexError::FMissingVertexError(const FOutputDataSource & InSource)
```

[Разбор связанной реализации](symbols-0690.md#sym-689494)

<a id="sym-690352"></a>

## Metasound::FMissingVertexError::~FMissingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 109 · prototype

```
Metasound::FMissingVertexError::~FMissingVertexError()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690353"></a>

## Metasound::FDuplicateInputError::FDuplicateInputError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 124 · prototype

```
UE_API Metasound::FDuplicateInputError::FDuplicateInputError(const TArrayView<FDataEdge> InEdges)
```

[Разбор связанной реализации](symbols-0690.md#sym-689495)

<a id="sym-690354"></a>

## Metasound::FDuplicateInputError::~FDuplicateInputError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 126 · prototype

```
Metasound::FDuplicateInputError::~FDuplicateInputError()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690355"></a>

## Metasound::FGraphCycleError::FGraphCycleError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 140 · prototype

```
UE_API Metasound::FGraphCycleError::FGraphCycleError(TArrayView<INode const * const> InNodes,const TArray<FDataEdge> & InEdges)
```

[Разбор связанной реализации](symbols-0690.md#sym-689496)

<a id="sym-690356"></a>

## Metasound::FGraphCycleError::~FGraphCycleError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 142 · prototype

```
Metasound::FGraphCycleError::~FGraphCycleError()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690357"></a>

## Metasound::FNodePrunedError::FNodePrunedError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 157 · prototype

```
UE_API Metasound::FNodePrunedError::FNodePrunedError(const INode * InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689497)

<a id="sym-690358"></a>

## Metasound::FNodePrunedError::~FNodePrunedError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 159 · prototype

```
Metasound::FNodePrunedError::~FNodePrunedError()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690359"></a>

## Metasound::FInternalError::FInternalError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 173 · prototype

```
UE_API Metasound::FInternalError::FInternalError(const FString & InFileName,int32 InLineNumber)
```

[Разбор связанной реализации](symbols-0690.md#sym-689498)

<a id="sym-690360"></a>

## Metasound::FInternalError::~FInternalError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 175 · prototype

```
Metasound::FInternalError::~FInternalError()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690361"></a>

## Metasound::FInternalError::GetFileName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 177 · prototype

```
UE_API const FString & Metasound::FInternalError::GetFileName() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689499)

<a id="sym-690362"></a>

## Metasound::FInternalError::GetLineNumber

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 178 · prototype

```
UE_API int32 Metasound::FInternalError::GetLineNumber() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689500)

<a id="sym-690363"></a>

## Metasound::FMissingInputDataReferenceError::FMissingInputDataReferenceError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 196 · prototype

```
UE_API Metasound::FMissingInputDataReferenceError::FMissingInputDataReferenceError(const FInputDataDestination & InInputDataDestination)
```

[Разбор связанной реализации](symbols-0690.md#sym-689501)

<a id="sym-690364"></a>

## Metasound::FMissingInputDataReferenceError::~FMissingInputDataReferenceError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 198 · prototype

```
Metasound::FMissingInputDataReferenceError::~FMissingInputDataReferenceError()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690365"></a>

## Metasound::FMissingOutputDataReferenceError::FMissingOutputDataReferenceError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 212 · prototype

```
UE_API Metasound::FMissingOutputDataReferenceError::FMissingOutputDataReferenceError(const FOutputDataSource & InOutputDataSource)
```

[Разбор связанной реализации](symbols-0690.md#sym-689502)

<a id="sym-690366"></a>

## Metasound::FMissingOutputDataReferenceError::~FMissingOutputDataReferenceError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 214 · prototype

```
Metasound::FMissingOutputDataReferenceError::~FMissingOutputDataReferenceError()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690367"></a>

## Metasound::FInvalidConnectionDataTypeError::FInvalidConnectionDataTypeError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 229 · prototype

```
UE_API Metasound::FInvalidConnectionDataTypeError::FInvalidConnectionDataTypeError(const FDataEdge & InEdge)
```

[Разбор связанной реализации](symbols-0690.md#sym-689503)

<a id="sym-690368"></a>

## Metasound::FInvalidConnectionDataTypeError::~FInvalidConnectionDataTypeError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 231 · prototype

```
Metasound::FInvalidConnectionDataTypeError::~FInvalidConnectionDataTypeError()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690369"></a>

## Metasound::FInputReceiverInitializationError::FInputReceiverInitializationError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 244 · prototype

```
UE_API Metasound::FInputReceiverInitializationError::FInputReceiverInitializationError(const INode & InInputNode,const FName & InVertexKey,const FName & InDataType)
```

[Разбор связанной реализации](symbols-0690.md#sym-689504)

<a id="sym-690370"></a>

## Metasound::FInputReceiverInitializationError::~FInputReceiverInitializationError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuildError.h, строка 246 · prototype

```
Metasound::FInputReceiverInitializationError::~FInputReceiverInitializationError()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690371"></a>

## Metasound::IOperatorBuildError::~IOperatorBuildError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 28 · prototype

```
Metasound::IOperatorBuildError::~IOperatorBuildError()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690372"></a>

## Metasound::IOperatorBuildError::GetErrorType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 31 · prototype

```
const FName & Metasound::IOperatorBuildError::GetErrorType() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690373"></a>

## Metasound::IOperatorBuildError::GetErrorDescription

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 34 · prototype

```
const FText & Metasound::IOperatorBuildError::GetErrorDescription() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690374"></a>

## Metasound::IOperatorBuildError::GetInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 37 · prototype

```
const TArray<FInputDataDestination> & Metasound::IOperatorBuildError::GetInputDataDestinations() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690375"></a>

## Metasound::IOperatorBuildError::GetOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 40 · prototype

```
const TArray<FOutputDataSource> & Metasound::IOperatorBuildError::GetOutputDataSources() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690376"></a>

## Metasound::IOperatorBuildError::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 43 · prototype

```
const TArray<const INode * > & Metasound::IOperatorBuildError::GetNodes() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690377"></a>

## Metasound::IOperatorBuildError::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 46 · prototype

```
const TArray<FDataEdge> & Metasound::IOperatorBuildError::GetDataEdges() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690378"></a>

## Metasound::FBuildOperatorParams::FBuildOperatorParams

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 67 · function

```
Metasound::FBuildOperatorParams::FBuildOperatorParams(const INode & InNode,const FOperatorSettings & InOperatorSettings,const FInputVertexInterfaceData & InInputData,const FMetasoundEnvironment & InEnvironment,const IOperatorBuilder * InBuilder=nullptr,FGraphRenderCost * InGraphRenderCost=nullptr)
```

AST · строки 67–75

```
68 Инициализирует — : Node(InNode) , OperatorSettings(InOperatorSettings) , InputData(InInputData) , Environment(InEnvironment) , Builder(InBuilder) , GraphRenderCost(InGraphRenderCost)
74 Пустое тело функции.
```

<a id="sym-690379"></a>

## Metasound::FBuildOperatorParams::operator IOperator::FResetParams

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 96 · function

```
Metasound::FBuildOperatorParams::operator IOperator::FResetParams() const
```

Границы Ctags · строки 96–99

```
98 Возвращает IOperator::FResetParams{OperatorSettings, Environment, GraphRenderCost}
```

<a id="sym-690380"></a>

## Metasound::FBuildGraphOperatorParams::FBuildGraphOperatorParams

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 122 · function

```
Metasound::FBuildGraphOperatorParams::FBuildGraphOperatorParams(const IGraph & InGraph,const FOperatorSettings & InOperatorSettings,const FInputVertexInterfaceData & InInputData,const FMetasoundEnvironment & InEnvironment,FGraphRenderCost * InGraphRenderCost=nullptr)
```

AST · строки 122–129

```
123 Инициализирует — : Graph(InGraph) , OperatorSettings(InOperatorSettings) , InputData(InInputData) , Environment(InEnvironment) , GraphRenderCost(InGraphRenderCost)
128 Пустое тело функции.
```

<a id="sym-690381"></a>

## Metasound::FBuildGraphOperatorParams::FromBuildOperatorParams

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 151 · function

```
FBuildGraphOperatorParams Metasound::FBuildGraphOperatorParams::FromBuildOperatorParams(const IGraph & InGraph,const FBuildOperatorParams & InParams)
```

AST · строки 151–154

```
153 Возвращает FBuildGraphOperatorParams{InGraph, InParams.OperatorSettings, InParams.InputData, InParams.Environment, InParams.GraphRenderCost}
```

<a id="sym-690382"></a>

## Metasound::AddBuildError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 168 · function

```
void Metasound::AddBuildError(FBuildErrorArray & OutErrors,ArgTypes &&...Args)
```

AST · строки 168–171

```
170 Вызывает OutErrors.Add(MakeUnique<ErrorType>(Forward<ArgTypes>(Args)...))
```

<a id="sym-690383"></a>

## Metasound::IOperatorFactory::~IOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 183 · prototype

```
Metasound::IOperatorFactory::~IOperatorFactory()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690384"></a>

## Metasound::IOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 185 · prototype

```
TUniquePtr<IOperator> Metasound::IOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690385"></a>

## Metasound::IOperatorBuilder::~IOperatorBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 199 · prototype

```
Metasound::IOperatorBuilder::~IOperatorBuilder()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690386"></a>

## Metasound::IOperatorBuilder::BuildGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundBuilderInterface.h, строка 208 · prototype

```
TUniquePtr<IOperator> Metasound::IOperatorBuilder::BuildGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690387"></a>

## Metasound::DataFactoryPrivate::TDataTypeCreator::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 207 · function

```
DataType Metasound::DataFactoryPrivate::TDataTypeCreator::CreateNew(ArgTypes &&...Args)
```

AST · строки 207–210

```
209 Возвращает DataType(Forward<ArgTypes>(Args)...)
```

<a id="sym-690388"></a>

## Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 244 · function

```
auto Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

AST · строки 244–247

```
246 Возвращает CreatorType::CreateNew(InSettings, Forward<ArgTypes>(Args)...)
```

<a id="sym-690389"></a>

## Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 264 · function

```
auto Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

AST · строки 264–267

```
266 Возвращает CreatorType::CreateNew(Forward<ArgTypes>(Args)...)
```

<a id="sym-690390"></a>

## Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 284 · function

```
auto Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

Возвращает результат CreatorType::CreateNew с аргументами InSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает CreatorType::CreateNew(InSettings)
```

<a id="sym-690391"></a>

## Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 304 · function

```
auto Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

Возвращает результат CreatorType::CreateNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает CreatorType::CreateNew()
```

<a id="sym-690392"></a>

## Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 324 · function

```
auto Metasound::DataFactoryPrivate::TDataFactoryInternal::CreateNew(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

AST · строки 324–327

```
326 Операция — static_assert(!ArgForwardType::bCannotForwardToConstructor, "No constructor exists for the DataType which matches the given arguments and argument forwarding type.");
```

<a id="sym-690393"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 362 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 362–368

```
365 Операция — using TExplicitArgsConstructorForwarding = TExplicitArgsConstructorForwarding<DataType, typename VariantParseType::ArgType>;
367 Возвращает FInternalFactory::template CreateNew<TExplicitArgsConstructorForwarding>(InSettings, InVariant.template Get<typename VariantParseType::ArgType>())
```

<a id="sym-690394"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 384 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 384–398

```
387 Операция — using TExplicitArgsConstructorForwarding = TExplicitArgsConstructorForwarding<DataType>;
389 Объявляет — constexpr bool bExpectsNone = std::is_same<typename VariantParseType::ArgType, FLiteral::FNone>::value;
395 Вызывает checkf(bExpectsNone, TEXT("The value passed to the constructor is being ignored"))
397 Возвращает FInternalFactory::template CreateNew<TExplicitArgsConstructorForwarding>(InSettings)
```

<a id="sym-690395"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 416 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 416–438

```
418 Операция — using FConstructorForwarding = TExplicitArgsConstructorForwarding<DataType>;
420 Операция — using FArgType = typename VariantParseType::ArgType;
421 Операция — using FArgElementType = typename VariantParseType::ArgElementType;
422 Операция — using FElementType = typename VariantParseType::ElementType;
423 Операция — using FElementConstructorForwarding = TExplicitArgsConstructorForwarding<FElementType, FArgElementType>;
425 Операция — using FElementFactory = TDataFactoryInternal<FElementType, DataFactoryPrivate::TDataTypeCreator<FElementType>>;
427 Объявляет — const FArgType& ConstructorValues = InVariant.template Get<FArgType>();
430 Объявляет — DataType OutputContainer;
431 Перебор — for (const FArgElementType& ConstructorValue : ConstructorValues)
433   Вызывает OutputContainer.Emplace(FElementFactory::template CreateNew<FElementConstructorForwarding>(InSettings, ConstructorValue))
437 Возвращает FInternalFactory::template CreateNew<FConstructorForwarding>(InSettings, MoveTemp(OutputContainer))
```

<a id="sym-690396"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 455 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 455–477

```
457 Операция — using FConstructorForwarding = TExplicitArgsConstructorForwarding<DataType>;
459 Операция — using FArgType = typename VariantParseType::ArgType;
460 Операция — using FArgElementType = typename VariantParseType::ArgElementType;
461 Операция — using FElementType = typename VariantParseType::ElementType;
462 Операция — using FElementConstructorForwarding = TExplicitArgsConstructorForwarding<FElementType>;
464 Операция — using FElementFactory = TDataFactoryInternal<FElementType, DataFactoryPrivate::TDataTypeCreator<FElementType>>;
466 Объявляет — const FArgType& ConstructorValues = InVariant.template Get<FArgType>();
469 Объявляет — DataType OutputContainer;
470 Перебор — for (const FArgElementType& ConstructorValue : ConstructorValues)
472   Вызывает OutputContainer.Add(FElementFactory::template CreateNew<FElementConstructorForwarding>(InSettings))
476 Возвращает FInternalFactory::template CreateNew<FConstructorForwarding>(InSettings, MoveTemp(OutputContainer))
```

<a id="sym-690397"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 494 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 494–522

```
496 Операция — using FConstructorForwarding = TExplicitArgsConstructorForwarding<DataType>;
498 Операция — using FArgType = typename VariantParseType::ArgType;
499 Операция — using FArgElementType = typename VariantParseType::ArgElementType;
500 Операция — using FElementType = typename VariantParseType::ElementType;
501 Операция — using FElementConstructorForwarding = TExplicitArgsConstructorForwarding<FElementType>;
502 Операция — using FElementFactory = TDataFactoryInternal<FElementType, DataFactoryPrivate::TDataTypeCreator<FElementType>>;
504 Объявляет — constexpr bool bExpectsNone = std::is_same<FArgElementType, FLiteral::FNone>::value;
510 Вызывает checkf(bExpectsNone, TEXT("The value passed to the constructor is being ignored"))
514 Объявляет — const FArgType& ConstructorValues = InVariant.template Get<FArgType>();
517 Объявляет — DataType OutputContainer;
518 Вызывает OutputContainer.AddDefaulted(ConstructorValues.Num())
521 Возвращает FInternalFactory::template CreateNew<FConstructorForwarding>(InSettings, MoveTemp(OutputContainer))
```

<a id="sym-690398"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 539 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 539–553

```
542 Операция — using TExplicitArgsConstructorForwarding = TExplicitArgsConstructorForwarding<DataType, typename VariantParseType::FallbackArgType>;
550 Вызывает checkf(false, TEXT("The value passed to the constructor is parsed as an unrelated type."))
552 Возвращает FInternalFactory::template CreateNew<TExplicitArgsConstructorForwarding>(InSettings, InVariant.template Get<typename VariantParseType::FallbackArgType>())
```

<a id="sym-690399"></a>

## Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 569 · function

```
auto Metasound::DataFactoryPrivate::TDataVariantFactoryInternal::CreateNewFromVariant(const FOperatorSettings & InSettings,const VariantType & InVariant)
```

AST · строки 569–575

```
574 Операция — static_assert(!VariantParseType::bCannotForwardToConstructor, "Constructor has no default constructor and does not support any supplied variant type");
```

<a id="sym-690400"></a>

## Metasound::TLiteralTraits::IsParsable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 806 · function

```
const bool Metasound::TLiteralTraits::IsParsable(const FLiteral & InLiteral)
```

AST с фрагментами · строки 806–868

```
808 Выбор ветви — switch (InLiteral.GetType())
810   Ветка ELiteralType::None
812     Возвращает TIsParsable<DataType>::Value
814   Ветка ELiteralType::Boolean
816     Возвращает TIsParsable<DataType, bool>::Value
818   Ветка ELiteralType::Integer
820     Возвращает TIsParsable<DataType, int32>::Value
822   Ветка ELiteralType::Float
824     Возвращает TIsParsable<DataType, float>::Value
826   Ветка ELiteralType::String
828     Возвращает TIsParsable<DataType, FString>::Value
830   Ветка ELiteralType::UObjectProxy
832     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return TIsParsable<DataType, TSharedPtr<Audio::IProxyData>>::Value || TIsParsable<DataType, DataFactoryPrivate::ProxyDataPtrType_DEPRECATED>::Value;
834     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS case ELiteralType::NoneArray: return TIsParsable<DataType, TArray<FLiteral::FNone>>::Value;
840   Ветка ELiteralType::BooleanArray
842     Возвращает TIsParsable<DataType, TArray<bool>>::Value
844   Ветка ELiteralType::IntegerArray
846     Возвращает TIsParsable<DataType, TArray<int32>>::Value
848   Ветка ELiteralType::FloatArray
850     Возвращает TIsParsable<DataType, TArray<float>>::Value
852   Ветка ELiteralType::StringArray
854     Возвращает TIsParsable<DataType, TArray<FString>>::Value
856   Ветка ELiteralType::UObjectProxyArray
858     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return TIsParsable<DataType, TArray<TSharedPtr<Audio::IProxyData>>>::Value || TIsParsable<DataType, TArray<DataFactoryPrivate::ProxyDataPtrType_DEPRECATED>>::Value;
860     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS default: checkNoEntry();
865   Операция — static_assert(static_cast<int32>(ELiteralType::Invalid) == 12, "Possible omitted ELiteralType value.");
866   Возвращает false
```

<a id="sym-690401"></a>

## Metasound::TDataFactory::CreateAny

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 889 · function

```
auto Metasound::TDataFactory::CreateAny(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

AST · строки 889–905

```
891 Операция — using TForwarding = DataFactoryPrivate::TAnyConstructorForwarding<DataType, ArgTypes...>;
902 Операция — static_assert(!TForwarding::bCannotForwardToConstructor, "No constructor exists for the DataType which accepts the forwarded arguments");
904 Возвращает FInternalFactory::template CreateNew<TForwarding>(InSettings, Forward<ArgTypes>(Args)...)
```

<a id="sym-690402"></a>

## Metasound::TDataFactory::CreateExplicit

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 911 · function

```
auto Metasound::TDataFactory::CreateExplicit(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

AST · строки 911–924

```
913 Операция — using TForwarding = DataFactoryPrivate::TExplicitConstructorForwarding<DataType, ArgTypes...>;
921 Операция — static_assert(!TForwarding::bCannotForwardToConstructor, "No constructor exists for the DataType which accepts the forwarded arguments");
923 Возвращает FInternalFactory::template CreateNew<TForwarding>(InSettings, Forward<ArgTypes>(Args)...)
```

<a id="sym-690403"></a>

## Metasound::TDataFactory::CreateExplicitArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 930 · function

```
auto Metasound::TDataFactory::CreateExplicitArgs(const FOperatorSettings & InSettings,ArgTypes &&...Args)
```

AST · строки 930–944

```
932 Операция — using TForwarding = DataFactoryPrivate::TExplicitArgsConstructorForwarding<DataType, ArgTypes...>;
941 Операция — static_assert(!TForwarding::bCannotForwardToConstructor, "No constructor exists for the DataType which accepts the forwarded arguments");
943 Возвращает FInternalFactory::template CreateNew<TForwarding>(InSettings, Forward<ArgTypes>(Args)...)
```

<a id="sym-690404"></a>

## Metasound::TDataLiteralFactory::CreateAny

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 1019 · function

```
auto Metasound::TDataLiteralFactory::CreateAny(const FOperatorSettings & InSettings,const TVariant<FirstVariantType,AdditionalVariantTypes...> & InVariant)
```

AST · строки 1019–1024

```
1021 Операция — using FDataVariantParsing = DataFactoryPrivate::TDataTypeVariantParsing<DataType, void, FirstVariantType, AdditionalVariantTypes...>;
1023 Возвращает FInternalFactory::template CreateNewFromVariant<FDataVariantParsing>(InSettings, InVariant)
```

<a id="sym-690405"></a>

## Metasound::TDataLiteralFactory::CreateExplicitArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 1028 · function

```
auto Metasound::TDataLiteralFactory::CreateExplicitArgs(const FOperatorSettings & InSettings,const TVariant<FirstVariantType,AdditionalVariantTypes...> & InVariant)
```

AST · строки 1028–1033

```
1030 Операция — using FDataVariantParsing = DataFactoryPrivate::TDataTypeVariantParsing<DataType, DesiredArgType, FirstVariantType, AdditionalVariantTypes...>;
1032 Возвращает FInternalFactory::template CreateNewFromVariant<FDataVariantParsing>(InSettings, InVariant)
```

<a id="sym-690406"></a>

## Metasound::TDataLiteralFactory::CreateExplicitArgs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataFactory.h, строка 1044 · function

```
auto Metasound::TDataLiteralFactory::CreateExplicitArgs(const FOperatorSettings & InSettings,const FLiteral & InLiteral)
```

AST с фрагментами · строки 1044–1160

```
1046 Выбор ветви — switch (InLiteral.GetType())
1048   Ветка ELiteralType::Boolean
1050     Возвращает CreateExplicitArgs<bool>(InSettings, InLiteral.Value)
1052   Ветка ELiteralType::Integer
1054     Возвращает CreateExplicitArgs<int32>(InSettings, InLiteral.Value)
1056   Ветка ELiteralType::Float
1058     Возвращает CreateExplicitArgs<float>(InSettings, InLiteral.Value)
1060   Ветка ELiteralType::String
1062     Возвращает CreateExplicitArgs<FString>(InSettings, InLiteral.Value)
1064   Ветка ELiteralType::UObjectProxy
1066     Объявляет — constexpr bool bIsParsable = TIsParsable<DataType, TSharedPtr<Audio::IProxyData>>::Value;
1068     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS constexpr bool bIsParsableWithDeprecatedPtr = TIsParsable<DataType, DataFactoryPrivate::ProxyDataPtrType_DEPRECATED>::Value;
1070     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Temporarily convert TSharedPtr to TUniquePtr in scenario where only the deprecated proxy factory exists. if constexpr (!bIsParsable && bIsParsableWithDeprecatedPtr)
1075     Операция — using FFactoryForDeprecatedPtr = TDataFactory<DataType, CreatorType>;
1080     Объявляет — TUniquePtr<Audio::IProxyData> DeprecatedProxyDataPtr(InLiteral.Value.Get<TSharedPtr<Audio::IProxyData>>().Get());
1082     Объявляет — auto Result = FFactoryForDeprecatedPtr::CreateExplicitArgs(InSettings, (const TUniquePtr<Audio::IProxyData>&)DeprecatedProxyDataPtr);
1084     Операция — (void)DeprecatedProxyDataPtr.Release()
1085     Возвращает Result
1087     Операция — else { return CreateExplicitArgs<TSharedPtr<Audio::IProxyData>>(InSettings, InLiteral.Value)
1093 Ветка ELiteralType::NoneArray
1095   Возвращает CreateExplicitArgs<TArray<FLiteral::FNone>>(InSettings, InLiteral.Value)
1097 Ветка ELiteralType::BooleanArray
1099   Возвращает CreateExplicitArgs<TArray<bool>>(InSettings, InLiteral.Value)
1101 Ветка ELiteralType::IntegerArray
1103   Возвращает CreateExplicitArgs<TArray<int>>(InSettings, InLiteral.Value)
1105 Ветка ELiteralType::FloatArray
1107   Возвращает CreateExplicitArgs<TArray<float>>(InSettings, InLiteral.Value)
1109 Ветка ELiteralType::StringArray
1111   Возвращает CreateExplicitArgs<TArray<FString>>(InSettings, InLiteral.Value)
1113 Ветка ELiteralType::UObjectProxyArray
1115   Объявляет — constexpr bool bIsParsable = TIsParsable<DataType, TArray<TSharedPtr<Audio::IProxyData>>>::Value;
1116   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS constexpr bool bIsParsableWithDeprecatedPtr = TIsParsable<DataType, TArray<DataFactoryPrivate::ProxyDataPtrType_DEPRECATED>>::Value;
1118   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Temporarily convert TSharedPtr to TUniquePtr in scenario where only the deprecated proxy factory exists. if constexpr (!bIsParsable && bIsParsableWithDeprecatedPtr)
1123   Операция — using FFactoryForDeprecatedPtr = TDataFactory<DataType, CreatorType>;
1128   Объявляет — const TArray<TSharedPtr<Audio::IProxyData>>& ProxyDataPtrArray = InLiteral.Value.Get<TArray<TSharedPtr<Audio::IProxyData>>>();
1129   Объявляет — TArray<TUniquePtr<Audio::IProxyData>> DeprecatedArray;
1131   Перебор — for (const TSharedPtr<Audio::IProxyData>& ProxyDataPtr : ProxyDataPtrArray)
1133     Вызывает DeprecatedArray.Emplace(ProxyDataPtr.Get())
1136   Объявляет — auto Result = FFactoryForDeprecatedPtr::CreateExplicitArgs(InSettings, (const TArray<TUniquePtr<Audio::IProxyData>>&)DeprecatedArray);
1138   Перебор — for (TUniquePtr<Audio::IProxyData>& DeprecatedPtr : DeprecatedArray)
1140     Операция — (void)DeprecatedPtr.Release()
1143   Возвращает Result
1147   Возвращает CreateExplicitArgs<TArray<TSharedPtr<Audio::IProxyData>>>(InSettings, InLiteral.Value)
1149 Ветка ELiteralType::None
1151   Возвращает CreateExplicitArgs<FLiteral::FNone>(InSettings, InLiteral.Value)
1153 Ветка ELiteralType::Invalid
1154 Ветка default
1156   Вызывает checkNoEntry()
1158   Возвращает CreateAny(InSettings, InLiteral.Value)
```

<a id="sym-690407"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 34 · prototype

```
FString LexToString(Metasound::EDataReferenceAccessType InAccessType)
```

[Разбор связанной реализации](symbols-0690.md#sym-689509)

Комментарий исходника

```
Convert a EDataReferenceAccessType to FString.
```

<a id="sym-690408"></a>

## Metasound::CreateArrayTypeNameFromElementTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 44 · prototype

```
FName Metasound::CreateArrayTypeNameFromElementTypeName(const FName InTypeName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689506)

Комментарий исходника

```
Returns array type associated with the base datatype provided(ex. 'Float:Array' if 'Float' is provided)
```

<a id="sym-690409"></a>

## Metasound::CreateElementTypeNameFromArrayTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 47 · prototype

```
FName Metasound::CreateElementTypeNameFromArrayTypeName(const FName InArrayTypeName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689507)

Комментарий исходника

```
Returns the base data type with the array extension(ex. 'Float' if 'Float:Array' is provided)
```

<a id="sym-690410"></a>

## Metasound::IDataReference::~IDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 59 · prototype

```
Metasound::IDataReference::~IDataReference()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690411"></a>

## Metasound::IDataReference::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 62 · prototype

```
const FName & Metasound::IDataReference::GetDataTypeName() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690412"></a>

## Metasound::IDataReference::GetDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 65 · prototype

```
const void * const Metasound::IDataReference::GetDataTypeId() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690413"></a>

## Metasound::IDataReference::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 68 · prototype

```
TUniquePtr<IDataReference> Metasound::IDataReference::Clone() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690414"></a>

## Metasound::IDataReference::GetRaw

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 71 · prototype

```
void * Metasound::IDataReference::GetRaw() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690415"></a>

## Metasound::GetDataReferenceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 75 · function

```
FDataReferenceID Metasound::GetDataReferenceID(const IDataReference & InDataReference)
```

AST · строки 75–78

```
77 Возвращает static_cast<FDataReferenceID>(InDataReference.GetRaw())
```

<a id="sym-690416"></a>

## Metasound::IsChildOf

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 82 · function

```
UE_EXPERIMENTAL (5.7,"Polymorphic API is under development")bool Metasound::IsChildOf(const FName InBaseType)
```

AST · строки 82–100

```
84 Объявляет — static const FName ThisName = GetMetasoundDataTypeName<T>();
85 Если (InBaseType == ThisName)
87   Возвращает true
90 Если (TPolymorphicTraits<T>::bIsPolymorphic)
92   Операция — using Base = typename TPolymorphicTraits<T>::BaseType;
93   Операция — static_assert(!std::is_same_v<Base, T>, "Polymorphic BaseType must not equal T");
94   Возвращает IsChildOf<Base>(InBaseType)
96 Иначе
98   Возвращает false
```

<a id="sym-690417"></a>

## Metasound::IsDataReferenceOfType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 106 · function

```
requires TPolymorphicTraits<DataType>::bIsPolymorphic bool Metasound::IsDataReferenceOfType(const IDataReference & InReference)
```

AST · строки 106–121

```
108 Объявляет — static const FName TypeName = GetMetasoundDataTypeName<DataType>();
109 Объявляет — static const void* const TypeId = GetMetasoundDataTypeId<DataType>();
111 Объявляет — const bool bEqualTypeName = InReference.GetDataTypeName() == TypeName;
112 Объявляет — const bool bEqualTypeId = InReference.GetDataTypeId() == TypeId;
113 Если (bEqualTypeName && bEqualTypeId)
115   Возвращает true
119 Операция — using FPolyType = TPolymorphicTraits<DataType>;
120 Возвращает IsDataReferenceOfType<typename FPolyType::BaseType>(InReference)
```

<a id="sym-690418"></a>

## Metasound::IsDataReferenceOfType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 126 · function

```
requires (!TPolymorphicTraits<DataType>::bIsPolymorphic)bool Metasound::IsDataReferenceOfType(const IDataReference & InReference)
```

AST · строки 126–134

```
128 Объявляет — static const FName TypeName = GetMetasoundDataTypeName<DataType>();
129 Объявляет — static const void* const TypeId = GetMetasoundDataTypeId<DataType>();
131 Объявляет — const bool bEqualTypeName = InReference.GetDataTypeName() == TypeName;
132 Объявляет — const bool bEqualTypeId = InReference.GetDataTypeId() == TypeId;
133 Возвращает bEqualTypeName && bEqualTypeId
```

<a id="sym-690419"></a>

## Metasound::MetasoundDataReferencePrivate::MakeRefOf

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 147 · function

```
Metasound::MetasoundDataReferencePrivate::MakeRefOf(ArgTypes &&...Args)
```

AST · строки 147–155

```
149 Операция — static_assert(std::is_base_of_v<Base, Derived>, "Target must derive from Base (or be Base)");
150 Операция — static_assert(std::is_constructible_v<Derived, ArgTypes...>, "Args do not match Target's constructor");
152 Объявляет — TSharedRef<Derived, ESPMode::NotThreadSafe> DerivedRef = MakeShared<Derived, ESPMode::NotThreadSafe>(Forward<ArgTypes>(Args)...);
154 Возвращает StaticCastSharedRef<Base>(DerivedRef)
```

<a id="sym-690420"></a>

## Metasound::MetasoundDataReferencePrivate::MakeRefOf

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 159 · function

```
Metasound::MetasoundDataReferencePrivate::MakeRefOf(ArgTypes &&...Args)
```

AST · строки 159–164

```
161 Операция — static_assert(std::is_base_of_v<Base, Derived>, "Target must derive from Base (or be Base)");
162 Объявляет — TSharedRef<Derived, ESPMode::NotThreadSafe> DerivedRef = Derived::CreateNew(Forward<ArgTypes>(Args)...);
163 Возвращает StaticCastSharedRef<Base>(DerivedRef)
```

<a id="sym-690421"></a>

## Metasound::TDynamicDataReferencePolicy::IsA

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 174 · function

```
bool Metasound::TDynamicDataReferencePolicy::IsA(const DataType *) const
```

AST · строки 174–174

```
174 Возвращает GetMetasoundDataTypeName<DataType>() == GetMetasoundDataTypeName<QueryType>()
```

<a id="sym-690422"></a>

## Metasound::TDynamicDataReferencePolicy::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 175 · function

```
const FName & Metasound::TDynamicDataReferencePolicy::GetDataTypeName(const DataType *) const
```

Границы Ctags · строки 175–175

```
175 Возвращает GetMetasoundDataTypeName<DataType>()
```

<a id="sym-690423"></a>

## Metasound::TDynamicDataReferencePolicy::GetDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 176 · function

```
const void * Metasound::TDynamicDataReferencePolicy::GetDataTypeId(const DataType *) const
```

AST · строки 176–176

```
176 Возвращает GetMetasoundDataTypeId<DataType>()
```

<a id="sym-690424"></a>

## Metasound::TDynamicDataReferencePolicy::IsA

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 185 · function

```
bool Metasound::TDynamicDataReferencePolicy::IsA(const DataType * InOuter) const
```

AST · строки 185–188

```
187 Возвращает IsChildOfByName(GetDataTypeName(InOuter), GetMetasoundDataTypeName<QueryType>())
```

<a id="sym-690425"></a>

## Metasound::TDynamicDataReferencePolicy::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 190 · function

```
const FName & Metasound::TDynamicDataReferencePolicy::GetDataTypeName(const DataType * InOuter) const
```

Возвращает результат InOuter->GetDataTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–193

```
192 Возвращает InOuter->GetDataTypeName()
```

<a id="sym-690426"></a>

## Metasound::TDynamicDataReferencePolicy::GetDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 195 · function

```
const void * Metasound::TDynamicDataReferencePolicy::GetDataTypeId(const DataType * InOuter) const
```

Возвращает результат InOuter->GetDataTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает InOuter->GetDataTypeId()
```

<a id="sym-690427"></a>

## Metasound::TDataReference::TDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 215 · function

```
Metasound::TDataReference::TDataReference(EDataRefShouldConstruct InToken,ArgTypes &&...Args)
```

AST · строки 215–218

```
216 Инициализирует — : ObjectReference(MakeShared<DataType, ESPMode::NotThreadSafe>(Forward<ArgTypes>(Args)...))
217 Пустое тело функции.
```

<a id="sym-690428"></a>

## Metasound::TDataReference::TDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 221 · function

```
Metasound::TDataReference::TDataReference(EDataRefShouldConstruct InToken,ArgTypes &&...Args)
```

AST · строки 221–225

```
222 Инициализирует — : ObjectReference(DataType::CreateNew(Forward<ArgTypes>(Args)...))
224 Операция — static_assert(CHasFactoryFunction<DataType, ArgTypes...>);
```

<a id="sym-690429"></a>

## Metasound::TDataReference::TDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 229 · function

```
Metasound::TDataReference::TDataReference(EDataRefShouldConstruct,FRefType InRef)
```

AST · строки 229–231

```
230 Инициализирует — : ObjectReference(MoveTemp(InRef))
231 Пустое тело функции.
```

<a id="sym-690430"></a>

## Metasound::TDataReference::TDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 233 · function

```
Metasound::TDataReference::TDataReference(EDataRefShouldConstruct,FRefType InRef,const FName InTypeName,const void * InTypeId)
```

AST · строки 233–238

```
237 Инициализирует — : ObjectReference(MoveTemp(InRef))
238 Пустое тело функции.
```

<a id="sym-690431"></a>

## Metasound::TDataReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 247 · function

```
TDataReference<DataType> Metasound::TDataReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 247–251

```
249 Операция — static_assert(std::is_constructible<DataType, ArgTypes...>::value, "Tried to call TDataReference::CreateNew with args that don't match any constructor for an underlying type!");
250 Возвращает TDataReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690432"></a>

## Metasound::TDataReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 257 · function

```
TDataReference<DataType> Metasound::TDataReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 257–261

```
259 Операция — static_assert(CHasFactoryFunction<DataType, ArgTypes...>);
260 Возвращает TDataReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690433"></a>

## Metasound::TDataReference::CreateNewDerived

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 266 · function

```
Metasound::TDataReference::CreateNewDerived(ArgTypes &&...Args)
```

AST · строки 266–273

```
268 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
269 Возвращает TDataReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...) )
```

<a id="sym-690434"></a>

## Metasound::TDataReference::CreateNewDerivedAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 277 · function

```
Metasound::TDataReference::CreateNewDerivedAs(const FName & InDerivedTypeName,FMetasoundDataTypeId InDerivedTypeId,ArgTypes &&...Args)
```

AST с фрагментами · строки 277–294

```
281 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
282 Ветка препроцессора — #if DO_CHECK
283   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS check(Metasound::IsChildOfByName(InDerivedTypeName, GetMetasoundDataTypeName<DataType>()));
285   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
288 Возвращает TDataReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...), InDerivedTypeName, InDerivedTypeId )
```

<a id="sym-690435"></a>

## Metasound::TDataReference::TDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 298 · prototype

```
Metasound::TDataReference::TDataReference(const TDataReference<DataType> & Other)
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690436"></a>

## Metasound::TDataReference::TDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 301 · prototype

```
Metasound::TDataReference::TDataReference(TDataReference<DataType> && Other)
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690437"></a>

## Metasound::TDataReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 304 · prototype

```
TDataReference<DataType> & Metasound::TDataReference::operator =(const TDataReference<DataType> & Other)
```

Явное объявление · строки 304–304

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690438"></a>

## Metasound::TDataReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 307 · prototype

```
TDataReference<DataType> & Metasound::TDataReference::operator =(TDataReference<DataType> && Other)
```

Явное объявление · строки 307–307

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690439"></a>

## Metasound::TDataReference::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 310 · function

```
const FName & Metasound::TDataReference::GetDataTypeName() const
```

Границы Ctags · строки 310–313

```
312 Возвращает ObjectReferencePolicy.GetDataTypeName(&ObjectReference.Get())
```

<a id="sym-690440"></a>

## Metasound::TDataReference::GetDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 316 · function

```
const void * const Metasound::TDataReference::GetDataTypeId() const
```

AST · строки 316–319

```
318 Возвращает ObjectReferencePolicy.GetDataTypeId(&ObjectReference.Get())
```

<a id="sym-690441"></a>

## Metasound::TDataReference::GetRaw

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 322 · function

```
void * Metasound::TDataReference::GetRaw() const
```

AST · строки 322–325

```
324 Возвращает &ObjectReference.Get()
```

<a id="sym-690442"></a>

## Metasound::TDataReference::IsA

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 329 · function

```
UE_EXPERIMENTAL (5.7,"Polymorphic API is under development")bool Metasound::TDataReference::IsA() const
```

AST · строки 329–332

```
331 Возвращает this->ObjectReferencePolicy.template IsA<QueryType>(&ObjectReference.Get())
```

<a id="sym-690443"></a>

## Metasound::TDataReference::TryCast

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 336 · function

```
Metasound::TDataReference::TryCast() const
```

AST · строки 336–343

```
338 Если (IsA<CastType>())
340   Возвращает StaticCastSharedRef<CastType>(ObjectReference)
342 Возвращает {}
```

<a id="sym-690444"></a>

## Metasound::TDataValueReference::TDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 368 · function

```
Metasound::TDataValueReference::TDataValueReference(EDataRefShouldConstruct InToken,ArgTypes &&...Args)
```

AST · строки 368–371

```
369 Инициализирует — : TDataReference<DataType>(InToken, Forward<ArgTypes>(Args)...)
370 Пустое тело функции.
```

<a id="sym-690445"></a>

## Metasound::TDataValueReference::TDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 374 · function

```
Metasound::TDataValueReference::TDataValueReference(const TDataReference<DataType> & InRef)
```

AST · строки 374–377

```
375 Инициализирует — : TDataReference<DataType>(InRef)
376 Пустое тело функции.
```

<a id="sym-690446"></a>

## Metasound::TDataValueReference::TDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 386 · function

```
Metasound::TDataValueReference::TDataValueReference(EDataRefShouldConstruct,FRefType InRef,FName InTypeName,const void * InTypeId)
```

AST · строки 386–389

```
387 Инициализирует — : TDataReference<DataType>(EDataRefShouldConstruct::NewObject, MoveTemp(InRef), InTypeName, InTypeId)
388 Пустое тело функции.
```

<a id="sym-690447"></a>

## Metasound::TDataValueReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 395 · function

```
TDataValueReference<DataType> Metasound::TDataValueReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 395–399

```
397 Операция — static_assert(std::is_constructible<DataType, ArgTypes...>::value, "TDataValueReference::CreateNew underlying type is not constructible with provided arguments.");
398 Возвращает TDataValueReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690448"></a>

## Metasound::TDataValueReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 402 · function

```
TDataValueReference<DataType> Metasound::TDataValueReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 402–406

```
404 Операция — static_assert(CHasFactoryFunction<DataType, ArgTypes...>);
405 Возвращает TDataValueReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690449"></a>

## Metasound::TDataValueReference::CreateNewDerived

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 410 · function

```
Metasound::TDataValueReference::CreateNewDerived(ArgTypes &&...Args)
```

AST · строки 410–417

```
412 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
413 Возвращает TDataValueReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...) )
```

<a id="sym-690450"></a>

## Metasound::TDataValueReference::CreateNewDerivedAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 421 · function

```
Metasound::TDataValueReference::CreateNewDerivedAs(const FName & InDerivedTypeName,FMetasoundDataTypeId InDerivedTypeId,ArgTypes &&...Args)
```

AST с фрагментами · строки 421–438

```
425 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
426 Ветка препроцессора — #if DO_CHECK
427   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS check(Metasound::IsChildOfByName(InDerivedTypeName, GetMetasoundDataTypeName<DataType>()));
429   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
432 Возвращает TDataValueReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...), InDerivedTypeName, InDerivedTypeId )
```

<a id="sym-690451"></a>

## Metasound::TDataValueReference::TDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 441 · prototype

```
Metasound::TDataValueReference::TDataValueReference(const TDataValueReference<DataType> & Other)
```

Явное объявление · строки 441–441

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690452"></a>

## Metasound::TDataValueReference::TDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 444 · prototype

```
Metasound::TDataValueReference::TDataValueReference(TDataValueReference<DataType> && Other)
```

Явное объявление · строки 444–444

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690453"></a>

## Metasound::TDataValueReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 447 · prototype

```
TDataValueReference<DataType> & Metasound::TDataValueReference::operator =(const TDataValueReference<DataType> & Other)
```

Явное объявление · строки 447–447

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690454"></a>

## Metasound::TDataValueReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 450 · prototype

```
TDataValueReference<DataType> & Metasound::TDataValueReference::operator =(TDataValueReference<DataType> && Other)
```

Явное объявление · строки 450–450

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690455"></a>

## Metasound::TDataValueReference::operator TDataReadReference<DataType>

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 453 · function

```
Metasound::TDataValueReference::operator TDataReadReference<DataType>() const
```

Границы Ctags · строки 453–456

```
455 Возвращает TDataReadReference<DataType>(*this)
```

<a id="sym-690456"></a>

## Metasound::TDataValueReference::operator *

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 459 · function

```
const DataType & Metasound::TDataValueReference::operator *() const
```

Границы Ctags · строки 459–462

```
461 Возвращает *TDataReference<DataType>::ObjectReference
```

<a id="sym-690457"></a>

## Metasound::TDataValueReference::operator ->

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 465 · function

```
const DataType * Metasound::TDataValueReference::operator ->() const
```

AST с фрагментами · строки 465–468

```
467 Возвращает TDataReference<DataType>::ObjectReference.operator->()
```

<a id="sym-690458"></a>

## Metasound::TDataValueReference::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 470 · function

```
const DataType * Metasound::TDataValueReference::Get() const
```

AST с фрагментами · строки 470–473

```
472 Возвращает TDataReference<DataType>::ObjectReference.operator->()
```

<a id="sym-690459"></a>

## Metasound::TDataValueReference::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 476 · function

```
TUniquePtr<IDataReference> Metasound::TDataValueReference::Clone() const
```

AST · строки 476–481

```
478 Операция — typedef TDataValueReference<DataType> FValueDataReference;
480 Возвращает MakeUnique< FValueDataReference >(*this)
```

<a id="sym-690460"></a>

## Metasound::ValueCast

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 492 · function

```
TDataValueReference<T> Metasound::ValueCast(const TDataReadReference<T> & InRef)
```

AST · строки 492–495

```
494 Возвращает TDataValueReference<T>(InRef)
```

<a id="sym-690461"></a>

## Metasound::ValueCast

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 505 · function

```
TDataValueReference<T> Metasound::ValueCast(const TDataWriteReference<T> & InRef)
```

AST · строки 505–508

```
507 Возвращает TDataValueReference<T>(InRef)
```

<a id="sym-690462"></a>

## Metasound::TDataWriteReference::TDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 516 · function

```
Metasound::TDataWriteReference::TDataWriteReference(EDataRefShouldConstruct InToken,ArgTypes &&...Args)
```

AST · строки 516–519

```
517 Инициализирует — : TDataReference<DataType>(InToken, Forward<ArgTypes>(Args)...)
518 Пустое тело функции.
```

<a id="sym-690463"></a>

## Metasound::TDataWriteReference::TDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 524 · function

```
Metasound::TDataWriteReference::TDataWriteReference(const TDataReference<DataType> & InDataReference)
```

AST · строки 524–527

```
525 Инициализирует — : TDataReference<DataType>(InDataReference)
526 Пустое тело функции.
```

<a id="sym-690464"></a>

## Metasound::TDataWriteReference::TDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 534 · function

```
Metasound::TDataWriteReference::TDataWriteReference(EDataRefShouldConstruct,FRefType InRef,FName InTypeName,const void * InTypeId)
```

AST · строки 534–537

```
535 Инициализирует — : TDataReference<DataType>(EDataRefShouldConstruct::NewObject, MoveTemp(InRef), InTypeName, InTypeId)
536 Пустое тело функции.
```

<a id="sym-690465"></a>

## Metasound::TDataWriteReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 542 · function

```
TDataWriteReference<DataType> Metasound::TDataWriteReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 542–546

```
544 Операция — static_assert(std::is_constructible<DataType, ArgTypes...>::value, "TDataWriteReference::CreateNew underlying type is not constructible with provided arguments.");
545 Возвращает TDataWriteReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690466"></a>

## Metasound::TDataWriteReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 550 · function

```
TDataWriteReference<DataType> Metasound::TDataWriteReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 550–554

```
552 Операция — static_assert(CHasFactoryFunction<DataType, ArgTypes...>);
553 Возвращает TDataWriteReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690467"></a>

## Metasound::TDataWriteReference::CreateNewDerived

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 558 · function

```
Metasound::TDataWriteReference::CreateNewDerived(ArgTypes &&...Args)
```

AST · строки 558–565

```
560 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
561 Возвращает TDataWriteReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...) )
```

<a id="sym-690468"></a>

## Metasound::TDataWriteReference::CreateNewDerivedAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 568 · function

```
TDataWriteReference Metasound::TDataWriteReference::CreateNewDerivedAs(const FName & InDerivedTypeName,FMetasoundDataTypeId InDerivedTypeId,ArgTypes &&...Args)
```

AST с фрагментами · строки 568–585

```
572 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
573 Ветка препроцессора — #if DO_CHECK
574   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS check(Metasound::IsChildOfByName(InDerivedTypeName, GetMetasoundDataTypeName<DataType>()));
576   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
579 Возвращает TDataWriteReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...), InDerivedTypeName, InDerivedTypeId )
```

<a id="sym-690469"></a>

## Metasound::TDataWriteReference::TDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 588 · prototype

```
Metasound::TDataWriteReference::TDataWriteReference(const TDataWriteReference<DataType> & Other)
```

Явное объявление · строки 588–588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690470"></a>

## Metasound::TDataWriteReference::TDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 591 · prototype

```
Metasound::TDataWriteReference::TDataWriteReference(TDataWriteReference<DataType> && Other)
```

Явное объявление · строки 591–591

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690471"></a>

## Metasound::TDataWriteReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 594 · prototype

```
TDataWriteReference<DataType> & Metasound::TDataWriteReference::operator =(const TDataWriteReference<DataType> & Other)
```

Явное объявление · строки 594–594

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690472"></a>

## Metasound::TDataWriteReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 597 · prototype

```
TDataWriteReference<DataType> & Metasound::TDataWriteReference::operator =(TDataWriteReference<DataType> && Other)
```

Явное объявление · строки 597–597

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690473"></a>

## Metasound::TDataWriteReference::operator TDataReadReference<DataType>

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 600 · function

```
Metasound::TDataWriteReference::operator TDataReadReference<DataType>() const
```

Границы Ctags · строки 600–603

```
602 Возвращает TDataReadReference<DataType>(*this)
```

<a id="sym-690474"></a>

## Metasound::TDataWriteReference::operator *

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 606 · function

```
DataType & Metasound::TDataWriteReference::operator *() const
```

Границы Ctags · строки 606–609

```
608 Возвращает *TDataReference<DataType>::ObjectReference
```

<a id="sym-690475"></a>

## Metasound::TDataWriteReference::operator ->

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 612 · function

```
DataType * Metasound::TDataWriteReference::operator ->() const
```

AST с фрагментами · строки 612–615

```
614 Возвращает TDataReference<DataType>::ObjectReference.operator->()
```

<a id="sym-690476"></a>

## Metasound::TDataWriteReference::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 618 · function

```
DataType * Metasound::TDataWriteReference::Get() const
```

AST с фрагментами · строки 618–621

```
620 Возвращает TDataReference<DataType>::ObjectReference.operator->()
```

<a id="sym-690477"></a>

## Metasound::TDataWriteReference::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 624 · function

```
TUniquePtr<IDataReference> Metasound::TDataWriteReference::Clone() const
```

AST · строки 624–629

```
626 Операция — typedef TDataWriteReference<DataType> FDataWriteReference;
628 Возвращает MakeUnique< FDataWriteReference >(*this)
```

<a id="sym-690478"></a>

## Metasound::WriteCast

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 644 · function

```
TDataWriteReference<DataType> Metasound::WriteCast(const TDataReadReference<DataType> & InReadableRef)
```

AST · строки 644–648

```
646 Объявляет — const TDataReference<DataType>& Ref = static_cast<const TDataReference<DataType>&>(InReadableRef);
647 Возвращает TDataWriteReference<DataType>(Ref)
```

<a id="sym-690479"></a>

## Metasound::TDataReadReference::TDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 658 · function

```
Metasound::TDataReadReference::TDataReadReference(EDataRefShouldConstruct InToken,ArgTypes &&...Args)
```

AST · строки 658–661

```
659 Инициализирует — : TDataReference<DataType>(InToken, Forward<ArgTypes>(Args)...)
660 Пустое тело функции.
```

<a id="sym-690480"></a>

## Metasound::TDataReadReference::TDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 664 · function

```
Metasound::TDataReadReference::TDataReadReference(EDataRefShouldConstruct,FRefType InRef,FName InTypeName,const void * InTypeId)
```

AST · строки 664–667

```
665 Инициализирует — : TDataReference<DataType>(EDataRefShouldConstruct::NewObject, MoveTemp(InRef), InTypeName, InTypeId)
666 Пустое тело функции.
```

<a id="sym-690481"></a>

## Metasound::TDataReadReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 673 · function

```
TDataReadReference<DataType> Metasound::TDataReadReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 673–677

```
675 Операция — static_assert(std::is_constructible<DataType, ArgTypes...>::value, "DataType constructor does not support provided types.");
676 Возвращает TDataReadReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690482"></a>

## Metasound::TDataReadReference::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 680 · function

```
TDataReadReference<DataType> Metasound::TDataReadReference::CreateNew(ArgTypes &&...Args)
```

AST · строки 680–684

```
682 Операция — static_assert(CHasFactoryFunction<DataType, ArgTypes...>);
683 Возвращает TDataReadReference<DataType>(EDataRefShouldConstruct::NewObject, Forward<ArgTypes>(Args)...)
```

<a id="sym-690483"></a>

## Metasound::TDataReadReference::CreateNewDerived

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 688 · function

```
Metasound::TDataReadReference::CreateNewDerived(ArgTypes &&...Args)
```

AST · строки 688–695

```
690 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
691 Возвращает TDataReadReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...) )
```

<a id="sym-690484"></a>

## Metasound::TDataReadReference::CreateNewDerivedAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 699 · function

```
Metasound::TDataReadReference::CreateNewDerivedAs(const FName & InDerivedTypeName,FMetasoundDataTypeId InDerivedTypeId,ArgTypes &&...Args)
```

AST с фрагментами · строки 699–714

```
701 Операция — static_assert(std::is_base_of_v<DataType, Derived>, "Derived must inherit from DataType");
702 Ветка препроцессора — #if DO_CHECK
703   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS check(Metasound::IsChildOfByName(InDerivedTypeName, GetMetasoundDataTypeName<DataType>()));
705   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
708 Возвращает TDataReadReference( EDataRefShouldConstruct::NewObject, MetasoundDataReferencePrivate::MakeRefOf<DataType, Derived>(Forward<ArgTypes>(Args)...), InDerivedTypeName, InDerivedTypeId )
```

<a id="sym-690485"></a>

## Metasound::TDataReadReference::TDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 716 · prototype

```
Metasound::TDataReadReference::TDataReadReference(const TDataReadReference & Other)
```

Явное объявление · строки 716–716

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690486"></a>

## Metasound::TDataReadReference::TDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 719 · function

```
Metasound::TDataReadReference::TDataReadReference(const TDataWriteReference<DataType> & WritableRef)
```

AST · строки 719–722

```
720 Инициализирует — : TDataReference<DataType>(WritableRef)
721 Пустое тело функции.
```

<a id="sym-690487"></a>

## Metasound::TDataReadReference::TDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 725 · function

```
Metasound::TDataReadReference::TDataReadReference(const TDataValueReference<DataType> & ValueRef)
```

AST · строки 725–728

```
726 Инициализирует — : TDataReference<DataType>(ValueRef)
727 Пустое тело функции.
```

<a id="sym-690488"></a>

## Metasound::TDataReadReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 731 · function

```
TDataReadReference<DataType> & Metasound::TDataReadReference::operator =(const TDataWriteReference<DataType> & Other)
```

Границы Ctags · строки 731–735

```
733 Записывает в TDataReference<DataType>::ObjectReference значение Other.ObjectReference
734 Возвращает *this
```

<a id="sym-690489"></a>

## Metasound::TDataReadReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 738 · prototype

```
TDataReadReference<DataType> & Metasound::TDataReadReference::operator =(const TDataReadReference<DataType> & Other)
```

Явное объявление · строки 738–738

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690490"></a>

## Metasound::TDataReadReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 741 · prototype

```
TDataReadReference<DataType> & Metasound::TDataReadReference::operator =(TDataReadReference<DataType> && Other)
```

Явное объявление · строки 741–741

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-690491"></a>

## Metasound::TDataReadReference::operator *

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 744 · function

```
const DataType & Metasound::TDataReadReference::operator *() const
```

Границы Ctags · строки 744–747

```
746 Возвращает *TDataReference<DataType>::ObjectReference
```

<a id="sym-690492"></a>

## Metasound::TDataReadReference::operator ->

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 750 · function

```
const DataType * Metasound::TDataReadReference::operator ->() const
```

AST с фрагментами · строки 750–753

```
752 Возвращает TDataReference<DataType>::ObjectReference.operator->()
```

<a id="sym-690493"></a>

## Metasound::TDataReadReference::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 756 · function

```
const DataType * Metasound::TDataReadReference::Get() const
```

AST с фрагментами · строки 756–759

```
758 Возвращает TDataReference<DataType>::ObjectReference.operator->()
```

<a id="sym-690494"></a>

## Metasound::TDataReadReference::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 762 · function

```
TUniquePtr<IDataReference> Metasound::TDataReadReference::Clone() const
```

AST · строки 762–767

```
764 Операция — typedef TDataReadReference<DataType> FDataReadReference;
766 Возвращает MakeUnique<FDataReadReference>(*this)
```

<a id="sym-690495"></a>

## Metasound::FAnyDataReference::TGetAs::DerefPointerIfNonPointerResultType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 806 · function

```
ResultType Metasound::FAnyDataReference::TGetAs::DerefPointerIfNonPointerResultType(const DataType * InData)
```

AST · строки 806–817

```
808 Если (std::is_pointer_v<ResultType>)
810   Возвращает InData
812 Иначе
814   Вызывает check(InData != nullptr)
815   Возвращает *InData
```

<a id="sym-690496"></a>

## Metasound::FAnyDataReference::TGetAs::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 823 · function

```
ResultType Metasound::FAnyDataReference::TGetAs::Get(EDataReferenceAccessType InAccessType,const IDataReference & InRef)
```

AST · строки 823–853

```
825 Вызывает check(IsDataReferenceOfType<DataType>(InRef))
827 Объявляет — const DataType* DataPtr = nullptr;
828 Выбор ветви — switch (InAccessType)
830   Ветка EDataReferenceAccessType::Read
832     Записывает в DataPtr значение static_cast<const TDataReadReference<DataType>*>(&InRef)->Get()
833     Выходит из ближайшего цикла или switch — break;
835   Ветка EDataReferenceAccessType::Write
837     Записывает в DataPtr значение static_cast<const TDataWriteReference<DataType>*>(&InRef)->Get()
838     Выходит из ближайшего цикла или switch — break;
840   Ветка EDataReferenceAccessType::Value
842     Записывает в DataPtr значение static_cast<const TDataValueReference<DataType>*>(&InRef)->Get()
843     Выходит из ближайшего цикла или switch — break;
845   Ветка default
847     Вызывает checkNoEntry()
848     Записывает в DataPtr значение static_cast<const DataType*>(InRef.GetRaw())
852 Возвращает DerefPointerIfNonPointerResultType(DataPtr)
```

<a id="sym-690497"></a>

## Metasound::FAnyDataReference::TGetAs::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 860 · function

```
TDataReadReference<DataType> Metasound::FAnyDataReference::TGetAs::Get(EDataReferenceAccessType InAccessType,const IDataReference & InRef)
```

AST · строки 860–885

```
862 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS check(Metasound::IsCastable(InRef.GetDataTypeName(), GetMetasoundDataTypeName<DataType>()));
864 Вложенное определение — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-690498"></a>

## Metasound::FAnyDataReference::TGetAs::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 892 · function

```
TDataValueReference<DataType> Metasound::FAnyDataReference::TGetAs::Get(EDataReferenceAccessType InAccessType,const IDataReference & InRef)
```

AST · строки 892–897

```
894 Вызывает check(IsDataReferenceOfType<DataType>(InRef))
895 Вызывает checkf(EDataReferenceAccessType::Value== InAccessType, TEXT("Invalid attempt to convert a data ref with \"%s\" access to \"%s\" access"), *LexToString(InAccessType), *LexToString(EDataReferenceAccessType::Value))
896 Возвращает *static_cast<const TDataValueReference<DataType>*>(&InRef)
```

<a id="sym-690499"></a>

## Metasound::FAnyDataReference::TGetAs::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 904 · function

```
TDataWriteReference<DataType> Metasound::FAnyDataReference::TGetAs::Get(EDataReferenceAccessType InAccessType,const IDataReference & InRef)
```

AST · строки 904–911

```
906 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS checkf(Metasound::IsCastable(InRef.GetDataTypeName(), GetMetasoundDataTypeName<DataType>()), TEXT("Attempt to get data reference with underlying type \"%s\" when actual underlying type is \"%s\"."), *GetMetasoundDataTypeString<DataType>(), *InRef.GetDataTypeName().ToString());
908 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS checkf(EDataReferenceAccessType::Write == InAccessType, TEXT("Invalid attempt to convert a data ref with \"%s\" access to \"%s\" access"), *LexToString(InAccessType), *LexToString(EDataReferenceAccessType::Write));
910 Возвращает *static_cast<const TDataWriteReference<DataType>*>(&InRef)
```

<a id="sym-690500"></a>

## Metasound::FAnyDataReference::FAnyDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 916 · function

```
Metasound::FAnyDataReference::FAnyDataReference(EDataReferenceAccessType InAccessType,const IDataReference & InDataRef)
```

AST · строки 916–922

```
917 Инициализирует — : AccessType(InAccessType) , DataRefPtr(InDataRef.Clone())
920 Вызывает check(DataRefPtr.IsValid())
921 Вызывает check(EDataReferenceAccessType::None != InAccessType)
```

<a id="sym-690501"></a>

## Metasound::FAnyDataReference::FAnyDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 927 · function

```
Metasound::FAnyDataReference::FAnyDataReference(const TDataReadReference<DataType> & InDataRef)
```

AST · строки 927–930

```
928 Инициализирует — : FAnyDataReference(EDataReferenceAccessType::Read, InDataRef)
929 Пустое тело функции.
```

<a id="sym-690502"></a>

## Metasound::FAnyDataReference::FAnyDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 934 · function

```
Metasound::FAnyDataReference::FAnyDataReference(const TDataWriteReference<DataType> & InDataRef)
```

AST · строки 934–937

```
935 Инициализирует — : FAnyDataReference(EDataReferenceAccessType::Write, InDataRef)
936 Пустое тело функции.
```

<a id="sym-690503"></a>

## Metasound::FAnyDataReference::FAnyDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 941 · function

```
Metasound::FAnyDataReference::FAnyDataReference(const TDataValueReference<DataType> & InDataRef)
```

AST · строки 941–944

```
942 Инициализирует — : FAnyDataReference(EDataReferenceAccessType::Value, InDataRef)
943 Пустое тело функции.
```

<a id="sym-690504"></a>

## Metasound::FAnyDataReference::FAnyDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 947 · function

```
Metasound::FAnyDataReference::FAnyDataReference(const FAnyDataReference & InOther)
```

AST · строки 947–950

```
948 Инициализирует — : FAnyDataReference(InOther.AccessType, *InOther.DataRefPtr)
949 Пустое тело функции.
```

<a id="sym-690505"></a>

## Metasound::FAnyDataReference::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 953 · function

```
FAnyDataReference & Metasound::FAnyDataReference::operator =(const FAnyDataReference & InOther)
```

Границы Ctags · строки 953–962

```
955 Записывает в AccessType значение InOther.AccessType
956 Записывает в DataRefPtr значение InOther.DataRefPtr->Clone()
958 Вызывает check(DataRefPtr.IsValid())
959 Вызывает check(EDataReferenceAccessType::None != AccessType)
961 Возвращает *this
```

<a id="sym-690506"></a>

## Metasound::FAnyDataReference::GetAccessType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 965 · function

```
EDataReferenceAccessType Metasound::FAnyDataReference::GetAccessType() const
```

AST · строки 965–968

```
967 Возвращает AccessType
```

<a id="sym-690507"></a>

## Metasound::FAnyDataReference::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 971 · function

```
const FName & Metasound::FAnyDataReference::GetDataTypeName() const
```

Границы Ctags · строки 971–975

```
973 Вызывает check(DataRefPtr.IsValid())
974 Возвращает DataRefPtr->GetDataTypeName()
```

<a id="sym-690508"></a>

## Metasound::FAnyDataReference::GetDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 978 · function

```
const void * const Metasound::FAnyDataReference::GetDataTypeId() const
```

AST · строки 978–982

```
980 Вызывает check(DataRefPtr.IsValid())
981 Возвращает DataRefPtr->GetDataTypeId()
```

<a id="sym-690509"></a>

## Metasound::FAnyDataReference::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 985 · function

```
TUniquePtr<IDataReference> Metasound::FAnyDataReference::Clone() const
```

AST · строки 985–989

```
987 Вызывает check(DataRefPtr.IsValid())
988 Возвращает DataRefPtr->Clone()
```

<a id="sym-690510"></a>

## Metasound::FAnyDataReference::GetRaw

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 992 · function

```
void * Metasound::FAnyDataReference::GetRaw() const
```

AST · строки 992–996

```
994 Вызывает check(DataRefPtr.IsValid())
995 Возвращает DataRefPtr->GetRaw()
```

<a id="sym-690511"></a>

## Metasound::FAnyDataReference::GetAs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 1003 · function

```
ReturnType Metasound::FAnyDataReference::GetAs() const
```

AST · строки 1003–1014

```
1005 Если (std::is_same_v<FAnyDataReference, ReturnType>)
1007   Возвращает *this
1009 Иначе
1011   Вызывает check(DataRefPtr.IsValid())
1012   Возвращает TGetAs<ReturnType>::Get(AccessType, *DataRefPtr)
```

<a id="sym-690512"></a>

## Metasound::FAnyDataReference::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 1022 · function

```
const DataType * Metasound::FAnyDataReference::GetValue() const
```

AST · строки 1022–1029

```
1024 Если (DataRefPtr.IsValid())
1026   Возвращает GetAs<const DataType*>()
1028 Возвращает nullptr
```

<a id="sym-690513"></a>

## Metasound::FAnyDataReference::GetWritableValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 1039 · function

```
DataType * Metasound::FAnyDataReference::GetWritableValue() const
```

AST · строки 1039–1049

```
1041 Если (DataRefPtr.IsValid())
1043   Вызывает check(IsDataReferenceOfType<DataType>(*DataRefPtr))
1044   Вызывает checkf(EDataReferenceAccessType::Write == AccessType, TEXT("Writable values can only be obtained with data references which have writable access"))
1046   Возвращает static_cast<TDataWriteReference<DataType>*>(DataRefPtr.Get())->Get()
1048 Возвращает nullptr
```

<a id="sym-690514"></a>

## Metasound::FAnyDataReference::GetDataValueReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 1062 · function

```
TDataValueReference<DataType> Metasound::FAnyDataReference::GetDataValueReference() const
```

AST · строки 1062–1066

```
1064 Вызывает check(DataRefPtr.IsValid())
1065 Возвращает GetAs<TDataValueReference<DataType>>()
```

<a id="sym-690515"></a>

## Metasound::FAnyDataReference::GetDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 1079 · function

```
TDataReadReference<DataType> Metasound::FAnyDataReference::GetDataReadReference() const
```

AST · строки 1079–1082

```
1081 Возвращает GetAs<TDataReadReference<DataType>>()
```

<a id="sym-690516"></a>

## Metasound::FAnyDataReference::GetDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReference.h, строка 1095 · function

```
TDataWriteReference<DataType> Metasound::FAnyDataReference::GetDataWriteReference() const
```

AST · строки 1095–1098

```
1097 Возвращает GetAs<TDataWriteReference<DataType>>()
```

<a id="sym-690517"></a>

## Metasound::FDataReferenceCollection::AddDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 29 · function

```
void Metasound::FDataReferenceCollection::AddDataReadReference(const FVertexName & InName,const TDataReadReference<DataType> & InDataReference)
```

AST · строки 29–34

```
31 Объявляет — FAnyDataReference Wrapper(InDataReference);
33 Вызывает AddDataReference(InName, MoveTemp(Wrapper))
```

<a id="sym-690518"></a>

## Metasound::FDataReferenceCollection::AddDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 42 · function

```
void Metasound::FDataReferenceCollection::AddDataReadReference(const FVertexName & InName,const TDataWriteReference<DataType> & InDataReference)
```

AST · строки 42–47

```
44 Объявляет — TDataReadReference<DataType> Readable(InDataReference);
46 Вызывает AddDataReadReference(InName, Readable)
```

<a id="sym-690519"></a>

## Metasound::FDataReferenceCollection::AddDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 55 · function

```
void Metasound::FDataReferenceCollection::AddDataWriteReference(const FVertexName & InName,const TDataWriteReference<DataType> & InDataReference)
```

AST · строки 55–60

```
57 Объявляет — FAnyDataReference Wrapper(InDataReference);
59 Вызывает AddDataReference(InName, MoveTemp(Wrapper))
```

<a id="sym-690520"></a>

## Metasound::FDataReferenceCollection::AddDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 63 · prototype

```
UE_API void Metasound::FDataReferenceCollection::AddDataReference(const FVertexName & InName,FAnyDataReference && InDataReference)
```

[Разбор связанной реализации](symbols-0690.md#sym-689515)

Комментарий исходника

```
Add a data reference to this collection.
```

<a id="sym-690521"></a>

## Metasound::FDataReferenceCollection::AddDataReadReferenceFrom

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 74 · prototype

```
UE_API bool Metasound::FDataReferenceCollection::AddDataReadReferenceFrom(const FVertexName & InLocalName,const FDataReferenceCollection & InOtherCollection,const FVertexName & InOtherName,const FName & InOtherTypeName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689513)

Комментарий исходника

```
Add a readable data reference from another collection.

@param InLocalName - Name to give data added to this collection.
@param InOtherCollection - Collection which contains the desired data reference. 
@param InOtherName - Name of desired data in other collection.
@param InOtherType - TypeName of desired data.

@return True if the data was successfully added. False otherwise.
```

<a id="sym-690522"></a>

## Metasound::FDataReferenceCollection::AddDataWriteReferenceFrom

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 85 · prototype

```
UE_API bool Metasound::FDataReferenceCollection::AddDataWriteReferenceFrom(const FVertexName & InLocalName,const FDataReferenceCollection & InOtherCollection,const FVertexName & InOtherName,const FName & InOtherTypeName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689514)

Комментарий исходника

```
Add a writable data reference from another collection.

@param InLocalName - Name to give data added to this collection.
@param InOtherCollection - Collection which contains the desired data reference. 
@param InOtherName - Name of desired data in other collection.
@param InOtherType - TypeName of desired data.

@return True if the data was successfully added. False otherwise.
```

<a id="sym-690523"></a>

## Metasound::FDataReferenceCollection::ContainsDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 94 · prototype

```
UE_API bool Metasound::FDataReferenceCollection::ContainsDataReadReference(const FVertexName & InName,const FName & InTypeName) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689510)

Комментарий исходника

```
Query whether a readable data reference is within the collection. 

@param InName - Name of the data.
@param InTypeName - TypeName of teh data.

@return True if the data exists in the collection. False otherwise.
```

<a id="sym-690524"></a>

## Metasound::FDataReferenceCollection::ContainsDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 103 · prototype

```
UE_API bool Metasound::FDataReferenceCollection::ContainsDataWriteReference(const FVertexName & InName,const FName & InTypeName) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689511)

Комментарий исходника

```
Query whether a writable data reference is within the collection. 

@param InName - Name of the data.
@param InTypeName - TypeName of teh data.

@return True if the data exists in the collection. False otherwise.
```

<a id="sym-690525"></a>

## Metasound::FDataReferenceCollection::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 109 · prototype

```
UE_API const FAnyDataReference * Metasound::FDataReferenceCollection::FindDataReference(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689512)

Комментарий исходника

```
Returns pointer to data reference if it exists for a given vertex name.

If no data reference exists for the given vertex name, a nullptr is returned.
```

<a id="sym-690526"></a>

## Metasound::FDataReferenceCollection::ContainsDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 118 · function

```
bool Metasound::FDataReferenceCollection::ContainsDataReadReference(const FVertexName & InName) const
```

AST · строки 118–130

```
120 Если (const FAnyDataReference* DataRef = FindDataReference(InName))
122   Если (IsDataReferenceOfType<DataType>(*DataRef))
124     Объявляет — const EDataReferenceAccessType AccessType = DataRef->GetAccessType();
125     Возвращает (AccessType == EDataReferenceAccessType::Read) || (AccessType == EDataReferenceAccessType::Write) || (AccessType == EDataReferenceAccessType::Value)
129 Возвращает false
```

<a id="sym-690527"></a>

## Metasound::FDataReferenceCollection::ContainsDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 139 · function

```
bool Metasound::FDataReferenceCollection::ContainsDataWriteReference(const FVertexName & InName) const
```

AST · строки 139–151

```
141 Если (const FAnyDataReference* DataRef = FindDataReference(InName))
143   Если (IsDataReferenceOfType<DataType>(*DataRef))
145     Объявляет — const EDataReferenceAccessType AccessType = DataRef->GetAccessType();
146     Возвращает AccessType == EDataReferenceAccessType::Write
150 Возвращает false
```

<a id="sym-690528"></a>

## Metasound::FDataReferenceCollection::GetDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 160 · function

```
TDataReadReference<DataType> Metasound::FDataReferenceCollection::GetDataReadReference(const FVertexName & InName) const
```

AST · строки 160–166

```
162 Объявляет — const FAnyDataReference* DataRefPtr = FindDataReference(InName);
163 Вызывает check(nullptr != DataRefPtr)
164 Возвращает DataRefPtr->GetDataReadReference<DataType>()
```

<a id="sym-690529"></a>

## Metasound::FDataReferenceCollection::GetDataReadReferenceOrConstruct

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 177 · function

```
TDataReadReference<DataType> Metasound::FDataReferenceCollection::GetDataReadReferenceOrConstruct(FVertexName InName,ConstructorArgTypes &&...ConstructorArgs) const
```

AST · строки 177–189

```
179 Операция — typedef TDataReadReference<DataType> FDataRefType;
181 Если (ContainsDataReadReference<DataType>(InName))
183   Возвращает GetDataReadReference<DataType>(InName)
185 Иначе
187   Возвращает FDataRefType::CreateNew(Forward<ConstructorArgTypes>(ConstructorArgs)...)
```

<a id="sym-690530"></a>

## Metasound::FDataReferenceCollection::GetDataReadReferenceOrConstructWithVertexDefault

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 201 · function

```
TDataReadReference<DataType> Metasound::FDataReferenceCollection::GetDataReadReferenceOrConstructWithVertexDefault(const FInputVertexInterface & InputVertices,FVertexName InName,const FOperatorSettings & InSettings) const
```

AST · строки 201–220

```
203 Операция — using FDataFactory = TDataReadReferenceLiteralFactory<DataType>;
205 Если (ContainsDataReadReference<DataType>(InName))
207   Возвращает GetDataReadReference<DataType>(InName)
209 Иначе
211   Если (ensure(InputVertices.Contains(InName)))
213     Возвращает FDataFactory::CreateExplicitArgs(InSettings, InputVertices[InName].GetDefaultLiteral())
215   Иначе
217     Возвращает FDataFactory::CreateExplicitArgs(InSettings, FLiteral::CreateInvalid())
```

<a id="sym-690531"></a>

## Metasound::FDataReferenceCollection::GetDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 229 · function

```
TDataWriteReference<DataType> Metasound::FDataReferenceCollection::GetDataWriteReference(const FVertexName & InName) const
```

AST · строки 229–235

```
231 Объявляет — const FAnyDataReference* DataRefPtr = FindDataReference(InName);
232 Вызывает check(nullptr != DataRefPtr)
234 Возвращает DataRefPtr->GetDataWriteReference<DataType>()
```

<a id="sym-690532"></a>

## Metasound::FDataReferenceCollection::GetDataWriteReferenceOrConstruct

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataReferenceCollection.h, строка 246 · function

```
TDataWriteReference<DataType> Metasound::FDataReferenceCollection::GetDataWriteReferenceOrConstruct(const FVertexName & InName,ConstructorArgTypes &&...ConstructorArgs) const
```

AST · строки 246–258

```
248 Операция — typedef TDataWriteReference<DataType> FDataRefType;
250 Если (ContainsDataWriteReference<DataType>(InName))
252   Возвращает GetDataWriteReference<DataType>(InName)
254 Иначе
256   Возвращает FDataRefType::CreateNew(Forward<ConstructorArgTypes>(ConstructorArgs)...)
```

<a id="sym-690533"></a>

## Metasound::TDataReferenceTypeInfo::GetTypeDisplayText

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataTypeGetTraits.h, строка 25 · prototype

```
const FText & Metasound::TDataReferenceTypeInfo::GetTypeDisplayText()
```

[Разбор связанной реализации](symbols-0690.md#sym-689505)

<a id="sym-690534"></a>

## Metasound::TDataReferenceTypeInfo::GetTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataTypeGetTraits.h, строка 26 · function

```
const void * Metasound::TDataReferenceTypeInfo::GetTypeId()
```

AST · строки 26–26

```
26 Возвращает TypeId
```

<a id="sym-690535"></a>

## Metasound::GetMetasoundDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataTypeGetTraits.h, строка 35 · function

```
const FName & Metasound::GetMetasoundDataTypeName()
```

Границы Ctags · строки 35–40

```
37 Объявляет — static const FName TypeName = FName(TDataReferenceTypeInfo<std::decay_t<DataType>>::TypeName);
39 Возвращает TypeName
```

<a id="sym-690536"></a>

## Metasound::GetMetasoundDataTypeString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataTypeGetTraits.h, строка 44 · function

```
const FString & Metasound::GetMetasoundDataTypeString()
```

Границы Ctags · строки 44–49

```
46 Объявляет — static const FString TypeString = FString(TDataReferenceTypeInfo<std::decay_t<DataType>>::TypeName);
48 Возвращает TypeString
```

<a id="sym-690537"></a>

## Metasound::GetMetasoundDataTypeDisplayText

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataTypeGetTraits.h, строка 53 · function

```
const FText & Metasound::GetMetasoundDataTypeDisplayText()
```

Границы Ctags · строки 53–56

```
55 Возвращает TDataReferenceTypeInfo<std::decay_t<DataType>>::GetTypeDisplayText()
```

<a id="sym-690538"></a>

## Metasound::GetMetasoundDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDataTypeGetTraits.h, строка 63 · function

```
const void * const Metasound::GetMetasoundDataTypeId()
```

AST · строки 63–66

```
65 Возвращает TDataReferenceTypeInfo<std::decay_t<DataType>>::GetTypeId()
```

<a id="sym-690539"></a>

## Metasound::DynamicGraph::Debug::CompareAndLogGraphRepresentationDiscrepancies

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 54 · prototype

```
bool Metasound::DynamicGraph::Debug::CompareAndLogGraphRepresentationDiscrepancies(const FDynamicOperatorTransactor & InTransactor,const FDynamicOperator & InDynamicOperator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689705)

Комментарий исходника

```
This can be used when debugging Dynamic Operator internals. The FDynamicOperatorTransactor and FDynamicOperator have three
graph representations. Maintaining three different graph representations can be error prone. This method can be used to
validate the graphs are equivalent, or help diagnose where they differ. 

The three graph representations are:
1. An IGraph contains in the FDynamicOperatorTransactor
2. A FDynamicGraphIncrementalSorter in the FDynamicOperatorTransactor
3. A FDynamicGraphOperatorData in the FDynamicOperator.

This method returns true if all three graph representations are equivalent, and false otherwsie. Graph differences are logged to help
diagnose the issue.
```

<a id="sym-690540"></a>

## Metasound::DynamicGraph::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 86 · function

```
bool Metasound::DynamicGraph::operator ==(const FOrdinalSwap & InOrdinalSwap,FOperatorID InOperatorID)
```

Результат определяет оператор == для левого операнда InOrdinalSwap.OperatorID и правого операнда InOperatorID.

AST · строки 86–89

```
88 Возвращает InOrdinalSwap.OperatorID == InOperatorID
```

<a id="sym-690541"></a>

## Metasound::DynamicGraph::FOrdinalSwap::OriginalOrdinalLessThan

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 91 · function

```
bool Metasound::DynamicGraph::FOrdinalSwap::OriginalOrdinalLessThan(const FOrdinalSwap & InLHS,const FOrdinalSwap & InRHS)
```

Результат определяет оператор < для левого операнда InLHS.OriginalOrdinal и правого операнда InRHS.OriginalOrdinal.

AST · строки 91–94

```
93 Возвращает InLHS.OriginalOrdinal < InRHS.OriginalOrdinal
```

<a id="sym-690542"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 116 · prototype

```
Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter()
```

[Разбор связанной реализации](symbols-0690.md#sym-689707)

<a id="sym-690543"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 118 · prototype

```
Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter(const FGraph & InGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689708)

<a id="sym-690544"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::InsertOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 123 · prototype

```
int32 Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::InsertOperator(FOperatorID InOperator,EInsertLocation InLocation)
```

Комментарий исходника

```
Insert a node into the graph.
@return Ordinal of added operator.
```

<a id="sym-690545"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 130 · prototype

```
int32 Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveOperator(FOperatorID InOperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689710)

Комментарий исходника

```
Remove a node from the graph.

@param OpeartorID - ID of operator to remove
@return Ordinal of removed operator.
```

<a id="sym-690546"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::GenerateOrdinals

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 133 · prototype

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::GenerateOrdinals(TMap<FOperatorID,int32> & OutOrdinals) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689711)

Комментарий исходника

```
Populate a TMap<> with an ordinal for every operator.
```

<a id="sym-690547"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 142 · prototype

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::AddDataEdge(FOperatorID InFromOperatorID,FOperatorID InToOperatorID,TArray<FOrdinalSwap> & OutOrdinalUpdates)
```

[Разбор связанной реализации](symbols-0690.md#sym-689712)

Комментарий исходника

```
Add an edge to the graph, connecting two vertices from two 
nodes. 

@param InFromOperatorID - Operator which contains the output vertex.
@param InToOperatorID - Operator which contains the input vertex.
@param OutOrdinalUpdates - Array to populate with ordinal updates to maintain topological sort of graph.
```

<a id="sym-690548"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 145 · prototype

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveDataEdge(FOperatorID InFromOperatorID,FOperatorID InToOperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689713)

Комментарий исходника

```
Remove the given data edge.
```

<a id="sym-690549"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::IncrementalTopologicalSortForNewEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 165 · prototype

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::IncrementalTopologicalSortForNewEdge(FOperatorID InFromOperatorID,int32 InFromOrdinal,FOperatorID InToOperatorID,int32 InToOdinal,TArray<FOrdinalSwap> & OutUpdates)
```

[Разбор связанной реализации](symbols-0690.md#sym-689715)

<a id="sym-690550"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::Init

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 167 · prototype

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::Init(const FGraph & InGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689714)

<a id="sym-690551"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 186 · prototype

```
FDynamicOperatorTransactor & Metasound::DynamicGraph::FDynamicOperatorTransactor::operator =(const FDynamicOperatorTransactor &)
```

Явное объявление · строки 186–186

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-690552"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 187 · prototype

```
Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor(const FDynamicOperatorTransactor &)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-690553"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 189 · prototype

```
UE_API Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor()
```

[Разбор связанной реализации](symbols-0690.md#sym-689718)

<a id="sym-690554"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 190 · prototype

```
UE_API Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor(const FGraph & InGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689717)

<a id="sym-690555"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 194 · prototype

```
UE_API TSharedRef<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue(const FOperatorSettings & InOperatorSettings,const FMetasoundEnvironment & InEnvironment)
```

[Разбор связанной реализации](symbols-0690.md#sym-689719)

Комментарий исходника

```
Create a queue for communication with a dynamic operator.
```

<a id="sym-690556"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 195 · prototype

```
UE_API TSharedRef<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue(const FOperatorSettings & InOperatorSettings,const FMetasoundEnvironment & InEnvironment,const TSharedPtr<FGraphRenderCost> & InRenderCost)
```

[Разбор связанной реализации](symbols-0690.md#sym-689720)

<a id="sym-690557"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 198 · prototype

```
UE_API bool Metasound::DynamicGraph::FDynamicOperatorTransactor::AddNode(const FGuid & InNodeID,TUniquePtr<INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689721)

Комментарий исходника

```
Add a node to the graph.
```

<a id="sym-690558"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 201 · prototype

```
UE_API bool Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNode(const FGuid & InNodeID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689722)

Комментарий исходника

```
Remove a node from the graph.
```

<a id="sym-690559"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 211 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdge(const FGuid & InFromNodeID,const FVertexName & InFromVertex,const FGuid & InToNodeID,const FVertexName & InToVertex)
```

[Разбор связанной реализации](symbols-0690.md#sym-689723)

Комментарий исходника

```
Add an edge to the graph, connecting two vertices from two 
nodes. 

@param FromNode - Node which contains the output vertex.
@param FromVertex - Key of the vertex in the FromNode.
@param ToNode - Node which contains the input vertex.
@param ToVertex - Key of the vertex in the ToNode.
```

<a id="sym-690560"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 214 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge(const FGuid & InFromNode,const FVertexName & InFromVertexName,const FGuid & InToNode,const FVertexName & InToVertexName,TUniquePtr<INode> InReplacementLiteralNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689724)

<a id="sym-690561"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 217 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge(const FGuid & InFromNode,const FVertexName & InFromVertexName,const FGuid & InToNode,const FVertexName & InToVertexName,FLiteral InReplacementLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689725)

Комментарий исходника

```
Remove the given data edge.
```

<a id="sym-690562"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 220 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue(const FGuid & InNodeID,const FVertexName & InVertexName,TUniquePtr<INode> InLiteralNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689726)

<a id="sym-690563"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 223 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue(const FGuid & InNodeID,const FVertexName & InVertexName,const FLiteral & InLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689728)

Комментарий исходника

```
Set the value on a unconnected node input vertex.
```

<a id="sym-690564"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 231 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddInputDataDestination(const FGuid & InNode,const FVertexName & InVertexName,const FLiteral & InDefaultLiteral,FReferenceCreationFunction InFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689730)

Комментарий исходника

```
Add an input data destination to describe how data provided 
outside this graph should be routed internally.

@param InNode - Node which receives the data.
@param InVertexName - Key for input vertex on InNode.
```

<a id="sym-690565"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 234 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveInputDataDestination(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689732)

Комментарий исходника

```
Remove an exposed input from the graph.
```

<a id="sym-690566"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 242 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddOutputDataSource(const FGuid & InNode,const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689734)

Комментарий исходника

```
Add an output data source which describes routing of data which is 
owned this graph and exposed externally.

@param InNode - Node which produces the data.
@param InVertexName - Key for output vertex on InNode.
```

<a id="sym-690567"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 245 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveOutputDataSource(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689736)

Комментарий исходника

```
Remove an exposed output from the graph.
```

<a id="sym-690568"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 248 · prototype

```
UE_API const FGraph & Metasound::DynamicGraph::FDynamicOperatorTransactor::GetGraph() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689738)

Комментарий исходника

```
Return internal version of graph.
```

<a id="sym-690569"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 254 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNodeInternal(const INode & InNode,bool bInRemoveDataEdgesWithNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689742)

<a id="sym-690570"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FadeAndRemoveNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 255 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::FadeAndRemoveNodeInternal(const INode & InNode,TArrayView<const FVertexName> InOutputsToFade,bool bInRemoveDataEdgesWithNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689743)

<a id="sym-690571"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueInsertOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 257 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueInsertOperatorTransform(const INode & InNode,int32 InOrdinal)
```

[Разбор связанной реализации](symbols-0690.md#sym-689740)

<a id="sym-690572"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 258 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveOperatorTransform(const INode & InNode,const TArray<FOperatorID> & InOperatorsConnectedToInput)
```

[Разбор связанной реализации](symbols-0690.md#sym-689752)

<a id="sym-690573"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueBeginFadeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 259 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueBeginFadeOperatorTransform(const INode & InNode,EAudioFadeType InFadeType,TArrayView<const FVertexName> InInputsToFade,TArrayView<const FVertexName> InOutputsToFade)
```

[Разбор связанной реализации](symbols-0690.md#sym-689748)

<a id="sym-690574"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueEndFadeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 260 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueEndFadeOperatorTransform(const INode & InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689750)

<a id="sym-690575"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform_Deprecated

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 263 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform_Deprecated(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const INode & InReplacementLiteralNode,int32 InLiteralOrdinal)
```

[Разбор связанной реализации](symbols-0690.md#sym-689754)

Комментарий исходника

```
Only used by deprecated 5.6 functions
```

<a id="sym-690576"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform_Deprecated

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 264 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform_Deprecated(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const INode & InReplacementLiteralNode,int32 InLiteralOrdinal)
```

[Разбор связанной реализации](symbols-0690.md#sym-689758)

<a id="sym-690577"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 266 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const FLiteral & InReplacementLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689756)

<a id="sym-690578"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 267 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const FLiteral & InReplacementLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689759)

<a id="sym-690579"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueAddEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 269 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueAddEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertex,const INode & InToNode,const FVertexName & InToVertex,const TArray<FOrdinalSwap> & InOrdinalUpdates)
```

[Разбор связанной реализации](symbols-0690.md#sym-689744)

<a id="sym-690580"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndAddEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 270 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndAddEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertex,const INode & InToNode,const FVertexName & InToVertex,const TArray<FOrdinalSwap> & InOrdinalUpdates)
```

[Разбор связанной реализации](symbols-0690.md#sym-689746)

<a id="sym-690581"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdgeInternal

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 272 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdgeInternal(const INode & InFromNode,const FVertexName & InFromVertex,const FGuid & InToNodeID,const INode & InToNode,const FVertexName & InToVertex)
```

[Разбор связанной реализации](symbols-0690.md#sym-689739)

<a id="sym-690582"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateInsertOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 283 · prototype

```
UE_API TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateInsertOperatorTransform(const INode & InNode,int32 InOrdinal,const FOperatorSettings & InOperatorSettings,const FMetasoundEnvironment & InEnvironment,FGraphRenderCost * InGraphRenderCost) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689760)

<a id="sym-690583"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueTransformOnOperatorQueues

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundDynamicOperatorTransactor.h, строка 285 · prototype

```
UE_API void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueTransformOnOperatorQueues(FCreateTransformFunctionRef InFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689761)

<a id="sym-690584"></a>

## Metasound::GetMetasoundEnvironmentVariableTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 64 · function

```
FMetasoundEnvironmentVariableTypeId Metasound::GetMetasoundEnvironmentVariableTypeId()
```

AST · строки 64–69

```
66 Операция — using FTypeInfo = TEnvironmentVariableTypeInfo< std::decay_t<Type> >;
68 Возвращает FTypeInfo::GetTypeId()
```

<a id="sym-690585"></a>

## Metasound::IMetasoundEnvironmentVariable::IMetasoundEnvironmentVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 82 · prototype

```
Metasound::IMetasoundEnvironmentVariable::IMetasoundEnvironmentVariable()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690586"></a>

## Metasound::IMetasoundEnvironmentVariable::~IMetasoundEnvironmentVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 85 · prototype

```
Metasound::IMetasoundEnvironmentVariable::~IMetasoundEnvironmentVariable()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690587"></a>

## Metasound::IMetasoundEnvironmentVariable::GetName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 88 · prototype

```
const FName & Metasound::IMetasoundEnvironmentVariable::GetName() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690588"></a>

## Metasound::IMetasoundEnvironmentVariable::GetTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 91 · prototype

```
FMetasoundEnvironmentVariableTypeId Metasound::IMetasoundEnvironmentVariable::GetTypeId() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690589"></a>

## Metasound::IMetasoundEnvironmentVariable::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 94 · prototype

```
TUniquePtr<IMetasoundEnvironmentVariable> Metasound::IMetasoundEnvironmentVariable::Clone() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690590"></a>

## Metasound::TMetasoundEnvironmentVariable::TMetasoundEnvironmentVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 115 · function

```
Metasound::TMetasoundEnvironmentVariable::TMetasoundEnvironmentVariable(const FName & InName,ArgTypes &&...Args)
```

AST · строки 115–119

```
116 Инициализирует — : Name(InName) , Value(Forward<ArgTypes>(Args)...)
118 Пустое тело функции.
```

<a id="sym-690591"></a>

## Metasound::TMetasoundEnvironmentVariable::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 122 · function

```
const Type & Metasound::TMetasoundEnvironmentVariable::GetValue() const
```

Границы Ctags · строки 122–125

```
124 Возвращает Value
```

<a id="sym-690592"></a>

## Metasound::TMetasoundEnvironmentVariable::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 128 · function

```
void Metasound::TMetasoundEnvironmentVariable::SetValue(const Type & InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в Value значение InValue
```

<a id="sym-690593"></a>

## Metasound::TMetasoundEnvironmentVariable::GetName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 134 · function

```
const FName & Metasound::TMetasoundEnvironmentVariable::GetName() const
```

Границы Ctags · строки 134–137

```
136 Возвращает Name
```

<a id="sym-690594"></a>

## Metasound::TMetasoundEnvironmentVariable::GetTypeId

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 140 · function

```
FMetasoundEnvironmentVariableTypeId Metasound::TMetasoundEnvironmentVariable::GetTypeId() const
```

AST · строки 140–143

```
142 Возвращает GetMetasoundEnvironmentVariableTypeId<Type>()
```

<a id="sym-690595"></a>

## Metasound::TMetasoundEnvironmentVariable::Clone

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 146 · function

```
TUniquePtr<IMetasoundEnvironmentVariable> Metasound::TMetasoundEnvironmentVariable::Clone() const
```

AST · строки 146–149

```
148 Возвращает MakeUnique<TMetasoundEnvironmentVariable<Type>>(Name, Value)
```

<a id="sym-690596"></a>

## Metasound::IsEnvironmentVariableOfType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 159 · function

```
bool Metasound::IsEnvironmentVariableOfType(const IMetasoundEnvironmentVariable & InVar)
```

AST · строки 159–162

```
161 Возвращает GetMetasoundEnvironmentVariableTypeId<VarType>() == InVar.GetTypeId()
```

<a id="sym-690597"></a>

## Metasound::CastMetasoundEnvironmentVariableChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 166 · function

```
TMetasoundEnvironmentVariable<Type> & Metasound::CastMetasoundEnvironmentVariableChecked(IMetasoundEnvironmentVariable & InVar)
```

Границы Ctags · строки 166–172

```
168 Операция — using FDerivedType = TMetasoundEnvironmentVariable<Type>;
170 Вызывает check(IsEnvironmentVariableOfType<Type>(InVar))
171 Возвращает static_cast<FDerivedType&>(InVar)
```

<a id="sym-690598"></a>

## Metasound::CastMetasoundEnvironmentVariableChecked

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 176 · function

```
const TMetasoundEnvironmentVariable<Type> & Metasound::CastMetasoundEnvironmentVariableChecked(const IMetasoundEnvironmentVariable & InVar)
```

Границы Ctags · строки 176–182

```
178 Операция — using FDerivedType = TMetasoundEnvironmentVariable<Type>;
180 Вызывает check(IsEnvironmentVariableOfType<Type>(InVar))
181 Возвращает static_cast<const FDerivedType&>(InVar)
```

<a id="sym-690599"></a>

## Metasound::FMetasoundEnvironment::FMetasoundEnvironment

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 190 · prototype

```
Metasound::FMetasoundEnvironment::FMetasoundEnvironment()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690600"></a>

## Metasound::FMetasoundEnvironment::~FMetasoundEnvironment

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 191 · prototype

```
Metasound::FMetasoundEnvironment::~FMetasoundEnvironment()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690601"></a>

## Metasound::FMetasoundEnvironment::FMetasoundEnvironment

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 193 · prototype

```
UE_API Metasound::FMetasoundEnvironment::FMetasoundEnvironment(const FMetasoundEnvironment & InOther)
```

[Разбор связанной реализации](symbols-0690.md#sym-689777)

<a id="sym-690602"></a>

## Metasound::FMetasoundEnvironment::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 195 · prototype

```
UE_API FMetasoundEnvironment & Metasound::FMetasoundEnvironment::operator =(const FMetasoundEnvironment & InOther)
```

[Разбор связанной реализации](symbols-0690.md#sym-689778)

<a id="sym-690603"></a>

## Metasound::FMetasoundEnvironment::IsType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 204 · function

```
bool Metasound::FMetasoundEnvironment::IsType(const FName & InVariableName) const
```

AST · строки 204–207

```
206 Возвращает IsEnvironmentVariableOfType<VarType>(*Variables[InVariableName])
```

<a id="sym-690604"></a>

## Metasound::FMetasoundEnvironment::Contains

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 216 · function

```
bool Metasound::FMetasoundEnvironment::Contains(const FName & InVariableName) const
```

AST · строки 216–223

```
218 Если (Variables.Contains(InVariableName))
220   Возвращает IsType<VarType>(InVariableName)
222 Возвращает false
```

<a id="sym-690605"></a>

## Metasound::FMetasoundEnvironment::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 233 · function

```
VarType Metasound::FMetasoundEnvironment::GetValue(const FName & InVariableName) const
```

AST · строки 233–242

```
235 Если (ensure(Contains<VarType>(InVariableName)))
237   Объявляет — const TMetasoundEnvironmentVariable<VarType>& Var = CastMetasoundEnvironmentVariableChecked<VarType>(*Variables[InVariableName]);
239   Возвращает Var.GetValue()
241 Возвращает VarType{}
```

<a id="sym-690606"></a>

## Metasound::FMetasoundEnvironment::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 252 · function

```
void Metasound::FMetasoundEnvironment::SetValue(const FName & InVariableName,const VarType & InValue)
```

AST · строки 252–255

```
254 Вызывает Variables.Add(InVariableName, MakeUnique<TMetasoundEnvironmentVariable<VarType>>(InVariableName, InValue))
```

<a id="sym-690607"></a>

## Metasound::FMetasoundEnvironment::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 261 · function

```
void Metasound::FMetasoundEnvironment::SetValue(TUniquePtr<IMetasoundEnvironmentVariable> InValue)
```

AST · строки 261–264

```
263 Вызывает Variables.Add(InValue->GetName(), MoveTemp(InValue))
```

<a id="sym-690608"></a>

## Metasound::FMetasoundEnvironment::begin

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 267 · function

```
FRangedForConstIteratorType Metasound::FMetasoundEnvironment::begin() const
```

Возвращает результат Variables.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает Variables.begin()
```

<a id="sym-690609"></a>

## Metasound::FMetasoundEnvironment::end

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundEnvironment.h, строка 272 · function

```
FRangedForConstIteratorType Metasound::FMetasoundEnvironment::end() const
```

Возвращает результат Variables.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает Variables.end()
```

<a id="sym-690610"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TIsResetMethodDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 24 · prototype

```
uint8 Metasound::MetasoundExecutableOperatorPrivate::TIsResetMethodDeclared::Check(Helper<void (T::*)(const IOperator::FResetParams &),& T::Reset> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-690611"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TIsResetMethodDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 26 · prototype

```
uint16 Metasound::MetasoundExecutableOperatorPrivate::TIsResetMethodDeclared::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690612"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TResetFunctionAdapter::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 49 · function

```
IOperator::FResetFunction Metasound::MetasoundExecutableOperatorPrivate::TResetFunctionAdapter::GetResetFunction()
```

AST · строки 49–59

```
51 Если (TIsResetMethodDeclared<OperatorType>::Value)
53   Возвращает &TResetFunctionAdapter::ResetFunction
55 Иначе
57   Возвращает nullptr
```

<a id="sym-690613"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TResetFunctionAdapter::ResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 62 · function

```
void Metasound::MetasoundExecutableOperatorPrivate::TResetFunctionAdapter::ResetFunction(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 62–76

```
64 Если (TIsResetMethodDeclared<OperatorType>::Value)
66   Объявляет — OperatorType* DerivedOperator = static_cast<OperatorType*>(InOperator);
68   Вызывает check(nullptr != DerivedOperator)
70   Вызывает DerivedOperator->Reset(InParams)
72 Иначе
74   Вызывает checkNoEntry()
```

<a id="sym-690614"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TIsPostExecuteMethodDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 89 · prototype

```
uint8 Metasound::MetasoundExecutableOperatorPrivate::TIsPostExecuteMethodDeclared::Check(Helper<void (T::*)(),& T::PostExecute> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-690615"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TIsPostExecuteMethodDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 91 · prototype

```
uint16 Metasound::MetasoundExecutableOperatorPrivate::TIsPostExecuteMethodDeclared::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690616"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TPostExecuteFunctionAdapter::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 108 · function

```
IOperator::FPostExecuteFunction Metasound::MetasoundExecutableOperatorPrivate::TPostExecuteFunctionAdapter::GetPostExecuteFunction()
```

AST · строки 108–118

```
110 Если (TIsPostExecuteMethodDeclared<OperatorType>::Value)
112   Возвращает &TPostExecuteFunctionAdapter::PostExecuteFunction
114 Иначе
116   Возвращает nullptr
```

<a id="sym-690617"></a>

## Metasound::MetasoundExecutableOperatorPrivate::TPostExecuteFunctionAdapter::PostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 121 · function

```
void Metasound::MetasoundExecutableOperatorPrivate::TPostExecuteFunctionAdapter::PostExecuteFunction(IOperator * InOperator)
```

AST · строки 121–135

```
123 Если (TIsPostExecuteMethodDeclared<OperatorType>::Value)
125   Объявляет — OperatorType* DerivedOperator = static_cast<OperatorType*>(InOperator);
127   Вызывает check(nullptr != DerivedOperator)
129   Вызывает DerivedOperator->PostExecute()
131 Иначе
133   Вызывает checkNoEntry()
```

<a id="sym-690618"></a>

## Metasound::TExecutableDataType::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 148 · function

```
void Metasound::TExecutableDataType::Execute(const DataType & InData,const DataType & OutData)
```

AST · строки 148–151

```
149 Пустое тело функции.
```

<a id="sym-690619"></a>

## Metasound::TExecutableDataType::ExecuteInline

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 153 · function

```
void Metasound::TExecutableDataType::ExecuteInline(DataType & InData,bool bInUpdated)
```

AST · строки 153–156

```
154 Пустое тело функции.
```

<a id="sym-690620"></a>

## Metasound::TExecutableOperator::~TExecutableOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 190 · prototype

```
Metasound::TExecutableOperator::~TExecutableOperator()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690621"></a>

## Metasound::TExecutableOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 192 · function

```
FResetFunction Metasound::TExecutableOperator::GetResetFunction()
```

AST · строки 192–195

```
194 Возвращает MetasoundExecutableOperatorPrivate::TResetFunctionAdapter<DerivedOperatorType>::GetResetFunction()
```

<a id="sym-690622"></a>

## Metasound::TExecutableOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 197 · function

```
FExecuteFunction Metasound::TExecutableOperator::GetExecuteFunction()
```

AST · строки 197–200

```
199 Возвращает &TExecutableOperator<DerivedOperatorType>::ExecuteFunction
```

<a id="sym-690623"></a>

## Metasound::TExecutableOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 202 · function

```
FPostExecuteFunction Metasound::TExecutableOperator::GetPostExecuteFunction()
```

AST · строки 202–205

```
204 Возвращает MetasoundExecutableOperatorPrivate::TPostExecuteFunctionAdapter<DerivedOperatorType>::GetPostExecuteFunction()
```

<a id="sym-690624"></a>

## Metasound::TExecutableOperator::ExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 209 · function

```
void Metasound::TExecutableOperator::ExecuteFunction(IOperator * InOperator)
```

AST · строки 209–216

```
211 Объявляет — DerivedOperatorType* DerivedOperator = static_cast<DerivedOperatorType*>(InOperator);
213 Вызывает check(nullptr != DerivedOperator)
215 Вызывает DerivedOperator->Execute()
```

<a id="sym-690625"></a>

## Metasound::FNoOpOperator::~FNoOpOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 226 · prototype

```
Metasound::FNoOpOperator::~FNoOpOperator()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690626"></a>

## Metasound::FNoOpOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 228 · function

```
FExecuteFunction Metasound::FNoOpOperator::GetExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 228–231

```
230 Возвращает nullptr
```

<a id="sym-690627"></a>

## Metasound::FNoOpOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 233 · function

```
FResetFunction Metasound::FNoOpOperator::GetResetFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 233–236

```
235 Возвращает nullptr
```

<a id="sym-690628"></a>

## Metasound::FNoOpOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 238 · function

```
FPostExecuteFunction Metasound::FNoOpOperator::GetPostExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 238–241

```
240 Возвращает nullptr
```

<a id="sym-690629"></a>

## Metasound::FExecuter::FExecuter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 253 · function

```
Metasound::FExecuter::FExecuter()
```

AST · строки 253–255

```
254 Пустое тело функции.
```

<a id="sym-690630"></a>

## Metasound::FExecuter::FExecuter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 257 · function

```
Metasound::FExecuter::FExecuter(FOperatorPtr InOperator)
```

AST · строки 257–260

```
259 Вызывает SetOperator(MoveTemp(InOperator))
```

<a id="sym-690631"></a>

## Metasound::FExecuter::SetOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 262 · function

```
void Metasound::FExecuter::SetOperator(FOperatorPtr InOperator)
```

AST · строки 262–276

```
264 Записывает в Operator значение MoveTemp(InOperator)
266 Записывает в ExecuteFunction значение nullptr
267 Записывает в PostExecuteFunction значение nullptr
268 Записывает в ResetFunction значение nullptr
270 Если (Operator.IsValid())
272   Записывает в ExecuteFunction значение Operator->GetExecuteFunction()
273   Записывает в PostExecuteFunction значение Operator->GetPostExecuteFunction()
274   Записывает в ResetFunction значение Operator->GetResetFunction()
```

<a id="sym-690632"></a>

## Metasound::FExecuter::ReleaseOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 278 · function

```
TUniquePtr<IOperator> Metasound::FExecuter::ReleaseOperator()
```

AST · строки 278–284

```
280 Записывает в ExecuteFunction значение nullptr
281 Записывает в PostExecuteFunction значение nullptr
282 Записывает в ResetFunction значение nullptr
283 Возвращает MoveTemp(Operator)
```

<a id="sym-690633"></a>

## Metasound::FExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 286 · function

```
void Metasound::FExecuter::Execute()
```

AST · строки 286–292

```
288 Если (ExecuteFunction)
290   Вызывает ExecuteFunction(Operator.Get())
```

<a id="sym-690634"></a>

## Metasound::FExecuter::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 294 · function

```
void Metasound::FExecuter::PostExecute()
```

AST · строки 294–300

```
296 Если (PostExecuteFunction)
298   Вызывает PostExecuteFunction(Operator.Get())
```

<a id="sym-690635"></a>

## Metasound::FExecuter::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 302 · function

```
void Metasound::FExecuter::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 302–308

```
304 Если (ResetFunction)
306   Вызывает ResetFunction(Operator.Get(), InParams)
```

<a id="sym-690636"></a>

## Metasound::FExecuter::IsNoOp

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 310 · function

```
bool Metasound::FExecuter::IsNoOp()
```

AST · строки 310–313

```
312 Возвращает (nullptr == ExecuteFunction) && (nullptr == ResetFunction) && (nullptr == PostExecuteFunction)
```

<a id="sym-690637"></a>

## Metasound::FExecuter::IsValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 315 · function

```
bool Metasound::FExecuter::IsValid() const
```

Возвращает результат Operator.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает Operator.IsValid()
```

<a id="sym-690638"></a>

## Metasound::FExecuter::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 320 · function

```
void Metasound::FExecuter::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 320–326

```
322 Если (Operator.IsValid())
324   Вызывает Operator->BindInputs(InVertexData)
```

<a id="sym-690639"></a>

## Metasound::FExecuter::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 328 · function

```
void Metasound::FExecuter::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 328–334

```
330 Если (Operator.IsValid())
332   Вызывает Operator->BindOutputs(InVertexData)
```

<a id="sym-690640"></a>

## Metasound::FExecuter::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 336 · function

```
IOperator::FExecuteFunction Metasound::FExecuter::GetExecuteFunction()
```

AST · строки 336–339

```
338 Возвращает ExecuteFunction
```

<a id="sym-690641"></a>

## Metasound::FExecuter::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 341 · function

```
IOperator::FPostExecuteFunction Metasound::FExecuter::GetPostExecuteFunction()
```

AST · строки 341–344

```
343 Возвращает PostExecuteFunction
```

<a id="sym-690642"></a>

## Metasound::FExecuter::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundExecutableOperator.h, строка 346 · function

```
IOperator::FResetFunction Metasound::FExecuter::GetResetFunction()
```

AST · строки 346–349

```
348 Возвращает ResetFunction
```

<a id="sym-690643"></a>

## Metasound::MetasoundFacadePrivate::TIsFactoryMethodDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 28 · prototype

```
uint8 Metasound::MetasoundFacadePrivate::TIsFactoryMethodDeclared::Check(Helper<TUniquePtr<IOperator> (*)(const FBuildOperatorParams & InParams,FBuildResults & OutResults),& T::CreateOperator> *)
```

Комментарий исходника

```
Check for "static TUniquePtr<IOperator> U::CreateOperator(const FBuildOperatorParams& Inparams, FBuildResults& OutErrors)"
```

<a id="sym-690644"></a>

## Metasound::MetasoundFacadePrivate::TIsFactoryMethodDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 30 · prototype

```
uint16 Metasound::MetasoundFacadePrivate::TIsFactoryMethodDeclared::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690645"></a>

## Metasound::MetasoundFacadePrivate::TIsNodeInfoDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 49 · prototype

```
uint8 Metasound::MetasoundFacadePrivate::TIsNodeInfoDeclared::Check(Helper<const FNodeClassMetadata & (*)(),& T::GetNodeInfo> *)
```

Комментарий исходника

```
Check for "static const FNodeClassMetadata& U::GetNodeInfo()"
```

<a id="sym-690646"></a>

## Metasound::MetasoundFacadePrivate::TIsNodeInfoDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 53 · prototype

```
uint8 Metasound::MetasoundFacadePrivate::TIsNodeInfoDeclared::Check(Helper<FNodeClassMetadata (*)(),& T::GetNodeInfo> *)
```

Комментарий исходника

```
Check for "static FNodeClassMetadata U::GetNodeInfo()"
```

<a id="sym-690647"></a>

## Metasound::MetasoundFacadePrivate::TIsNodeInfoDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 55 · prototype

```
uint16 Metasound::MetasoundFacadePrivate::TIsNodeInfoDeclared::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690648"></a>

## Metasound::FNodeFacade::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 101 · prototype

```
UE_API Metasound::FNodeFacade::FFactory::FFactory(FCreateOperatorFunction InCreateFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689779)

<a id="sym-690649"></a>

## Metasound::FNodeFacade::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 103 · prototype

```
UE_API TUniquePtr<IOperator> Metasound::FNodeFacade::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689780)

<a id="sym-690650"></a>

## Metasound::FNodeFacade::FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 112 · prototype

```
Metasound::FNodeFacade::FNodeFacade()
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-690651"></a>

## Metasound::FNodeFacade::FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 123 · function

```
Metasound::FNodeFacade::FNodeFacade(const FVertexName & InInstanceName,const FGuid & InInstanceID,TFacadeOperatorClass<OperatorType> OperatorClass)
```

AST · строки 123–126

```
124 Инициализирует — : FNodeFacade(InInstanceName, InInstanceID, OperatorType::GetNodeInfo(), &OperatorType::CreateOperator)
125 Пустое тело функции.
```

<a id="sym-690652"></a>

## Metasound::FNodeFacade::FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 129 · function

```
Metasound::FNodeFacade::FNodeFacade(const FNodeInitData & InInitData,TFacadeOperatorClass<OperatorType> OperatorClass)
```

AST · строки 129–132

```
130 Инициализирует — : FNodeFacade(InInitData.InstanceName, InInitData.InstanceID, OperatorType::GetNodeInfo(), &OperatorType::CreateOperator)
131 Пустое тело функции.
```

<a id="sym-690653"></a>

## Metasound::FNodeFacade::FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 135 · function

```
Metasound::FNodeFacade::FNodeFacade(const FNodeData & InNodeData,const TSharedRef<const FNodeClassMetadata> & InClassMetadata,TFacadeOperatorClass<OperatorType> OperatorClass)
```

AST · строки 135–138

```
136 Инициализирует — : FNodeFacade(InNodeData, InClassMetadata, &OperatorType::CreateOperator)
137 Пустое тело функции.
```

<a id="sym-690654"></a>

## Metasound::FNodeFacade::~FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 140 · prototype

```
Metasound::FNodeFacade::~FNodeFacade()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690655"></a>

## Metasound::FNodeFacade::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 143 · prototype

```
UE_API FOperatorFactorySharedRef Metasound::FNodeFacade::GetDefaultOperatorFactory() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689781)

Комментарий исходника

```
Return a reference to the default operator factory.
```

<a id="sym-690656"></a>

## Metasound::FNodeFacade::FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 146 · function

```
FORCENOINLINE Metasound::FNodeFacade::FNodeFacade(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FNodeClassMetadata & InNodeInfo,FFactory::FCreateOperatorFunction InCreate)
```

Границы Ctags · строки 146–150

```
149 Пустое тело функции.
```

<a id="sym-690657"></a>

## Metasound::FNodeFacade::FNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 152 · function

```
FORCENOINLINE Metasound::FNodeFacade::FNodeFacade(const FNodeData & InNodeData,const TSharedRef<const FNodeClassMetadata> & InClassMetadata,FFactory::FCreateOperatorFunction InCreate)
```

Границы Ctags · строки 152–156

```
155 Пустое тело функции.
```

<a id="sym-690658"></a>

## Metasound::TNodeFacade::TNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 169 · function

```
Metasound::TNodeFacade::TNodeFacade(const FName & InNodeName,const FGuid & InNodeID)
```

AST · строки 169–172

```
170 Инициализирует — : TNodeFacade(FNodeInitData{InNodeName, InNodeID})
171 Пустое тело функции.
```

<a id="sym-690659"></a>

## Metasound::TNodeFacade::TNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 174 · function

```
Metasound::TNodeFacade::TNodeFacade(const FNodeInitData & InInitData)
```

AST · строки 174–177

```
175 Инициализирует — : FNodeFacade(InInitData, TFacadeOperatorClass<OperatorType>())
176 Пустое тело функции.
```

<a id="sym-690660"></a>

## Metasound::TNodeFacade::TNodeFacade

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 179 · function

```
Metasound::TNodeFacade::TNodeFacade(const FNodeData & InNodeData,const TSharedRef<const FNodeClassMetadata> & InClassMetadata)
```

AST · строки 179–182

```
180 Инициализирует — : FNodeFacade(InNodeData, InClassMetadata, TFacadeOperatorClass<OperatorType>())
181 Пустое тело функции.
```

<a id="sym-690661"></a>

## Metasound::TNodeFacade::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundFacade.h, строка 184 · function

```
FNodeClassMetadata Metasound::TNodeFacade::CreateNodeClassMetadata()
```

Возвращает результат OperatorType::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает OperatorType::GetNodeInfo()
```

<a id="sym-690662"></a>

## Metasound::CanEverExecuteGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGlobals.h, строка 10 · prototype

```
bool Metasound::CanEverExecuteGraph(bool bIsCooking=false)
```

[Разбор связанной реализации](symbols-0690.md#sym-689782)

Комментарий исходника

```
Returns true if a MetaSound is expected to execute, false if not.
```

<a id="sym-690663"></a>

## Metasound::FGraph::FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 23 · prototype

```
UE_API Metasound::FGraph::FGraph(const FString & InInstanceName,const FGuid & InInstanceID,TSharedPtr<const IOperatorData> InNodeConfig={ })
```

[Разбор связанной реализации](symbols-0690.md#sym-689785)

<a id="sym-690664"></a>

## Metasound::FGraph::FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 27 · prototype

```
UE_API Metasound::FGraph::FGraph(const FName & InInstanceName,const FGuid & InInstanceID,TSharedPtr<const IOperatorData> InNodeConfig={ })
```

[Разбор связанной реализации](symbols-0690.md#sym-689786)

Комментарий исходника

```
Constructor to be used for dynamically generated MetaSounds not associated with a given asset (ex. test graphs, graphs
not represented by an asset-contained frontend document, etc.)
```

<a id="sym-690665"></a>

## Metasound::FGraph::FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 31 · prototype

```
UE_API Metasound::FGraph::FGraph(const FTopLevelAssetPath & InAssetPath,const FGuid & InInstanceID,TSharedPtr<const IOperatorData> InNodeConfig={ })
```

[Разбор связанной реализации](symbols-0690.md#sym-689787)

Комментарий исходника

```
Constructor to be used for MetaSounds associated with a given asset. Both transient and serialized assets should use this constructor,
as transient assets are contained in the transient package)
```

<a id="sym-690666"></a>

## Metasound::FGraph::~FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 33 · prototype

```
Metasound::FGraph::~FGraph()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690667"></a>

## Metasound::FGraph::GetAssetPath

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 36 · prototype

```
UE_API const FTopLevelAssetPath & Metasound::FGraph::GetAssetPath() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689788)

Комментарий исходника

```
Returns path to graph's authoring content (invalid if generated dynamically).
```

<a id="sym-690668"></a>

## Metasound::FGraph::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 39 · prototype

```
UE_API const FVertexName & Metasound::FGraph::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689789)

Комментарий исходника

```
Return the name of this specific instance of the node class.
```

<a id="sym-690669"></a>

## Metasound::FGraph::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 42 · prototype

```
UE_API const FGuid & Metasound::FGraph::GetInstanceID() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689790)

Комментарий исходника

```
Return the ID of this specific instance of the node class.
```

<a id="sym-690670"></a>

## Metasound::FGraph::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 45 · prototype

```
UE_API const FNodeClassMetadata & Metasound::FGraph::GetMetadata() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689791)

Комментарий исходника

```
Return metadata about this graph.
```

<a id="sym-690671"></a>

## Metasound::FGraph::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 48 · prototype

```
UE_API const TArray<FDataEdge> & Metasound::FGraph::GetDataEdges() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689820)

Комментарий исходника

```
Retrieve all the edges associated with a graph.
```

<a id="sym-690672"></a>

## Metasound::FGraph::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 51 · prototype

```
UE_API const FVertexInterface & Metasound::FGraph::GetVertexInterface() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689821)

Комментарий исходника

```
Return the current vertex interface.
```

<a id="sym-690673"></a>

## Metasound::FGraph::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 54 · prototype

```
UE_API void Metasound::FGraph::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689822)

Комментарий исходника

```
Set the default value associated with an input vertex.
```

<a id="sym-690674"></a>

## Metasound::FGraph::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 57 · prototype

```
UE_API TSharedPtr<const IOperatorData> Metasound::FGraph::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689823)

Комментарий исходника

```
Return the configuration for this graph.
```

<a id="sym-690675"></a>

## Metasound::FGraph::GetInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 60 · prototype

```
UE_API const FInputDataDestinationCollection & Metasound::FGraph::GetInputDataDestinations() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689795)

Комментарий исходника

```
Get vertices which contain input parameters.
```

<a id="sym-690676"></a>

## Metasound::FGraph::GetOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 63 · prototype

```
UE_API const FOutputDataSourceCollection & Metasound::FGraph::GetOutputDataSources() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689799)

Комментарий исходника

```
Get vertices which contain output parameters.
```

<a id="sym-690677"></a>

## Metasound::FGraph::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 66 · prototype

```
UE_API void Metasound::FGraph::AddDataEdge(const FDataEdge & InEdge)
```

[Разбор связанной реализации](symbols-0690.md#sym-689800)

Комментарий исходника

```
Add an edge to the graph.
```

<a id="sym-690678"></a>

## Metasound::FGraph::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 78 · prototype

```
UE_API bool Metasound::FGraph::AddDataEdge(const INode & FromNode,const FVertexName & FromVertexKey,const INode & ToNode,const FVertexName & ToVertexKey)
```

[Разбор связанной реализации](symbols-0690.md#sym-689801)

Комментарий исходника

```
Add an edge to the graph, connecting two vertices from two 
nodes. 

@param FromNode - Node which contains the output vertex.
@param FromVertexKey - Key of the vertex in the FromNode.
@param ToNode - Node which contains the input vertex.
@param ToVertexKey - Key of the vertex in the ToNode.

@return True if the edge was successfully added. False otherwise.
```

<a id="sym-690679"></a>

## Metasound::FGraph::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 84 · prototype

```
UE_API bool Metasound::FGraph::RemoveDataEdge(const INode & FromNode,const FVertexName & FromVertexKey,const INode & ToNode,const FVertexName & ToVertexKey)
```

[Разбор связанной реализации](symbols-0690.md#sym-689802)

Комментарий исходника

```
Remove the given data edge. 

@return True on success, false on failure.
```

<a id="sym-690680"></a>

## Metasound::FGraph::RemoveDataEdgeByPredicate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 93 · function

```
void Metasound::FGraph::RemoveDataEdgeByPredicate(const PredicateType & Predicate)
```

Передаёт управление Edges.RemoveAllSwap с аргументами Predicate. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Edges.RemoveAllSwap(Predicate)
```

<a id="sym-690681"></a>

## Metasound::FGraph::RemoveDataEdgesWithNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 99 · prototype

```
UE_API void Metasound::FGraph::RemoveDataEdgesWithNode(const INode & InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689804)

Комментарий исходника

```
Removes all edges with connected to the node.
```

<a id="sym-690682"></a>

## Metasound::FGraph::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 102 · prototype

```
UE_API void Metasound::FGraph::AddNode(const FGuid & InNodeID,TSharedPtr<const INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689806)

<a id="sym-690683"></a>

## Metasound::FGraph::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 109 · prototype

```
UE_API void Metasound::FGraph::AddNode(const FGuid & InNodeID,TUniquePtr<INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689807)

Комментарий исходника

```
Store a node on this graph. 

@param InNodeID - A unique ID associated with the node.
@param InNode - A shared pointer to a node.
```

<a id="sym-690684"></a>

## Metasound::FGraph::SetNodeDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 117 · prototype

```
UE_API void Metasound::FGraph::SetNodeDefaultInput(const FGuid & InNodeID,const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689808)

Комментарий исходника

```
Set the input default literal for a node that exists in the graph. 

@param InNodeID - ID of not to update. 
@param InVertexName - Name of input vertex on the node.
@param InLiteral - Literal used to construct default input.
```

<a id="sym-690685"></a>

## Metasound::FGraph::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 126 · prototype

```
UE_API void Metasound::FGraph::AddInputNode(FGuid InNodeID,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689809)

Комментарий исходника

```
Add an input node to this graph.

@param InNodeID - A unique ID associated with the node.
@param InVertexName - The key for the graph input vertex.
@param InNode - A shared pointer to an input node.
```

<a id="sym-690686"></a>

## Metasound::FGraph::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 134 · prototype

```
UE_API void Metasound::FGraph::AddInputNode(FGuid InNodeID,const FVertexName & InVertexName,TUniquePtr<INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689810)

Комментарий исходника

```
Add an input node to this graph.

@param InNodeID - A unique ID associated with the node.
@param InVertexName - The key for the graph input vertex.
@param InNode - A unique pointer to an input node.
```

<a id="sym-690687"></a>

## Metasound::FGraph::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 143 · prototype

```
UE_API void Metasound::FGraph::AddOutputNode(FGuid InNodeID,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689811)

Комментарий исходника

```
Add an output node to this graph.

@param InNodeID - A unique ID associated with the node.
@param InVertexName - The key for the graph output vertex.
@param InNode - A shared pointer to an output node.
```

<a id="sym-690688"></a>

## Metasound::FGraph::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 151 · prototype

```
UE_API void Metasound::FGraph::AddOutputNode(FGuid InNodeID,const FVertexName & InVertexName,TUniquePtr<INode> InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689812)

Комментарий исходника

```
Add an output node to this graph.

@param InNodeID - A unique ID associated with the node.
@param InVertexName - The key for the graph output vertex.
@param InNode - A shared pointer to an output node.
```

<a id="sym-690689"></a>

## Metasound::FGraph::FindNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 159 · prototype

```
UE_API const INode * Metasound::FGraph::FindNode(const FGuid & InNodeID) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689813)

Комментарий исходника

```
Retrieve node by node ID.

@param InNodeID - The NodeID of the requested Node.

@return Pointer to the Node if it is stored on this graph. nullptr otherwise.
```

<a id="sym-690690"></a>

## Metasound::FGraph::FindUnconnectedNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 167 · prototype

```
UE_API int32 Metasound::FGraph::FindUnconnectedNodes(TArray<TPair<FGuid,const INode * >> & OutUnconnectedNodes) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689815)

Комментарий исходника

```
Populates an array with all nodes which exist in the graph but do not have
any connections.

@param OutUnconnectedNodes - Array to populate.
@return Number of unconnected nodes found.
```

<a id="sym-690691"></a>

## Metasound::FGraph::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 176 · prototype

```
UE_API bool Metasound::FGraph::RemoveNode(const FGuid & InNodeID,bool bInRemoveDataEdgesWithNode=true)
```

[Разбор связанной реализации](symbols-0690.md#sym-689819)

Комментарий исходника

```
Removes node from graph.

@param InNodeID - ID of node to remove.
@param bInRemoveDataEdgesWithNode - If true, will also call RemoveDataEdgesWithNode(...)

@return true if node exists and is removed, false otherwise.
```

<a id="sym-690692"></a>

## Metasound::FGraph::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 187 · prototype

```
UE_API bool Metasound::FGraph::AddInputDataDestination(const INode & InNode,const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689792)

Комментарий исходника

```
Add an input data destination to describe how data provided 
outside this graph should be routed internally.

@param InNode - Node which receives the data.
@param InVertexName - Key for input vertex on InNode.

@return True if the destination was successfully added. False 
otherwise.
```

<a id="sym-690693"></a>

## Metasound::FGraph::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 193 · prototype

```
UE_API void Metasound::FGraph::AddInputDataDestination(const FInputDataDestination & InDestination)
```

[Разбор связанной реализации](symbols-0690.md#sym-689793)

Комментарий исходника

```
Add an input data destination to describe how data provided 
outside this graph should be routed internally.
```

<a id="sym-690694"></a>

## Metasound::FGraph::RemoveInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 201 · prototype

```
UE_API bool Metasound::FGraph::RemoveInputDataDestination(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689794)

Комментарий исходника

```
Remove an input data destination by vertex name

@param InVertexName - Name of vertex to remove.

@return True if destination existed and was successfully removed. False otherwise.
```

<a id="sym-690695"></a>

## Metasound::FGraph::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 212 · prototype

```
UE_API bool Metasound::FGraph::AddOutputDataSource(const INode & InNode,const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689796)

Комментарий исходника

```
Add an output data source which describes routing of data which is 
owned this graph and exposed externally.

@param InNode - Node which produces the data.
@param InVertexName - Key for output vertex on InNode.

@return True if the source was successfully added. False 
otherwise.
```

<a id="sym-690696"></a>

## Metasound::FGraph::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 217 · prototype

```
UE_API void Metasound::FGraph::AddOutputDataSource(const FOutputDataSource & InSource)
```

[Разбор связанной реализации](symbols-0690.md#sym-689797)

Комментарий исходника

```
Add an output data source which describes routing of data which is 
owned this graph and exposed externally.
```

<a id="sym-690697"></a>

## Metasound::FGraph::RemoveOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 225 · prototype

```
UE_API bool Metasound::FGraph::RemoveOutputDataSource(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689798)

Комментарий исходника

```
Remove an output data source by vertex name

@param InVertexName - Name of vertex to remove.

@return True if source existed and was successfully removed. False otherwise.
```

<a id="sym-690698"></a>

## Metasound::FGraph::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 228 · prototype

```
UE_API FOperatorFactorySharedRef Metasound::FGraph::GetDefaultOperatorFactory() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689824)

Комментарий исходника

```
Return a reference to the default operator factory.
```

<a id="sym-690699"></a>

## Metasound::FGraph::FindMutableNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 233 · prototype

```
UE_API INode * Metasound::FGraph::FindMutableNode(const FGuid & InNodeID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689814)

Комментарий исходника

```
Non-const access to nodes should not be exposed publicly so that
graph edges can be assured to be consistent.
```

<a id="sym-690700"></a>

## Metasound::FGraph::FFactory::~FFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 238 · prototype

```
Metasound::FGraph::FFactory::~FFactory()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690701"></a>

## Metasound::FGraph::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 240 · prototype

```
TUniquePtr<IOperator> Metasound::FGraph::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689825)

<a id="sym-690702"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::FDeprecationNodeStorageAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 263 · prototype

```
Metasound::FGraph::FDeprecationNodeStorageAdapter::FDeprecationNodeStorageAdapter()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690703"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::FDeprecationNodeStorageAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 265 · function

```
Metasound::FGraph::FDeprecationNodeStorageAdapter::FDeprecationNodeStorageAdapter(TUniquePtr<INode> InNode)
```

AST · строки 265–269

```
266 Инициализирует — : Storage(InNode.Get())
268 Записывает в MutableNode значение InNode.Release()
```

<a id="sym-690704"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::FDeprecationNodeStorageAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 271 · function

```
Metasound::FGraph::FDeprecationNodeStorageAdapter::FDeprecationNodeStorageAdapter(TSharedPtr<const INode> InNode)
```

AST · строки 271–274

```
272 Инициализирует — : Storage(MoveTemp(InNode))
273 Пустое тело функции.
```

<a id="sym-690705"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::GetConstNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 276 · prototype

```
const INode * Metasound::FGraph::FDeprecationNodeStorageAdapter::GetConstNode() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689783)

<a id="sym-690706"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::GetMutableNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraph.h, строка 277 · prototype

```
INode * Metasound::FGraph::FDeprecationNodeStorageAdapter::GetMutableNode() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689784)

<a id="sym-690707"></a>

## Metasound::FDirectedGraphAlgo::CreateDirectedGraphAlgoAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 47 · prototype

```
UE_API TPimplPtr<FDirectedGraphAlgoAdapter> Metasound::FDirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(const IGraph & InGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689842)

Комментарий исходника

```
The FDirectedGraphAlgoAdapter caches internal representations of the
passed in IGraph. Using this can reduce redundant calcuations when 
multiple algorithms are run on the same IGraph (without altering the IGraph).

This function creates the adapter.
```

<a id="sym-690708"></a>

## Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 58 · prototype

```
UE_API bool Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689843)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using a depth-first 
topological sorting algorithm.

@param InGraph      - The graph containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690709"></a>

## Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 69 · prototype

```
UE_API bool Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689844)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using a depth-first 
topological sorting algorithm.

@param InAdapter    - The adapter containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690710"></a>

## Metasound::FDirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 80 · prototype

```
UE_API bool Metasound::FDirectedGraphAlgo::KahnTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689845)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using Kahn's topological
sorting algorithm.

@param InGraph      - The graph containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690711"></a>

## Metasound::FDirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 91 · prototype

```
UE_API bool Metasound::FDirectedGraphAlgo::KahnTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689846)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using Kahn's topological
sorting algorithm.

@param InAdapter    - The adapter containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690712"></a>

## Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 106 · prototype

```
UE_API bool Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents(const IGraph & InGraph,TArray<DirectedGraphAlgo::FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex=true)
```

[Разбор связанной реализации](symbols-0690.md#sym-689847)

Комментарий исходника

```
Find strongly connected components given a Metasound IGraph.

@param InGraph              - Graph to be analyzed. 
@param OutComponents        - Strongly connected components found in
								 the graph are be added to this array.
@param bExcludeSingleVertex - If true, single vertices are not be 
                              returned as strongly connected components. 
                              If false, single vertices may be returned
                              as strongly connected components. 

@return True if one or more strongly connected components are added
        to OutComponents. False otherwise.
```

<a id="sym-690713"></a>

## Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 121 · prototype

```
UE_API bool Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents(const FDirectedGraphAlgoAdapter & InAdapter,TArray<DirectedGraphAlgo::FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex=true)
```

[Разбор связанной реализации](symbols-0690.md#sym-689848)

Комментарий исходника

```
Find strongly connected components given a Metasound IGraph.

@param InAdapter            - The adapter containing edges and nodes to analyze.
@param OutComponents        - Strongly connected components found in
								 the graph are be added to this array.
@param bExcludeSingleVertex - If true, single vertices are not be 
                              returned as strongly connected components. 
                              If false, single vertices may be returned
                              as strongly connected components. 

@return True if one or more strongly connected components are added
        to OutComponents. False otherwise.
```

<a id="sym-690714"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 129 · prototype

```
UE_API void Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689849)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph beginning
from FInputDataDestination nodes. 

@param InGraph  - The graph to be traversed.
@param OutNodes - The nodes which were reached during traversal.
```

<a id="sym-690715"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 137 · prototype

```
UE_API void Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689850)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph beginning
from FInputDataDestination nodes. 

@param InAdapter - The adapter to be traversed.
@param OutNodes  - The nodes which were reached during traversal.
```

<a id="sym-690716"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 145 · prototype

```
UE_API void Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689851)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the transpose graph 
beginning from FOutputDataSource nodes. 

@param InGraph  - The graph to be traversed.
@param OutNodes - The nodes which were reached during traversal.
```

<a id="sym-690717"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 153 · prototype

```
UE_API void Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689852)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the transpose graph 
beginning from FOutputDataSource nodes. 

@param InAdapter - The adapter to be traversed.
@param OutNodes  - The nodes which were reached during traversal.
```

<a id="sym-690718"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 162 · prototype

```
UE_API void Metasound::FDirectedGraphAlgo::FindReachableNodes(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689853)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph 
beginning from FInputDataDestinations or by traversing the transpose
graph beginning from FOutputDataSource nodes. 

@param InGraph  - The graph to be traversed.
@param OutNodes - The nodes which were reached during traversal.
```

<a id="sym-690719"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 171 · prototype

```
UE_API void Metasound::FDirectedGraphAlgo::FindReachableNodes(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689854)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph 
beginning from FInputDataDestinations or by traversing the transpose
graph beginning from FOutputDataSource nodes. 

@param InAdapter - The adapter to be traversed.
@param OutNodes  - The nodes which were reached during traversal.
```

<a id="sym-690720"></a>

## Metasound::DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 182 · prototype

```
TPimplPtr<FDirectedGraphAlgoAdapter> Metasound::DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(const IGraph & InGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689855)

Комментарий исходника

```
The FDirectedGraphAlgoAdapter caches internal representations of the
passed in IGraph. Using this can reduce redundant calcuations when 
multiple algorithms are run on the same IGraph (without altering the IGraph).

This function creates the adapter.
```

<a id="sym-690721"></a>

## Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 193 · prototype

```
bool Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689856)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using a depth-first 
topological sorting algorithm.

@param InGraph      - The graph containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690722"></a>

## Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 204 · prototype

```
bool Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689857)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using a depth-first 
topological sorting algorithm.

@param InAdapter    - The adapter containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690723"></a>

## Metasound::DirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 215 · prototype

```
bool Metasound::DirectedGraphAlgo::KahnTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689858)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using Kahn's topological
sorting algorithm.

@param InGraph      - The graph containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690724"></a>

## Metasound::DirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 226 · prototype

```
bool Metasound::DirectedGraphAlgo::KahnTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

[Разбор связанной реализации](symbols-0690.md#sym-689859)

Комментарий исходника

```
Sort the nodes of a directed acyclic graph using Kahn's topological
sorting algorithm.

@param InAdapter    - The adapter containing edges and nodes to sort. 
@param OutNodeOrder - An array of nodes from InGraph put in a valid 
                      topological sorted order.

@return True if sorting was successful, false otherwise.
```

<a id="sym-690725"></a>

## Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 241 · prototype

```
bool Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents(const IGraph & InGraph,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex=true)
```

[Разбор связанной реализации](symbols-0690.md#sym-689860)

Комментарий исходника

```
Find strongly connected components given a Metasound IGraph.

@param InGraph              - Graph to be analyzed. 
@param OutComponents        - Strongly connected components found in
								 the graph are be added to this array.
@param bExcludeSingleVertex - If true, single vertices are not be 
                              returned as strongly connected components. 
                              If false, single vertices may be returned
                              as strongly connected components. 

@return True if one or more strongly connected components are added
        to OutComponents. False otherwise.
```

<a id="sym-690726"></a>

## Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 256 · prototype

```
bool Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents(const FDirectedGraphAlgoAdapter & InAdapter,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex=true)
```

[Разбор связанной реализации](symbols-0690.md#sym-689861)

Комментарий исходника

```
Find strongly connected components given a Metasound IGraph.

@param InAdapter            - The adapter containing edges and nodes to analyze.
@param OutComponents        - Strongly connected components found in
								 the graph are be added to this array.
@param bExcludeSingleVertex - If true, single vertices are not be 
                              returned as strongly connected components. 
                              If false, single vertices may be returned
                              as strongly connected components. 

@return True if one or more strongly connected components are added
        to OutComponents. False otherwise.
```

<a id="sym-690727"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 264 · prototype

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromInput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689862)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph beginning
from FInputDataDestination nodes. 

@param InGraph  - The graph to be traversed.
@param OutNodes - The nodes which were reached during traversal.
```

<a id="sym-690728"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 272 · prototype

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromInput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689863)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph beginning
from FInputDataDestination nodes. 

@param InAdapter - The adapter to be traversed.
@param OutNodes  - The nodes which were reached during traversal.
```

<a id="sym-690729"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 280 · prototype

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689865)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the transpose graph 
beginning from FOutputDataSource nodes. 

@param InGraph  - The graph to be traversed.
@param OutNodes - The nodes which were reached during traversal.
```

<a id="sym-690730"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 288 · prototype

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689866)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the transpose graph 
beginning from FOutputDataSource nodes. 

@param InAdapter - The adapter to be traversed.
@param OutNodes  - The nodes which were reached during traversal.
```

<a id="sym-690731"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 297 · prototype

```
void Metasound::DirectedGraphAlgo::FindReachableNodes(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689868)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph 
beginning from FInputDataDestinations or by traversing the transpose
graph beginning from FOutputDataSource nodes. 

@param InGraph  - The graph to be traversed.
@param OutNodes - The nodes which were reached during traversal.
```

<a id="sym-690732"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphAlgo.h, строка 306 · prototype

```
void Metasound::DirectedGraphAlgo::FindReachableNodes(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

[Разбор связанной реализации](symbols-0690.md#sym-689869)

Комментарий исходника

```
Finds all nodes which can be reached by traversing the graph 
beginning from FInputDataDestinations or by traversing the transpose
graph beginning from FOutputDataSource nodes. 

@param InAdapter - The adapter to be traversed.
@param OutNodes  - The nodes which were reached during traversal.
```

<a id="sym-690733"></a>

## Metasound::FGraphLinter::ValidateEdgeDataTypesMatch

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphLinter.h, строка 37 · prototype

```
UE_API bool Metasound::FGraphLinter::ValidateEdgeDataTypesMatch(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

[Разбор связанной реализации](symbols-0690.md#sym-689883)

Комментарий исходника

```
Validate each FDataEdge in the IGraph by checking that the FInputDataSource 
and FOutputDataDestination data types are equal. Errors will be generated 
if unequal data types are detected.

@param InGraph - Graph to analyze.
@param OutErrors - Array to hold detected errors.

@return True if no errors detected. False otherwise.
```

<a id="sym-690734"></a>

## Metasound::FGraphLinter::ValidateVerticesExist

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphLinter.h, строка 49 · prototype

```
UE_API bool Metasound::FGraphLinter::ValidateVerticesExist(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

[Разбор связанной реализации](symbols-0690.md#sym-689884)

Комментарий исходника

```
Validate each FDataEdge in the IGraph by checking that the corresponding 
INodes contain matching FDataVertex information as described by the 
FDataEdge. Errors will be generated if inconsistencies are detected.

@param InGraph - Graph to analyze.
@param OutErrors - Array to hold detected errors.

@return True if no errors detected. False otherwise.
```

<a id="sym-690735"></a>

## Metasound::FGraphLinter::ValidateNoDuplicateInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphLinter.h, строка 61 · prototype

```
UE_API bool Metasound::FGraphLinter::ValidateNoDuplicateInputs(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

[Разбор связанной реализации](symbols-0690.md#sym-689885)

Комментарий исходника

```
Validate the IGraph by checking for duplicate inputs connected to 
an individual vertex on a given node. Errors will be generated if 
duplicates are detected. 

@param InGraph - Graph to analyze.
@param OutErrors - Array to hold detected errors.

@return True if no errors detected. False otherwise.
```

<a id="sym-690736"></a>

## Metasound::FGraphLinter::ValidateNoCyclesInGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphLinter.h, строка 72 · prototype

```
UE_API bool Metasound::FGraphLinter::ValidateNoCyclesInGraph(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

[Разбор связанной реализации](symbols-0690.md#sym-689887)

Комментарий исходника

```
Validate the IGraph by checking for cycles. Errors will be generated
if a cycle is detected in the graph.

@param InGraph - Graph to analyze.
@param OutErrors - Array to hold detected errors.

@return True if no errors detected. False otherwise.
```

<a id="sym-690737"></a>

## Metasound::FGraphLinter::ValidateNoCyclesInGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphLinter.h, строка 83 · prototype

```
UE_API bool Metasound::FGraphLinter::ValidateNoCyclesInGraph(const FDirectedGraphAlgoAdapter & InAdapter,TArray<FBuildErrorPtr> & OutErrors)
```

[Разбор связанной реализации](symbols-0690.md#sym-689888)

Комментарий исходника

```
Validate the IGraph by checking for cycles. Errors will be generated
if a cycle is detected in the graph.

@param InAdapter - Graph adapter to analyze.
@param OutErrors - Array to hold detected errors.

@return True if no errors detected. False otherwise.
```

<a id="sym-690738"></a>

## Metasound::FGraphOperator::FGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 31 · prototype

```
Metasound::FGraphOperator::FGraphOperator()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690739"></a>

## Metasound::FGraphOperator::FGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 32 · prototype

```
UE_API Metasound::FGraphOperator::FGraphOperator(TUniquePtr<DirectedGraphAlgo::FStaticGraphOperatorData> InOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689890)

<a id="sym-690740"></a>

## Metasound::FGraphOperator::~FGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 34 · prototype

```
Metasound::FGraphOperator::~FGraphOperator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690741"></a>

## Metasound::FGraphOperator::AppendOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 37 · prototype

```
UE_API void Metasound::FGraphOperator::AppendOperator(FOperatorPtr InOperator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689891)

Комментарий исходника

```
Add an operator to the end of the executation stack.
```

<a id="sym-690742"></a>

## Metasound::FGraphOperator::SetVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 41 · prototype

```
UE_API void Metasound::FGraphOperator::SetVertexInterfaceData(FVertexInterfaceData && InVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689892)

Комментарий исходника

```
Set the vertex interface data. This data will be copied to output
during calls to Bind(InOutVertexData).
```

<a id="sym-690743"></a>

## Metasound::FGraphOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 44 · prototype

```
UE_API void Metasound::FGraphOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689893)

Комментарий исходника

```
Bind the graph's interface data references to FVertexInterfaceData.
```

<a id="sym-690744"></a>

## Metasound::FGraphOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 45 · prototype

```
UE_API void Metasound::FGraphOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689894)

<a id="sym-690745"></a>

## Metasound::FGraphOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 47 · prototype

```
UE_API IOperator::FPostExecuteFunction Metasound::FGraphOperator::GetPostExecuteFunction()
```

[Разбор связанной реализации](symbols-0690.md#sym-689895)

<a id="sym-690746"></a>

## Metasound::FGraphOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 49 · prototype

```
UE_API void Metasound::FGraphOperator::Execute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689897)

<a id="sym-690747"></a>

## Metasound::FGraphOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 50 · prototype

```
UE_API void Metasound::FGraphOperator::PostExecute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689898)

<a id="sym-690748"></a>

## Metasound::FGraphOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 51 · prototype

```
UE_API void Metasound::FGraphOperator::Reset(const FResetParams & InParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-690749"></a>

## Metasound::FGraphOperator::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 55 · prototype

```
FGraphOperator & Metasound::FGraphOperator::operator =(const FGraphOperator &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-690750"></a>

## Metasound::FGraphOperator::FGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 56 · prototype

```
Metasound::FGraphOperator::FGraphOperator(const FGraphOperator &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-690751"></a>

## Metasound::FGraphOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 58 · prototype

```
UE_API void Metasound::FGraphOperator::StaticPostExecute(IOperator * Operator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689896)

<a id="sym-690752"></a>

## Metasound::FGraphOperator::FExecuteEntry::FExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 62 · prototype

```
Metasound::FGraphOperator::FExecuteEntry::FExecuteEntry(IOperator & InOperator,FExecuteFunction InFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689900)

<a id="sym-690753"></a>

## Metasound::FGraphOperator::FExecuteEntry::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 63 · prototype

```
void Metasound::FGraphOperator::FExecuteEntry::Execute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689901)

<a id="sym-690754"></a>

## Metasound::FGraphOperator::FPostExecuteEntry::FPostExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 71 · prototype

```
Metasound::FGraphOperator::FPostExecuteEntry::FPostExecuteEntry(IOperator & InOperator,FPostExecuteFunction InFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689902)

<a id="sym-690755"></a>

## Metasound::FGraphOperator::FPostExecuteEntry::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 72 · prototype

```
void Metasound::FGraphOperator::FPostExecuteEntry::PostExecute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689903)

<a id="sym-690756"></a>

## Metasound::FGraphOperator::FResetEntry::FResetEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 80 · prototype

```
Metasound::FGraphOperator::FResetEntry::FResetEntry(IOperator & InOperator,FResetFunction InFunc)
```

[Разбор связанной реализации](symbols-0690.md#sym-689904)

<a id="sym-690757"></a>

## Metasound::FGraphOperator::FResetEntry::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundGraphOperator.h, строка 81 · prototype

```
void Metasound::FGraphOperator::FResetEntry::Reset(const FResetParams & InParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-690758"></a>

## Metasound::FLiteral::FLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 97 · function

```
Metasound::FLiteral::FLiteral(ArgType && Arg)
```

AST · строки 97–103

```
99 Вызывает Value.Set<typename std::decay<ArgType>::type>(Forward<ArgType>(Arg))
100 Ветка препроцессора — #if METASOUND_DEBUG_LITERALS
101   Вызывает InitDebugString()
```

<a id="sym-690759"></a>

## Metasound::FLiteral::FLiteral

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 106 · function

```
Metasound::FLiteral::FLiteral()
```

AST · строки 106–112

```
108 Вызывает Value.Set<FNone>(FNone())
109 Ветка препроцессора — #if METASOUND_DEBUG_LITERALS
110   Вызывает InitDebugString()
```

<a id="sym-690760"></a>

## Metasound::FLiteral::CreateInvalid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 117 · prototype

```
UE_API FLiteral Metasound::FLiteral::CreateInvalid()
```

[Разбор связанной реализации](symbols-0690.md#sym-689907)

Комментарий исходника

```
builds an invalid FLiteral.
```

<a id="sym-690761"></a>

## Metasound::FLiteral::GetDefaultForType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 118 · prototype

```
UE_API FLiteral Metasound::FLiteral::GetDefaultForType(ELiteralType InType)
```

[Разбор связанной реализации](symbols-0690.md#sym-689908)

<a id="sym-690762"></a>

## Metasound::FLiteral::IsValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 120 · prototype

```
UE_API bool Metasound::FLiteral::IsValid() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689909)

<a id="sym-690763"></a>

## Metasound::FLiteral::GetType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 122 · prototype

```
UE_API ELiteralType Metasound::FLiteral::GetType() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689910)

<a id="sym-690764"></a>

## Metasound::FLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 125 · function

```
void Metasound::FLiteral::Set(ArgType && Arg)
```

AST · строки 125–131

```
127 Вызывает Value.Set<typename std::decay<ArgType>::type>(Forward<ArgType>(Arg))
128 Ветка препроцессора — #if METASOUND_DEBUG_LITERALS
129   Вызывает InitDebugString()
```

<a id="sym-690765"></a>

## Metasound::FLiteral::InitDebugString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 138 · prototype

```
UE_API void Metasound::FLiteral::InitDebugString() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689906)

<a id="sym-690766"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 168 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 168–171

```
170 Возвращает ELiteralType::Invalid
```

<a id="sym-690767"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 174 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 174–178

```
176 Вызывает checkNoEntry()
177 Возвращает ELiteralType::None
```

<a id="sym-690768"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 181 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 181–184

```
183 Возвращает ELiteralType::Boolean
```

<a id="sym-690769"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 187 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 187–190

```
189 Возвращает ELiteralType::Integer
```

<a id="sym-690770"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 193 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 193–196

```
195 Возвращает ELiteralType::Float
```

<a id="sym-690771"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 199 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 199–202

```
201 Возвращает ELiteralType::String
```

<a id="sym-690772"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 205 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 205–208

```
207 Возвращает ELiteralType::UObjectProxy
```

<a id="sym-690773"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 211 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 211–214

```
213 Возвращает ELiteralType::NoneArray
```

<a id="sym-690774"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 217 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 217–220

```
219 Возвращает ELiteralType::BooleanArray
```

<a id="sym-690775"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 223 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 223–226

```
225 Возвращает ELiteralType::IntegerArray
```

<a id="sym-690776"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 229 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 229–232

```
231 Возвращает ELiteralType::FloatArray
```

<a id="sym-690777"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 235 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 235–238

```
237 Возвращает ELiteralType::StringArray
```

<a id="sym-690778"></a>

## Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 241 · function

```
ELiteralType Metasound::MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed()
```

AST · строки 241–244

```
243 Возвращает ELiteralType::UObjectProxyArray
```

<a id="sym-690779"></a>

## Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 252 · function

```
const ArgType & Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue()
```

Границы Ctags · строки 252–256

```
254 Объявляет — static const ArgType Value = static_cast<ArgType>(0);
255 Возвращает Value
```

<a id="sym-690780"></a>

## Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 262 · function

```
FLiteral::FNone Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue()
```

AST · строки 262–265

```
264 Возвращает FLiteral::FNone{}
```

<a id="sym-690781"></a>

## Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 271 · function

```
const FString & Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue()
```

Границы Ctags · строки 271–275

```
273 Объявляет — static const FString Value = TEXT("");
274 Возвращает Value
```

<a id="sym-690782"></a>

## Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 281 · function

```
const TArray<ElementType> & Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue()
```

Границы Ctags · строки 281–285

```
283 Объявляет — static const TArray<ElementType> Value;
284 Возвращает Value
```

<a id="sym-690783"></a>

## Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 291 · function

```
TSharedPtr<Audio::IProxyData> Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue()
```

AST · строки 291–294

```
293 Возвращает TSharedPtr<Audio::IProxyData>(nullptr)
```

<a id="sym-690784"></a>

## Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 300 · function

```
TArray<TSharedPtr<Audio::IProxyData>> Metasound::MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed::GetValue()
```

AST · строки 300–303

```
302 Возвращает TArray<TSharedPtr<Audio::IProxyData>>()
```

<a id="sym-690785"></a>

## Metasound::TLiteralTypeInfo::GetLiteralArgTypeEnum

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 320 · function

```
const ELiteralType Metasound::TLiteralTypeInfo::GetLiteralArgTypeEnum()
```

AST · строки 320–324

```
323 Возвращает MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed<FDecayedType>()
```

<a id="sym-690786"></a>

## Metasound::TLiteralTypeInfo::GetDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 326 · function

```
auto Metasound::TLiteralTypeInfo::GetDefaultValue()
```

AST · строки 326–329

```
328 Возвращает MetasoundLiteralIntrinsics::TLiteralDefaultValueFromDecayed<FDecayedType>::GetValue()
```

<a id="sym-690787"></a>

## Metasound::TLiteralTypeInfo::GetLiteralArgTypeEnum

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 340 · function

```
const ELiteralType Metasound::TLiteralTypeInfo::GetLiteralArgTypeEnum()
```

AST · строки 340–344

```
343 Возвращает MetasoundLiteralIntrinsics::GetLiteralArgTypeFromDecayed<>()
```

<a id="sym-690788"></a>

## Metasound::TLiteralTypeInfo::GetDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 346 · function

```
FLiteral::FNone Metasound::TLiteralTypeInfo::GetDefaultValue()
```

AST · строки 346–349

```
348 Возвращает FLiteral::FNone{}
```

<a id="sym-690789"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLiteral.h, строка 353 · prototype

```
FString LexToString(const Metasound::FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689911)

<a id="sym-690790"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaSound,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-690791"></a>

## Metasound::FNode::FNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 19 · prototype

```
UE_API Metasound::FNode::FNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FNodeClassMetadata & InInfo,TSharedPtr<const IOperatorData> InOperatorData={})
```

[Разбор связанной реализации](symbols-0690.md#sym-689912)

<a id="sym-690792"></a>

## Metasound::FNode::~FNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 21 · prototype

```
Metasound::FNode::~FNode()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690793"></a>

## Metasound::FNode::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 24 · prototype

```
UE_API const FVertexName & Metasound::FNode::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689913)

Комментарий исходника

```
Return the name of this specific instance of the node class.
```

<a id="sym-690794"></a>

## Metasound::FNode::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 27 · prototype

```
UE_API const FGuid & Metasound::FNode::GetInstanceID() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689914)

Комментарий исходника

```
Return the ID of this specific instance of the node class.
```

<a id="sym-690795"></a>

## Metasound::FNode::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 30 · prototype

```
UE_API const FNodeClassMetadata & Metasound::FNode::GetMetadata() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689915)

Комментарий исходника

```
Return metadata associated with this node.
```

<a id="sym-690796"></a>

## Metasound::FNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 32 · prototype

```
UE_API const FVertexInterface & Metasound::FNode::GetVertexInterface() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689916)

<a id="sym-690797"></a>

## Metasound::FNode::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 34 · prototype

```
UE_API void Metasound::FNode::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689917)

<a id="sym-690798"></a>

## Metasound::FNode::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNode.h, строка 36 · prototype

```
UE_API TSharedPtr<const IOperatorData> Metasound::FNode::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689918)

<a id="sym-690799"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 41 · prototype

```
UE_API Metasound::FNodeData::FNodeData()
```

[Разбор связанной реализации](symbols-0690.md#sym-689919)

<a id="sym-690800"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 42 · prototype

```
UE_API Metasound::FNodeData::FNodeData(const FNodeData &)
```

[Разбор связанной реализации](symbols-0690.md#sym-689920)

<a id="sym-690801"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 43 · prototype

```
UE_API Metasound::FNodeData::FNodeData(const FName & InName,const FGuid & InID,FVertexInterface InInterface)
```

[Разбор связанной реализации](symbols-0690.md#sym-689921)

<a id="sym-690802"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 44 · prototype

```
UE_API Metasound::FNodeData::FNodeData(const FName & InName,const FGuid & InID,FVertexInterface InInterface,TSharedPtr<const IOperatorData> InOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689922)

<a id="sym-690803"></a>

## Metasound::FNodeData::~FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 45 · prototype

```
UE_API Metasound::FNodeData::~FNodeData()
```

[Разбор связанной реализации](symbols-0690.md#sym-689923)

<a id="sym-690804"></a>

## Metasound::FNodeClassName::FNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 96 · prototype

```
UE_API Metasound::FNodeClassName::FNodeClassName()
```

[Разбор связанной реализации](symbols-0690.md#sym-689924)

<a id="sym-690805"></a>

## Metasound::FNodeClassName::FNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 98 · prototype

```
UE_API Metasound::FNodeClassName::FNodeClassName(const FName & InNamespace,const FName & InName,const FName & InVariant)
```

[Разбор связанной реализации](symbols-0690.md#sym-689925)

<a id="sym-690806"></a>

## Metasound::FNodeClassName::GetNamespace

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 101 · prototype

```
UE_API const FName & Metasound::FNodeClassName::GetNamespace() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689926)

Комментарий исходника

```
Namespace of node class.
```

<a id="sym-690807"></a>

## Metasound::FNodeClassName::GetName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 104 · prototype

```
UE_API const FName & Metasound::FNodeClassName::GetName() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689927)

Комментарий исходника

```
Name of node class.
```

<a id="sym-690808"></a>

## Metasound::FNodeClassName::GetVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 107 · prototype

```
UE_API const FName & Metasound::FNodeClassName::GetVariant() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689928)

Комментарий исходника

```
Variant of node class.
```

<a id="sym-690809"></a>

## Metasound::FNodeClassName::ToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 110 · prototype

```
UE_API const FString Metasound::FNodeClassName::ToString() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689929)

Комментарий исходника

```
The full name of the Node formatted Namespace.Name and optionally appended with .Variant if valid
```

<a id="sym-690810"></a>

## Metasound::FNodeClassName::IsValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 113 · prototype

```
UE_API bool Metasound::FNodeClassName::IsValid() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689934)

Комментарий исходника

```
Whether or not this instance of a node class name is a valid name.
```

<a id="sym-690811"></a>

## Metasound::FNodeClassName::FormatFullName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 115 · prototype

```
UE_API FName Metasound::FNodeClassName::FormatFullName(const FName & InNamespace,const FName & InName,const FName & InVariant)
```

[Разбор связанной реализации](symbols-0690.md#sym-689930)

<a id="sym-690812"></a>

## Metasound::FNodeClassName::FormatScopedName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 116 · prototype

```
UE_API FName Metasound::FNodeClassName::FormatScopedName(const FName & InNamespace,const FName & InName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689931)

<a id="sym-690813"></a>

## Metasound::FNodeClassName::FormatFullName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 118 · prototype

```
UE_API void Metasound::FNodeClassName::FormatFullName(FNameBuilder & InBuilder,const FName & InNamespace,const FName & InName,const FName & InVariant)
```

[Разбор связанной реализации](symbols-0690.md#sym-689932)

<a id="sym-690814"></a>

## Metasound::FNodeClassName::FormatScopedName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 119 · prototype

```
UE_API void Metasound::FNodeClassName::FormatScopedName(FNameBuilder & InBuilder,const FName & InNamespace,const FName & InName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689933)

<a id="sym-690815"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 124 · function

```
bool Metasound::operator ==(const FNodeClassName & InLHS,const FNodeClassName & InRHS)
```

AST · строки 124–127

```
126 Возвращает (InLHS.Namespace == InRHS.Namespace) && (InLHS.Name == InRHS.Name) && (InLHS.Variant == InRHS.Variant)
```

<a id="sym-690816"></a>

## Metasound::FNodeClassMetadata::FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 152 · prototype

```
UE_API Metasound::FNodeClassMetadata::FNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0690.md#sym-689935)

<a id="sym-690817"></a>

## Metasound::FNodeClassMetadata::FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 153 · prototype

```
UE_API Metasound::FNodeClassMetadata::FNodeClassMetadata(const FNodeClassMetadata & InOther)
```

[Разбор связанной реализации](symbols-0690.md#sym-689936)

<a id="sym-690818"></a>

## Metasound::FNodeClassMetadata::FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 154 · prototype

```
UE_API Metasound::FNodeClassMetadata::FNodeClassMetadata(FNodeClassName InClassName,int32 InMajorVersion,int32 InMinorVersion,FText InDisplayName={ },FText InDescription={ },FString InAuthor={ },FText InPromptIfMissing={ },FClassInterface InDefaultInterface={ },TArray<FText> InCategoryHierarchy={ },TArray<FText> InKeywords={ },FNodeDisplayStyle InDisplayStyle={ })
```

[Разбор связанной реализации](symbols-0690.md#sym-689937)

<a id="sym-690819"></a>

## Metasound::FNodeClassMetadata::~FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 167 · prototype

```
UE_API Metasound::FNodeClassMetadata::~FNodeClassMetadata()
```

[Разбор связанной реализации](symbols-0690.md#sym-689940)

<a id="sym-690820"></a>

## Metasound::FNodeClassMetadata::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 169 · prototype

```
UE_API FNodeClassMetadata & Metasound::FNodeClassMetadata::operator =(const FNodeClassMetadata & InOther)
```

[Разбор связанной реализации](symbols-0690.md#sym-689938)

<a id="sym-690821"></a>

## Metasound::FNodeClassMetadata::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 170 · prototype

```
UE_API FNodeClassMetadata & Metasound::FNodeClassMetadata::operator =(FNodeClassMetadata && InOther)
```

[Разбор связанной реализации](symbols-0690.md#sym-689939)

<a id="sym-690822"></a>

## Metasound::FNodeClassMetadata::GetEmpty

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 173 · prototype

```
UE_API const FNodeClassMetadata & Metasound::FNodeClassMetadata::GetEmpty()
```

[Разбор связанной реализации](symbols-0690.md#sym-689941)

Комментарий исходника

```
Returns an empty FNodeClassMetadata object.
```

<a id="sym-690823"></a>

## Metasound::INodeBase::~INodeBase

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 223 · prototype

```
Metasound::INodeBase::~INodeBase()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690824"></a>

## Metasound::INodeBase::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 226 · prototype

```
const FName & Metasound::INodeBase::GetInstanceName() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690825"></a>

## Metasound::INodeBase::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 229 · prototype

```
const FGuid & Metasound::INodeBase::GetInstanceID() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690826"></a>

## Metasound::INodeBase::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 232 · prototype

```
const FNodeClassMetadata & Metasound::INodeBase::GetMetadata() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690827"></a>

## Metasound::INodeBase::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 235 · prototype

```
const FVertexInterface & Metasound::INodeBase::GetVertexInterface() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690828"></a>

## Metasound::INodeBase::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 240 · prototype

```
void Metasound::INodeBase::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689951)

<a id="sym-690829"></a>

## Metasound::INodeBase::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 242 · prototype

```
void Metasound::INodeBase::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0690.md#sym-689951)

<a id="sym-690830"></a>

## Metasound::INodeBase::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 248 · prototype

```
Metasound::INodeBase::GetOperatorData() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690831"></a>

## Metasound::INodeBase::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 251 · prototype

```
Metasound::INodeBase::GetOperatorData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-690832"></a>

## Metasound::MakeOperatorFactoryRef

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 263 · function

```
TSharedRef<FactoryType,ESPMode::ThreadSafe> Metasound::MakeOperatorFactoryRef(ArgTypes &&...Args)
```

AST · строки 263–266

```
265 Возвращает MakeShared<FactoryType, ESPMode::ThreadSafe>(Forward<ArgTypes>(Args)...)
```

<a id="sym-690833"></a>

## Metasound::INode::~INode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 275 · prototype

```
Metasound::INode::~INode()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690834"></a>

## Metasound::INode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 278 · prototype

```
FOperatorFactorySharedRef Metasound::INode::GetDefaultOperatorFactory() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690835"></a>

## Metasound::FOutputDataSource::FOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 292 · function

```
Metasound::FOutputDataSource::FOutputDataSource()
```

AST · строки 292–294

```
293 Пустое тело функции.
```

<a id="sym-690836"></a>

## Metasound::FOutputDataSource::FOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 296 · function

```
Metasound::FOutputDataSource::FOutputDataSource(const INode & InNode,const FOutputDataVertex & InVertex)
```

AST · строки 296–300

```
297 Инициализирует — : Node(&InNode) , Vertex(InVertex)
299 Пустое тело функции.
```

<a id="sym-690837"></a>

## Metasound::FInputDataDestination::FInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 320 · function

```
Metasound::FInputDataDestination::FInputDataDestination()
```

AST · строки 320–322

```
321 Пустое тело функции.
```

<a id="sym-690838"></a>

## Metasound::FInputDataDestination::FInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 324 · function

```
Metasound::FInputDataDestination::FInputDataDestination(const INode & InNode,const FInputDataVertex & InVertex)
```

AST · строки 324–328

```
325 Инициализирует — : Node(&InNode) , Vertex(InVertex)
327 Пустое тело функции.
```

<a id="sym-690839"></a>

## Metasound::MakeSourceDataVertexKey

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 350 · function

```
FNodeDataVertexKey Metasound::MakeSourceDataVertexKey(const FOutputDataSource & InSource)
```

Возвращает результат FNodeDataVertexKey с аргументами InSource.Node, InSource.Vertex.VertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает FNodeDataVertexKey(InSource.Node, InSource.Vertex.VertexName)
```

<a id="sym-690840"></a>

## Metasound::MakeDestinationDataVertexKey

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 355 · function

```
FNodeDataVertexKey Metasound::MakeDestinationDataVertexKey(const FInputDataDestination & InDestination)
```

Возвращает результат FNodeDataVertexKey с аргументами InDestination.Node, InDestination.Vertex.VertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает FNodeDataVertexKey(InDestination.Node, InDestination.Vertex.VertexName)
```

<a id="sym-690841"></a>

## Metasound::FDataEdge::FDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 370 · function

```
Metasound::FDataEdge::FDataEdge()
```

AST · строки 370–372

```
371 Пустое тело функции.
```

<a id="sym-690842"></a>

## Metasound::FDataEdge::FDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 374 · function

```
Metasound::FDataEdge::FDataEdge(const FOutputDataSource & InFrom,const FInputDataDestination & InTo)
```

AST · строки 374–378

```
375 Инициализирует — : From(InFrom) , To(InTo)
377 Пустое тело функции.
```

<a id="sym-690843"></a>

## Metasound::IGraph::~IGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 391 · prototype

```
Metasound::IGraph::~IGraph()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690844"></a>

## Metasound::IGraph::GetAssetPath

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 394 · prototype

```
const FTopLevelAssetPath & Metasound::IGraph::GetAssetPath() const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690845"></a>

## Metasound::IGraph::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 397 · prototype

```
const TArray<FDataEdge> & Metasound::IGraph::GetDataEdges() const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690846"></a>

## Metasound::IGraph::GetInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 400 · prototype

```
const FInputDataDestinationCollection & Metasound::IGraph::GetInputDataDestinations() const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690847"></a>

## Metasound::IGraph::GetOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundNodeInterface.h, строка 403 · prototype

```
const FOutputDataSourceCollection & Metasound::IGraph::GetOutputDataSources() const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690848"></a>

## Metasound::FOperatorBuilder::FOperatorBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 63 · prototype

```
UE_API Metasound::FOperatorBuilder::FOperatorBuilder(const FOperatorBuilderSettings & InBuilderSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689955)

Комментарий исходника

```
FOperatorBuilder constructor.

@param InBuilderSettings  - Settings to configure builder options.
```

<a id="sym-690849"></a>

## Metasound::FOperatorBuilder::~FOperatorBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 65 · prototype

```
UE_API Metasound::FOperatorBuilder::~FOperatorBuilder()
```

[Разбор связанной реализации](symbols-0690.md#sym-689956)

<a id="sym-690850"></a>

## Metasound::FOperatorBuilder::BuildGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 75 · prototype

```
UE_API TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689957)

Комментарий исходника

```
Create an IOperator from an IGraph.

@param InParams   - Params of the current build
@param OutResults - Results data pertaining to the given build operator result.

@return A TUniquePtr to an IOperator. If the processes was unsuccessful, 
        the returned pointer will contain a nullptr and be invalid.
```

<a id="sym-690851"></a>

## Metasound::FOperatorBuilder::BuildDynamicGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 85 · prototype

```
UE_API TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildDynamicGraphOperator(const FBuildDynamicGraphOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689958)

Комментарий исходника

```
Create an dynamic IOperator from an IGraph.

@param InParams                  - Params of the current build
@param OutResults                - Results data pertaining to the given build operator result.

@return A TUniquePtr to an IOperator. If the processes was unsuccessful, 
        the returned pointer will contain a nullptr and be invalid.
```

<a id="sym-690852"></a>

## Metasound::FOperatorBuilder::FBuildStatus::FBuildStatus

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 112 · prototype

```
Metasound::FOperatorBuilder::FBuildStatus::FBuildStatus()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690853"></a>

## Metasound::FOperatorBuilder::FBuildStatus::FBuildStatus

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 114 · function

```
Metasound::FOperatorBuilder::FBuildStatus::FBuildStatus(FBuildStatus::EStatus InStatus)
```

AST · строки 114–117

```
115 Инициализирует — : Value(InStatus)
116 Пустое тело функции.
```

<a id="sym-690854"></a>

## Metasound::FOperatorBuilder::FBuildStatus::operator |=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 120 · function

```
FBuildStatus & Metasound::FOperatorBuilder::FBuildStatus::operator |=(FBuildStatus RHS)
```

Границы Ctags · строки 120–124

```
122 Записывает в Value значение Value > RHS.Value ? Value : RHS.Value
123 Возвращает *this
```

<a id="sym-690855"></a>

## Metasound::FOperatorBuilder::FBuildStatus::operator EStatus

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 126 · function

```
Metasound::FOperatorBuilder::FBuildStatus::operator EStatus() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Value
```

<a id="sym-690856"></a>

## Metasound::FOperatorBuilder::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 137 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::DepthFirstTopologicalSort(OperatorBuilder::FBuildContext & InOutContext,TArray<const INode * > & OutNodes) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689963)

Комментарий исходника

```
Perform topological sort using depth first algorithm.
```

<a id="sym-690857"></a>

## Metasound::FOperatorBuilder::KahnsTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 140 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::KahnsTopologicalSort(OperatorBuilder::FBuildContext & InOutContext,TArray<const INode * > & OutNodes) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689964)

Комментарий исходника

```
Perform topological sort using kahns algorithm.
```

<a id="sym-690858"></a>

## Metasound::FOperatorBuilder::PruneNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 143 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::PruneNodes(OperatorBuilder::FBuildContext & InOutContext,TArray<const INode * > & InOutNodes) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689965)

Комментарий исходника

```
Prune unreachable nodes from InOutNodes
```

<a id="sym-690859"></a>

## Metasound::FOperatorBuilder::InitializeVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 146 · prototype

```
void Metasound::FOperatorBuilder::InitializeVertexInterfaceData(const IGraph & InGraph,DirectedGraphAlgo::FGraphOperatorData & InOutGraphOperatorData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689966)

Комментарий исходника

```
Creates FVertexInterfaceData from the IGraph.
```

<a id="sym-690860"></a>

## Metasound::FOperatorBuilder::InitializeOperatorInfo

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 149 · prototype

```
void Metasound::FOperatorBuilder::InitializeOperatorInfo(const IGraph & InGraph,TArray<const INode * > & InSortedNodes,DirectedGraphAlgo::FGraphOperatorData & InOutGraphOperatorData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689967)

Комментарий исходника

```
Initialize Operator Info
```

<a id="sym-690861"></a>

## Metasound::FOperatorBuilder::GatherExternalInputDataReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 152 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::GatherExternalInputDataReferences(OperatorBuilder::FBuildContext & InOutContext,const FInputVertexInterfaceData & InExternalInputData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689968)

Комментарий исходника

```
Get and route input data references for inputs provided externally to the graph.
```

<a id="sym-690862"></a>

## Metasound::FOperatorBuilder::GatherInternalGraphDataReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 155 · prototype

```
void Metasound::FOperatorBuilder::GatherInternalGraphDataReferences(OperatorBuilder::FBuildContext & InOutContext,const TArray<const INode * > & InNodes,TMap<FGuid,FDataReferenceCollection> & OutNodeVertexData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689969)

Комментарий исходника

```
Graphs all internal graph references and places them in output map.
```

<a id="sym-690863"></a>

## Metasound::FOperatorBuilder::ValidateOperatorOutputsAreBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 158 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::ValidateOperatorOutputsAreBound(const INode & InNode,const FOutputVertexInterfaceData & InVertexData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689970)

Комментарий исходника

```
Validates whether all operator outputs are bound to data references.
```

<a id="sym-690864"></a>

## Metasound::FOperatorBuilder::GatherGraphDataReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 161 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::GatherGraphDataReferences(OperatorBuilder::FBuildContext & InOutContext,FVertexInterfaceData & OutVertexData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689972)

Комментарий исходника

```
Get all input/output data references for a given graph.
```

<a id="sym-690865"></a>

## Metasound::FOperatorBuilder::CreateOperators

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 164 · prototype

```
FBuildStatus Metasound::FOperatorBuilder::CreateOperators(OperatorBuilder::FBuildContext & InOutContext,const TArray<const INode * > & InSortedNodes,const FInputVertexInterfaceData & InExternalInputData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689971)

Комментарий исходника

```
Call the operator factories for the nodes
```

<a id="sym-690866"></a>

## Metasound::FOperatorBuilder::BuildRebindableGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 167 · prototype

```
TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildRebindableGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689959)

Комментарий исходника

```
Creates a graph operator where the set of operators does not change, but the input data can be rebound.
```

<a id="sym-690867"></a>

## Metasound::FOperatorBuilder::BuildStaticGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 170 · prototype

```
TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildStaticGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689960)

Комментарий исходника

```
Creates a graph operator where teh set of operators is constant and the input data cannot be rebound.
```

<a id="sym-690868"></a>

## Metasound::FOperatorBuilder::BuildGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 173 · prototype

```
bool Metasound::FOperatorBuilder::BuildGraphOperatorData(const FBuildGraphOperatorParams & InParams,DirectedGraphAlgo::FGraphOperatorData & OutGraphOperatorData,TArray<const INode * > & OutNodeOrder,FBuildResults & OutResults) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689962)

Комментарий исходника

```
Builds graph operator data structure.
```

<a id="sym-690869"></a>

## Metasound::FOperatorBuilder::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 176 · prototype

```
DynamicGraph::FDynamicGraphOperatorData & Metasound::FOperatorBuilder::GetDynamicGraphOperatorData(DynamicGraph::IDynamicGraphInPlaceBuildable & InBuildable) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689961)

Комментарий исходника

```
Access function for retrieving FDynamicGraphOperatorData from an IDynamicGraphInPlaceBuildable.
```

<a id="sym-690870"></a>

## Metasound::FOperatorBuilder::GetMaxErrorLevel

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilder.h, строка 178 · prototype

```
FBuildStatus::EStatus Metasound::FOperatorBuilder::GetMaxErrorLevel() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689973)

<a id="sym-690871"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilderSettings.h, строка 97 · prototype

```
UE_API const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultSettings()
```

[Разбор связанной реализации](symbols-0690.md#sym-689974)

Комментарий исходника

```
Return the default settings for the current build environment.
```

<a id="sym-690872"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultDebugSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilderSettings.h, строка 100 · prototype

```
UE_API const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultDebugSettings()
```

[Разбор связанной реализации](symbols-0690.md#sym-689975)

Комментарий исходника

```
Return the default settings for a debug build environment.
```

<a id="sym-690873"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultDevelopementSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilderSettings.h, строка 103 · prototype

```
UE_API const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultDevelopementSettings()
```

[Разбор связанной реализации](symbols-0690.md#sym-689977)

Комментарий исходника

```
Return the default settings for a development build environment.
```

<a id="sym-690874"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultTestSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilderSettings.h, строка 106 · prototype

```
UE_API const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultTestSettings()
```

[Разбор связанной реализации](symbols-0690.md#sym-689979)

Комментарий исходника

```
Return the default settings for a test build environment.
```

<a id="sym-690875"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultShippingSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorBuilderSettings.h, строка 109 · prototype

```
UE_API const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultShippingSettings()
```

[Разбор связанной реализации](symbols-0690.md#sym-689981)

Комментарий исходника

```
Return the default settings for a shipping build environment.
```

<a id="sym-690876"></a>

## Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::HasStaticMemberHelper

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 19 · prototype

```
std::negation<std::is_member_pointer<decltype(& T::OperatorDataTypeName) >> Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::HasStaticMemberHelper(int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-690877"></a>

## Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::HasStaticMemberHelper

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 22 · prototype

```
std::false_type Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::HasStaticMemberHelper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690878"></a>

## Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::IsConvertibleToFNameHelper

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 29 · prototype

```
std::is_convertible<decltype(T::OperatorDataTypeName) ,FName> Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::IsConvertibleToFNameHelper(int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-690879"></a>

## Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::IsConvertibleToFNameHelper

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 32 · prototype

```
std::false_type Metasound::OperatorDataPrivate::THasOperatorDataTypeNameMember::IsConvertibleToFNameHelper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690880"></a>

## Metasound::IOperatorData::IOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 47 · prototype

```
Metasound::IOperatorData::IOperatorData()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690881"></a>

## Metasound::IOperatorData::~IOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 48 · prototype

```
Metasound::IOperatorData::~IOperatorData()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690882"></a>

## Metasound::IOperatorData::GetOperatorDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 51 · prototype

```
FName Metasound::IOperatorData::GetOperatorDataTypeName() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690883"></a>

## Metasound::TOperatorData::TOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 68 · prototype

```
Metasound::TOperatorData::TOperatorData()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690884"></a>

## Metasound::TOperatorData::~TOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 69 · prototype

```
Metasound::TOperatorData::~TOperatorData()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690885"></a>

## Metasound::TOperatorData::GetOperatorDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 71 · function

```
FName Metasound::TOperatorData::GetOperatorDataTypeName() const
```

AST · строки 71–75

```
73 Операция — static_assert(OperatorDataPrivate::THasOperatorDataTypeNameMember<DerivedType>::Value, "Types deriving from TOperatorData must define a static class member which can describes the name of the data type");
74 Возвращает DerivedType::OperatorDataTypeName
```

<a id="sym-690886"></a>

## Metasound::GetStaticOperatorDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 80 · function

```
FName Metasound::GetStaticOperatorDataTypeName()
```

AST · строки 80–83

```
82 Возвращает OperatorDataType::OperatorDataTypeName
```

<a id="sym-690887"></a>

## Metasound::IsOperatorDataOfType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 90 · function

```
bool Metasound::IsOperatorDataOfType(const IOperatorData & InNodeConfig)
```

AST · строки 90–93

```
92 Возвращает InNodeConfig.GetOperatorDataTypeName() == GetStaticOperatorDataTypeName<OperatorDataType>()
```

<a id="sym-690888"></a>

## Metasound::CastOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorData.h, строка 104 · function

```
Metasound::CastOperatorData(ProvidedOperatorDataType * InOperatorData)
```

AST · строки 104–114

```
106 Если (InOperatorData)
108   Если (IsOperatorDataOfType<DesiredOperatorDataType>(*InOperatorData))
110     Возвращает static_cast<DesiredOperatorDataType*>(InOperatorData)
113 Возвращает nullptr
```

<a id="sym-690889"></a>

## Metasound::IOperator::~IOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 33 · prototype

```
Metasound::IOperator::~IOperator()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690890"></a>

## Metasound::IOperator::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 45 · prototype

```
FDataReferenceCollection Metasound::IOperator::GetInputs() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689984)

Комментарий исходника

```
GetInputs() has been deprecated in favor of BindInputs(...). Please update
your code by removing the implementation to GetInputs() and implementing
BindInputs(...).  In future releases, the GetInputs() virtual method
will be removed.

Note: IOperators which do not correctly implement BindInputs(...) and
BindOutputs(...) will not function correctly with MetaSound operator
caching and live auditioning in the MetaSound Builder BP API.
```

<a id="sym-690891"></a>

## Metasound::IOperator::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 57 · prototype

```
FDataReferenceCollection Metasound::IOperator::GetOutputs() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689985)

Комментарий исходника

```
GetOutputs() has been deprecated in favor of BindOutputs(...). Please update
your code by removing the implementation to GetOutputs() and implementing
BindOutputs(...).  In future releases, the GetOutputs() virtual method
will be removed.

Note: IOperators which do not correctly implement BindInputs(...) and
BindOutputs(...) will not function correctly with MetaSound operator
caching and live auditioning in the MetaSound Builder BP API.
```

<a id="sym-690892"></a>

## Metasound::IOperator::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 69 · prototype

```
void Metasound::IOperator::Bind(FVertexInterfaceData & InVertexData) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689986)

Комментарий исходника

```
Bind(...) has been deprecated in favor of BindInputs(...) and BindOutputs(...). 
Please update your code by removing the implementation to Bind(...) 
and implementing BindOutputs(...).  In future releases, the Bind(...) 
virtual method will be removed.

Note: IOperators which do not correctly implement BindInputs(...) and
BindOutputs(...) will not function correctly with MetaSound operator
caching and live auditioning in the MetaSound Builder BP API.
```

<a id="sym-690893"></a>

## Metasound::IOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 103 · prototype

```
void Metasound::IOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689987)

Комментарий исходника

```
BindInputs binds data references in the IOperator with the FInputVertexInterfaceData.

All input data references should be bound to the InVertexData to support
other MetaSound systems such as MetaSound BP API, Operator Caching, 
and live auditioning. 

Note: The virtual function IOPerator::BindInputs(...) will be made a
pure virtual when IOperator::GetInputs() is removed at or after release 5.5

Note: Binding an data reference may update the which underlying object 
the reference points to. Any operator which caches pointers or values 
from data references must update their cached pointers in the call to 
BindInputs(...).  Operators which do not cache the underlying pointer 
of a data reference do not need to update anything after BindInputs(...)

Example:
	FMyOperator::FMyOperator(TDataReadReference<float> InGain, TDataReadReference<FAudioBuffer> InAudioBuffer)
	: Gain(InGain)
	, AudioBuffer(InAudioBuffer)
	{
		MyBufferPtr = AudioBuffer->GetData();		
	}

	void FMyOperator::BindInputs(FInputVertexInterfaceData& InVertexData)
	{
		InVertexData.BindReadVertex("Gain", Gain);
		InVertexData.BindReadVertex("Audio", AudioBuffer);

		// Update MyBufferPtr in case AudioBuffer references a new FAudioBuffer.
		MyBufferPtr = AudioBuffer->GetData();
	}
```

<a id="sym-690894"></a>

## Metasound::IOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 137 · prototype

```
void Metasound::IOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689988)

Комментарий исходника

```
BindOutputs binds data references in the IOperator with the FOutputVertexInterfaceData.

All output data references should be bound to the InVertexData to support
other MetaSound systems such as MetaSound BP API, Operator Caching, 
and live auditioning. 

Note: The virtual function IOPerator::BindOutputs(...) will be made a
pure virtual when IOperator::GetOutputs() is removed at or after release 5.5

Note: Binding an data reference may update the which underlying object 
the reference points to. Any operator which caches pointers or values 
from data references must update their cached pointers in the call to 
BindOutputs(...).  Operators which do not cache the underlying pointer 
of a data reference do not need to update anything after BindOutputs(...)

Example:
	FMyOperator::FMyOperator(TDataWriteReference<float> InGain, TDataWriteReference<FAudioBuffer> InAudioBuffer)
	: Gain(InGain)
	, AudioBuffer(InAudioBuffer)
	{
		MyBufferPtr = AudioBuffer->GetData();		
	}

	void FMyOperator::BindOutputs(FOutputVertexInterfaceData& InVertexData)
	{
		InVertexData.BindReadVertex("Gain", Gain);
		InVertexData.BindReadVertex("Audio", AudioBuffer);

		// Update MyBufferPtr in case AudioBuffer references a new FAudioBuffer.
		MyBufferPtr = AudioBuffer->GetData();
	}
```

<a id="sym-690895"></a>

## Metasound::IOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 153 · prototype

```
FResetFunction Metasound::IOperator::GetResetFunction()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690896"></a>

## Metasound::IOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 169 · prototype

```
FExecuteFunction Metasound::IOperator::GetExecuteFunction()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690897"></a>

## Metasound::IOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorInterface.h, строка 185 · prototype

```
FPostExecuteFunction Metasound::IOperator::GetPostExecuteFunction()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-690898"></a>

## Metasound::FOperatorSettings::FOperatorSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 48 · prototype

```
UE_API Metasound::FOperatorSettings::FOperatorSettings(FSampleRate InSampleRate,float InTargetBlockRate)
```

[Разбор связанной реализации](symbols-0690.md#sym-689989)

Комментарий исходника

```
FOperatorSettings constructor.

@param InSampleRate      - Audio sample rate in Hz. 
@param InTargetBlockRate - The desired block rate in Hz.
```

<a id="sym-690899"></a>

## Metasound::FOperatorSettings::SetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 51 · prototype

```
UE_API void Metasound::FOperatorSettings::SetSampleRate(FSampleRate InSampleRate)
```

[Разбор связанной реализации](symbols-0690.md#sym-689990)

Комментарий исходника

```
Set the audio sample rate in Hz.
```

<a id="sym-690900"></a>

## Metasound::FOperatorSettings::GetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 54 · function

```
float Metasound::FOperatorSettings::GetSampleRate() const
```

AST · строки 54–57

```
56 Возвращает SampleRate
```

<a id="sym-690901"></a>

## Metasound::FOperatorSettings::SetTargetBlockRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 66 · prototype

```
UE_API void Metasound::FOperatorSettings::SetTargetBlockRate(float InTargetBlockRate)
```

[Разбор связанной реализации](symbols-0690.md#sym-689991)

Комментарий исходника

```
Set the target block rate in Hz. 

In order to achieve SIMD alignment, target block rates must be 
adjusted to match the boundaries of the given sample rate and 
SIMD alignment. GetActualBlockRate() returns the true block rate 
after adhering to sample rate and SIMD boundaries.
```

<a id="sym-690902"></a>

## Metasound::FOperatorSettings::GetTargetBlockRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 69 · prototype

```
UE_API float Metasound::FOperatorSettings::GetTargetBlockRate() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689992)

Комментарий исходника

```
Get the target block rate in Hz.
```

<a id="sym-690903"></a>

## Metasound::FOperatorSettings::GetActualBlockRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 74 · prototype

```
UE_API float Metasound::FOperatorSettings::GetActualBlockRate() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689993)

Комментарий исходника

```
Get the actual block rate in Hz after adhering to sample rate 
and SIMD alignment.
```

<a id="sym-690904"></a>

## Metasound::FOperatorSettings::GetNumFramesPerBlock

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 84 · function

```
int32 Metasound::FOperatorSettings::GetNumFramesPerBlock() const
```

AST · строки 84–87

```
86 Возвращает NumFramesPerBlock
```

<a id="sym-690905"></a>

## Metasound::FOperatorSettings::ToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 90 · prototype

```
UE_API FString Metasound::FOperatorSettings::ToString() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689997)

Комментарий исходника

```
Convert to human readable string.
```

<a id="sym-690906"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 95 · function

```
uint32 Metasound::GetTypeHash(const FOperatorSettings & InSettings)
```

AST · строки 95–100

```
99 Возвращает HashCombineFast(GetTypeHash(InSettings.SampleRate), GetTypeHash(InSettings.NumFramesPerBlock))
```

<a id="sym-690907"></a>

## Metasound::FOperatorSettings::Update

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 104 · prototype

```
UE_API void Metasound::FOperatorSettings::Update()
```

[Разбор связанной реализации](symbols-0690.md#sym-689994)

Комментарий исходника

```
Update actual block rate and frames per block.
```

<a id="sym-690908"></a>

## Metasound::FOperatorSettings::RoundToAligned

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundOperatorSettings.h, строка 106 · prototype

```
UE_API int32 Metasound::FOperatorSettings::RoundToAligned(int32 Alignment,int32 InNum) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689995)

<a id="sym-690909"></a>

## Metasound::DataType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 48 · prototype

```
::new Metasound::DataType(Forward<ArgTypes> (Args)...)
```

Реализация для этой записи пока не установлена.

<a id="sym-690910"></a>

## Metasound::FPolyRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 81 · prototype

```
Metasound::FPolyRegistry::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-690911"></a>

## Metasound::FPolyRegistry::Register

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 84 · prototype

```
UE_EXPERIMENTAL (5.7,"Metasound Polymorphism is still under development")void Metasound::FPolyRegistry::Register(const FPolyTypeInfo & Info)
```

Реализация для этой записи пока не установлена.

<a id="sym-690912"></a>

## Metasound::FPolyRegistry::Find

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 87 · prototype

```
UE_EXPERIMENTAL (5.7,"Metasound Polymorphism is still under development")const FPolyTypeInfo * Metasound::FPolyRegistry::Find(const FName Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-690913"></a>

## Metasound::FPolyRegistry::Unregister

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 90 · prototype

```
UE_EXPERIMENTAL (5.7,"Metasound Polymorphism is still under development")void Metasound::FPolyRegistry::Unregister(const FPolyTypeInfo & Info)
```

Реализация для этой записи пока не установлена.

<a id="sym-690914"></a>

## Metasound::FPolyRegistry::GetAllRegisteredTypes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 92 · prototype

```
void Metasound::FPolyRegistry::GetAllRegisteredTypes(TArray<FPolyTypeInfo> & Out) const
```

[Разбор связанной реализации](symbols-0691.md#sym-690003)

<a id="sym-690915"></a>

## Metasound::TPolyRegistrar::TPolyRegistrar

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 101 · function

```
Metasound::TPolyRegistrar::TPolyRegistrar()
```

AST с фрагментами · строки 101–122

```
103 Объявляет — static const FName ThisName = GetMetasoundDataTypeName<T>();
104 Объявляет — FPolyTypeInfo Info;
105 Записывает в Info.TypeName значение ThisName
106 Записывает в Info.bIsPolymorphic значение TPolymorphicTraits<T>::bIsPolymorphic
108 Если (TPolymorphicTraits<T>::bIsPolymorphic)
110   Операция — using Base = TPolymorphicTraits<T>::BaseType;
111   Объявляет — static const FName BaseName = GetMetasoundDataTypeName<Base>();
112   Операция — static_assert(!std::is_same_v<Base, T>, "Polymorphic BaseType must not equal T");
113   Записывает в Info.BaseTypeName значение BaseName
115 Иначе
117   Записывает в Info.BaseTypeName значение NAME_None
119 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS FPolyRegistry::Get().Register(Info);
121 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-690916"></a>

## Metasound::IsChildOfByName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 126 · prototype

```
UE_EXPERIMENTAL (5.7,"Metasound Polymorphism is still under development")bool Metasound::IsChildOfByName(const FName InDataType,const FName InPotentialBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-690917"></a>

## Metasound::IsCastable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundPolymorphic.h, строка 129 · prototype

```
UE_EXPERIMENTAL (5.7,"Metasound Polymorphism is still under development")bool Metasound::IsCastable(const FName InType,const FName InPotentialBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-690918"></a>

## Metasound::FGraphRenderCost::FGraphRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 36 · prototype

```
UE_API Metasound::FGraphRenderCost::FGraphRenderCost(EPrivateToken InToken)
```

[Разбор связанной реализации](symbols-0691.md#sym-690049)

<a id="sym-690919"></a>

## Metasound::FGraphRenderCost::MakeGraphRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 38 · prototype

```
UE_API TSharedRef<FGraphRenderCost> Metasound::FGraphRenderCost::MakeGraphRenderCost()
```

[Разбор связанной реализации](symbols-0691.md#sym-690050)

<a id="sym-690920"></a>

## Metasound::FGraphRenderCost::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 46 · prototype

```
UE_API FNodeRenderCost Metasound::FGraphRenderCost::AddNode(const FGuid & InNodeInstanceID,const FMetasoundEnvironment & InEnv)
```

[Разбор связанной реализации](symbols-0691.md#sym-690051)

Комментарий исходника

```
Add a node to the graph's render cost.

@param InNodeInstanceID - ID of the node to add.
@param InEnv - The environment used to create the node. 

@return FNodeRenderCost object for reporting the render cost of individual nodes.
```

<a id="sym-690921"></a>

## Metasound::FGraphRenderCost::ResetNodeRenderCosts

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 49 · prototype

```
UE_API void Metasound::FGraphRenderCost::ResetNodeRenderCosts()
```

[Разбор связанной реализации](symbols-0691.md#sym-690052)

Комментарий исходника

```
Reset the individual node render costs to zero.
```

<a id="sym-690922"></a>

## Metasound::FGraphRenderCost::ComputeGraphRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 52 · prototype

```
UE_API float Metasound::FGraphRenderCost::ComputeGraphRenderCost() const
```

[Разбор связанной реализации](symbols-0691.md#sym-690054)

Комментарий исходника

```
Adds all the individual node render costs and returns the result.
```

<a id="sym-690923"></a>

## Metasound::FGraphRenderCost::SetNodeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 55 · prototype

```
UE_API void Metasound::FGraphRenderCost::SetNodeRenderCost(int32 InNodeIndex,float InRenderCost)
```

[Разбор связанной реализации](symbols-0691.md#sym-690053)

<a id="sym-690924"></a>

## Metasound::FGraphRenderCost::AddNodeHierarchy

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 58 · prototype

```
UE_API void Metasound::FGraphRenderCost::AddNodeHierarchy(const FGuid & InNodeInstanceID,const FMetasoundEnvironment & InEnv)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0691.md#sym-690055) · [вариант 2](symbols-0691.md#sym-690056)

Употребления имени в той же области · [строка 30](symbols-0691.md#sym-690051)

<a id="sym-690925"></a>

## Metasound::FNodeRenderCost::FNodeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 71 · prototype

```
UE_API Metasound::FNodeRenderCost::FNodeRenderCost(int32 InNodeIndex,TSharedRef<FGraphRenderCost> InGraphRenderCost)
```

[Разбор связанной реализации](symbols-0691.md#sym-690057)

<a id="sym-690926"></a>

## Metasound::FNodeRenderCost::FNodeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 79 · prototype

```
Metasound::FNodeRenderCost::FNodeRenderCost()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690927"></a>

## Metasound::FNodeRenderCost::SetRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundRenderCost.h, строка 82 · prototype

```
UE_API void Metasound::FNodeRenderCost::SetRenderCost(float InCost)
```

[Разбор связанной реализации](symbols-0691.md#sym-690058)

Комментарий исходника

```
Set the render cost of this node.
```

<a id="sym-690928"></a>

## Metasound::ThreadLocalDebug::GetDebugInfoOnThisThread

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 63 · prototype

```
FDebugInfo * Metasound::ThreadLocalDebug::GetDebugInfoOnThisThread()
```

[Разбор связанной реализации](symbols-0691.md#sym-690073)

<a id="sym-690929"></a>

## Metasound::ThreadLocalDebug::SetAssetScopeForThisThread

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 64 · prototype

```
void Metasound::ThreadLocalDebug::SetAssetScopeForThisThread(FName Class,FName Name,FName Path)
```

[Разбор связанной реализации](symbols-0691.md#sym-690072)

<a id="sym-690930"></a>

## Metasound::ThreadLocalDebug::GetActiveNodeClassNameAndVersionOnThisThread

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 66 · prototype

```
const TCHAR * Metasound::ThreadLocalDebug::GetActiveNodeClassNameAndVersionOnThisThread()
```

[Разбор связанной реализации](symbols-0691.md#sym-690071)

<a id="sym-690931"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 71 · prototype

```
Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode(FDebugInfo * InDebugInfo,const INode * InNode)
```

[Разбор связанной реализации](symbols-0691.md#sym-690074)

<a id="sym-690932"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::~FScopeDebugActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 73 · prototype

```
Metasound::ThreadLocalDebug::FScopeDebugActiveNode::~FScopeDebugActiveNode()
```

[Разбор связанной реализации](symbols-0691.md#sym-690075)

<a id="sym-690933"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 75 · prototype

```
Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode(const FScopeDebugActiveNode &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-690934"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 76 · prototype

```
Metasound::ThreadLocalDebug::FScopeDebugActiveNode::FScopeDebugActiveNode(FScopeDebugActiveNode &&)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-690935"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 77 · prototype

```
FScopeDebugActiveNode & Metasound::ThreadLocalDebug::FScopeDebugActiveNode::operator =(const FScopeDebugActiveNode &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-690936"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 78 · prototype

```
FScopeDebugActiveNode & Metasound::ThreadLocalDebug::FScopeDebugActiveNode::operator =(FScopeDebugActiveNode &&)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-690937"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::GetAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 80 · function

```
const FAssetMetaData & Metasound::ThreadLocalDebug::FScopeDebugActiveNode::GetAssetMetaData() const
```

Границы Ctags · строки 80–80

```
80 Возвращает AssetMetaData
```

<a id="sym-690938"></a>

## Metasound::ThreadLocalDebug::FScopeDebugActiveNode::UpdateAssetMetaData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundThreadLocalDebug.h, строка 83 · prototype

```
void Metasound::ThreadLocalDebug::FScopeDebugActiveNode::UpdateAssetMetaData()
```

[Разбор связанной реализации](symbols-0691.md#sym-690076)

<a id="sym-690939"></a>

## Metasound::TVariable::TVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 32 · prototype

```
Metasound::TVariable::TVariable()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-690940"></a>

## Metasound::TVariable::TVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 33 · prototype

```
Metasound::TVariable::TVariable(TVariable &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690941"></a>

## Metasound::TVariable::TVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 34 · prototype

```
Metasound::TVariable::TVariable(const TVariable &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690942"></a>

## Metasound::TVariable::TVariable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 41 · function

```
Metasound::TVariable::TVariable(const FLiteral & InInitialValue,MetasoundVariablePrivate::FConstructWithLiteral)
```

AST · строки 41–44

```
42 Инициализирует — : Literal(InInitialValue)
43 Пустое тело функции.
```

<a id="sym-690943"></a>

## Metasound::TVariable::RequiresDelayedDataCopy

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 46 · function

```
bool Metasound::TVariable::RequiresDelayedDataCopy() const
```

AST · строки 46–56

```
48 Если (TPolymorphicTraits<DataType>::bIsPolymorphic)
50   Возвращает false
52 Иначе
54   Возвращает DelayedDataReference.IsSet() && DataReference.IsSet()
```

<a id="sym-690944"></a>

## Metasound::TVariable::CopyReferencedData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 58 · function

```
void Metasound::TVariable::CopyReferencedData()
```

AST · строки 58–65

```
60 Если (!TPolymorphicTraits<DataType>::bIsPolymorphic)
62   Вызывает check(RequiresDelayedDataCopy())
63   Записывает в *(*DelayedDataReference) значение *(*DataReference)
```

<a id="sym-690945"></a>

## Metasound::TVariable::SetDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 67 · function

```
void Metasound::TVariable::SetDataReference(FReadReference InDataReference)
```

Передаёт управление DataReference.Emplace с аргументами InDataReference. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает DataReference.Emplace(InDataReference)
```

<a id="sym-690946"></a>

## Metasound::TVariable::InitDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 72 · function

```
void Metasound::TVariable::InitDataReference(const FOperatorSettings & InOperatorSettings)
```

AST · строки 72–79

```
74 Если (!DataReference.IsSet())
76   Вызывает InitDelayedDataReference(InOperatorSettings)
77   Записывает в DataReference значение GetDelayedDataReference()
```

<a id="sym-690947"></a>

## Metasound::TVariable::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 82 · function

```
FReadReference Metasound::TVariable::GetDataReference() const
```

AST · строки 82–86

```
84 Вызывает checkf(DataReference.IsSet(), TEXT("InitDataReference must be called before accessing"))
85 Возвращает *DataReference
```

<a id="sym-690948"></a>

## Metasound::TVariable::BindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 88 · function

```
void Metasound::TVariable::BindDataReference(FOutputVertexInterfaceData & InVertexData,const FVertexName & InVertexName)
```

AST · строки 88–92

```
90 Вызывает checkf(DataReference.IsSet(), TEXT("InitDataReference must be called before accessing"))
91 Вызывает InVertexData.BindReadVertex(InVertexName, *DataReference)
```

<a id="sym-690949"></a>

## Metasound::TVariable::BindDelayedDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 94 · function

```
void Metasound::TVariable::BindDelayedDataReference(FOutputVertexInterfaceData & InVertexData,const FVertexName & InVertexName)
```

AST · строки 94–98

```
96 Вызывает checkf(DelayedDataReference.IsSet(), TEXT("InitDelayedDataReference must be called before accessing"))
97 Вызывает InVertexData.BindReadVertex(InVertexName, *DelayedDataReference)
```

<a id="sym-690950"></a>

## Metasound::TVariable::InitDelayedDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 100 · function

```
void Metasound::TVariable::InitDelayedDataReference(const FOperatorSettings & InOperatorSettings)
```

AST · строки 100–106

```
102 Если (!DelayedDataReference.IsSet())
104   Вызывает DelayedDataReference.Emplace(TDataWriteReferenceLiteralFactory<DataType>::CreateExplicitArgs(InOperatorSettings, Literal))
```

<a id="sym-690951"></a>

## Metasound::TVariable::GetDelayedDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 109 · function

```
FReadReference Metasound::TVariable::GetDelayedDataReference() const
```

AST · строки 109–113

```
111 Вызывает checkf(DelayedDataReference.IsSet(), TEXT("InitDelayedDataReference must be called before accessing"))
112 Возвращает *DelayedDataReference
```

<a id="sym-690952"></a>

## Metasound::TVariable::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariable.h, строка 115 · function

```
void Metasound::TVariable::Reset(const FOperatorSettings & InOperatorSettings)
```

AST · строки 115–125

```
117 Если (!TPolymorphicTraits<DataType>::bIsPolymorphic)
119   Если (DelayedDataReference.IsSet())
121     Объявляет — FWriteReference DelayedWritable = *DelayedDataReference;
122     Записывает в *DelayedWritable значение TDataTypeLiteralFactory<DataType>::CreateExplicitArgs(InOperatorSettings, Literal)
```

<a id="sym-690953"></a>

## Metasound::VariableNames::GetVariableNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 33 · prototype

```
FNodeClassName Metasound::VariableNames::GetVariableNodeClassName(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690077)

Комментарий исходника

```
Class name for variable node.
```

<a id="sym-690954"></a>

## Metasound::VariableNames::GetVariableMutatorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 36 · prototype

```
FNodeClassName Metasound::VariableNames::GetVariableMutatorNodeClassName(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690078)

Комментарий исходника

```
Class name for variable mutator node.
```

<a id="sym-690955"></a>

## Metasound::VariableNames::GetVariableAccessorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 39 · prototype

```
FNodeClassName Metasound::VariableNames::GetVariableAccessorNodeClassName(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690080)

Комментарий исходника

```
Class name for variable accessor node
```

<a id="sym-690956"></a>

## Metasound::VariableNames::GetVariableDeferredAccessorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 42 · prototype

```
FNodeClassName Metasound::VariableNames::GetVariableDeferredAccessorNodeClassName(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0691.md#sym-690079)

Комментарий исходника

```
Class name for variable deferred accessor node.
```

<a id="sym-690957"></a>

## Metasound::VariableNames::GetVariableNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 46 · function

```
const FNodeClassName & Metasound::VariableNames::GetVariableNodeClassName()
```

Границы Ctags · строки 46–50

```
48 Объявляет — static const FNodeClassName ClassName = GetVariableNodeClassName(GetMetasoundDataTypeName<DataType>());
49 Возвращает ClassName
```

<a id="sym-690958"></a>

## Metasound::VariableNames::GetVariableMutatorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 54 · function

```
const FNodeClassName & Metasound::VariableNames::GetVariableMutatorNodeClassName()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static const FNodeClassName ClassName = GetVariableMutatorNodeClassName(GetMetasoundDataTypeName<DataType>());
57 Возвращает ClassName
```

<a id="sym-690959"></a>

## Metasound::VariableNames::GetVariableAccessorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 62 · function

```
const FNodeClassName & Metasound::VariableNames::GetVariableAccessorNodeClassName()
```

Границы Ctags · строки 62–66

```
64 Объявляет — static const FNodeClassName ClassName = GetVariableAccessorNodeClassName(GetMetasoundDataTypeName<DataType>());
65 Возвращает ClassName
```

<a id="sym-690960"></a>

## Metasound::VariableNames::GetVariableDeferredAccessorNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 70 · function

```
const FNodeClassName & Metasound::VariableNames::GetVariableDeferredAccessorNodeClassName()
```

Границы Ctags · строки 70–74

```
72 Объявляет — static const FNodeClassName ClassName = GetVariableDeferredAccessorNodeClassName(GetMetasoundDataTypeName<DataType>());
73 Возвращает ClassName
```

<a id="sym-690961"></a>

## Metasound::MetasoundVariableNodesPrivate::IsSupportedVertexData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 80 · prototype

```
bool Metasound::MetasoundVariableNodesPrivate::IsSupportedVertexData(const IDataReference & InCurrentVariableRef,const FInputVertexInterfaceData & InNew)
```

[Разбор связанной реализации](symbols-0691.md#sym-690081)

<a id="sym-690962"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableOperator::TVariableOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 88 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableOperator::TVariableOperator(const FOperatorSettings & InOperatorSettings,const FLiteral & InLiteral)
```

AST · строки 88–91

```
89 Инициализирует — : Variable(TDataWriteReference<FVariable>::CreateNew(InLiteral, MetasoundVariablePrivate::FConstructWithLiteral()))
90 Пустое тело функции.
```

<a id="sym-690963"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableOperator::~TVariableOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 93 · prototype

```
Metasound::MetasoundVariableNodesPrivate::TVariableOperator::~TVariableOperator()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690964"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 95 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-690965"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 99 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableOperator::BindOutputs(FOutputVertexInterfaceData & OutVertexData)
```

AST · строки 99–104

```
101 Объявляет — using namespace VariableNames;
103 Вызывает OutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputVariable), Variable)
```

<a id="sym-690966"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 118 · function

```
FVertexInterface Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::DeclareVertexInterface()
```

AST · строки 118–131

```
120 Объявляет — using namespace VariableNames;
122 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<DataType>(METASOUND_GET_PARAM_NAME(InputData), InputDataMetadata), TInputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(InputVariable), InputVariableMetadata) ), FOutputVertexInterface( TOutputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), OutputVariableMetadata) ) )
```

<a id="sym-690967"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 133 · function

```
const FNodeClassMetadata & Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetNodeInfo()
```

Границы Ctags · строки 133–158

```
135 Объявляет — auto CreateNodeClassMetadata = []() { FNodeClassMetadata Info; Info.ClassName = VariableNames::GetVariableMutatorNodeClassName<DataType>(); Info.MajorVersion = 1; Info.MinorVersion = 0; #if WITH_EDITOR Info.DisplayStyle.bShowName = false; Info.DisplayName = LOCTEXT("Metasound_VariableMutatorNodeDisplayName", "Set"); Info.Description = LOCTEXT("Metasound_VariableMutatorNodeDescription", "Set variable on MetaSound graph."); Info.CategoryHierarchy = { LOCTEXT("Metasound_VariableCategory", "Variable") }; #endif // WITH_EDITOR Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); return Info; };
156 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
157 Возвращает Metadata
```

<a id="sym-690968"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetNodeInfo::__anon82d18bd50102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 136 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetNodeInfo::__anon82d18bd50102()
```

Лямбда AST · строки 136–154

```
135 Захват лямбды — []
137 Объявляет — FNodeClassMetadata Info;
139 Записывает в Info.ClassName значение VariableNames::GetVariableMutatorNodeClassName<DataType>()
140 Записывает в Info.MajorVersion значение 1
141 Записывает в Info.MinorVersion значение 0
143 Ветка препроцессора — #if WITH_EDITOR
144   Записывает в Info.DisplayStyle.bShowName значение false
145   Записывает в Info.DisplayName значение LOCTEXT("Metasound_VariableMutatorNodeDisplayName", "Set")
146   Записывает в Info.Description значение LOCTEXT("Metasound_VariableMutatorNodeDescription", "Set variable on MetaSound graph.")
147   Записывает в Info.CategoryHierarchy значение { LOCTEXT("Metasound_VariableCategory", "Variable") }
149 Записывает в Info.Author значение PluginAuthor
150 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
151 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
153 Возвращает Info
```

<a id="sym-690969"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::TVariableMutatorOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 160 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::TVariableMutatorOperator(TDataWriteReference<FVariable> InVariable,TDataReadReference<DataType> InData)
```

AST · строки 160–165

```
161 Инициализирует — : Variable(InVariable) , Data(InData)
164 Вызывает Variable->SetDataReference(Data)
```

<a id="sym-690970"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 167 · function

```
TUniquePtr<IOperator> Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 167–184

```
169 Объявляет — using namespace VariableNames;
171 Если (const FAnyDataReference* VariableRef = InParams.InputData.FindDataReference(METASOUND_GET_PARAM_NAME(InputVariable)))
173   Объявляет — TDataWriteReference<FVariable> Variable = VariableRef->GetDataWriteReference<FVariable>();
174   Объявляет — TDataReadReference<DataType> Data = InParams.InputData.GetOrCreateDefaultDataReadReference<DataType>(METASOUND_GET_PARAM_NAME(InputData), InParams.OperatorSettings);
176   Возвращает MakeUnique<TVariableMutatorOperator<DataType>>(Variable, Data)
178 Иначе
181   Вызывает UE_LOGF(LogMetaSound, Verbose, "Missing internal variable connection. Failed to create valid \"SetVariable\" operator")
182   Возвращает MakeUnique<FNoOpOperator>()
```

<a id="sym-690971"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::~TVariableMutatorOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 186 · prototype

```
Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::~TVariableMutatorOperator()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690972"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 188 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 188–199

```
190 Объявляет — using namespace VariableNames;
192 Вызывает checkf(IsSupportedVertexData(Variable, InVertexData), TEXT("Input variables cannot be bound to new underlying objects"))
194 Вызывает InVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(InputVariable), Variable)
195 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputData), Data)
198 Вызывает Variable->SetDataReference(Data)
```

<a id="sym-690973"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 201 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 201–205

```
203 Объявляет — using namespace VariableNames;
204 Вызывает InVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputVariable), Variable)
```

<a id="sym-690974"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 207 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::PostExecute()
```

Передаёт управление Variable->CopyReferencedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Variable->CopyReferencedData()
```

<a id="sym-690975"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 212 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Variable->Reset с аргументами InParams.OperatorSettings. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает Variable->Reset(InParams.OperatorSettings)
```

<a id="sym-690976"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 217 · function

```
IOperator::FExecuteFunction Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 217–221

```
220 Возвращает nullptr
```

<a id="sym-690977"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 223 · function

```
IOperator::FPostExecuteFunction Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetPostExecuteFunction()
```

AST · строки 223–235

```
225 Если (Variable->RequiresDelayedDataCopy())
229   Возвращает &StaticPostExecute
231 Иначе
233   Возвращает nullptr
```

<a id="sym-690978"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 237 · function

```
IOperator::FResetFunction Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::GetResetFunction()
```

AST · строки 237–250

```
239 Если (Variable->RequiresDelayedDataCopy())
244   Возвращает &StaticReset
246 Иначе
248   Возвращает nullptr
```

<a id="sym-690979"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 253 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::StaticPostExecute(IOperator * InOperator)
```

AST · строки 253–256

```
255 Вызывает static_cast<TVariableMutatorOperator<DataType>*>(InOperator)->PostExecute()
```

<a id="sym-690980"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::StaticReset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 258 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableMutatorOperator::StaticReset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 258–261

```
260 Вызывает static_cast<TVariableMutatorOperator<DataType>*>(InOperator)->Reset(InParams)
```

<a id="sym-690981"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 275 · function

```
FVertexInterface Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::DeclareVertexInterface()
```

AST · строки 275–288

```
277 Объявляет — using namespace VariableNames;
279 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(InputVariable), InputVariableMetadata) ), FOutputVertexInterface( TOutputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), OutputVariableMetadata), TOutputDataVertex<DataType>(METASOUND_GET_PARAM_NAME(OutputData), OutputDataMetadata) ) )
```

<a id="sym-690982"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 290 · function

```
const FNodeClassMetadata & Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::GetNodeInfo()
```

Границы Ctags · строки 290–314

```
292 Объявляет — auto CreateNodeClassMetadata = []() { FNodeClassMetadata Info; Info.ClassName = VariableNames::GetVariableDeferredAccessorNodeClassName<DataType>(); Info.MajorVersion = 1; Info.MinorVersion = 0; #if WITH_EDITOR Info.DisplayStyle.bShowName = false; Info.DisplayName = LOCTEXT("Metasound_VariableDeferredAccessorNodeDisplayName", "Get Delayed"); Info.Description = LOCTEXT("Metasound_VariableDeferredAccessorNodeDescription", "Get a delayed variable on MetaSound graph."); Info.CategoryHierarchy = { LOCTEXT("Metasound_VariableCategory", "Variable") }; #endif // WITH_EDITOR Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); return Info; };
312 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
313 Возвращает Metadata
```

<a id="sym-690983"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::GetNodeInfo::__anon82d18bd50202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 293 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::GetNodeInfo::__anon82d18bd50202()
```

Лямбда AST · строки 293–310

```
292 Захват лямбды — []
294 Объявляет — FNodeClassMetadata Info;
296 Записывает в Info.ClassName значение VariableNames::GetVariableDeferredAccessorNodeClassName<DataType>()
297 Записывает в Info.MajorVersion значение 1
298 Записывает в Info.MinorVersion значение 0
299 Ветка препроцессора — #if WITH_EDITOR
300   Записывает в Info.DisplayStyle.bShowName значение false
301   Записывает в Info.DisplayName значение LOCTEXT("Metasound_VariableDeferredAccessorNodeDisplayName", "Get Delayed")
302   Записывает в Info.Description значение LOCTEXT("Metasound_VariableDeferredAccessorNodeDescription", "Get a delayed variable on MetaSound graph.")
303   Записывает в Info.CategoryHierarchy значение { LOCTEXT("Metasound_VariableCategory", "Variable") }
305 Записывает в Info.Author значение PluginAuthor
306 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
307 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
309 Возвращает Info
```

<a id="sym-690984"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::TVariableDeferredAccessorOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 316 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::TVariableDeferredAccessorOperator(TDataWriteReference<FVariable> InVariable)
```

AST · строки 316–320

```
317 Инициализирует — : Variable(InVariable) , DelayedData(Variable->GetDelayedDataReference())
319 Пустое тело функции.
```

<a id="sym-690985"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 322 · function

```
TUniquePtr<IOperator> Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 322–339

```
324 Объявляет — using namespace VariableNames;
326 Если (const FAnyDataReference* VariableRef = InParams.InputData.FindDataReference(METASOUND_GET_PARAM_NAME(InputVariable)))
328   Объявляет — TDataWriteReference<FVariable> DelayedVariable = VariableRef->GetDataWriteReference<FVariable>();
329   Вызывает DelayedVariable->InitDelayedDataReference(InParams.OperatorSettings)
331   Возвращает MakeUnique<TVariableDeferredAccessorOperator>(DelayedVariable)
333 Иначе
336   Вызывает UE_LOGF(LogMetaSound, Verbose, "Missing internal variable connection. Failed to create valid \"GetDelayedVariable\" operator")
337   Возвращает MakeUnique<FNoOpOperator>()
```

<a id="sym-690986"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::~TVariableDeferredAccessorOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 341 · prototype

```
Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::~TVariableDeferredAccessorOperator()
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690987"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 343 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 343–350

```
345 Объявляет — using namespace VariableNames;
347 Вызывает checkf(IsSupportedVertexData(Variable, InVertexData), TEXT("Input variables cannot be bound to new underlying objects"))
349 Вызывает InVertexData.BindWriteVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), Variable)
```

<a id="sym-690988"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 352 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableDeferredAccessorOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 352–358

```
354 Объявляет — using namespace VariableNames;
356 Вызывает InVertexData.BindWriteVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), Variable)
357 Вызывает Variable->BindDelayedDataReference(InVertexData, METASOUND_GET_PARAM_NAME(OutputData))
```

<a id="sym-690989"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 374 · function

```
FVertexInterface Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::DeclareVertexInterface()
```

AST · строки 374–387

```
376 Объявляет — using namespace VariableNames;
378 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(InputVariable), InputDataMetadata) ), FOutputVertexInterface( TOutputDataVertex<DataType>(METASOUND_GET_PARAM_NAME(OutputData), OutputDataMetadata), TOutputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), OutputVariableMetadata) ) )
```

<a id="sym-690990"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 389 · function

```
const FNodeClassMetadata & Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::GetNodeInfo()
```

Границы Ctags · строки 389–413

```
391 Объявляет — auto CreateNodeClassMetadata = []() { FNodeClassMetadata Info; Info.ClassName = VariableNames::GetVariableAccessorNodeClassName<DataType>(); Info.MajorVersion = 1; Info.MinorVersion = 0; #if WITH_EDITOR Info.DisplayStyle.bShowName = false; Info.DisplayName = LOCTEXT("Metasound_VariableAccessorNodeDisplayName", "Get"); Info.Description = LOCTEXT("Metasound_VariableAccessorNodeDescription", "Get variable on MetaSound graph."); #endif // WITH_EDITOR Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); return Info; };
411 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
412 Возвращает Metadata
```

<a id="sym-690991"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::GetNodeInfo::__anon82d18bd50302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 392 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::GetNodeInfo::__anon82d18bd50302()
```

Лямбда AST · строки 392–409

```
391 Захват лямбды — []
393 Объявляет — FNodeClassMetadata Info;
395 Записывает в Info.ClassName значение VariableNames::GetVariableAccessorNodeClassName<DataType>()
396 Записывает в Info.MajorVersion значение 1
397 Записывает в Info.MinorVersion значение 0
398 Ветка препроцессора — #if WITH_EDITOR
399   Записывает в Info.DisplayStyle.bShowName значение false
400   Записывает в Info.DisplayName значение LOCTEXT("Metasound_VariableAccessorNodeDisplayName", "Get")
401   Записывает в Info.Description значение LOCTEXT("Metasound_VariableAccessorNodeDescription", "Get variable on MetaSound graph.")
404 Записывает в Info.Author значение PluginAuthor
405 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
406 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
408 Возвращает Info
```

<a id="sym-690992"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::TVariableAccessorOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 415 · function

```
Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::TVariableAccessorOperator(TDataWriteReference<FVariable> InVariable)
```

AST · строки 415–418

```
416 Инициализирует — : Variable(InVariable)
417 Пустое тело функции.
```

<a id="sym-690993"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 420 · function

```
TUniquePtr<IOperator> Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 420–437

```
422 Объявляет — using namespace VariableNames;
424 Если (const FAnyDataReference* VariableRef = InParams.InputData.FindDataReference(METASOUND_GET_PARAM_NAME(InputVariable)))
426   Объявляет — TDataWriteReference<FVariable> Variable = VariableRef->GetDataWriteReference<FVariable>();
427   Вызывает Variable->InitDataReference(InParams.OperatorSettings)
429   Возвращает MakeUnique<TVariableAccessorOperator>(Variable)
431 Иначе
434   Вызывает UE_LOGF(LogMetaSound, Verbose, "Missing internal variable connection. Failed to create valid \"GetVariable\" operator")
435   Возвращает MakeUnique<FNoOpOperator>()
```

<a id="sym-690994"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::~TVariableAccessorOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 439 · prototype

```
Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::~TVariableAccessorOperator()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690995"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 441 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 441–448

```
443 Объявляет — using namespace VariableNames;
445 Вызывает checkf(IsSupportedVertexData(Variable, InVertexData), TEXT("Input variables cannot be bound to new underlying objects"))
447 Вызывает InVertexData.BindWriteVertex<FVariable>(METASOUND_GET_PARAM_NAME(InputVariable), Variable)
```

<a id="sym-690996"></a>

## Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 450 · function

```
void Metasound::MetasoundVariableNodesPrivate::TVariableAccessorOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 450–456

```
452 Объявляет — using namespace VariableNames;
454 Вызывает InVertexData.BindWriteVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), Variable)
455 Вызывает Variable->BindDataReference(InVertexData, METASOUND_GET_PARAM_NAME(OutputData))
```

<a id="sym-690997"></a>

## Metasound::TVariableNode::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 475 · function

```
Metasound::TVariableNode::FFactory::FFactory(FLiteral && InLiteral)
```

AST · строки 475–478

```
476 Инициализирует — : Literal(MoveTemp(InLiteral))
477 Пустое тело функции.
```

<a id="sym-690998"></a>

## Metasound::TVariableNode::FFactory::~FFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 480 · prototype

```
Metasound::TVariableNode::FFactory::~FFactory()
```

Явное объявление · строки 480–480

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-690999"></a>

## Metasound::TVariableNode::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 482 · function

```
TUniquePtr<IOperator> Metasound::TVariableNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 482–485

```
484 Возвращает MakeUnique<MetasoundVariableNodesPrivate::TVariableOperator<DataType>>(InParams.OperatorSettings, Literal)
```

<a id="sym-691000"></a>

## Metasound::TVariableNode::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Public/MetasoundVariableNodes.h, строка 491 · function

```
FVertexInterface Metasound::TVariableNode::DeclareVertexInterface()
```

AST · строки 491–502

```
493 Объявляет — using namespace VariableNames;
495 Возвращает FVertexInterface( FInputVertexInterface( ), FOutputVertexInterface( TOutputDataVertex<FVariable>(METASOUND_GET_PARAM_NAME(OutputVariable), OutputVariableMetadata) ) )
```

