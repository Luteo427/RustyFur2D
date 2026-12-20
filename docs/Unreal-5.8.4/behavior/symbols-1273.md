# Записи 1272001–1273000

[По модулям](README.md) · [Предыдущий том](symbols-1272.md) · [Следующий том](symbols-1274.md)

<a id="sym-1272001"></a>

## UE::Dataflow::FContext::Error

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 321 · prototype

```
void UE::Dataflow::FContext::Error(const FText & InError,const FDataflowNode * InNode=nullptr,const FDataflowOutput * InOutput=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270978)

<a id="sym-1272002"></a>

## UE::Dataflow::FContext::Error

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 322 · prototype

```
void UE::Dataflow::FContext::Error(const FString & InError,const FDataflowNode * InNode=nullptr,const FDataflowOutput * InOutput=nullptr)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270979)

<a id="sym-1272003"></a>

## UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 324 · prototype

```
UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNodeBeginEvaluateMulticast,const FDataflowNode * Node,const FDataflowOutput * Output)
```

Явное объявление · строки 324–324

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeBeginEvaluateMulticast,const FDataflowNode * Node,const FDataflowOutput * Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1272004"></a>

## UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 327 · prototype

```
UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNodeFinishEvaluateMulticast,const FDataflowNode * Node,const FDataflowOutput * Output)
```

Явное объявление · строки 327–327

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeFinishEvaluateMulticast,const FDataflowNode * Node,const FDataflowOutput * Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1272005"></a>

## UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 338 · prototype

```
UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_OneParam(FOnContextLogMulticast,const FLogMessage & Message)
```

Явное объявление · строки 338–338

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContextLogMulticast,const FLogMessage & Message). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1272006"></a>

## UE::Dataflow::FContext::GetOnContextLogMulticast

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 339 · function

```
FOnContextLogMulticast & UE::Dataflow::FContext::GetOnContextLogMulticast()
```

Границы Ctags · строки 339–339

```
339 Возвращает Delegates->OnContextLog
```

<a id="sym-1272007"></a>

## UE::Dataflow::FContext::GetArraySizeFromData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 345 · prototype

```
int32 UE::Dataflow::FContext::GetArraySizeFromData(const FContextCacheKey InKey) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270985)

Комментарий исходника

```
---------------------------------------------------------------
Deprecated methods section
---------------------------------------------------------------
```

<a id="sym-1272008"></a>

## UE::Dataflow::FContext::SetArrayElementFromData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 348 · prototype

```
void UE::Dataflow::FContext::SetArrayElementFromData(const FContextCacheKey InArrayKey,int32 Index,const FContextCacheKey InElementKey,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270986)

<a id="sym-1272009"></a>

## UE::Dataflow::FContext::GetNumInfo

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 351 · function

```
int32 UE::Dataflow::FContext::GetNumInfo() const
```

AST · строки 351–351

```
351 Возвращает 0
```

<a id="sym-1272010"></a>

## UE::Dataflow::FContext::GetNumWarnings

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 354 · function

```
int32 UE::Dataflow::FContext::GetNumWarnings() const
```

AST · строки 354–354

```
354 Возвращает 0
```

<a id="sym-1272011"></a>

## UE::Dataflow::FContext::GetNumErrors

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 357 · function

```
int32 UE::Dataflow::FContext::GetNumErrors() const
```

AST · строки 357–357

```
357 Возвращает 0
```

<a id="sym-1272012"></a>

## UE::Dataflow::FContext::NodeHasWarning

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 360 · function

```
bool UE::Dataflow::FContext::NodeHasWarning(const FDataflowNode * InNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 360–360

```
360 Возвращает false
```

<a id="sym-1272013"></a>

## UE::Dataflow::FContext::NodeHasError

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 363 · function

```
bool UE::Dataflow::FContext::NodeHasError(const FDataflowNode * InNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 363–363

```
363 Возвращает false
```

<a id="sym-1272014"></a>

## UE::Dataflow::FContext::NodeFailed

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 366 · function

```
bool UE::Dataflow::FContext::NodeFailed(const FDataflowNode * InNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 366–366

```
366 Возвращает false
```

<a id="sym-1272015"></a>

## UE::Dataflow::FContext::ClearNodesData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 369 · function

```
void UE::Dataflow::FContext::ClearNodesData()
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-1272016"></a>

## UE::Dataflow::FContext::ClearNodeData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 372 · function

```
void UE::Dataflow::FContext::ClearNodeData(const FDataflowNode * InNode)
```

AST · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-1272017"></a>

## UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 374 · prototype

```
UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnContextHasInfoMulticast,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Info)
```

Явное объявление · строки 374–374

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContextHasInfoMulticast,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Info). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1272018"></a>

## UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 378 · prototype

```
UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnContextHasWarningMulticast,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Info)
```

Явное объявление · строки 378–378

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContextHasWarningMulticast,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Info). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1272019"></a>

## UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 382 · prototype

```
UE::Dataflow::FContext::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnContextHasErrorMulticast,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Info)
```

Явное объявление · строки 382–382

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContextHasErrorMulticast,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Info). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1272020"></a>

## UE::Dataflow::FContext::BeginContextEvaluation

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 387 · prototype

```
void UE::Dataflow::FContext::BeginContextEvaluation(const FDataflowNode * Node,const FDataflowOutput * Output)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270988)

<a id="sym-1272021"></a>

## UE::Dataflow::FContext::GetPerfData

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 389 · prototype

```
const FContextPerfData & UE::Dataflow::FContext::GetPerfData() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270963)

<a id="sym-1272022"></a>

## UE::Dataflow::FContext::BroadCastLog

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 391 · prototype

```
void UE::Dataflow::FContext::BroadCastLog(EMessageSeverity::Type Severity,const FText & InMessage,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270980)

<a id="sym-1272023"></a>

## UE::Dataflow::FContextScopedCallstack::FContextScopedCallstack

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 412 · prototype

```
UE::Dataflow::FContextScopedCallstack::FContextScopedCallstack(FContext & InContext,const FDataflowConnection * InConnection)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270982)

<a id="sym-1272024"></a>

## UE::Dataflow::FContextScopedCallstack::~FContextScopedCallstack

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 413 · prototype

```
UE::Dataflow::FContextScopedCallstack::~FContextScopedCallstack()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270983)

<a id="sym-1272025"></a>

## UE::Dataflow::FContextScopedCallstack::IsLoopDetected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 415 · function

```
bool UE::Dataflow::FContextScopedCallstack::IsLoopDetected() const
```

AST · строки 415–415

```
415 Возвращает bLoopDetected
```

<a id="sym-1272026"></a>

## UE::Dataflow::FContextSingle::DATAFLOW_CONTEXT_INTERNAL

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 432 · prototype

```
UE::Dataflow::FContextSingle::DATAFLOW_CONTEXT_INTERNAL(FContext,FContextSingle)
```

[Одноимённые определения макроса](macros.md#macro-223)

<a id="sym-1272027"></a>

## UE::Dataflow::FContextThreaded::DATAFLOW_CONTEXT_INTERNAL

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 438 · prototype

```
UE::Dataflow::FContextThreaded::DATAFLOW_CONTEXT_INTERNAL(FContext,FContextThreaded)
```

[Одноимённые определения макроса](macros.md#macro-223)

<a id="sym-1272028"></a>

## UE::Dataflow::FContextThreaded::FContextThreaded

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowNodeParameters.h, строка 440 · function

```
UE::Dataflow::FContextThreaded::FContextThreaded()
```

AST · строки 440–444

```
441 Инициализирует — : FContext()
443 Вызывает SetThreaded(true)
```

<a id="sym-1272029"></a>

## FDataflowOverrideNode::~FDataflowOverrideNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 39 · prototype

```
FDataflowOverrideNode::~FDataflowOverrideNode()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272030"></a>

## FDataflowOverrideNode::ShouldInvalidate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 41 · prototype

```
bool FDataflowOverrideNode::ShouldInvalidate(FName InKey) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270997)

<a id="sym-1272031"></a>

## FDataflowOverrideNode::GetDefaultValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 44 · function

```
T FDataflowOverrideNode::GetDefaultValue(UE::Dataflow::FContext & Context) const
```

AST · строки 44–47

```
46 Возвращает GetValue<T>(Context, &Default, Default)
```

<a id="sym-1272032"></a>

## FDataflowOverrideNode::GetDefaultValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 50 · prototype

```
int32 FDataflowOverrideNode::GetDefaultValue(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270998)

<a id="sym-1272033"></a>

## FDataflowOverrideNode::GetDefaultValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 53 · prototype

```
float FDataflowOverrideNode::GetDefaultValue(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270999)

<a id="sym-1272034"></a>

## FDataflowOverrideNode::GetValueFromAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 55 · prototype

```
FString FDataflowOverrideNode::GetValueFromAsset(UE::Dataflow::FContext & Context,const UObject * InOwner) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1271000)

<a id="sym-1272035"></a>

## FDataflowOverrideNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowOverrideNode.h, строка 60 · function

```
void FDataflowOverrideNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает ensure(false)
```

<a id="sym-1272036"></a>

## FDataflowPath::FDataflowPath

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 12 · prototype

```
GENERATED_USTRUCT_BODY () FDataflowPath::FDataflowPath()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272037"></a>

## FDataflowPath::FDataflowPath

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 14 · function

```
FDataflowPath::FDataflowPath(const FString & InGraph,const FString & InNode,const FString & InInput=TEXT (""),const FString & InOutput=TEXT (""))
```

AST · строки 14–19

```
15 Инициализирует — : Graph(InGraph) , Node(InNode) , Input(InInput) , Output(InOutput)
19 Пустое тело функции.
```

<a id="sym-1272038"></a>

## FDataflowPath::GetGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 21 · function

```
const FString & FDataflowPath::GetGraph() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Graph
```

<a id="sym-1272039"></a>

## FDataflowPath::GetNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 22 · function

```
const FString & FDataflowPath::GetNode() const
```

Границы Ctags · строки 22–22

```
22 Возвращает Node
```

<a id="sym-1272040"></a>

## FDataflowPath::GetInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 23 · function

```
const FString & FDataflowPath::GetInput() const
```

Границы Ctags · строки 23–23

```
23 Возвращает Input
```

<a id="sym-1272041"></a>

## FDataflowPath::GetOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 24 · function

```
const FString & FDataflowPath::GetOutput() const
```

Границы Ctags · строки 24–24

```
24 Возвращает Output
```

<a id="sym-1272042"></a>

## FDataflowPath::SetGraph

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 25 · function

```
void FDataflowPath::SetGraph(const FString InGraph)
```

Выполняет присваивание Graph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в Graph значение InGraph
```

<a id="sym-1272043"></a>

## FDataflowPath::SetNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 26 · function

```
void FDataflowPath::SetNode(const FString InNode)
```

Выполняет присваивание Node из InNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в Node значение InNode
```

<a id="sym-1272044"></a>

## FDataflowPath::SetInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 27 · function

```
void FDataflowPath::SetInput(const FString InInput)
```

Выполняет присваивание Input из InInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в Input значение InInput
```

<a id="sym-1272045"></a>

## FDataflowPath::SetOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 28 · function

```
void FDataflowPath::SetOutput(const FString InOutput)
```

Выполняет присваивание Output из InOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Output значение InOutput
```

<a id="sym-1272046"></a>

## FDataflowPath::ToString

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 29 · prototype

```
FString FDataflowPath::ToString() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271001)

<a id="sym-1272047"></a>

## FDataflowPath::DecodePath

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 30 · prototype

```
void FDataflowPath::DecodePath(const FString InPath)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271004)

<a id="sym-1272048"></a>

## FDataflowPath::PathHasInput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 31 · prototype

```
bool FDataflowPath::PathHasInput() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271002)

<a id="sym-1272049"></a>

## FDataflowPath::PathHasOutput

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPath.h, строка 32 · prototype

```
bool FDataflowPath::PathHasOutput() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271003)

<a id="sym-1272050"></a>

## FDataflowPlane::FDataflowPlane

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FDataflowPlane::FDataflowPlane()
```

AST · строки 19–22

```
19 Инициализирует — : Point(FVector::ZeroVector), Normal(FVector::UpVector)
22 Пустое тело функции.
```

<a id="sym-1272051"></a>

## FDataflowPlane::FDataflowPlane

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 24 · function

```
FDataflowPlane::FDataflowPlane(const FVector & InPoint,const FVector & InNormal)
```

AST · строки 24–27

```
24 Инициализирует — : Point(InPoint), Normal(InNormal.GetSafeNormal())
27 Пустое тело функции.
```

<a id="sym-1272052"></a>

## FDataflowPlane::FDataflowPlane

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 29 · prototype

```
FDataflowPlane::FDataflowPlane(const FPlane & InPlane)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271005)

<a id="sym-1272053"></a>

## FDataflowPlane::GetPoint

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 31 · function

```
FVector FDataflowPlane::GetPoint() const
```

AST · строки 31–31

```
31 Возвращает Point
```

<a id="sym-1272054"></a>

## FDataflowPlane::GetNormal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 32 · function

```
FVector FDataflowPlane::GetNormal() const
```

AST · строки 32–32

```
32 Возвращает Normal
```

<a id="sym-1272055"></a>

## FDataflowPlane::AsPlane

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 34 · prototype

```
FPlane FDataflowPlane::AsPlane() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271006)

<a id="sym-1272056"></a>

## FDataflowPlane::AsTransform

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 35 · prototype

```
FTransform FDataflowPlane::AsTransform() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271007)

<a id="sym-1272057"></a>

## FDataflowPlane::DistanceFromPoint

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 37 · prototype

```
double FDataflowPlane::DistanceFromPoint(const FVector & InPoint) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271008)

<a id="sym-1272058"></a>

## FDataflowPlane::GetTransformed

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPlane.h, строка 39 · prototype

```
FDataflowPlane FDataflowPlane::GetTransformed(const FTransform & InTransform) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271009)

<a id="sym-1272059"></a>

## FDataflowPoints::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPoints.h, строка 17 · prototype

```
FDataflowPoints::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272060"></a>

## FDataflowPoints::GetPointsFacade

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPoints.h, строка 21 · prototype

```
GeometryCollection::Facades::FPointsFacade FDataflowPoints::GetPointsFacade()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271011)

<a id="sym-1272061"></a>

## FDataflowPoints::Set

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPoints.h, строка 23 · prototype

```
void FDataflowPoints::Set(const FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271013)

<a id="sym-1272062"></a>

## FDataflowPoints::Set

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPoints.h, строка 24 · prototype

```
void FDataflowPoints::Set(FManagedArrayCollection & InCollection)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271012)

<a id="sym-1272063"></a>

## FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 17 · prototype

```
FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272064"></a>

## FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 18 · prototype

```
FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage(const FDataflowPrimitiveTypesStorage & Other)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272065"></a>

## FDataflowPrimitiveTypesStorage::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 19 · prototype

```
FDataflowPrimitiveTypesStorage & FDataflowPrimitiveTypesStorage::operator =(const FDataflowPrimitiveTypesStorage & Other)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1272066"></a>

## FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 20 · prototype

```
FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage(FDataflowPrimitiveTypesStorage && Other)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272067"></a>

## FDataflowPrimitiveTypesStorage::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 21 · prototype

```
FDataflowPrimitiveTypesStorage & FDataflowPrimitiveTypesStorage::operator =(FDataflowPrimitiveTypesStorage && Other)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1272068"></a>

## FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 22 · function

```
FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage(const FBox & Primitive)
```

AST · строки 22–25

```
23 Инициализирует — : Storage(TInPlaceType<FBox>(), Primitive)
24 Пустое тело функции.
```

<a id="sym-1272069"></a>

## FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 26 · function

```
FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage(const FSphere & Primitive)
```

AST · строки 26–29

```
27 Инициализирует — : Storage(TInPlaceType<FSphere>(), Primitive)
28 Пустое тело функции.
```

<a id="sym-1272070"></a>

## FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 30 · function

```
FDataflowPrimitiveTypesStorage::FDataflowPrimitiveTypesStorage(const FDataflowPlane & Primitive)
```

AST · строки 30–33

```
31 Инициализирует — : Storage(TInPlaceType<FDataflowPlane>(), Primitive)
32 Пустое тело функции.
```

<a id="sym-1272071"></a>

## FDataflowPrimitiveTypesStorage::TryGet

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 36 · function

```
const T * FDataflowPrimitiveTypesStorage::TryGet() const
```

AST · строки 36–39

```
38 Возвращает Storage.TryGet<T>()
```

<a id="sym-1272072"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 50 · function

```
void FDataflowConverter::From(const TFromType & From,FDataflowPrimitiveTypesStorage & To)
```

AST · строки 50–53

```
52 Записывает в To значение TFromType(From)
```

<a id="sym-1272073"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 55 · function

```
void FDataflowConverter::To(const FDataflowPrimitiveTypesStorage & From,TToType & To)
```

AST · строки 55–61

```
57 Если (const TToType* Ptr = From.TryGet<TToType>())
59   Записывает в To значение *Ptr
```

<a id="sym-1272074"></a>

## FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 95 · prototype

```
FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272075"></a>

## FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 96 · prototype

```
FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage(const FDataflowPrimitiveArrayStorage & Other)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272076"></a>

## FDataflowPrimitiveArrayStorage::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 97 · prototype

```
FDataflowPrimitiveArrayStorage & FDataflowPrimitiveArrayStorage::operator =(const FDataflowPrimitiveArrayStorage & Other)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1272077"></a>

## FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 98 · prototype

```
FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage(FDataflowPrimitiveArrayStorage && Other)
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272078"></a>

## FDataflowPrimitiveArrayStorage::operator =

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 99 · prototype

```
FDataflowPrimitiveArrayStorage & FDataflowPrimitiveArrayStorage::operator =(FDataflowPrimitiveArrayStorage && Other)
```

Явное объявление · строки 99–99

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1272079"></a>

## FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 100 · function

```
FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage(const TArray<FBox> & PrimitiveArray)
```

AST · строки 100–103

```
101 Инициализирует — : Storage(TInPlaceType<TArray<FBox>>(), PrimitiveArray)
102 Пустое тело функции.
```

<a id="sym-1272080"></a>

## FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 104 · function

```
FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage(const TArray<FSphere> & PrimitiveArray)
```

AST · строки 104–107

```
105 Инициализирует — : Storage(TInPlaceType<TArray<FSphere>>(), PrimitiveArray)
106 Пустое тело функции.
```

<a id="sym-1272081"></a>

## FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 108 · function

```
FDataflowPrimitiveArrayStorage::FDataflowPrimitiveArrayStorage(const TArray<FDataflowPlane> & PrimitiveArray)
```

AST · строки 108–111

```
109 Инициализирует — : Storage(TInPlaceType<TArray<FDataflowPlane>>(), PrimitiveArray)
110 Пустое тело функции.
```

<a id="sym-1272082"></a>

## FDataflowPrimitiveArrayStorage::TryGet

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 114 · function

```
const T * FDataflowPrimitiveArrayStorage::TryGet() const
```

AST · строки 114–117

```
116 Возвращает Storage.TryGet<T>()
```

<a id="sym-1272083"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 128 · function

```
void FDataflowConverter::From(const TFromType & From,FDataflowPrimitiveArrayStorage & To)
```

AST · строки 128–131

```
130 Записывает в To значение TFromType(From)
```

<a id="sym-1272084"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 133 · function

```
void FDataflowConverter::To(const FDataflowPrimitiveArrayStorage & From,TToType & To)
```

AST · строки 133–139

```
135 Если (const TToType* Ptr = From.TryGet<TToType>())
137   Записывает в To значение *Ptr
```

<a id="sym-1272085"></a>

## UE::Dataflow::RegisterPrimitiveTypes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowPrimitiveTypes.h, строка 164 · prototype

```
void UE::Dataflow::RegisterPrimitiveTypes()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271014)

<a id="sym-1272086"></a>

## FDataflowSelection::FDataflowSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FDataflowSelection::FDataflowSelection()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1272087"></a>

## FDataflowSelection::FDataflowSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 20 · function

```
FDataflowSelection::FDataflowSelection(FName InGroupName)
```

AST · строки 20–22

```
21 Инициализирует — : GroupName(InGroupName)
22 Пустое тело функции.
```

<a id="sym-1272088"></a>

## FDataflowSelection::Initialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 24 · prototype

```
void FDataflowSelection::Initialize(int32 NumBits,bool Value)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271015)

<a id="sym-1272089"></a>

## FDataflowSelection::Initialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 25 · prototype

```
void FDataflowSelection::Initialize(const FDataflowSelection & Other)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271016)

<a id="sym-1272090"></a>

## FDataflowSelection::Initialize

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 26 · prototype

```
void FDataflowSelection::Initialize(const TBitArray<> & Other)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271017)

<a id="sym-1272091"></a>

## FDataflowSelection::InitializeFromCollection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 27 · prototype

```
void FDataflowSelection::InitializeFromCollection(const FManagedArrayCollection & InCollection,bool Value)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271018)

<a id="sym-1272092"></a>

## FDataflowSelection::Clear

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 28 · prototype

```
void FDataflowSelection::Clear()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271019)

<a id="sym-1272093"></a>

## FDataflowSelection::Num

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 29 · prototype

```
int32 FDataflowSelection::Num() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271020)

<a id="sym-1272094"></a>

## FDataflowSelection::NumSelected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 30 · prototype

```
int32 FDataflowSelection::NumSelected() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271033)

<a id="sym-1272095"></a>

## FDataflowSelection::AnySelected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 31 · prototype

```
bool FDataflowSelection::AnySelected() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271034)

<a id="sym-1272096"></a>

## FDataflowSelection::IsValid

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 33 · prototype

```
bool FDataflowSelection::IsValid() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271032)

<a id="sym-1272097"></a>

## FDataflowSelection::IsValidIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 35 · function

```
bool FDataflowSelection::IsValidIndex(int32 Idx) const
```

Возвращает результат SelectionArray.IsValidIndex с аргументами Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает SelectionArray.IsValidIndex(Idx)
```

<a id="sym-1272098"></a>

## FDataflowSelection::IsSelected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 39 · function

```
bool FDataflowSelection::IsSelected(int32 Idx) const
```

Возвращает результат индексирования SelectionArray значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа SelectionArray.

AST · строки 39–39

```
39 Возвращает SelectionArray[Idx]
```

<a id="sym-1272099"></a>

## FDataflowSelection::SetSelected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 40 · function

```
void FDataflowSelection::SetSelected(int32 Idx)
```

AST · строки 40–40

```
40 Записывает в SelectionArray[Idx] значение true
```

<a id="sym-1272100"></a>

## FDataflowSelection::SetSelected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 41 · prototype

```
void FDataflowSelection::SetSelected(const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271036)

<a id="sym-1272101"></a>

## FDataflowSelection::SetSelectedWithCheck

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 42 · prototype

```
bool FDataflowSelection::SetSelectedWithCheck(const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271037)

<a id="sym-1272102"></a>

## FDataflowSelection::SetNotSelected

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 43 · function

```
void FDataflowSelection::SetNotSelected(int32 Idx)
```

AST · строки 43–43

```
43 Записывает в SelectionArray[Idx] значение false
```

<a id="sym-1272103"></a>

## FDataflowSelection::AsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 44 · prototype

```
void FDataflowSelection::AsArray(TArray<int32> & SelectionArr) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271023)

<a id="sym-1272104"></a>

## FDataflowSelection::AsArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 45 · prototype

```
TArray<int32> FDataflowSelection::AsArray() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271024)

<a id="sym-1272105"></a>

## FDataflowSelection::AsArrayValidated

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 46 · prototype

```
void FDataflowSelection::AsArrayValidated(TArray<int32> & SelectionArr,const FManagedArrayCollection & InCollection) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271021)

<a id="sym-1272106"></a>

## FDataflowSelection::AsArrayValidated

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 47 · prototype

```
TArray<int32> FDataflowSelection::AsArrayValidated(const FManagedArrayCollection & InCollection) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271022)

<a id="sym-1272107"></a>

## FDataflowSelection::SetFromArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 53 · prototype

```
bool FDataflowSelection::SetFromArray(const TArray<int32> & SelectionArr)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271025)

Комментарий исходника

```
Sets the selection from a sparse array (it only contains the indices of the selected items)
@return true if all indices were successfully set, false if some indices were invalid and could not be set
```

<a id="sym-1272108"></a>

## FDataflowSelection::SetFromBitArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 54 · prototype

```
void FDataflowSelection::SetFromBitArray(TBitArray<> && Other)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271026)

<a id="sym-1272109"></a>

## FDataflowSelection::SetFromArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 60 · prototype

```
void FDataflowSelection::SetFromArray(const TArray<bool> & SelectionArr)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271027)

Комментарий исходника

```
Sets the selection from a dense array (it contains a true/false element for every item)
(for example from the "Internal" attr from FacesGroup)
```

<a id="sym-1272110"></a>

## FDataflowSelection::AND

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 61 · prototype

```
void FDataflowSelection::AND(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271028)

<a id="sym-1272111"></a>

## FDataflowSelection::OR

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 62 · prototype

```
void FDataflowSelection::OR(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271029)

<a id="sym-1272112"></a>

## FDataflowSelection::XOR

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 63 · prototype

```
void FDataflowSelection::XOR(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271030)

<a id="sym-1272113"></a>

## FDataflowSelection::Subtract

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 65 · prototype

```
void FDataflowSelection::Subtract(const FDataflowSelection & Other,FDataflowSelection & Result) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271031)

Комментарий исходника

```
subtract the selected elements of 'Other' from this selection
```

<a id="sym-1272114"></a>

## FDataflowSelection::Invert

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 66 · function

```
void FDataflowSelection::Invert()
```

Передаёт управление SelectionArray.BitwiseNOT без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает SelectionArray.BitwiseNOT()
```

<a id="sym-1272115"></a>

## FDataflowSelection::SetWithMask

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 67 · prototype

```
void FDataflowSelection::SetWithMask(const bool Value,const FDataflowSelection & Mask)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271035)

<a id="sym-1272116"></a>

## FDataflowSelection::GetBitArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 68 · function

```
const TBitArray<> & FDataflowSelection::GetBitArray() const
```

Границы Ctags · строки 68–68

```
68 Возвращает SelectionArray
```

<a id="sym-1272117"></a>

## FDataflowSelection::InitFromArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 74 · prototype

```
bool FDataflowSelection::InitFromArray(const FManagedArrayCollection & InCollection,const TArray<int32> & InSelectionArr)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271039)

Комментарий исходника

```
Initialize from a Collection and an array
@return true if all indices were successfully set, false if some indices were invalid and could not be set
```

<a id="sym-1272118"></a>

## FDataflowSelection::IsValidForCollection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 77 · prototype

```
bool FDataflowSelection::IsValidForCollection(const FManagedArrayCollection & InCollection) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271038)

Комментарий исходника

```
@return true if this selection is valid for the given collection -- i.e., if the selection expects the group to have the correct number of elements
```

<a id="sym-1272119"></a>

## FDataflowSelection::ToString

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 83 · prototype

```
FString FDataflowSelection::ToString()
```

[Разбор связанной реализации](symbols-1272.md#sym-1271040)

Комментарий исходника

```
Print selection in 
"Selected Transforms: 23 of 34" format;
```

<a id="sym-1272120"></a>

## FDataflowSelection::GetGroupName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 85 · function

```
FName FDataflowSelection::GetGroupName() const
```

AST · строки 85–85

```
85 Возвращает GroupName
```

<a id="sym-1272121"></a>

## FDataflowSelection::GetSelectionTypeFromCollection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 90 · prototype

```
FName FDataflowSelection::GetSelectionTypeFromCollection(const FDataflowConnection & InConnection)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271041)

Комментарий исходника

```
Returns group name from input or output connection
```

<a id="sym-1272122"></a>

## FDataflowTransformSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 100 · prototype

```
FDataflowTransformSelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272123"></a>

## FDataflowTransformSelection::FDataflowTransformSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 104 · function

```
FDataflowTransformSelection::FDataflowTransformSelection()
```

AST · строки 104–106

```
105 Инициализирует — : FDataflowSelection(TransformGroupName)
106 Пустое тело функции.
```

<a id="sym-1272124"></a>

## FDataflowVertexSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 113 · prototype

```
FDataflowVertexSelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272125"></a>

## FDataflowVertexSelection::FDataflowVertexSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 117 · function

```
FDataflowVertexSelection::FDataflowVertexSelection()
```

AST · строки 117–119

```
118 Инициализирует — : FDataflowSelection(VerticesGroupName)
119 Пустое тело функции.
```

<a id="sym-1272126"></a>

## FDataflowFaceSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 126 · prototype

```
FDataflowFaceSelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272127"></a>

## FDataflowFaceSelection::FDataflowFaceSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 130 · function

```
FDataflowFaceSelection::FDataflowFaceSelection()
```

AST · строки 130–132

```
131 Инициализирует — : FDataflowSelection(FacesGroupName)
132 Пустое тело функции.
```

<a id="sym-1272128"></a>

## FDataflowGeometrySelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 138 · prototype

```
FDataflowGeometrySelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272129"></a>

## FDataflowGeometrySelection::FDataflowGeometrySelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 142 · function

```
FDataflowGeometrySelection::FDataflowGeometrySelection()
```

AST · строки 142–144

```
143 Инициализирует — : FDataflowSelection(GeometryGroupName)
144 Пустое тело функции.
```

<a id="sym-1272130"></a>

## FDataflowMaterialSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 150 · prototype

```
FDataflowMaterialSelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272131"></a>

## FDataflowMaterialSelection::FDataflowMaterialSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 154 · function

```
FDataflowMaterialSelection::FDataflowMaterialSelection()
```

AST · строки 154–156

```
155 Инициализирует — : FDataflowSelection(MaterialGroupName)
156 Пустое тело функции.
```

<a id="sym-1272132"></a>

## FDataflowCurveSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 162 · prototype

```
FDataflowCurveSelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272133"></a>

## FDataflowCurveSelection::FDataflowCurveSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 166 · function

```
FDataflowCurveSelection::FDataflowCurveSelection()
```

AST · строки 166–168

```
167 Инициализирует — : FDataflowSelection(CurveGroupName)
168 Пустое тело функции.
```

<a id="sym-1272134"></a>

## FDataflowPointsSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 174 · prototype

```
FDataflowPointsSelection::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272135"></a>

## FDataflowPointsSelection::FDataflowPointsSelection

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSelection.h, строка 178 · function

```
FDataflowPointsSelection::FDataflowPointsSelection()
```

AST · строки 178–181

```
179 Инициализирует — : FDataflowSelection(PointsGroupName)
180 Пустое тело функции.
```

<a id="sym-1272136"></a>

## FNodeColors::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 16 · prototype

```
FNodeColors::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272137"></a>

## FPinSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 28 · prototype

```
FPinSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272138"></a>

## FTransformLevelColors::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 40 · prototype

```
FTransformLevelColors::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272139"></a>

## UDataflowSettings::GetCategoryName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 64 · prototype

```
FName UDataflowSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271043)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-1272140"></a>

## UDataflowSettings::RegisterColors

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 66 · prototype

```
FNodeColors UDataflowSettings::RegisterColors(const FName & Category,const FNodeColors & Colors)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271046)

<a id="sym-1272141"></a>

## UDataflowSettings::RegisterPinSettings

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 67 · prototype

```
FPinSettings UDataflowSettings::RegisterPinSettings(const FName & PinType,const FPinSettings & InSettings)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271047)

<a id="sym-1272142"></a>

## UDataflowSettings::GetNodeColorsMap

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 69 · function

```
const TMap<FName,FNodeColors> & UDataflowSettings::GetNodeColorsMap()
```

Границы Ctags · строки 69–69

```
69 Возвращает NodeColorsMap
```

<a id="sym-1272143"></a>

## UDataflowSettings::GetPinSettingsMap

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 70 · function

```
const TMap<FName,FPinSettings> & UDataflowSettings::GetPinSettingsMap()
```

Границы Ctags · строки 70–70

```
70 Возвращает PinSettingsMap
```

<a id="sym-1272144"></a>

## UDataflowSettings::GetSectionText

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 73 · prototype

```
FText UDataflowSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271044)

<a id="sym-1272145"></a>

## UDataflowSettings::PostEditChangeProperty

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 78 · prototype

```
void UDataflowSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271045)

<a id="sym-1272146"></a>

## UDataflowSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 82 · prototype

```
UDataflowSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDataflowSettingsChanged,const FNodeColorsMap &)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataflowSettingsChanged,const FNodeColorsMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1272147"></a>

## UDataflowSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 83 · prototype

```
UDataflowSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDataflowSettingsChangedPinSettings,const FPinSettingsMap &)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataflowSettingsChangedPinSettings,const FPinSettingsMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1272148"></a>

## UDataflowSettings::GetOnDataflowSettingsChangedDelegate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 86 · function

```
FOnDataflowSettingsChanged & UDataflowSettings::GetOnDataflowSettingsChangedDelegate()
```

Границы Ctags · строки 86–86

```
86 Возвращает OnDataflowSettingsChangedDelegate
```

<a id="sym-1272149"></a>

## UDataflowSettings::GetOnDataflowSettingsChangedPinSettingsDelegate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSettings.h, строка 87 · function

```
FOnDataflowSettingsChangedPinSettings & UDataflowSettings::GetOnDataflowSettingsChangedPinSettingsDelegate()
```

Границы Ctags · строки 87–87

```
87 Возвращает OnDataflowSettingsChangedPinSettingsDelegate
```

<a id="sym-1272150"></a>

## FSimpleDebugDrawMesh::~FSimpleDebugDrawMesh

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 13 · prototype

```
FSimpleDebugDrawMesh::~FSimpleDebugDrawMesh()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272151"></a>

## FSimpleDebugDrawMesh::GetMaxVertexIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 14 · prototype

```
int32 FSimpleDebugDrawMesh::GetMaxVertexIndex() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271048)

<a id="sym-1272152"></a>

## FSimpleDebugDrawMesh::IsValidVertex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 15 · prototype

```
bool FSimpleDebugDrawMesh::IsValidVertex(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271049)

<a id="sym-1272153"></a>

## FSimpleDebugDrawMesh::GetVertexPosition

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 16 · prototype

```
FVector FSimpleDebugDrawMesh::GetVertexPosition(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271050)

<a id="sym-1272154"></a>

## FSimpleDebugDrawMesh::GetVertexNormal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 17 · prototype

```
FVector FSimpleDebugDrawMesh::GetVertexNormal(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271051)

<a id="sym-1272155"></a>

## FSimpleDebugDrawMesh::SetVertex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 18 · prototype

```
void FSimpleDebugDrawMesh::SetVertex(const int32 VertexIndex,const FVector & VertexPosition)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271052)

<a id="sym-1272156"></a>

## FSimpleDebugDrawMesh::GetMaxTriangleIndex

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 20 · prototype

```
int32 FSimpleDebugDrawMesh::GetMaxTriangleIndex() const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271053)

<a id="sym-1272157"></a>

## FSimpleDebugDrawMesh::IsValidTriangle

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 21 · prototype

```
bool FSimpleDebugDrawMesh::IsValidTriangle(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271054)

<a id="sym-1272158"></a>

## FSimpleDebugDrawMesh::GetTriangle

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 22 · prototype

```
FIntVector3 FSimpleDebugDrawMesh::GetTriangle(int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271055)

<a id="sym-1272159"></a>

## FSimpleDebugDrawMesh::SetTriangle

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 23 · prototype

```
void FSimpleDebugDrawMesh::SetTriangle(const int32 TriangleIndex,const int32 VertexIndexA,const int32 VertexIndexB,const int32 VertexIndexC)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271056)

<a id="sym-1272160"></a>

## FSimpleDebugDrawMesh::MakeRectangleMesh

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 25 · prototype

```
void FSimpleDebugDrawMesh::MakeRectangleMesh(const FVector & Origin,const float Width,const float Height,const int32 WidthVertexCount,const int32 HeightVertexCount)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271059)

<a id="sym-1272161"></a>

## FSimpleDebugDrawMesh::TransformVertices

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowSimpleDebugDrawMesh.h, строка 26 · prototype

```
void FSimpleDebugDrawMesh::TransformVertices(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271057)

<a id="sym-1272162"></a>

## FDataflowTerminalNode::FDataflowTerminalNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 36 · function

```
GENERATED_USTRUCT_BODY () FDataflowTerminalNode::FDataflowTerminalNode()
```

AST · строки 36–37

```
37 Инициализирует — : Super()
37 Пустое тело функции.
```

<a id="sym-1272163"></a>

## FDataflowTerminalNode::FDataflowTerminalNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 39 · function

```
FDataflowTerminalNode::FDataflowTerminalNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 39–41

```
40 Инициализирует — : Super(Param,InGuid)
40 Пустое тело функции.
```

<a id="sym-1272164"></a>

## FDataflowTerminalNode::~FDataflowTerminalNode

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 43 · prototype

```
FDataflowTerminalNode::~FDataflowTerminalNode()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272165"></a>

## FDataflowTerminalNode::StaticType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 45 · function

```
FName FDataflowTerminalNode::StaticType()
```

Возвращает результат FName с аргументами "FDataflowTerminalNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FName("FDataflowTerminalNode")
```

<a id="sym-1272166"></a>

## FDataflowTerminalNode::IsA

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 47 · function

```
bool FDataflowTerminalNode::IsA(FName InType) const
```

AST · строки 47–51

```
49 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-1272167"></a>

## FDataflowTerminalNode::IsTerminal

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 53 · function

```
bool FDataflowTerminalNode::IsTerminal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-1272168"></a>

## FDataflowTerminalNode::GetTerminalAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 59 · function

```
TObjectPtr<UObject> FDataflowTerminalNode::GetTerminalAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 59–59

```
59 Возвращает nullptr
```

<a id="sym-1272169"></a>

## FDataflowTerminalNode::SetAssetValue

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 69 · function

```
void FDataflowTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает ensure(false)
```

<a id="sym-1272170"></a>

## FDataflowTerminalNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 75 · function

```
void FDataflowTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает ensure(false)
```

<a id="sym-1272171"></a>

## FDataflowTerminalNode::GetAssetPath

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 78 · prototype

```
FString FDataflowTerminalNode::GetAssetPath(const FString & InputPath,UObject * BoundAsset)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271085)

<a id="sym-1272172"></a>

## FDataflowTerminalNode::GetOrCreateAsset

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 80 · prototype

```
UObject * FDataflowTerminalNode::GetOrCreateAsset(UE::Dataflow::FContext & Context,const FString & InAssetPath,const UClass * AssetClass) const
```

[Разбор связанной реализации](symbols-1272.md#sym-1271086)

<a id="sym-1272173"></a>

## FDataflowTerminalNode::Evaluate

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTerminalNode.h, строка 83 · function

```
void FDataflowTerminalNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление Evaluate с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Evaluate(Context)
```

<a id="sym-1272174"></a>

## UE::Dataflow::GetTypeName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 22 · function

```
FName UE::Dataflow::GetTypeName()
```

AST · строки 22–22

```
22 Возвращает TDataflowPolicyTypeName<T>::GetName()
```

<a id="sym-1272175"></a>

## UE::Dataflow::GetTypeName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 25 · function

```
FName UE::Dataflow::GetTypeName(bool bAsArray)
```

AST · строки 25–32

```
27 Если (bAsArray)
29   Возвращает TDataflowPolicyTypeName<TArray<T>>::GetName()
31 Возвращает TDataflowPolicyTypeName<T>::GetName()
```

<a id="sym-1272176"></a>

## TDataflowPolicyTypeName::GetName

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 41 · function

```
const TCHAR * TDataflowPolicyTypeName::GetName()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("")
```

<a id="sym-1272177"></a>

## IDataflowTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 111 · prototype

```
bool IDataflowTypePolicy::SupportsType(FName Type) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272178"></a>

## IDataflowTypePolicy::GetSupportedTypes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 115 · function

```
void IDataflowTypePolicy::GetSupportedTypes(TArray<FName> & OutSupportedTypes) const
```

Границы Ctags · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1272179"></a>

## FDataflowAllTypesPolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 120 · function

```
bool FDataflowAllTypesPolicy::SupportsType(FName InType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–123

```
122 Возвращает true
```

<a id="sym-1272180"></a>

## FDataflowAllTypesPolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 125 · function

```
bool FDataflowAllTypesPolicy::SupportsTypeStatic(FName InType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-1272181"></a>

## FDataflowAllTypesPolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 130 · function

```
IDataflowTypePolicy * FDataflowAllTypesPolicy::GetInterface()
```

AST · строки 130–134

```
132 Объявляет — static FDataflowAllTypesPolicy Instance;
133 Возвращает &Instance
```

<a id="sym-1272182"></a>

## TDataflowSingleTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 142 · function

```
bool TDataflowSingleTypePolicy::SupportsType(FName InType) const
```

Возвращает результат SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает SupportsTypeStatic(InType)
```

<a id="sym-1272183"></a>

## TDataflowSingleTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 147 · function

```
bool TDataflowSingleTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 147–150

```
149 Возвращает (InType == TypeName)
```

<a id="sym-1272184"></a>

## TDataflowSingleTypePolicy::GetSupportedTypes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 152 · function

```
void TDataflowSingleTypePolicy::GetSupportedTypes(TArray<FName> & OutSupportedTypes) const
```

Передаёт управление GetSupportedTypesStatic с аргументами OutSupportedTypes. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает GetSupportedTypesStatic(OutSupportedTypes)
```

<a id="sym-1272185"></a>

## TDataflowSingleTypePolicy::GetSupportedTypesStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 157 · function

```
void TDataflowSingleTypePolicy::GetSupportedTypesStatic(TArray<FName> & OutSupportedTypes)
```

Передаёт управление OutSupportedTypes.Add с аргументами TypeName. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает OutSupportedTypes.Add(TypeName)
```

<a id="sym-1272186"></a>

## TDataflowSingleTypePolicy::VisitPolicyByType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 163 · function

```
bool TDataflowSingleTypePolicy::VisitPolicyByType(FName RequestedType,TVisitor Visitor)
```

AST · строки 163–172

```
165 Если (RequestedType == TypeName)
167   Объявляет — TDataflowSingleTypePolicy<T> SingleTypePolicy;
168   Вызывает Visitor(SingleTypePolicy)
169   Возвращает true
171 Возвращает false
```

<a id="sym-1272187"></a>

## TDataflowSingleTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 174 · function

```
IDataflowTypePolicy * TDataflowSingleTypePolicy::GetInterface()
```

AST · строки 174–178

```
176 Объявляет — static TDataflowSingleTypePolicy Instance;
177 Возвращает &Instance
```

<a id="sym-1272188"></a>

## TDataflowMultiTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 189 · function

```
bool TDataflowMultiTypePolicy::SupportsType(FName InType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–192

```
191 Возвращает false
```

<a id="sym-1272189"></a>

## TDataflowMultiTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 194 · function

```
bool TDataflowMultiTypePolicy::SupportsTypeStatic(FName InType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–197

```
196 Возвращает false
```

<a id="sym-1272190"></a>

## TDataflowMultiTypePolicy::VisitPolicyByType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 200 · function

```
bool TDataflowMultiTypePolicy::VisitPolicyByType(FName RequestedType,TVisitor Visitor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–203

```
202 Возвращает false
```

<a id="sym-1272191"></a>

## TDataflowMultiTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 211 · function

```
bool TDataflowMultiTypePolicy::SupportsType(FName InType) const
```

Возвращает результат SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает SupportsTypeStatic(InType)
```

<a id="sym-1272192"></a>

## TDataflowMultiTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 216 · function

```
bool TDataflowMultiTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 216–220

```
218 Возвращает TDataflowSingleTypePolicy<T>::SupportsTypeStatic(InType) || Super::SupportsTypeStatic(InType)
```

<a id="sym-1272193"></a>

## TDataflowMultiTypePolicy::GetSupportedTypes

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 222 · function

```
void TDataflowMultiTypePolicy::GetSupportedTypes(TArray<FName> & OutSupportedTypes) const
```

AST · строки 222–226

```
224 Вызывает Super::GetSupportedTypes(OutSupportedTypes)
225 Вызывает TDataflowSingleTypePolicy<T>::GetSupportedTypesStatic(OutSupportedTypes)
```

<a id="sym-1272194"></a>

## TDataflowMultiTypePolicy::VisitPolicyByType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 229 · function

```
bool TDataflowMultiTypePolicy::VisitPolicyByType(FName RequestedType,TVisitor Visitor)
```

AST · строки 229–236

```
231 Если (TDataflowSingleTypePolicy<T>::VisitPolicyByType(RequestedType, Visitor))
233   Возвращает true
235 Возвращает Super::VisitPolicyByType(RequestedType, Visitor)
```

<a id="sym-1272195"></a>

## TDataflowMultiTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 238 · function

```
IDataflowTypePolicy * TDataflowMultiTypePolicy::GetInterface()
```

AST · строки 238–242

```
240 Объявляет — static TDataflowMultiTypePolicy<T, TTypes...> Instance;
241 Возвращает &Instance
```

<a id="sym-1272196"></a>

## FDataflowArrayTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 250 · function

```
bool FDataflowArrayTypePolicy::SupportsType(FName InType) const
```

Возвращает результат FDataflowArrayTypePolicy::SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает FDataflowArrayTypePolicy::SupportsTypeStatic(InType)
```

<a id="sym-1272197"></a>

## FDataflowArrayTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 255 · function

```
bool FDataflowArrayTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 255–258

```
257 Возвращает (InType.ToString().StartsWith(ArrayPrefix))
```

<a id="sym-1272198"></a>

## FDataflowArrayTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 260 · function

```
IDataflowTypePolicy * FDataflowArrayTypePolicy::GetInterface()
```

AST · строки 260–264

```
262 Объявляет — static FDataflowArrayTypePolicy Instance;
263 Возвращает &Instance
```

<a id="sym-1272199"></a>

## FDataflowArrayTypePolicy::GetElementType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 266 · function

```
FName FDataflowArrayTypePolicy::GetElementType(FName InType)
```

AST · строки 266–277

```
268 Если (SupportsTypeStatic(InType))
270   Объявляет — const int32 ArrayPrefixLen = FCString::Strlen(ArrayPrefix);
271   Объявляет — const FString RightStr = InType.ToString().RightChop(ArrayPrefixLen);
272   Вызывает check(!RightStr.IsEmpty() && RightStr[RightStr.Len() - 1] == '>')
273   Возвращает FName(RightStr.LeftChop(1))
276 Возвращает InType
```

<a id="sym-1272200"></a>

## FDataflowArrayTypePolicy::GetArrayType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 279 · function

```
FName FDataflowArrayTypePolicy::GetArrayType(FName InType)
```

AST · строки 279–282

```
281 Возвращает FName(FString::Format(ArrayFormat, { InType.ToString() }))
```

<a id="sym-1272201"></a>

## FDataflowUStructTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 287 · function

```
bool FDataflowUStructTypePolicy::SupportsType(FName InType) const
```

Возвращает результат SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает SupportsTypeStatic(InType)
```

<a id="sym-1272202"></a>

## FDataflowUStructTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 292 · function

```
bool FDataflowUStructTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 292–305

```
294 Объявляет — FString InnerTypeStr;
295 Если (GetStructType(InType.ToString(), InnerTypeStr))
297   Если (StaticFindFirstObject(UStruct::StaticClass(), *InnerTypeStr, EFindFirstObjectOptions::NativeFirst))
299     Возвращает true
304 Возвращает false
```

<a id="sym-1272203"></a>

## FDataflowUStructTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 307 · function

```
IDataflowTypePolicy * FDataflowUStructTypePolicy::GetInterface()
```

AST · строки 307–311

```
309 Объявляет — static FDataflowUStructTypePolicy Instance;
310 Возвращает &Instance
```

<a id="sym-1272204"></a>

## FDataflowUStructTypePolicy::GetStructType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 319 · function

```
bool FDataflowUStructTypePolicy::GetStructType(const FString & InTypeStr,FString & OutInnerType)
```

AST · строки 319–331

```
321 Объявляет — static constexpr const TCHAR* ObjectPtrPrefix = TEXT("F");
322 Объявляет — static const int32 ObjectPtrPrefixLen = FCString::Strlen(ObjectPtrPrefix);
322 Операция — ;
323 Если (InTypeStr.StartsWith(ObjectPtrPrefix))
325   Записывает в OutInnerType значение InTypeStr .RightChop(ObjectPtrPrefixLen) // remove the type prefix .TrimStartAndEnd()
328   Возвращает true
330 Возвращает false
```

<a id="sym-1272205"></a>

## FDataflowUDerivedStructTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 337 · function

```
bool FDataflowUDerivedStructTypePolicy::SupportsType(FName InType) const
```

Возвращает результат SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает SupportsTypeStatic(InType)
```

<a id="sym-1272206"></a>

## FDataflowUDerivedStructTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 342 · function

```
bool FDataflowUDerivedStructTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 342–355

```
344 Объявляет — FString InnerTypeStr;
345 Если (FDataflowUStructTypePolicy::GetStructType(InType.ToString(), InnerTypeStr))
347   Если (UStruct* StructObject = Cast< UStruct>(StaticFindFirstObject(UStruct::StaticClass(), *InnerTypeStr, EFindFirstObjectOptions::NativeFirst)))
349     Возвращает StructObject->IsChildOf<BaseStructType>()
354 Возвращает false
```

<a id="sym-1272207"></a>

## FDataflowUDerivedStructTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 357 · function

```
IDataflowTypePolicy * FDataflowUDerivedStructTypePolicy::GetInterface()
```

AST · строки 357–361

```
359 Объявляет — static FDataflowUDerivedStructTypePolicy< BaseStructType> Instance;
360 Возвращает &Instance
```

<a id="sym-1272208"></a>

## FDataflowStringConvertibleTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 421 · function

```
bool FDataflowStringConvertibleTypePolicy::SupportsType(FName InType) const
```

Возвращает результат SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает SupportsTypeStatic(InType)
```

<a id="sym-1272209"></a>

## FDataflowStringConvertibleTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 426 · function

```
bool FDataflowStringConvertibleTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 426–434

```
428 Возвращает FDataflowStringTypePolicy::SupportsTypeStatic(InType) || FDataflowNumericTypePolicy::SupportsTypeStatic(InType) || FDataflowVectorTypePolicy::SupportsTypeStatic(InType) || TDataflowSingleTypePolicy<bool>::SupportsTypeStatic(InType) || TDataflowSingleTypePolicy<FTransform>::SupportsTypeStatic(InType)
```

<a id="sym-1272210"></a>

## FDataflowStringConvertibleTypePolicy::VisitPolicyByType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 437 · function

```
bool FDataflowStringConvertibleTypePolicy::VisitPolicyByType(FName RequestedType,TVisitor Visitor)
```

AST · строки 437–445

```
439 Возвращает FDataflowStringTypePolicy::VisitPolicyByType(RequestedType, Visitor) || FDataflowNumericTypePolicy::VisitPolicyByType(RequestedType, Visitor) || FDataflowVectorTypePolicy::VisitPolicyByType(RequestedType, Visitor) || TDataflowSingleTypePolicy<bool>::VisitPolicyByType(RequestedType, Visitor) || TDataflowSingleTypePolicy<FTransform>::VisitPolicyByType(RequestedType, Visitor)
```

<a id="sym-1272211"></a>

## FDataflowStringConvertibleTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 447 · function

```
IDataflowTypePolicy * FDataflowStringConvertibleTypePolicy::GetInterface()
```

AST · строки 447–451

```
449 Объявляет — static FDataflowStringConvertibleTypePolicy Instance;
450 Возвращает &Instance
```

<a id="sym-1272212"></a>

## FDataflowUObjectConvertibleTypePolicy::SupportsType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 456 · function

```
bool FDataflowUObjectConvertibleTypePolicy::SupportsType(FName InType) const
```

Возвращает результат SupportsTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает SupportsTypeStatic(InType)
```

<a id="sym-1272213"></a>

## FDataflowUObjectConvertibleTypePolicy::SupportsTypeStatic

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 461 · function

```
bool FDataflowUObjectConvertibleTypePolicy::SupportsTypeStatic(FName InType)
```

AST · строки 461–473

```
463 Объявляет — FString InnerTypeStr;
464 Если (GetObjectPtrInnerType(InType.ToString(), InnerTypeStr))
466   Если (StaticFindFirstObject(UObject::StaticClass(), *InnerTypeStr, EFindFirstObjectOptions::NativeFirst))
468     Возвращает true
472 Возвращает false
```

<a id="sym-1272214"></a>

## FDataflowUObjectConvertibleTypePolicy::VisitPolicyByType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 476 · function

```
bool FDataflowUObjectConvertibleTypePolicy::VisitPolicyByType(FName RequestedType,TVisitor Visitor)
```

AST · строки 476–485

```
478 Если (SupportsTypeStatic(RequestedType))
480   Объявляет — TDataflowSingleTypePolicy<TObjectPtr<UObject>> SingleTypePolicy;
481   Вызывает Visitor(SingleTypePolicy)
482   Возвращает true
484 Возвращает false
```

<a id="sym-1272215"></a>

## FDataflowUObjectConvertibleTypePolicy::GetInterface

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 487 · function

```
IDataflowTypePolicy * FDataflowUObjectConvertibleTypePolicy::GetInterface()
```

AST · строки 487–491

```
489 Объявляет — static FDataflowUObjectConvertibleTypePolicy Instance;
490 Возвращает &Instance
```

<a id="sym-1272216"></a>

## FDataflowUObjectConvertibleTypePolicy::GetObjectPtrInnerType

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 494 · function

```
bool FDataflowUObjectConvertibleTypePolicy::GetObjectPtrInnerType(const FString & InTypeStr,FString & InnerType)
```

AST · строки 494–507

```
496 Объявляет — static constexpr const TCHAR* ObjectPtrPrefix = TEXT("TObjectPtr<U");
497 Объявляет — static constexpr size_t ObjectPtrPrefixLen = std::char_traits<TCHAR>::length(ObjectPtrPrefix);
498 Если (InTypeStr.StartsWith(ObjectPtrPrefix))
500   Записывает в InnerType значение InTypeStr .RightChop(ObjectPtrPrefixLen) // remove the TObjectPtr< type .LeftChop(1) // remove the last ">" .TrimStartAndEnd()
504   Возвращает true
506 Возвращает false
```

<a id="sym-1272217"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 516 · function

```
void FDataflowConverter::From(const TFromType & From,T & To)
```

Выполняет присваивание To из From. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 516–516

```
516 Записывает в To значение From
```

<a id="sym-1272218"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 519 · function

```
void FDataflowConverter::To(const T & From,TToType & To)
```

Выполняет присваивание To из From. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 519–519

```
519 Записывает в To значение From
```

<a id="sym-1272219"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 539 · function

```
void FDataflowConverter::From(const TFromType & From,FString & To)
```

AST · строки 539–565

```
541 Если (std::is_same_v<TFromType, FName>)
543   Записывает в To значение From.ToString()
545 Иначе
545   Если (std::is_same_v<TFromType, FText>)
547     Записывает в To значение From.ToString()
549   Иначе
549     Если (std::is_same_v<TFromType, bool>)
551       Записывает в To значение FString((From == true) ? "True" : "False")
553     Иначе
553       Если (std::is_convertible_v<TFromType, double>)
555         Записывает в To значение FString::SanitizeFloat(double(From), 0)
557       Иначе
557         Если (HasToStringMethod<TFromType>)
559           Записывает в To значение From.ToString()
561         Иначе
563           Записывает в To значение From
```

<a id="sym-1272220"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 568 · function

```
void FDataflowConverter::To(const FString & From,TToType & To)
```

AST · строки 568–596

```
570 Если (std::is_same_v<TToType, FName>)
572   Записывает в To значение FName(From)
574 Иначе
574   Если (std::is_same_v<TToType, FText>)
576     Записывает в To значение FText::FromString(From)
578   Иначе
578     Если (std::is_same_v<TToType, bool>)
580       Записывает в To значение From.ToBool()
582     Иначе
582       Если (std::is_convertible_v<double, TToType>)
584         Объявляет — double Result = {0};
585         Вызывает LexTryParseString(Result, *From)
586         Записывает в To значение Result
588       Иначе
588         Если (HasInitFromStringMethod<TToType>)
590           Вызывает To.InitFromString(From)
592         Иначе
594           Записывает в To значение From
```

<a id="sym-1272221"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 603 · function

```
void FDataflowConverter::From(const TFromType & From,FVector4 & To)
```

AST · строки 603–645

```
605 Если (std::is_same_v<TFromType, FVector2D> || std::is_same_v<TFromType, FVector2f>)
607   Записывает в To значение FVector4{ (double)From.X, (double)From.Y, 0, 0}
609 Иначе
609   Если (std::is_same_v<TFromType, FVector> || std::is_same_v<TFromType, FVector3f>)
611     Записывает в To значение FVector4{ (double)From.X, (double)From.Y, (double)From.Z, 0 }
613   Иначе
613     Если (std::is_same_v<TFromType, FVector4f>)
615       Записывает в To значение FVector4{ (double)From.X, (double)From.Y, (double)From.Z, (double)From.W }
617     Иначе
617       Если (std::is_same_v<TFromType, FQuat4f> || std::is_same_v<TFromType, FQuat>)
619         Записывает в To значение FVector4{ (double)From.X, (double)From.Y, (double)From.Z, (double)From.W }
621       Иначе
621         Если (std::is_same_v<TFromType, FLinearColor>)
623           Записывает в To значение FVector4 {(double)From.R, (double)From.G, (double)From.B, (double)From.A }
625         Иначе
625           Если (std::is_same_v<TFromType, FIntVector3>)
627             Записывает в To значение FVector4 {(double)From.X, (double)From.Y, (double)From.Z, 0}
629           Иначе
629             Если (std::is_same_v<TFromType, FIntVector4>)
631               Записывает в To значение FVector4 {(double)From.X, (double)From.Y, (double)From.Z, (double)From.W}
633             Иначе
633               Если (std::is_same_v<TFromType, FIntPoint>)
635                 Записывает в To значение FVector4 {(double)From.X, (double)From.Y, 0, 0}
637               Иначе
637                 Если (std::is_same_v<TFromType, FRotator>)
639                   Записывает в To значение FVector4 {(double)From.Pitch, (double)From.Yaw, (double)From.Roll, 0}
641                 Иначе
643                   Записывает в To значение From
```

<a id="sym-1272222"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 648 · function

```
void FDataflowConverter::To(const FVector4 & From,TToType & To)
```

AST · строки 648–702

```
650 Если (std::is_same_v<TToType, FVector2D>)
652   Записывает в To значение FVector2D{ From.X, From.Y }
654 Иначе
654   Если (std::is_same_v<TToType, FVector2f>)
656     Записывает в To значение FVector2f{ (float)From.X, (float)From.Y }
658   Иначе
658     Если (std::is_same_v<TToType, FVector>)
660       Записывает в To значение FVector{ From.X, From.Y, From.Z }
662     Иначе
662       Если (std::is_same_v<TToType, FVector3f>)
664         Записывает в To значение FVector3f{ (float)From.X, (float)From.Y, (float)From.Z }
666       Иначе
666         Если (std::is_same_v<TToType, FVector4f>)
668           Записывает в To значение FVector4f{ (float)From.X, (float)From.Y, (float)From.Z, (float)From.W }
670         Иначе
670           Если (std::is_same_v<TToType, FQuat>)
672             Записывает в To значение FQuat{ From.X, From.Y, From.Z, From.W }
674           Иначе
674             Если (std::is_same_v<TToType, FQuat4f>)
676               Записывает в To значение FQuat4f{ (float)From.X, (float)From.Y, (float)From.Z, (float)From.W }
678             Иначе
678               Если (std::is_same_v<TToType, FLinearColor>)
680                 Записывает в To значение FLinearColor{ (float)From.X, (float)From.Y, (float)From.Z, (float)From.W }
682               Иначе
682                 Если (std::is_same_v<TToType, FIntPoint>)
684                   Записывает в To значение FIntPoint{ (int32)From.X, (int32)From.Y }
686                 Иначе
686                   Если (std::is_same_v<TToType, FIntVector3>)
688                     Записывает в To значение FIntVector3{ (int32)From.X, (int32)From.Y, (int32)From.Z }
690                   Иначе
690                     Если (std::is_same_v<TToType, FIntVector4>)
692                       Записывает в To значение FIntVector4{ (int32)From.X, (int32)From.Y, (int32)From.Z, (int32)From.W }
694                     Иначе
694                       Если (std::is_same_v<TToType, FRotator>)
696                         Записывает в To значение FRotator{ (double)From.X, (double)From.Y, (double)From.Z}
698                       Иначе
700                         Записывает в To значение From
```

<a id="sym-1272223"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 709 · function

```
void FDataflowConverter::From(const TFromType & From,FDataflowSelection & To)
```

Передаёт управление To.Initialize с аргументами From. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает To.Initialize(From)
```

<a id="sym-1272224"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 715 · function

```
void FDataflowConverter::To(const FDataflowSelection & From,TToType & To)
```

Передаёт управление To.Initialize с аргументами From. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает To.Initialize(From)
```

<a id="sym-1272225"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 725 · function

```
void FDataflowConverter::From(const TFromType & From,TArray<ArrayType> & To)
```

AST · строки 725–732

```
727 Вызывает To.SetNum(From.Num())
728 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < From.Num(); ++ArrayIndex)
730   Вызывает FDataflowConverter<ArrayType>::From(From[ArrayIndex], To[ArrayIndex])
```

<a id="sym-1272226"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 735 · function

```
void FDataflowConverter::To(const TArray<ArrayType> & From,TToType & To)
```

AST · строки 735–742

```
737 Вызывает To.SetNum(From.Num())
738 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < From.Num(); ++ArrayIndex)
740   Вызывает FDataflowConverter<ArrayType>::To(From[ArrayIndex], To[ArrayIndex])
```

<a id="sym-1272227"></a>

## FDataflowConverter::From

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 749 · function

```
void FDataflowConverter::From(const TFromType & From,FRotator & To)
```

AST · строки 749–763

```
751 Если (std::is_same_v<TFromType, FQuat>)
753   Записывает в To значение FRotator(From)
755 Иначе
755   Если (std::is_same_v<TFromType, FVector>)
757     Записывает в To значение FRotator::MakeFromEuler(From)
759   Иначе
761     Записывает в To значение From
```

<a id="sym-1272228"></a>

## FDataflowConverter::To

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowTypePolicy.h, строка 766 · function

```
void FDataflowConverter::To(const FRotator & From,TToType & To)
```

AST · строки 766–780

```
768 Если (std::is_same_v<TToType, FQuat>)
770   Записывает в To значение FQuat::MakeFromRotator(From)
772 Иначе
772   Если (std::is_same_v<TToType, FVector>)
774     Записывает в To значение FQuat::MakeFromRotator(From).Euler()
776   Иначе
778     Записывает в To значение From
```

<a id="sym-1272229"></a>

## UE::Dataflow::Utils::ParseIndicesStr

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowUtils.h, строка 21 · prototype

```
EErrorCode UE::Dataflow::Utils::ParseIndicesStr(const FString & InFramesString,TArray<int32> & OutIndices)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271087)

Комментарий исходника

```
e.g. "0, 2, 5-10, 12-15"
```

<a id="sym-1272230"></a>

## UE::Dataflow::Utils::GetMinMaxInArray

Source/Runtime/Dataflow/Core/Public/Dataflow/DataflowUtils.h, строка 24 · prototype

```
void UE::Dataflow::Utils::GetMinMaxInArray(const TArray<float> & InArray,float & OutMin,float & OutMax)
```

[Разбор связанной реализации](symbols-1272.md#sym-1271088)

Комментарий исходника

```
Compute Min/Max value in an array
```

<a id="sym-1272231"></a>

## UE::Dataflow::Private::AutoConvertUObjectConvertibleToString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 21 · function

```
bool UE::Dataflow::Private::AutoConvertUObjectConvertibleToString(FName FromType,FName ToType)
```

Возвращает результат FDataflowUObjectConvertibleTypePolicy::SupportsTypeStatic с аргументами FromType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FDataflowUObjectConvertibleTypePolicy::SupportsTypeStatic(FromType)
```

<a id="sym-1272232"></a>

## UE::Dataflow::RegisterAssetPathNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 27 · function

```
void UE::Dataflow::RegisterAssetPathNodes()
```

AST · строки 27–33

```
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetAssetPathNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPathReplaceNode)
32 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT_WITH_FILTER(FDataflowUObjectConvertibleTypes, FString, FDataflowGetAssetPathNode, &Private::AutoConvertUObjectConvertibleToString)
```

<a id="sym-1272233"></a>

## FDataflowGetAssetPathNode::FDataflowGetAssetPathNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 38 · function

```
FDataflowGetAssetPathNode::FDataflowGetAssetPathNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 38–43

```
39 Инициализирует — : FDataflowNode(InParam, InGuid)
41 Вызывает RegisterInputConnection(&Asset)
42 Вызывает RegisterOutputConnection(&Path)
```

<a id="sym-1272234"></a>

## FDataflowGetAssetPathNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 45 · function

```
void FDataflowGetAssetPathNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 45–72

```
47 Если (Out->IsA(&Path))
49   Объявляет — FString OutPath;
51   Объявляет — TObjectPtr<UObject> InAsset = GetValue(Context, &Asset);
52   Если (InAsset == nullptr)
55     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
57       Записывает в InAsset значение EngineContext->Owner
60   Если (InAsset == nullptr)
62     Вызывает Context.Warning(LOCTEXT("NullAsset", "Asset is null, empty path will be returned"), this, Out)
64   Иначе
67     Объявляет — FSoftObjectPath SoftPath(InAsset);
68     Записывает в OutPath значение SoftPath.GetAssetPath().ToString()
70   Вызывает SetValue(Context, OutPath, &Path)
```

<a id="sym-1272235"></a>

## FDataflowGetAssetPathNode::SupportsAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 74 · function

```
bool FDataflowGetAssetPathNode::SupportsAssetProperty(UObject * InAsset) const
```

AST · строки 74–77

```
76 Возвращает (InAsset != nullptr)
```

<a id="sym-1272236"></a>

## FDataflowGetAssetPathNode::SetAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 79 · function

```
void FDataflowGetAssetPathNode::SetAssetProperty(UObject * InAsset)
```

AST · строки 79–85

```
81 Если (InAsset)
83   Записывает в Asset.Value значение InAsset
```

<a id="sym-1272237"></a>

## FDataflowPathReplaceNode::FDataflowPathReplaceNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 89 · function

```
FDataflowPathReplaceNode::FDataflowPathReplaceNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 89–94

```
90 Инициализирует — : FDataflowNode(InParam, InGuid)
92 Вызывает RegisterInputConnection(&Path)
93 Вызывает RegisterOutputConnection(&Path, &Path)
```

<a id="sym-1272238"></a>

## FDataflowPathReplaceNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 96 · function

```
void FDataflowPathReplaceNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 96–139

```
98 Если (Out->IsA(&Path))
100   Объявляет — const FString& InPath = GetValue(Context, &Path);
102   Объявляет — FString PathSection;
103   Объявляет — FString NameSection;
104   Вызывает InPath.Split("/", &PathSection, &NameSection, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
105   Объявляет — FString LeftName;
106   Объявляет — FString RightName;
107   Вызывает NameSection.Split(".", &LeftName, &RightName, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
109   Если (!PathSection.IsEmpty())
111     Перебор — for (const FDataflowPathReplaceRule& PathRule : PathRules)
113       Записывает в PathSection значение ApplyRule(PathSection, PathRule)
115     Обновляет PathSection операцией += с "/"
118   Если (!LeftName.IsEmpty())
120     Перебор — for (const FDataflowPathReplaceRule& NameRule : NameRules)
122       Записывает в LeftName значение ApplyRule(LeftName, NameRule)
125     Обновляет LeftName операцией += с "."
128   Если (!RightName.IsEmpty())
130     Перебор — for (const FDataflowPathReplaceRule& NameRule : NameRules)
132       Записывает в RightName значение ApplyRule(RightName, NameRule)
136   Объявляет — const FString OutPath = PathSection + LeftName + RightName;
137   Вызывает SetValue(Context, OutPath, &Path)
```

<a id="sym-1272239"></a>

## FDataflowPathReplaceNode::ApplyRule

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.cpp, строка 141 · function

```
FString FDataflowPathReplaceNode::ApplyRule(const FString & InString,const FDataflowPathReplaceRule & Rule) const
```

AST · строки 141–175

```
143 Объявляет — const ESearchCase::Type SearchCase = Rule.bIgnoreCase ? ESearchCase::IgnoreCase : ESearchCase::CaseSensitive;
145 Объявляет — FString OutString = InString;
146 Выбор ветви — switch (Rule.Method)
148   Ветка EDataflowPathReplaceMethod::Anywhere
149     Записывает в OutString значение InString.Replace(*Rule.From, *Rule.To, SearchCase)
150     Выходит из ближайшего цикла или switch — break;
152   Ветка EDataflowPathReplaceMethod::Beginning
153     Если (InString.StartsWith(Rule.From, SearchCase))
155       Записывает в OutString значение Rule.To + InString.RightChop(Rule.From.Len())
157     Иначе
157       Если (Rule.bInsertIfNoFound)
159         Записывает в OutString значение Rule.To + InString
161     Выходит из ближайшего цикла или switch — break;
163   Ветка EDataflowPathReplaceMethod::End
164     Если (InString.EndsWith(Rule.From, SearchCase))
166       Записывает в OutString значение InString.LeftChop(Rule.From.Len()) + Rule.To
168     Иначе
168       Если (Rule.bInsertIfNoFound)
170         Записывает в OutString значение InString + Rule.To
172     Выходит из ближайшего цикла или switch — break;
174 Возвращает OutString
```

<a id="sym-1272240"></a>

## FDataflowGetAssetPathNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 30 · prototype

```
void FDataflowGetAssetPathNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272234)

<a id="sym-1272241"></a>

## FDataflowGetAssetPathNode::FDataflowGetAssetPathNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 33 · prototype

```
FDataflowGetAssetPathNode::FDataflowGetAssetPathNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272233)

<a id="sym-1272242"></a>

## FDataflowGetAssetPathNode::SupportsAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 35 · prototype

```
bool FDataflowGetAssetPathNode::SupportsAssetProperty(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272235)

<a id="sym-1272243"></a>

## FDataflowGetAssetPathNode::SetAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 36 · prototype

```
void FDataflowGetAssetPathNode::SetAssetProperty(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272236)

<a id="sym-1272244"></a>

## FDataflowPathReplaceNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 104 · prototype

```
void FDataflowPathReplaceNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272238)

<a id="sym-1272245"></a>

## FDataflowPathReplaceNode::ApplyRule

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 106 · prototype

```
FString FDataflowPathReplaceNode::ApplyRule(const FString & InString,const FDataflowPathReplaceRule & Rule) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272239)

<a id="sym-1272246"></a>

## FDataflowPathReplaceNode::FDataflowPathReplaceNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 109 · prototype

```
FDataflowPathReplaceNode::FDataflowPathReplaceNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272237)

<a id="sym-1272247"></a>

## UE::Dataflow::RegisterAssetPathNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAssetPathNodes.h, строка 116 · prototype

```
void UE::Dataflow::RegisterAssetPathNodes()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272232)

<a id="sym-1272248"></a>

## UDataflowAttachment::UDataflowAttachment

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 6 · function

```
UDataflowAttachment::UDataflowAttachment()
```

AST · строки 6–8

```
7 Инициализирует — : Instance(this)
8 Пустое тело функции.
```

<a id="sym-1272249"></a>

## UDataflowAttachment::GetDataflowInstance

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 10 · function

```
const FDataflowInstance & UDataflowAttachment::GetDataflowInstance() const
```

Границы Ctags · строки 10–13

```
12 Возвращает Instance
```

<a id="sym-1272250"></a>

## UDataflowAttachment::GetDataflowInstance

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 15 · function

```
FDataflowInstance & UDataflowAttachment::GetDataflowInstance()
```

Границы Ctags · строки 15–18

```
17 Возвращает Instance
```

<a id="sym-1272251"></a>

## UDataflowAttachment::PostLoad

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 20 · function

```
void UDataflowAttachment::PostLoad()
```

AST · строки 20–24

```
22 Вызывает Super::PostLoad()
23 Вызывает Instance.PostLoad()
```

<a id="sym-1272252"></a>

## UDataflowAttachment::GetPreviewActorPath

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 27 · function

```
FString UDataflowAttachment::GetPreviewActorPath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FString()
```

<a id="sym-1272253"></a>

## FDataflowAttachmentFactory::Get

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 35 · function

```
FDataflowAttachmentFactory & FDataflowAttachmentFactory::Get()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static FDataflowAttachmentFactory Instance;
38 Возвращает Instance
```

<a id="sym-1272254"></a>

## FDataflowAttachmentFactory::Register

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 41 · function

```
void FDataflowAttachmentFactory::Register(FName ClassName,FCreateAttachmentFunction CreateFunction)
```

Передаёт управление CreateFunctionsByName.Add с аргументами ClassName, CreateFunction. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает CreateFunctionsByName.Add(ClassName, CreateFunction)
```

<a id="sym-1272255"></a>

## FDataflowAttachmentFactory::FDataflowAttachmentFactory::Create

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowAttachment.cpp, строка 46 · function

```
UDataflowAttachment * FDataflowAttachmentFactory::FDataflowAttachmentFactory::Create(UObject * Owner)
```

Границы Ctags · строки 46–57

```
48 Объявляет — const FName OwnerClassName = Owner->GetClass()->GetFName();
49 Если (FCreateAttachmentFunction* Function = CreateFunctionsByName.Find(OwnerClassName))
51   Если (Function->IsSet())
53     Возвращает (*Function)(Owner)
56 Возвращает nullptr
```

<a id="sym-1272256"></a>

## UDataflowBlueprintLibrary::EvaluateTerminalNodeByName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 12 · function

```
void UDataflowBlueprintLibrary::EvaluateTerminalNodeByName(UDataflow * Dataflow,FName TerminalNodeName,UObject * ResultAsset)
```

AST · строки 12–38

```
14 Если (Dataflow && Dataflow->Dataflow)
16   Если (const TSharedPtr<FDataflowNode> Node = Dataflow->Dataflow->FindFilteredNode(FDataflowTerminalNode::StaticType(), TerminalNodeName))
18     Если (const FDataflowTerminalNode* TerminalNode = Node->AsType<const FDataflowTerminalNode>())
20       Вызывает UE_LOGF(LogChaosDataflow, Verbose, "UDataflowBlueprintLibrary::EvaluateTerminalNodeByName(): Node [%ls]", *TerminalNodeName.ToString())
21       Объявляет — UE::Dataflow::FEngineContext Context(ResultAsset);
25       Вызывает TerminalNode->Evaluate(Context)
26       Если (TerminalNode->IsActive())
28         Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FDataflowTerminalNode::SetAssetValue(): TerminalNode [%ls], Asset [%ls]", *TerminalNodeName.ToString(), *(ResultAsset? ResultAsset->GetName(): FString()))
29         Вызывает TerminalNode->SetAssetValue(ResultAsset, Context)
33   Иначе
35     Вызывает UE_LOGF(LogChaos, Warning, "EvaluateTerminalNodeByName : Could not find terminal node : [%ls], skipping evaluation", *TerminalNodeName.ToString())
```

<a id="sym-1272257"></a>

## UDataflowBlueprintLibrary::EvaluateDataflow

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 40 · function

```
bool UDataflowBlueprintLibrary::EvaluateDataflow(UDataflow * Dataflow,UObject * AssetToUpdate)
```

AST · строки 40–68

```
42 Если (Dataflow && Dataflow->Dataflow)
44   Объявляет — TAtomic<bool> bHasError = false;
46   Объявляет — using namespace UE::Dataflow;
47   Объявляет — FEngineContext Context(AssetToUpdate);
48   Вызывает Context.GetOnContextLogMulticast().AddLambda( [&bHasError](const FContext::FLogMessage& Message) { if (Message.Severity == EMessageSeverity::Error) { bHasError = true; FString NodeString(TEXT("None")); if (TSharedPtr<const FDataflowNode> Node = Message.Node.Pin()) { NodeString = Node->GetName().ToString(); } UE_LOGF(LogChaosDataflow, Error, "EvaluateDataflow : (%ls) %ls", *NodeString, *Message.Text.ToString()); } })
63   Вызывает Context.EvaluateGraph<FDataflowDirectEvaluator>(Dataflow, {})
64   Возвращает bHasError
66 Вызывает UE_LOGF(LogChaosDataflow, Error, "EvaluateDataflow : Invalid Dataflow Asset : %ls", *(Dataflow? Dataflow->GetFName().ToString(): FString(TEXT("null"))))
67 Возвращает false
```

<a id="sym-1272258"></a>

## UDataflowBlueprintLibrary::EvaluateDataflow::__anon087339560102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 50 · function

```
UDataflowBlueprintLibrary::EvaluateDataflow::__anon087339560102(const FContext::FLogMessage& Message)
```

Лямбда AST · строки 50–62

```
49 Захват лямбды — [&bHasError]
51 Если (Message.Severity == EMessageSeverity::Error)
53   Записывает в bHasError значение true
55   Объявляет — FString NodeString(TEXT("None"));
56   Если (TSharedPtr<const FDataflowNode> Node = Message.Node.Pin())
58     Записывает в NodeString значение Node->GetName().ToString()
60   Вызывает UE_LOGF(LogChaosDataflow, Error, "EvaluateDataflow : (%ls) %ls", *NodeString, *Message.Text.ToString())
```

<a id="sym-1272259"></a>

## UDataflowBlueprintLibrary::RegenerateAssetFromDataflow

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 70 · function

```
bool UDataflowBlueprintLibrary::RegenerateAssetFromDataflow(UObject * AssetToRegenerate,bool bRegenerateDependentAssets)
```

AST · строки 70–78

```
72 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(AssetToRegenerate))
74   Объявляет — FDataflowInstance& DataflowInstance = DataflowInterface->GetDataflowInstance();
75   Возвращает DataflowInstance.UpdateOwnerAsset(bRegenerateDependentAssets)
77 Возвращает false
```

<a id="sym-1272260"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableBool

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 80 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableBool(UObject * Asset,FName VariableName,bool VariableValue)
```

AST · строки 80–87

```
82 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
84   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableBool(VariableName, VariableValue)
86 Возвращает false
```

<a id="sym-1272261"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableBoolArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 89 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableBoolArray(UObject * Asset,FName VariableName,const TArray<bool> & VariableArrayValue)
```

AST · строки 89–96

```
91 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
93   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableBoolArray(VariableName, VariableArrayValue)
95 Возвращает false
```

<a id="sym-1272262"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableInt

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 98 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableInt(UObject * Asset,FName VariableName,int64 VariableValue)
```

AST · строки 98–105

```
100 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
102   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableInt(VariableName, VariableValue)
104 Возвращает false
```

<a id="sym-1272263"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableIntArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 107 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableIntArray(UObject * Asset,FName VariableName,const TArray<int32> & VariableArrayValue)
```

AST · строки 107–114

```
109 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
111   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableInt32Array(VariableName, VariableArrayValue)
113 Возвращает false
```

<a id="sym-1272264"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableFloat

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 116 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableFloat(UObject * Asset,FName VariableName,float VariableValue)
```

AST · строки 116–123

```
118 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
120   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableFloat(VariableName, VariableValue)
122 Возвращает false
```

<a id="sym-1272265"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableFloatArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 125 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableFloatArray(UObject * Asset,FName VariableName,const TArray<float> & VariableArrayValue)
```

AST · строки 125–132

```
127 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
129   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableFloatArray(VariableName, VariableArrayValue)
131 Возвращает false
```

<a id="sym-1272266"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 134 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableObject(UObject * Asset,FName VariableName,UObject * VariableValue)
```

AST · строки 134–141

```
136 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
138   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableObject(VariableName, VariableValue)
140 Возвращает false
```

<a id="sym-1272267"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableObjectArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 143 · function

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableObjectArray(UObject * Asset,FName VariableName,const TArray<UObject * > & VariableArrayValue)
```

AST · строки 143–150

```
145 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
147   Возвращает DataflowInterface->GetDataflowInstance().GetVariableOverrides().OverrideVariableObjectArray(VariableName, VariableArrayValue)
149 Возвращает false
```

<a id="sym-1272268"></a>

## UDataflowBlueprintLibrary::GetDataflowVariableList

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowBlueprintLibrary.cpp, строка 154 · function

```
TArray<FDataflowVariable> UDataflowBlueprintLibrary::GetDataflowVariableList(UObject * Asset)
```

AST · строки 154–254

```
156 Объявляет — TArray<FDataflowVariable> PropArray;
157 Если (IDataflowInstanceInterface* DataflowInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(Asset))
159   Объявляет — FInstancedPropertyBag& AssetBag = DataflowInterface->GetDataflowInstance().GetVariableOverrides().GetVariables();
160   Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = AssetBag.GetPropertyBagStruct()->GetPropertyDescs();
161   Перебор — for (FPropertyBagPropertyDesc desc : Descs)
163     Объявляет — FDataflowVariable NewPropVar;
164     Записывает в NewPropVar.VariableName значение desc.Name
165     Записывает в NewPropVar.Type значение desc.ValueType
166     Записывает в NewPropVar.ContainerType значение desc.ContainerTypes.GetFirstContainerType()
167     Если (desc.ValueType == EPropertyBagPropertyType::Int64)
169       Объявляет — const TValueOrError<int64, EPropertyBagResult> res = AssetBag.GetValueInt64(desc.Name);
170       Если (res.HasValue())
172         Записывает в NewPropVar.Value значение FString::FromInt(res.GetValue())
173         Вызывает PropArray.Add(NewPropVar)
175       Иначе
177         Объявляет — EPropertyBagResult Err = res.GetError();
178         Вызывает UE_LOGF(LogTemp, Warning, "Could not read int: error code %d", (int32)Err)
181     Иначе
181       Если (desc.ValueType == EPropertyBagPropertyType::Int32)
183         Объявляет — const TValueOrError<int32, EPropertyBagResult> res = AssetBag.GetValueInt32(desc.Name);
184         Если (res.HasValue())
186           Записывает в NewPropVar.Value значение FString::FromInt(res.GetValue())
187           Вызывает PropArray.Add(NewPropVar)
189         Иначе
191           Объявляет — EPropertyBagResult Err = res.GetError();
192           Вызывает UE_LOGF(LogTemp, Warning, "Could not read int: error code %d", (int32)Err)
195       Иначе
195         Если (desc.ValueType == EPropertyBagPropertyType::Float)
197           Объявляет — const TValueOrError<float, EPropertyBagResult> res = AssetBag.GetValueFloat(desc.Name);
198           Если (res.HasValue())
200             Записывает в NewPropVar.Value значение LexToString(res.GetValue())
201             Вызывает PropArray.Add(NewPropVar)
203           Иначе
205             Объявляет — EPropertyBagResult Err = res.GetError();
206             Вызывает UE_LOGF(LogTemp, Warning, "Could not read float: error code %d", (int32)Err)
209         Иначе
209           Если (desc.ValueType == EPropertyBagPropertyType::Double)
211             Объявляет — const TValueOrError<double, EPropertyBagResult> res = AssetBag.GetValueDouble(desc.Name);
212             Если (res.HasValue())
214               Записывает в NewPropVar.Value значение LexToString(res.GetValue())
215               Вызывает PropArray.Add(NewPropVar)
217             Иначе
219               Объявляет — EPropertyBagResult Err = res.GetError();
220               Вызывает UE_LOGF(LogTemp, Warning, "Could not read double: error code %d", (int32)Err)
223           Иначе
223             Если (desc.ValueType == EPropertyBagPropertyType::Object)
225               Объявляет — const TValueOrError<UObject*, EPropertyBagResult> res = AssetBag.GetValueObject(desc.Name, UObject::StaticClass());
226               Если (res.HasValue())
228                 Записывает в NewPropVar.Value значение res.GetValue()->GetOutermost()->GetName()
229                 Вызывает PropArray.Add(NewPropVar)
231               Иначе
233                 Объявляет — EPropertyBagResult Err = res.GetError();
234                 Вызывает UE_LOGF(LogTemp, Warning, "Could not read Object: error code %d", (int32)Err)
237             Иначе
237               Если (desc.ValueType == EPropertyBagPropertyType::Bool)
239                 Объявляет — const TValueOrError<bool, EPropertyBagResult> res = AssetBag.GetValueBool(desc.Name);
240                 Если (res.HasValue())
242                   Записывает в NewPropVar.Value значение LexToString(res.GetValue())
243                   Вызывает PropArray.Add(NewPropVar)
245                 Иначе
247                   Объявляет — EPropertyBagResult Err = res.GetError();
248                   Вызывает UE_LOGF(LogTemp, Warning, "Could not read bool: error code %d", (int32)Err)
253 Возвращает PropArray
```

<a id="sym-1272269"></a>

## FDataflowColorCurveOwner::IsEmpty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 16 · function

```
bool FDataflowColorCurveOwner::IsEmpty() const
```

AST · строки 16–22

```
18 Возвращает (RichCurves[0].IsEmpty() && RichCurves[1].IsEmpty() && RichCurves[2].IsEmpty() && RichCurves[3].IsEmpty())
```

<a id="sym-1272270"></a>

## FDataflowColorCurveOwner::SetColorAtTime

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 24 · function

```
void FDataflowColorCurveOwner::SetColorAtTime(float Time,const FLinearColor & Color,bool bOnlyRBG)
```

AST · строки 24–33

```
26 Вызывает RichCurves[0].AddKey(Time, Color.R)
27 Вызывает RichCurves[1].AddKey(Time, Color.G)
28 Вызывает RichCurves[2].AddKey(Time, Color.B)
29 Если (!bOnlyRBG)
31   Вызывает RichCurves[3].AddKey(Time, Color.A)
```

<a id="sym-1272271"></a>

## FDataflowColorCurveOwner::GetCurves

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 35 · function

```
TArray<FRichCurveEditInfoConst> FDataflowColorCurveOwner::GetCurves() const
```

AST · строки 35–45

```
37 Объявляет — using namespace UE::Dataflow::ColorMap;
39 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
40 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[0], Private::RedCurveName))
41 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[1], Private::GreenCurveName))
42 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[2], Private::BlueCurveName))
43 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[3], Private::AlphaCurveName))
44 Возвращает Curves
```

<a id="sym-1272272"></a>

## FDataflowColorCurveOwner::GetCurves

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 47 · function

```
void FDataflowColorCurveOwner::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 47–55

```
49 Объявляет — using namespace UE::Dataflow::ColorMap;
51 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[0], Private::RedCurveName))
52 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[1], Private::GreenCurveName))
53 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[2], Private::BlueCurveName))
54 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[3], Private::AlphaCurveName))
```

<a id="sym-1272273"></a>

## FDataflowColorCurveOwner::GetCurves

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 57 · function

```
TArray<FRichCurveEditInfo> FDataflowColorCurveOwner::GetCurves()
```

AST · строки 57–67

```
59 Объявляет — using namespace UE::Dataflow::ColorMap;
61 Объявляет — TArray<FRichCurveEditInfo> Curves;
62 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[0], Private::RedCurveName))
63 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[1], Private::GreenCurveName))
64 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[2], Private::BlueCurveName))
65 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[3], Private::AlphaCurveName))
66 Возвращает Curves
```

<a id="sym-1272274"></a>

## FDataflowColorCurveOwner::ModifyOwner

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 69 · function

```
void FDataflowColorCurveOwner::ModifyOwner()
```

AST · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-1272275"></a>

## FDataflowColorCurveOwner::GetOwners

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 72 · function

```
TArray<const UObject * > FDataflowColorCurveOwner::GetOwners() const
```

AST · строки 72–76

```
74 Объявляет — static TArray<const UObject*> EmptyObjectArray;
75 Возвращает EmptyObjectArray
```

<a id="sym-1272276"></a>

## FDataflowColorCurveOwner::MakeTransactional

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 78 · function

```
void FDataflowColorCurveOwner::MakeTransactional()
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1272277"></a>

## FDataflowColorCurveOwner::OnCurveChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 81 · function

```
void FDataflowColorCurveOwner::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 81–92

```
83 Объявляет — TArray<FRichCurve*> ChangedCurves;
84 Перебор — for (const FRichCurveEditInfo& ChangedCurveEditInfo : ChangedCurveEditInfos)
86   Вызывает ChangedCurves.Add((FRichCurve*)ChangedCurveEditInfo.CurveToEdit)
88 Если (ChangedCurves.Num() > 0)
90   Вызывает OnColorCurveChangedDelegate.Broadcast(ChangedCurves)
```

<a id="sym-1272278"></a>

## FDataflowColorCurveOwner::IsLinearColorCurve

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 94 · function

```
bool FDataflowColorCurveOwner::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–97

```
96 Возвращает true
```

<a id="sym-1272279"></a>

## FDataflowColorCurveOwner::GetLinearColorValue

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 99 · function

```
FLinearColor FDataflowColorCurveOwner::GetLinearColorValue(float InTime) const
```

AST · строки 99–106

```
101 Возвращает FLinearColor( RichCurves[0].Eval(InTime), RichCurves[1].Eval(InTime), RichCurves[2].Eval(InTime), RichCurves[3].Eval(InTime))
```

<a id="sym-1272280"></a>

## FDataflowColorCurveOwner::HasAnyAlphaKeys

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 108 · function

```
bool FDataflowColorCurveOwner::HasAnyAlphaKeys() const
```

AST · строки 108–111

```
110 Возвращает RichCurves[3].GetNumKeys() != 0
```

<a id="sym-1272281"></a>

## FDataflowColorCurveOwner::IsValidCurve

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 113 · function

```
bool FDataflowColorCurveOwner::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 113–119

```
115 Возвращает (CurveInfo.CurveToEdit == &RichCurves[0] || CurveInfo.CurveToEdit == &RichCurves[1] || CurveInfo.CurveToEdit == &RichCurves[2] || CurveInfo.CurveToEdit == &RichCurves[3])
```

<a id="sym-1272282"></a>

## FDataflowColorCurveOwner::GetCurveColor

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 121 · function

```
FLinearColor FDataflowColorCurveOwner::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

AST · строки 121–124

```
123 Возвращает FLinearColor::White
```

<a id="sym-1272283"></a>

## FDataflowLinearColorRamp::SetFrom

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 129 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDataflowLinearColorRamp::SetFrom(const FDataflowLinearColorRamp & Other)
```

AST · строки 129–136

```
131 Записывает в RichCurves[0] значение Other.RichCurves[0]
132 Записывает в RichCurves[1] значение Other.RichCurves[1]
133 Записывает в RichCurves[2] значение Other.RichCurves[2]
134 Записывает в RichCurves[3] значение Other.RichCurves[3]
135 Вызывает OnCurveChanged(GetCurves())
```

<a id="sym-1272284"></a>

## FDataflowLinearColorRamp::IsEmpty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 139 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FDataflowLinearColorRamp::IsEmpty() const
```

AST · строки 139–145

```
141 Возвращает (RichCurves[0].IsEmpty() && RichCurves[1].IsEmpty() && RichCurves[2].IsEmpty() && RichCurves[3].IsEmpty())
```

<a id="sym-1272285"></a>

## FDataflowLinearColorRamp::Reset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 147 · function

```
void FDataflowLinearColorRamp::Reset()
```

AST · строки 147–153

```
149 Вызывает RichCurves[0].Reset()
150 Вызывает RichCurves[1].Reset()
151 Вызывает RichCurves[2].Reset()
152 Вызывает RichCurves[3].Reset()
```

<a id="sym-1272286"></a>

## FDataflowLinearColorRamp::SetColorAtTime

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 155 · function

```
void FDataflowLinearColorRamp::SetColorAtTime(float Time,const FLinearColor & Color,bool bOnlyRBG)
```

AST · строки 155–164

```
157 Вызывает RichCurves[0].AddKey(Time, Color.R)
158 Вызывает RichCurves[1].AddKey(Time, Color.G)
159 Вызывает RichCurves[2].AddKey(Time, Color.B)
160 Если (!bOnlyRBG)
162   Вызывает RichCurves[3].AddKey(Time, Color.A)
```

<a id="sym-1272287"></a>

## FDataflowLinearColorRamp::GetCurves

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 166 · function

```
TArray<FRichCurveEditInfoConst> FDataflowLinearColorRamp::GetCurves() const
```

AST · строки 166–176

```
168 Объявляет — using namespace UE::Dataflow::ColorMap;
170 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
171 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[0], Private::RedCurveName))
172 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[1], Private::GreenCurveName))
173 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[2], Private::BlueCurveName))
174 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[3], Private::AlphaCurveName))
175 Возвращает Curves
```

<a id="sym-1272288"></a>

## FDataflowLinearColorRamp::GetCurves

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 178 · function

```
void FDataflowLinearColorRamp::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 178–186

```
180 Объявляет — using namespace UE::Dataflow::ColorMap;
182 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[0], Private::RedCurveName))
183 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[1], Private::GreenCurveName))
184 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[2], Private::BlueCurveName))
185 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[3], Private::AlphaCurveName))
```

<a id="sym-1272289"></a>

## FDataflowLinearColorRamp::GetCurves

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 188 · function

```
TArray<FRichCurveEditInfo> FDataflowLinearColorRamp::GetCurves()
```

AST · строки 188–198

```
190 Объявляет — using namespace UE::Dataflow::ColorMap;
192 Объявляет — TArray<FRichCurveEditInfo> Curves;
193 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[0], Private::RedCurveName))
194 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[1], Private::GreenCurveName))
195 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[2], Private::BlueCurveName))
196 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[3], Private::AlphaCurveName))
197 Возвращает Curves
```

<a id="sym-1272290"></a>

## FDataflowLinearColorRamp::ModifyOwner

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 200 · function

```
void FDataflowLinearColorRamp::ModifyOwner()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-1272291"></a>

## FDataflowLinearColorRamp::GetOwners

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 204 · function

```
TArray<const UObject * > FDataflowLinearColorRamp::GetOwners() const
```

AST · строки 204–208

```
206 Объявляет — static TArray<const UObject*> EmptyObjectArray;
207 Возвращает EmptyObjectArray
```

<a id="sym-1272292"></a>

## FDataflowLinearColorRamp::MakeTransactional

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 210 · function

```
void FDataflowLinearColorRamp::MakeTransactional()
```

AST · строки 210–212

```
211 Пустое тело функции.
```

<a id="sym-1272293"></a>

## FDataflowLinearColorRamp::OnCurveChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 214 · function

```
void FDataflowLinearColorRamp::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 214–225

```
216 Объявляет — TArray<FRichCurve*> ChangedCurves;
217 Перебор — for (const FRichCurveEditInfo& ChangedCurveEditInfo : ChangedCurveEditInfos)
219   Вызывает ChangedCurves.Add((FRichCurve*)ChangedCurveEditInfo.CurveToEdit)
221 Если (ChangedCurves.Num() > 0)
223   Вызывает OnColorCurveChangedDelegate.Broadcast(ChangedCurves)
```

<a id="sym-1272294"></a>

## FDataflowLinearColorRamp::IsLinearColorCurve

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 227 · function

```
bool FDataflowLinearColorRamp::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 227–230

```
229 Возвращает true
```

<a id="sym-1272295"></a>

## FDataflowLinearColorRamp::GetLinearColorValue

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 232 · function

```
FLinearColor FDataflowLinearColorRamp::GetLinearColorValue(float InTime) const
```

AST · строки 232–239

```
234 Возвращает FLinearColor( RichCurves[0].Eval(InTime), RichCurves[1].Eval(InTime), RichCurves[2].Eval(InTime), RichCurves[3].Eval(InTime))
```

<a id="sym-1272296"></a>

## FDataflowLinearColorRamp::HasAnyAlphaKeys

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 241 · function

```
bool FDataflowLinearColorRamp::HasAnyAlphaKeys() const
```

AST · строки 241–244

```
243 Возвращает RichCurves[3].GetNumKeys() != 0
```

<a id="sym-1272297"></a>

## FDataflowLinearColorRamp::IsValidCurve

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 246 · function

```
bool FDataflowLinearColorRamp::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 246–252

```
248 Возвращает (CurveInfo.CurveToEdit == &RichCurves[0] || CurveInfo.CurveToEdit == &RichCurves[1] || CurveInfo.CurveToEdit == &RichCurves[2] || CurveInfo.CurveToEdit == &RichCurves[3])
```

<a id="sym-1272298"></a>

## FDataflowLinearColorRamp::GetCurveColor

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowColorRamp.cpp, строка 254 · function

```
FLinearColor FDataflowLinearColorRamp::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

AST · строки 254–257

```
256 Возвращает FLinearColor::White
```

<a id="sym-1272299"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowCompiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1272300"></a>

## UE::Dataflow::Private::FNodeSequence::Build

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 28 · prototype

```
void UE::Dataflow::Private::FNodeSequence::Build(FConstNodeRef StartNode)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272320)

<a id="sym-1272301"></a>

## UE::Dataflow::Private::FNodeSequence::GetNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 30 · function

```
const TArray<FConstNodeRef> & UE::Dataflow::Private::FNodeSequence::GetNodes() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Nodes
```

<a id="sym-1272302"></a>

## UE::Dataflow::Private::FNodeSequence::GetDownstreamNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 31 · function

```
const TArray<FConstNodeRef> & UE::Dataflow::Private::FNodeSequence::GetDownstreamNodes() const
```

Границы Ctags · строки 31–31

```
31 Возвращает DownstreamNodes
```

<a id="sym-1272303"></a>

## UE::Dataflow::Private::FNodeSequence::IsEmpty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 33 · function

```
bool UE::Dataflow::Private::FNodeSequence::IsEmpty() const
```

Возвращает результат Nodes.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Nodes.IsEmpty()
```

<a id="sym-1272304"></a>

## UE::Dataflow::Private::FNodeSequence::HasTerminalNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 38 · function

```
bool UE::Dataflow::Private::FNodeSequence::HasTerminalNode() const
```

AST · строки 38–48

```
40 Перебор — for (const FConstNodeRef& Node : Nodes)
42   Если (Node->IsTerminal())
44     Возвращает true
47 Возвращает false
```

<a id="sym-1272305"></a>

## UE::Dataflow::Private::FNodeSequence::IsDeadEnd

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 50 · function

```
bool UE::Dataflow::Private::FNodeSequence::IsDeadEnd() const
```

AST · строки 50–53

```
52 Возвращает (DownstreamNodes.IsEmpty() && !HasTerminalNode())
```

<a id="sym-1272306"></a>

## UE::Dataflow::Private::FNodeSequence::AddDependency

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 55 · function

```
void UE::Dataflow::Private::FNodeSequence::AddDependency(FNodeSequenceRef UpstreamSequence,FNodeSequenceRef DownstreamSequence)
```

AST · строки 55–65

```
57 Если (ensure(!UpstreamSequence->IsEmpty() && !DownstreamSequence->IsEmpty()))
59   Вызывает UpstreamSequence->AddDownstreamDependency(DownstreamSequence)
60   Вызывает DownstreamSequence->AddUpstreamDependency(UpstreamSequence)
62   Объявляет — FConstNodeRef DownstreamNode = DownstreamSequence->GetNodes()[0];
63   Вызывает ensure(UpstreamSequence->GetDownstreamNodes().Contains(DownstreamNode))
```

<a id="sym-1272307"></a>

## UE::Dataflow::Private::FNodeSequence::CutFromUpstream

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 67 · function

```
void UE::Dataflow::Private::FNodeSequence::CutFromUpstream(FNodeSequenceRef SequenceToCut)
```

AST · строки 67–75

```
69 Вызывает SequenceToCut->Log(TEXT("CutFromUpstream"))
70 Перебор — for (FNodeSequenceRef UpstreamSequence : SequenceToCut->GetUpstreamDependencies())
72   Вызывает UpstreamSequence->RemoveDownstreamDependency(SequenceToCut)
74 Вызывает SequenceToCut->ClearUpstreamDependencies()
```

<a id="sym-1272308"></a>

## UE::Dataflow::Private::FNodeSequence::GetExecutionIndex

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 77 · function

```
int32 UE::Dataflow::Private::FNodeSequence::GetExecutionIndex() const
```

AST · строки 77–80

```
79 Возвращает ExecutionIndex
```

<a id="sym-1272309"></a>

## UE::Dataflow::Private::FNodeSequence::InitExecutionIndex

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 82 · function

```
void UE::Dataflow::Private::FNodeSequence::InitExecutionIndex(int32 Value)
```

AST · строки 82–89

```
84 Записывает в ExecutionIndex значение FMath::Max(ExecutionIndex, Value)
85 Перебор — for (FNodeSequenceRef DownstreamSequence : DownstreamDependencies)
87   Вызывает DownstreamSequence->InitExecutionIndex(ExecutionIndex + 1)
```

<a id="sym-1272310"></a>

## UE::Dataflow::Private::FNodeSequence::SetTaskIndex

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 91 · function

```
void UE::Dataflow::Private::FNodeSequence::SetTaskIndex(int32 Index)
```

Выполняет присваивание TaskIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в TaskIndex значение Index
```

<a id="sym-1272311"></a>

## UE::Dataflow::Private::FNodeSequence::GetTaskIndex

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 92 · function

```
int32 UE::Dataflow::Private::FNodeSequence::GetTaskIndex() const
```

AST · строки 92–92

```
92 Возвращает TaskIndex
```

<a id="sym-1272312"></a>

## UE::Dataflow::Private::FNodeSequence::AddToCompiledGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 94 · function

```
void UE::Dataflow::Private::FNodeSequence::AddToCompiledGraph(FCompiledGraph & OutCompiledGraph)
```

AST · строки 94–119

```
96 Вызывает Log(TEXT("AddToCompiledGraph"))
97 Объявляет — const int32 NewTaskIndex = OutCompiledGraph.StartTask();
99 Объявляет — TArray<FConstNodeRef> UpstreamNodes;
100 Объявляет — TArray<FGuid> UpstreamNodeIds;
101 Перебор — for (FConstNodeRef Node : Nodes)
103   Вызывает FCompiler::FindUpstreamNodes(Node, UpstreamNodes)
104   Вызывает UpstreamNodeIds.Reset(UpstreamNodes.Num())
105   Перебор — for (const FConstNodeRef& UpstreamNode : UpstreamNodes)
107     Вызывает UpstreamNodeIds.Add(UpstreamNode->GetGuid())
109   Вызывает OutCompiledGraph.AddNode(Node->GetGuid(), UpstreamNodeIds, Node->IsTerminal())
112 Перебор — for (FNodeSequenceRef Dependency : UpstreamDependencies)
114   Вызывает OutCompiledGraph.AddDependency(Dependency->GetTaskIndex())
117 Вызывает OutCompiledGraph.EndTask()
118 Вызывает ensure(NewTaskIndex == GetTaskIndex())
```

<a id="sym-1272313"></a>

## UE::Dataflow::Private::FNodeSequence::AddDownstreamDependency

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 121 · function

```
void UE::Dataflow::Private::FNodeSequence::AddDownstreamDependency(FNodeSequenceRef DownstreamSequence)
```

Передаёт управление DownstreamDependencies.AddUnique с аргументами DownstreamSequence. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает DownstreamDependencies.AddUnique(DownstreamSequence)
```

<a id="sym-1272314"></a>

## UE::Dataflow::Private::FNodeSequence::AddUpstreamDependency

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 126 · function

```
void UE::Dataflow::Private::FNodeSequence::AddUpstreamDependency(FNodeSequenceRef UpstreamSequence)
```

Передаёт управление UpstreamDependencies.AddUnique с аргументами UpstreamSequence. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает UpstreamDependencies.AddUnique(UpstreamSequence)
```

<a id="sym-1272315"></a>

## UE::Dataflow::Private::FNodeSequence::RemoveDownstreamDependency

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 131 · function

```
void UE::Dataflow::Private::FNodeSequence::RemoveDownstreamDependency(FNodeSequenceRef DownStreamSequence)
```

AST · строки 131–139

```
133 Вызывает DownstreamDependencies.Remove(DownStreamSequence)
134 Объявляет — const TArray<FConstNodeRef>& DownStreamSequenceNodes = DownStreamSequence->GetNodes();
135 Если (DownStreamSequenceNodes.Num() > 0)
137   Вызывает DownstreamNodes.Remove(DownStreamSequenceNodes[0])
```

<a id="sym-1272316"></a>

## UE::Dataflow::Private::FNodeSequence::GetUpstreamDependencies

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 141 · function

```
const TArray<FNodeSequenceRef> & UE::Dataflow::Private::FNodeSequence::GetUpstreamDependencies()
```

Границы Ctags · строки 141–144

```
143 Возвращает UpstreamDependencies
```

<a id="sym-1272317"></a>

## UE::Dataflow::Private::FNodeSequence::GetDownstreamDependencies

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 146 · function

```
const TArray<FNodeSequenceRef> & UE::Dataflow::Private::FNodeSequence::GetDownstreamDependencies()
```

Границы Ctags · строки 146–149

```
148 Возвращает DownstreamDependencies
```

<a id="sym-1272318"></a>

## UE::Dataflow::Private::FNodeSequence::ClearUpstreamDependencies

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 151 · function

```
void UE::Dataflow::Private::FNodeSequence::ClearUpstreamDependencies()
```

Передаёт управление UpstreamDependencies.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает UpstreamDependencies.Reset()
```

<a id="sym-1272319"></a>

## UE::Dataflow::Private::FNodeSequence::Log

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 156 · function

```
void UE::Dataflow::Private::FNodeSequence::Log(const TCHAR * Message) const
```

AST · строки 156–168

```
158 Если (UE_LOG_ACTIVE(LogDataflowCompiler, Verbose))
160   Объявляет — TStringBuilder<256> NodeList;
161   Перебор — for (const FConstNodeRef& Node : Nodes)
163     Вызывает NodeList.Append(Node->GetName().ToString())
164     Вызывает NodeList.Append(", ")
166   Вызывает UE_LOGF(LogDataflowCompiler, Verbose, "%ls - [%p] - nodes:[%ls]", Message, this, *NodeList)
```

<a id="sym-1272320"></a>

## UE::Dataflow::Private::FNodeSequence::Build

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 179 · function

```
void UE::Dataflow::Private::FNodeSequence::Build(FConstNodeRef StartNode)
```

AST · строки 179–220

```
181 Вызывает Nodes.Reset()
182 Вызывает DownstreamNodes.Reset()
184 Вызывает Nodes.Add(StartNode)
186 Объявляет — TArray<FConstNodeRef> UpstreamNodes;
188 Объявляет — FConstNodePtr NodeToProcess = StartNode;
189 Цикл с условием — while (NodeToProcess)
192   Вызывает FCompiler::FindDownstreamNodes(NodeToProcess.ToSharedRef(), DownstreamNodes)
195   Если (NodeToProcess->IsTerminal())
197     Выходит из ближайшего цикла или switch — break;
201   Если (DownstreamNodes.Num() != 1)
204     Выходит из ближайшего цикла или switch — break;
208   Вызывает FCompiler::FindUpstreamNodes(DownstreamNodes[0], UpstreamNodes)
209   Если (UpstreamNodes.Num() != 1 || UpstreamNodes[0] != NodeToProcess)
212     Выходит из ближайшего цикла или switch — break;
215   Вызывает Nodes.Add(DownstreamNodes[0])
216   Записывает в NodeToProcess значение Nodes.Last()
217   Вызывает DownstreamNodes.Reset()
219 Вызывает Log(TEXT("Built"))
```

<a id="sym-1272321"></a>

## UE::Dataflow::FCompilerResults::Succedded

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 225 · function

```
bool UE::Dataflow::FCompilerResults::Succedded() const
```

Результат определяет оператор == для левого операнда NumErrors и правого операнда 0.

AST · строки 225–228

```
227 Возвращает NumErrors == 0
```

<a id="sym-1272322"></a>

## UE::Dataflow::FCompilerResults::Failed

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 230 · function

```
bool UE::Dataflow::FCompilerResults::Failed() const
```

Результат определяет оператор > для левого операнда NumErrors и правого операнда 0.

AST · строки 230–233

```
232 Возвращает NumErrors > 0
```

<a id="sym-1272323"></a>

## UE::Dataflow::FCompilerResults::AddMessage

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 235 · function

```
void UE::Dataflow::FCompilerResults::AddMessage(EMessageSeverity::Type InSeverity,const FGuid & InNode,const FGuid & InOutput,const FText & Text)
```

AST · строки 235–253

```
237 Если (InSeverity == EMessageSeverity::Error)
239   Операция — NumErrors++
241 Иначе
241   Если (InSeverity == EMessageSeverity::Warning)
243     Операция — NumWarnings++
245 Вызывает Messages.Emplace( FCompilerMessage { .Severity = InSeverity, .Node = InNode, .Output = InOutput, .Text = Text, })
```

<a id="sym-1272324"></a>

## UE::Dataflow::FCompiler::Compile

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 261 · function

```
bool UE::Dataflow::FCompiler::Compile(const FCompilerParameters & Params,FCompilerResults & Results)
```

AST · строки 261–300

```
263 Объявляет — static FGuid NoGuid;
265 Вызывает UE_LOGF(LogDataflowCompiler, Verbose, "Dataflow Compiler - START")
267 Объявляет — const double StartCompilationTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
270 Объявляет — TStrongObjectPtr<const UDataflow> DataflowObject = Params.DataflowObjectToCompile.Pin();
271 Если (DataflowObject)
273   Вызывает UE_LOGF(LogDataflowCompiler, Verbose, "Dataflow Compiler - Asset [%ls]", *DataflowObject->GetFName().ToString())
275   Объявляет — TArray<FConstNodeRef> NodesInGraph;
278   Вызывает CompileGraph(*DataflowObject, Params, Results)
281   Перебор — for (const UDataflowSubGraph* SubGraph : DataflowObject->GetSubGraphs())
283     Если (SubGraph)
285       Вызывает CompileGraph(*SubGraph, Params, Results)
289 Иначе
291   Вызывает Results.AddMessage(EMessageSeverity::Error, NoGuid, NoGuid, LOCTEXT("NullDataflowObject", "Dataflow object is null"))
294 Объявляет — const double EndCompilationTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
295 Записывает в Results.CompilationTimeMs значение (EndCompilationTimeMs - StartCompilationTimeMs)
297 Вызывает UE_LOGF(LogDataflowCompiler, Verbose, "Dataflow Compiler - END - time=%.3fms", (float)Results.CompilationTimeMs)
299 Возвращает Results.Succedded()
```

<a id="sym-1272325"></a>

## UE::Dataflow::FCompiler::CompileGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 302 · function

```
bool UE::Dataflow::FCompiler::CompileGraph(const UEdGraph & GraphObject,const FCompilerParameters & Params,FCompilerResults & Results)
```

AST · строки 302–414

```
304 Объявляет — const UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(&GraphObject);
305 Если (!Dataflow || !Dataflow->Dataflow.IsValid())
307   Возвращает false
311 Объявляет — TSharedRef<FCompiledGraph> CompiledGraph = MakeShared<FCompiledGraph>(Dataflow->Dataflow.ToSharedRef());
312 Вызывает Results.AddCompiledGraph(&GraphObject, CompiledGraph)
315 Объявляет — TArray<FConstNodeRef> StartNodes;
316 Вызывает FindStartNodes(GraphObject, StartNodes)
318 Объявляет — TArray<FConstNodeRef> NodeToProcess;
319 Вызывает NodeToProcess.Append(StartNodes)
321 Объявляет — TMap<FConstNodeRef, Private::FNodeSequenceRef> NodeSequencesByStartNode;
324 Цикл с условием — while (NodeToProcess.Num() > 0)
326   Объявляет — FConstNodeRef StartNode = NodeToProcess.Pop();
327   Если (ensure(!NodeSequencesByStartNode.Contains(StartNode)))
329     Объявляет — Private::FNodeSequenceRef NodeSequence = MakeShared<Private::FNodeSequence>();
330     Вызывает NodeSequence->Build(StartNode)
331     Вызывает NodeSequencesByStartNode.Add(StartNode, NodeSequence)
333     Перебор — for (FConstNodeRef DownstreamNode : NodeSequence->GetDownstreamNodes())
335       Если (!NodeSequencesByStartNode.Contains(DownstreamNode))
337         Вызывает NodeToProcess.AddUnique(DownstreamNode)
343 Объявляет — const Private::FNodeSequenceRef EmptyNodeSequence = MakeShared<Private::FNodeSequence>();
346 Перебор — for (const TPair<FConstNodeRef, Private::FNodeSequenceRef>& NodeSequenceByStartNode : NodeSequencesByStartNode)
348   Объявляет — const Private::FNodeSequenceRef UpstreamNodeSequence = NodeSequenceByStartNode.Value;
349   Объявляет — const TArray<FConstNodeRef>& DownstreamNodes = UpstreamNodeSequence->GetDownstreamNodes();
350   Перебор — for (FConstNodeRef DownstreamNode: DownstreamNodes)
352     Объявляет — const Private::FNodeSequenceRef DownstreamNodeSequence = NodeSequencesByStartNode.FindRef(DownstreamNode, EmptyNodeSequence);
353     Если (!DownstreamNodeSequence->IsEmpty())
355       Вызывает Private::FNodeSequence::AddDependency(UpstreamNodeSequence, DownstreamNodeSequence)
362 Если (Params.bRemoveDeadEnds)
364   Объявляет — TArray<TPair<FConstNodeRef, Private::FNodeSequenceRef>> SequencesToProcess = NodeSequencesByStartNode.Array();
365   Цикл с условием — while (SequencesToProcess.Num() > 0)
367     Объявляет — TPair<FConstNodeRef, Private::FNodeSequenceRef> SequenceToProcess = SequencesToProcess.Pop();
368     Если (SequenceToProcess.Value->IsDeadEnd())
371       Перебор — for (Private::FNodeSequenceRef UpstreamSequence : SequenceToProcess.Value->GetUpstreamDependencies())
373         Объявляет — TArray<FConstNodeRef> UpstreamNodes = UpstreamSequence->GetNodes();
374         Если (UpstreamNodes.Num())
376           Объявляет — TPair<FConstNodeRef, Private::FNodeSequenceRef> SequenceToAdd{ UpstreamNodes[0], UpstreamSequence };
377           Если (!SequencesToProcess.Contains(SequenceToAdd))
379             Вызывает SequencesToProcess.Push(SequenceToAdd)
383       Вызывает Private::FNodeSequence::CutFromUpstream(SequenceToProcess.Value)
384       Вызывает NodeSequencesByStartNode.Remove(SequenceToProcess.Key)
390 Объявляет — TArray<Private::FNodeSequenceRef> SortedSequencesByDependencies;
391 Вызывает NodeSequencesByStartNode.GenerateValueArray(SortedSequencesByDependencies)
393 Перебор — for (Private::FNodeSequenceRef Sequence : SortedSequencesByDependencies)
395   Вызывает Sequence->InitExecutionIndex(0)
398 Вызывает Algo::Sort(SortedSequencesByDependencies, [](const Private::FNodeSequenceRef& A, const Private::FNodeSequenceRef& B) -> bool { return (A->GetExecutionIndex() < B->GetExecutionIndex()); })
404 Цикл — for (int32 TaskIndex = 0; TaskIndex < SortedSequencesByDependencies.Num(); ++TaskIndex)
406   Вызывает SortedSequencesByDependencies[TaskIndex]->SetTaskIndex(TaskIndex)
408 Перебор — for (Private::FNodeSequenceRef Sequence : SortedSequencesByDependencies)
410   Вызывает Sequence->AddToCompiledGraph(*CompiledGraph)
413 Возвращает Results.Succedded()
```

<a id="sym-1272326"></a>

## UE::Dataflow::FCompiler::CompileGraph::__anon8c2e27270102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 400 · function

```
bool UE::Dataflow::FCompiler::CompileGraph::__anon8c2e27270102(const Private::FNodeSequenceRef& A, const Private::FNodeSequenceRef& B)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — []
401 Возвращает (A->GetExecutionIndex() < B->GetExecutionIndex())
```

<a id="sym-1272327"></a>

## UE::Dataflow::FCompiler::FindStartNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 416 · function

```
void UE::Dataflow::FCompiler::FindStartNodes(const UEdGraph & GraphObject,TArray<FConstNodeRef> & OutStartNodes)
```

AST · строки 416–441

```
418 Вызывает OutStartNodes.Reset()
419 Перебор — for (const UEdGraphNode* EdNode : GraphObject.Nodes)
421   Если (const UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
423     Если (TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
425       Объявляет — bool bHasAnyInputConnected = false;
426       Перебор — for (const FDataflowInput* Input : DataflowNode->GetInputs())
428         Если (Input && Input->IsConnected())
430           Записывает в bHasAnyInputConnected значение true
431           Выходит из ближайшего цикла или switch — break;
434       Если (!bHasAnyInputConnected)
436         Вызывает OutStartNodes.Add(DataflowNode.ToSharedRef())
```

<a id="sym-1272328"></a>

## UE::Dataflow::FCompiler::FindDownstreamNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 443 · function

```
void UE::Dataflow::FCompiler::FindDownstreamNodes(const FConstNodeRef & Node,TArray<FConstNodeRef> & OutDownstreamNodes)
```

AST · строки 443–459

```
445 Вызывает OutDownstreamNodes.Reset()
446 Перебор — for (const FDataflowOutput* Output : Node->GetOutputs())
448   Если (Output && Output->IsConnected())
450     Перебор — for (const FDataflowInput* Input : Output->GetConnections())
452       Если (Input && Input->GetOwningNode())
454         Вызывает OutDownstreamNodes.AddUnique(Input->GetOwningNode()->AsShared())
```

<a id="sym-1272329"></a>

## UE::Dataflow::FCompiler::FindUpstreamNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.cpp, строка 461 · function

```
void UE::Dataflow::FCompiler::FindUpstreamNodes(const FConstNodeRef & Node,TArray<FConstNodeRef> & OutUpstreamNodes)
```

AST · строки 461–477

```
463 Вызывает OutUpstreamNodes.Reset()
464 Перебор — for (const FDataflowInput* Input : Node->GetInputs())
466   Если (Input && Input->IsConnected())
468     Если (const FDataflowOutput* Output = Input->GetConnection())
470       Если (Output && Output->GetOwningNode())
472         Вызывает OutUpstreamNodes.AddUnique(Output->GetOwningNode()->AsShared())
```

<a id="sym-1272330"></a>

## UE::Dataflow::FCompilerResults::Succedded

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 45 · prototype

```
bool UE::Dataflow::FCompilerResults::Succedded() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272321)

<a id="sym-1272331"></a>

## UE::Dataflow::FCompilerResults::Failed

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 46 · prototype

```
bool UE::Dataflow::FCompilerResults::Failed() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272322)

<a id="sym-1272332"></a>

## UE::Dataflow::FCompilerResults::AddMessage

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 48 · prototype

```
void UE::Dataflow::FCompilerResults::AddMessage(EMessageSeverity::Type InSeverity,const FGuid & InNode,const FGuid & InOutput,const FText & Text)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272323)

<a id="sym-1272333"></a>

## UE::Dataflow::FCompilerResults::AddCompiledGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 50 · function

```
void UE::Dataflow::FCompilerResults::AddCompiledGraph(const UObject * GraphObject,TSharedRef<FCompiledGraph> CompiledGraph)
```

AST · строки 50–54

```
52 Вызывает ensure(!CompiledGraphs.Contains(GraphObject))
53 Вызывает CompiledGraphs.Add(GraphObject, CompiledGraph)
```

<a id="sym-1272334"></a>

## UE::Dataflow::FCompilerResults::GetCompiledGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 56 · function

```
TSharedPtr<const FCompiledGraph> UE::Dataflow::FCompilerResults::GetCompiledGraph(const UObject * GraphObject) const
```

AST · строки 56–60

```
58 Объявляет — const TSharedRef<FCompiledGraph>* CompiledGraphPtr = CompiledGraphs.Find(GraphObject);
59 Возвращает CompiledGraphPtr ? CompiledGraphPtr->ToSharedPtr() : TSharedPtr<const FCompiledGraph>()
```

<a id="sym-1272335"></a>

## UE::Dataflow::FCompilerResults::GetCompiledGraphs

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 62 · function

```
const TMap<const UObject *,TSharedRef<FCompiledGraph>> UE::Dataflow::FCompilerResults::GetCompiledGraphs() const
```

AST · строки 62–62

```
62 Возвращает CompiledGraphs
```

<a id="sym-1272336"></a>

## UE::Dataflow::FCompilerResults::GetCompilationTimeMs

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 64 · function

```
double UE::Dataflow::FCompilerResults::GetCompilationTimeMs() const
```

AST · строки 64–64

```
64 Возвращает CompilationTimeMs
```

<a id="sym-1272337"></a>

## UE::Dataflow::FCompiler::Compile

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 79 · prototype

```
bool UE::Dataflow::FCompiler::Compile(const FCompilerParameters & Params,FCompilerResults & Results)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272324)

<a id="sym-1272338"></a>

## UE::Dataflow::FCompiler::CompileGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 81 · prototype

```
bool UE::Dataflow::FCompiler::CompileGraph(const UEdGraph & GraphObject,const FCompilerParameters & Params,FCompilerResults & Results)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272325)

<a id="sym-1272339"></a>

## UE::Dataflow::FCompiler::FindStartNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 82 · prototype

```
void UE::Dataflow::FCompiler::FindStartNodes(const UEdGraph & GraphObject,TArray<FConstNodeRef> & OutStartNodes)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272327)

<a id="sym-1272340"></a>

## UE::Dataflow::FCompiler::FindDownstreamNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 83 · prototype

```
void UE::Dataflow::FCompiler::FindDownstreamNodes(const FConstNodeRef & Node,TArray<FConstNodeRef> & OutDownstreamNodes)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272328)

<a id="sym-1272341"></a>

## UE::Dataflow::FCompiler::FindUpstreamNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowCompiler.h, строка 84 · prototype

```
void UE::Dataflow::FCompiler::FindUpstreamNodes(const FConstNodeRef & Node,TArray<FConstNodeRef> & OutUpstreamNodes)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272329)

<a id="sym-1272342"></a>

## UE::DataflowContextHelpers::BindContextToGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 34 · function

```
bool UE::DataflowContextHelpers::BindContextToGraph(TObjectPtr<UObject> & Asset,UDataflow * DataflowAsset)
```

AST · строки 34–80

```
36 Объявляет — using namespace UE::Dataflow;
38 Объявляет — TSharedPtr<FGraph> Dataflow = DataflowAsset->GetDataflow();
39 Если (!Dataflow)
39   Возвращает false
41 Объявляет — UDataflowBaseContent* BaseContent = Cast< UDataflowBaseContent>(Asset.Get());
42 Если (!BaseContent)
42   Возвращает false
44 Объявляет — TSharedPtr<FEngineContext>& Context = BaseContent->GetDataflowContext();
45 Если (!Context)
45   Возвращает false
47 Объявляет — TSet<FContextCacheKey> Keys;
47 Вызывает Context->GetKeys(Keys)
48 Перебор — for (FContextCacheKey Key : Keys)
50   Объявляет — bool bValidKey = false;
52   Если (const TUniquePtr<FContextCacheElementBase>* Data = Context->GetBaseData(Key))
54     Если ((*Data) && !(*Data)->GetProperty())
56       Если (TSharedPtr<FDataflowNode> Node = Dataflow->FindBaseNode((*Data)->GetNodeGuid()))
58         Если (FDataflowOutput* Output = Node->FindOutput(Key))
60           Если (const FProperty* Property = Output->GetProperty())
62             Вызывает (*Data)->SetProperty(Property)
63             Записывает в bValidKey значение true
68     Иначе
70       Записывает в bValidKey значение true
74   Если (!bValidKey)
76     Возвращает false
79 Возвращает true
```

<a id="sym-1272343"></a>

## UE::DataflowContextHelpers::ValidateCachedNodeHash

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 89 · function

```
bool UE::DataflowContextHelpers::ValidateCachedNodeHash(TObjectPtr<UObject> & Asset,UDataflow * DataflowAsset)
```

AST · строки 89–127

```
91 Объявляет — using namespace UE::Dataflow;
93 Объявляет — TSharedPtr<FGraph> Dataflow = DataflowAsset->GetDataflow();
94 Если (!Dataflow)
94   Возвращает false
96 Объявляет — UDataflowBaseContent* BaseContent = Cast< UDataflowBaseContent>(Asset.Get());
97 Если (!BaseContent)
97   Возвращает false
99 Объявляет — TSharedPtr<FEngineContext>& Context = BaseContent->GetDataflowContext();
100 Если (!Context)
100   Возвращает false
102 Объявляет — TSet<FContextCacheKey> Keys;
102 Вызывает Context->GetKeys(Keys)
103 Перебор — for (FContextCacheKey Key : Keys)
105   Объявляет — bool bValidKey = false;
106   Если (const TUniquePtr<FContextCacheElementBase>* Data = Context->GetBaseData(Key))
108     Если (!(*Data))
108       Возвращает false
109     Если (!(*Data)->GetProperty())
109       Возвращает false
110     Если (TSharedPtr<FDataflowNode> Node = Dataflow->FindBaseNode((*Data)->GetNodeGuid()))
112       Если ((*Data)->GetNodeHash() != Node->GetValueHash())
114         Возвращает false
116       Записывает в bValidKey значение true
119   Если (!bValidKey)
121     Возвращает false
126 Возвращает true
```

<a id="sym-1272344"></a>

## UE::DataflowContextHelpers::ResetCacheTimestamp

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 129 · function

```
bool UE::DataflowContextHelpers::ResetCacheTimestamp(TObjectPtr<UObject> & Asset,UDataflow * DataflowAsset)
```

AST · строки 129–161

```
131 Объявляет — using namespace UE::Dataflow;
133 Объявляет — UDataflowBaseContent* BaseContent = Cast< UDataflowBaseContent>(Asset.Get());
134 Если (!BaseContent)
134   Возвращает false
135 Если (!BaseContent->GetDataflowContext())
135   Возвращает false
137 Объявляет — UE::Dataflow::FTimestamp NewTimestamp = DataflowAsset->GetRenderingTimestamp().Value + 1;
138 Вызывает BaseContent->SetLastModifiedTimestamp(NewTimestamp, false /*bMakeDirty*/)
140 Объявляет — TSharedPtr<FEngineContext>& Context = BaseContent->GetDataflowContext();
141 Объявляет — TSet<FContextCacheKey> Keys;
141 Вызывает Context->GetKeys(Keys)
142 Перебор — for (FContextCacheKey Key : Keys)
144   Если (const TUniquePtr<FContextCacheElementBase>* Data = Context->GetBaseData(Key))
146     Если (*Data)
148       Вызывает (*Data)->SetTimestamp(NewTimestamp)
150     Иначе
152       Возвращает false
155   Иначе
157     Возвращает false
160 Возвращает true
```

<a id="sym-1272345"></a>

## UE::DataflowContextHelpers::CreateNewDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 168 · function

```
TObjectPtr<T> UE::DataflowContextHelpers::CreateNewDataflowContent(const TObjectPtr<UObject> & ContentOwner)
```

AST · строки 168–237

```
170 Вызывает check(ContentOwner.Get())
171 Объявляет — bool bNeedsNewAsset = true;
172 Объявляет — TObjectPtr<UObject> Asset = nullptr;
174 Объявляет — UDataflow* DataflowAsset = UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(ContentOwner);
175 Если (bDataflowEnableContextCaching)
177   Объявляет — UClass* DataflowClass = T::StaticClass();
179   Объявляет — const FString AssetPackageName = ContentOwner->GetOutermost()->GetName();
180   Объявляет — const FString AssetDefaultPath = FPackageName::GetLongPackagePath(AssetPackageName);
182   Объявляет — FString PackageName = FString::Printf(TEXT("%s/Cache/Dataflow/DataflowContext_%s"), *AssetDefaultPath, *ContentOwner.GetName());
183   Если (DataflowAsset)
185     Записывает в PackageName значение FString::Printf(TEXT("%s_%s"), *PackageName, *DataflowAsset->GetName())
188   Объявляет — UPackage* Package = FindPackage(nullptr, *PackageName);
189   Если (!Package)
191     Записывает в Package значение CreatePackage(*PackageName)
195   Записывает в Asset значение StaticLoadObject(DataflowClass, Package, *PackageName)
196   Если (Asset && DataflowAsset)
199     Записывает в bNeedsNewAsset значение !BindContextToGraph(Asset, DataflowAsset) || !ValidateCachedNodeHash(Asset, DataflowAsset) || !ResetCacheTimestamp(Asset, DataflowAsset)
205   Если (!Asset || bNeedsNewAsset)
207     Объявляет — const FName AssetName(FPackageName::GetLongPackageAssetName(PackageName));
208     Записывает в Asset значение NewObject<UObject>(Package, DataflowClass, AssetName, RF_Public | RF_Standalone | RF_Transactional)
210     Вызывает Asset->MarkPackageDirty()
212     Если (UDataflowBaseContent* BaseContent = Cast< UDataflowBaseContent>(Asset.Get()))
214       Вызывает BaseContent->SetIsSaved(true)
215       Вызывает BaseContent->SetDataflowOwner(ContentOwner)
216       Вызывает BaseContent->SetDataflowAsset(DataflowAsset)
220 Иначе
222   Записывает в Asset значение NewObject<T>(GetTransientPackage(), T::StaticClass(), NAME_None, RF_Transient)
223   Если (UDataflowBaseContent* BaseContent = Cast< UDataflowBaseContent>(Asset.Get()))
225     Вызывает BaseContent->SetIsSaved(false)
226     Вызывает BaseContent->SetDataflowOwner(ContentOwner)
227     Вызывает BaseContent->SetDataflowAsset(DataflowAsset)
232 Если (UDataflowBaseContent* BaseContent = Cast< UDataflowBaseContent>(Asset.Get()))
234   Вызывает BaseContent->SetDataflowOwner(ContentOwner)
236 Возвращает Cast<T>(Asset.Get())
```

<a id="sym-1272346"></a>

## UE::DataflowContextHelpers::CreateNewDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 239 · prototype

```
TObjectPtr UE::DataflowContextHelpers::CreateNewDataflowContent(const TObjectPtr<UObject> & ContentOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1272347"></a>

## UE::DataflowContextHelpers::CreateNewDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 240 · prototype

```
TObjectPtr UE::DataflowContextHelpers::CreateNewDataflowContent(const TObjectPtr<UObject> & ContentOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1272348"></a>

## IDataflowContentOwner::BuildDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 243 · function

```
TObjectPtr<UDataflowBaseContent> IDataflowContentOwner::BuildDataflowContent()
```

AST · строки 243–252

```
245 Если (TObjectPtr<UDataflowBaseContent> DataflowContent = CreateDataflowContent())
248   Вызывает OnContentOwnerChanged.AddUObject(DataflowContent, &UDataflowBaseContent::UpdateContentDatas)
249   Возвращает DataflowContent
251 Возвращает nullptr
```

<a id="sym-1272349"></a>

## UDataflowBaseContent::SetConstructionDirty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 258 · function

```
void UDataflowBaseContent::SetConstructionDirty(bool InDirty)
```

Выполняет присваивание bIsConstructionDirty из InDirty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в bIsConstructionDirty значение InDirty
```

<a id="sym-1272350"></a>

## UDataflowBaseContent::SetSimulationDirty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 263 · function

```
void UDataflowBaseContent::SetSimulationDirty(bool InDirty)
```

Выполняет присваивание bIsSimulationDirty из InDirty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в bIsSimulationDirty значение InDirty
```

<a id="sym-1272351"></a>

## UDataflowBaseContent::UDataflowBaseContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 268 · function

```
UDataflowBaseContent::UDataflowBaseContent()
```

AST · строки 268–270

```
269 Пустое тело функции.
```

<a id="sym-1272352"></a>

## UDataflowBaseContent::~UDataflowBaseContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 272 · function

```
UDataflowBaseContent::~UDataflowBaseContent()
```

AST · строки 272–276

```
273 Пустое тело функции.
```

<a id="sym-1272353"></a>

## UDataflowBaseContent::UpdateContentDatas

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 278 · function

```
void UDataflowBaseContent::UpdateContentDatas()
```

AST · строки 278–287

```
280 Если (GetDataflowOwner())
282   Если (const IDataflowContentOwner* ContentOwner = Cast<IDataflowContentOwner>(GetDataflowOwner()))
284     Вызывает ContentOwner->WriteDataflowContent(this)
```

<a id="sym-1272354"></a>

## UDataflowBaseContent::SetDataflowOwner

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 289 · function

```
void UDataflowBaseContent::SetDataflowOwner(const TObjectPtr<UObject> & InOwner)
```

AST · строки 289–298

```
291 Если (!DataflowContext)
293   Записывает в DataflowContext значение MakeShared<UE::Dataflow::FEngineContext>(nullptr)
295 Записывает в DataflowContext->Owner значение InOwner
296 Вызывает SetConstructionDirty(true)
297 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272355"></a>

## UDataflowBaseContent::GetDataflowOwner

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 300 · function

```
TObjectPtr<UObject> UDataflowBaseContent::GetDataflowOwner() const
```

Выбирает возвращаемое выражение по условию DataflowContext. При истинном условии вычисляется DataflowContext->Owner, при ложном — nullptr.

AST · строки 300–303

```
302 Возвращает DataflowContext ? DataflowContext->Owner : nullptr
```

<a id="sym-1272356"></a>

## UDataflowBaseContent::SetDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 305 · function

```
void UDataflowBaseContent::SetDataflowAsset(const TObjectPtr<UDataflow> & DataflowAsset)
```

AST · строки 305–314

```
307 Если (!DataflowContext)
309   Записывает в DataflowContext значение MakeShared<UE::Dataflow::FEngineContext>(nullptr)
311 Записывает в DataflowGraph значение DataflowAsset
312 Вызывает SetConstructionDirty(true)
313 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272357"></a>

## UDataflowBaseContent::PostEditChangeProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 318 · function

```
void UDataflowBaseContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 318–326

```
320 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
322 Если (IDataflowContentOwner* ContentOwner = Cast<IDataflowContentOwner>(GetDataflowOwner()))
324   Вызывает ContentOwner->ReadDataflowContent(this)
```

<a id="sym-1272358"></a>

## UDataflowBaseContent::SetLastModifiedTimestamp

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 330 · function

```
void UDataflowBaseContent::SetLastModifiedTimestamp(UE::Dataflow::FTimestamp InTimestamp,bool bMakeDirty)
```

AST · строки 330–345

```
332 Если (InTimestamp.IsInvalid() || LastModifiedTimestamp < InTimestamp)
334   Записывает в LastModifiedTimestamp значение InTimestamp
335   Если (bMakeDirty)
337     Если (GetDataflowAsset() && GetDataflowAsset()->Type == EDataflowType::Construction)
339       Вызывает SetConstructionDirty(true)
340       Вызывает SetSimulationDirty(true)
342     Вызывает MarkPackageDirty()
```

<a id="sym-1272359"></a>

## UDataflowBaseContent::SetDataflowContext

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 347 · function

```
void UDataflowBaseContent::SetDataflowContext(const TSharedPtr<UE::Dataflow::FEngineContext> & InContext)
```

AST · строки 347–353

```
349 Записывает в DataflowContext значение InContext
350 Вызывает SetConstructionDirty(true)
351 Вызывает SetSimulationDirty(true)
352 Вызывает MarkPackageDirty()
```

<a id="sym-1272360"></a>

## UDataflowBaseContent::Serialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 355 · function

```
void UDataflowBaseContent::Serialize(FArchive & Ar)
```

AST · строки 355–365

```
357 Вызывает Super::Serialize(Ar)
358 Операция — Ar << LastModifiedTimestamp
360 Если (!DataflowContext)
362   Записывает в DataflowContext значение MakeShared<UE::Dataflow::FEngineContext>(nullptr)
364 Вызывает DataflowContext->Serialize(Ar)
```

<a id="sym-1272361"></a>

## UDataflowBaseContent::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 367 · function

```
void UDataflowBaseContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 367–376

```
369 Объявляет — UDataflowBaseContent* This = CastChecked<UDataflowBaseContent>(InThis);
370 Если (This->DataflowContext)
372   Вызывает Collector.AddReferencedObject(This->DataflowContext->Owner)
373   Вызывает Collector.AddReferencedObject(This->DataflowGraph)
375 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1272362"></a>

## UDataflowBaseContent::OverrideActorProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 378 · function

```
void UDataflowBaseContent::OverrideActorProperty(const TObjectPtr<AActor> & PreviewActor,TObjectPtr<UObject> PropertyValue,const FName & PropertyName)
```

AST · строки 378–396

```
380 Если (PreviewActor && PropertyValue)
382   Если (const FProperty* DataflowProperty = PreviewActor->GetClass()->FindPropertyByName(PropertyName))
384     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(DataflowProperty))
386       Если (ObjectProperty->PropertyClass == PropertyValue->GetClass())
388         Если (UObject** PropertyObject = DataflowProperty->ContainerPtrToValuePtr<UObject*>(PreviewActor))
390           Записывает в (*PropertyObject) значение PropertyValue
```

<a id="sym-1272363"></a>

## UDataflowBaseContent::SetActorProperties

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 398 · function

```
void UDataflowBaseContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

AST · строки 398–401

```
400 Вызывает OverrideActorProperty(PreviewActor, GetDataflowOwner(), TEXT("DataflowAsset"))
```

<a id="sym-1272364"></a>

## UDataflowSkeletalContent::UDataflowSkeletalContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 407 · function

```
UDataflowSkeletalContent::UDataflowSkeletalContent()
```

AST · строки 407–409

```
407 Инициализирует — : Super()
408 Пустое тело функции.
```

<a id="sym-1272365"></a>

## UDataflowSkeletalContent::SetSkeletalMesh

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 411 · function

```
void UDataflowSkeletalContent::SetSkeletalMesh(const TObjectPtr<USkeletalMesh> & SkeletalMeshAsset,const bool bHideAsset)
```

AST · строки 411–417

```
413 Записывает в SkeletalMesh значение SkeletalMeshAsset
414 Записывает в bHideSkeletalMesh значение bHideAsset
415 Вызывает SetConstructionDirty(true)
416 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272366"></a>

## UDataflowSkeletalContent::SetAnimationAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 419 · function

```
void UDataflowSkeletalContent::SetAnimationAsset(const TObjectPtr<UAnimationAsset> & SkeletalAnimationAsset,const bool bHideAsset)
```

AST · строки 419–425

```
421 Записывает в AnimationAsset значение SkeletalAnimationAsset
422 Записывает в bHideAnimationAsset значение bHideAsset
423 Вызывает SetConstructionDirty(true)
424 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272367"></a>

## UDataflowSkeletalContent::PostEditChangeProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 429 · function

```
void UDataflowSkeletalContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 429–442

```
431 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
433 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSkeletalContent, SkeletalMesh))
435   Вызывает SetSkeletalMesh(SkeletalMesh)
437 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataflowSkeletalContent, AnimationAsset))
439   Вызывает SetAnimationAsset(AnimationAsset)
441 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1272368"></a>

## UDataflowSkeletalContent::CanEditChange

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 444 · function

```
bool UDataflowSkeletalContent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 444–462

```
446 Если (!Super::CanEditChange(InProperty))
448   Возвращает false
451 Объявляет — const FName& Name = InProperty->GetFName();
452 Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, SkeletalMesh))
454   Возвращает bHideSkeletalMesh == false
456 Иначе
456   Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, AnimationAsset))
458     Возвращает bHideAnimationAsset == false
461 Возвращает true
```

<a id="sym-1272369"></a>

## UDataflowSkeletalContent::AddContentObjects

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 466 · function

```
void UDataflowSkeletalContent::AddContentObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddContentObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает Super::AddContentObjects(Collector)
```

<a id="sym-1272370"></a>

## UDataflowSkeletalContent::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 471 · function

```
void UDataflowSkeletalContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 471–477

```
473 Объявляет — UDataflowSkeletalContent* This = CastChecked<UDataflowSkeletalContent>(InThis);
474 Вызывает Collector.AddReferencedObject(This->SkeletalMesh)
475 Вызывает Collector.AddReferencedObject(This->AnimationAsset)
476 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1272371"></a>

## UDataflowSkeletalContent::SetActorProperties

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 479 · function

```
void UDataflowSkeletalContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

AST · строки 479–485

```
481 Вызывает Super::SetActorProperties(PreviewActor)
483 Вызывает OverrideActorProperty(PreviewActor, AnimationAsset, TEXT("AnimationAsset"))
484 Вызывает OverrideActorProperty(PreviewActor, SkeletalMesh, TEXT("SkeletalMesh"))
```

<a id="sym-1272372"></a>

## UDataflowSkeletalContent::ShouldFilterAnimation

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContent.cpp, строка 488 · function

```
bool UDataflowSkeletalContent::ShouldFilterAnimation(const FAssetData & AssetData) const
```

AST · строки 488–498

```
490 Если (!SkeletalMesh || !SkeletalMesh->GetSkeleton() || !bListCompatibleAnimationsOnly)
492   Возвращает false
495 Объявляет — const FString TargetSkeleton = FAssetData(SkeletalMesh->GetSkeleton()).GetExportTextName();
496 Объявляет — const FString AssetSkeleton = AssetData.GetTagValueRef<FString>(TEXT("Skeleton"));
497 Возвращает AssetSkeleton != TargetSkeleton
```

<a id="sym-1272373"></a>

## UDataflowContextObject::EvaluateGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContextObject.cpp, строка 10 · function

```
void UDataflowContextObject::EvaluateGraph(UE::Dataflow::FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 10–21

```
12 Если (DataflowEvaluator)
14   Вызывает DataflowEvaluator->Cancel()
16 Если (DataflowContext)
18   Записывает в DataflowEvaluator значение DataflowContext->EvaluateGraph<UE::Dataflow::FDataflowTaskGraphEvaluator>(OnPostEvaluation)
```

<a id="sym-1272374"></a>

## UDataflowContextObject::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowContextObject.cpp, строка 23 · function

```
void UDataflowContextObject::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 23–28

```
25 Объявляет — UDataflowContextObject* This = CastChecked<UDataflowContextObject>(InThis);
26 Вызывает Collector.AddReferencedObject(This->SelectedNode)
27 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1272375"></a>

## FDataflowDebugDraw::FDataflowDebugDraw

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 10 · function

```
FDataflowDebugDraw::FDataflowDebugDraw(FDataflowDebugRenderSceneProxy * InDebugRenderSceneProxy,IDataflowDebugDrawInterface::FDataflowElementsType & InDataflowElements)
```

AST · строки 10–16

```
10 Инициализирует — : DebugRenderSceneProxy(InDebugRenderSceneProxy), DataflowElements(InDataflowElements)
13 Записывает в DebugRenderSceneProxy->DrawAlpha значение 1
14 Вызывает DebugRenderSceneProxy->ClearAll()
15 Вызывает ResetAllState()
```

<a id="sym-1272376"></a>

## FDataflowDebugDraw::SetColor

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 19 · function

```
void FDataflowDebugDraw::SetColor(const FLinearColor & InColor)
```

AST · строки 19–30

```
21 Записывает в Color значение InColor
22 Если (bTranslucent)
24   Записывает в ColorWithTranslucency значение Color.CopyWithNewOpacity(0.25)
26 Иначе
28   Записывает в ColorWithTranslucency значение Color
```

<a id="sym-1272377"></a>

## FDataflowDebugDraw::SetPointSize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 32 · function

```
void FDataflowDebugDraw::SetPointSize(float InSize)
```

Выполняет присваивание PointSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в PointSize значение InSize
```

<a id="sym-1272378"></a>

## FDataflowDebugDraw::SetLineWidth

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 37 · function

```
void FDataflowDebugDraw::SetLineWidth(double InWidth)
```

Выполняет присваивание LineWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в LineWidth значение InWidth
```

<a id="sym-1272379"></a>

## FDataflowDebugDraw::SetWireframe

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 42 · function

```
void FDataflowDebugDraw::SetWireframe(bool bInWireframe)
```

AST · строки 42–58

```
44 Записывает в bWireframe значение bInWireframe
46 Если (bWireframe && bShaded)
48   Записывает в DrawType значение FDebugRenderSceneProxy::EDrawType::SolidAndWireMeshes
50 Иначе
50   Если (bWireframe)
52     Записывает в DrawType значение FDebugRenderSceneProxy::EDrawType::WireMesh
54   Иначе
54     Если (bShaded)
56       Записывает в DrawType значение FDebugRenderSceneProxy::EDrawType::SolidMesh
```

<a id="sym-1272380"></a>

## FDataflowDebugDraw::SetShaded

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 60 · function

```
void FDataflowDebugDraw::SetShaded(bool bInShaded)
```

AST · строки 60–76

```
62 Записывает в bShaded значение bInShaded
64 Если (bWireframe && bShaded)
66   Записывает в DrawType значение FDebugRenderSceneProxy::EDrawType::SolidAndWireMeshes
68 Иначе
68   Если (bWireframe)
70     Записывает в DrawType значение FDebugRenderSceneProxy::EDrawType::WireMesh
72   Иначе
72     Если (bShaded)
74       Записывает в DrawType значение FDebugRenderSceneProxy::EDrawType::SolidMesh
```

<a id="sym-1272381"></a>

## FDataflowDebugDraw::SetTranslucent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 78 · function

```
void FDataflowDebugDraw::SetTranslucent(bool bInTranslucent)
```

AST · строки 78–90

```
80 Записывает в bTranslucent значение bInTranslucent
82 Если (bTranslucent)
84   Записывает в ColorWithTranslucency значение Color.CopyWithNewOpacity(0.25)
86 Иначе
88   Записывает в ColorWithTranslucency значение Color
```

<a id="sym-1272382"></a>

## FDataflowDebugDraw::SetForegroundPriority

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 92 · function

```
void FDataflowDebugDraw::SetForegroundPriority()
```

Выполняет присваивание PriorityGroup из SDPG_Foreground. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–96

```
95 Записывает в PriorityGroup значение SDPG_Foreground
```

<a id="sym-1272383"></a>

## FDataflowDebugDraw::SetWorldPriority

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 98 · function

```
void FDataflowDebugDraw::SetWorldPriority()
```

Выполняет присваивание PriorityGroup из SDPG_World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в PriorityGroup значение SDPG_World
```

<a id="sym-1272384"></a>

## FDataflowDebugDraw::ResetAllState

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 103 · function

```
void FDataflowDebugDraw::ResetAllState()
```

AST · строки 103–112

```
105 Записывает в Color значение FLinearColor::White
106 Записывает в LineWidth значение 1.0
107 Записывает в bWireframe значение true
108 Записывает в bShaded значение false
109 Записывает в bTranslucent значение false
110 Записывает в PriorityGroup значение SDPG_World
111 Записывает в ColorWithTranslucency значение Color
```

<a id="sym-1272385"></a>

## FDataflowDebugDraw::ReservePoints

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 114 · function

```
void FDataflowDebugDraw::ReservePoints(int32 NumAdditionalPoints)
```

Передаёт управление DebugRenderSceneProxy->ReservePoints с аргументами NumAdditionalPoints. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает DebugRenderSceneProxy->ReservePoints(NumAdditionalPoints)
```

<a id="sym-1272386"></a>

## FDataflowDebugDraw::DrawObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 119 · function

```
void FDataflowDebugDraw::DrawObject(const TRefCountPtr<IDataflowDebugDrawObject> & Object)
```

Передаёт управление DebugRenderSceneProxy->AddObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает DebugRenderSceneProxy->AddObject(Object)
```

<a id="sym-1272387"></a>

## FDataflowDebugDraw::DrawPoint

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 124 · function

```
void FDataflowDebugDraw::DrawPoint(const FVector & Position)
```

AST · строки 124–134

```
126 Объявляет — FDataflowDebugRenderSceneProxy::FDebugPoint NewPoint { .Position = Position, .Size = PointSize, .Color = ColorWithTranslucency.ToFColor(true), .Priority = PriorityGroup, };
133 Вызывает DebugRenderSceneProxy->AddPoint(NewPoint)
```

<a id="sym-1272388"></a>

## FDataflowDebugDraw::DrawLine

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 136 · function

```
void FDataflowDebugDraw::DrawLine(const FVector & Start,const FVector & End) const
```

AST · строки 136–139

```
138 Вызывает DebugRenderSceneProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine(Start, End, ColorWithTranslucency.ToFColor(true), LineWidth, PriorityGroup))
```

<a id="sym-1272389"></a>

## FDataflowDebugDraw::DrawMesh

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 141 · function

```
void FDataflowDebugDraw::DrawMesh(const IDebugDrawMesh & Mesh) const
```

AST · строки 141–203

```
143 Объявляет — const FColor MeshColor = ColorWithTranslucency.ToFColor(true);
145 Если (bWireframe)
147   Вызывает DebugRenderSceneProxy->Lines.Reserve(DebugRenderSceneProxy->Lines.Num() + Mesh.GetMaxTriangleIndex() * 3)
149   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < Mesh.GetMaxTriangleIndex(); ++TriangleIndex)
151     Если (Mesh.IsValidTriangle(TriangleIndex))
153       Объявляет — const FIntVector3 Tri = Mesh.GetTriangle(TriangleIndex);
154       Объявляет — const FVector A = Mesh.GetVertexPosition(Tri[0]);
155       Объявляет — const FVector B = Mesh.GetVertexPosition(Tri[1]);
156       Объявляет — const FVector C = Mesh.GetVertexPosition(Tri[2]);
157       Вызывает DrawLine(A, B)
158       Вызывает DrawLine(B, C)
159       Вызывает DrawLine(C, A)
164 Если (bShaded)
166   Объявляет — FDebugRenderSceneProxy::FMesh SceneProxyMesh;
168   Записывает в SceneProxyMesh.Box значение FBox(EForceInit::ForceInit)
170   Вызывает SceneProxyMesh.Vertices.Reserve(Mesh.GetMaxVertexIndex())
172   Цикл — for (int32 VertexIndex = 0; VertexIndex < Mesh.GetMaxVertexIndex(); ++VertexIndex)
174     Если (!Mesh.IsValidVertex(VertexIndex))
176       Вызывает SceneProxyMesh.Vertices.Add(FDynamicMeshVertex(FVector3f(0.0f), FVector2f(0.f), FColor(0)))
178     Иначе
180       Объявляет — const FVector Vertex = Mesh.GetVertexPosition(VertexIndex);
181       Вызывает SceneProxyMesh.Vertices.Add(FDynamicMeshVertex(FVector3f(Vertex), FVector2f(0.f, 0.f), MeshColor))
182       Обновляет SceneProxyMesh.Box операцией += с Vertex
186   Вызывает SceneProxyMesh.Indices.Reserve(3 * Mesh.GetMaxTriangleIndex())
187   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < Mesh.GetMaxTriangleIndex(); ++TriangleIndex)
189     Если (Mesh.IsValidTriangle(TriangleIndex))
191       Объявляет — const FIntVector3 Tri = Mesh.GetTriangle(TriangleIndex);
192       Вызывает SceneProxyMesh.Indices.Add(Tri[0])
193       Вызывает SceneProxyMesh.Indices.Add(Tri[1])
194       Вызывает SceneProxyMesh.Indices.Add(Tri[2])
198   Записывает в SceneProxyMesh.Color значение MeshColor
200   Вызывает DebugRenderSceneProxy->Meshes.Add(SceneProxyMesh)
```

<a id="sym-1272390"></a>

## FDataflowDebugDraw::DrawBox

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 205 · function

```
void FDataflowDebugDraw::DrawBox(const FVector & Extents,const FQuat & Rotation,const FVector & Center,double UniformScale) const
```

AST · строки 205–208

```
207 Вызывает DebugRenderSceneProxy->Boxes.Add(FDebugRenderSceneProxy::FDebugBox(FBox(-Extents, Extents), ColorWithTranslucency.ToFColor(true), FTransform(Rotation, Center, FVector(UniformScale)), DrawType, LineWidth))
```

<a id="sym-1272391"></a>

## FDataflowDebugDraw::DrawSphere

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 210 · function

```
void FDataflowDebugDraw::DrawSphere(const FVector & Center,double Radius) const
```

AST · строки 210–213

```
212 Вызывает DebugRenderSceneProxy->Spheres.Add(FDebugRenderSceneProxy::FSphere(Radius, Center, ColorWithTranslucency, DrawType))
```

<a id="sym-1272392"></a>

## FDataflowDebugDraw::DrawCapsule

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 215 · function

```
void FDataflowDebugDraw::DrawCapsule(const FVector & Center,const double & Radius,const double & HalfHeight,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis) const
```

AST · строки 215–218

```
217 Вызывает DebugRenderSceneProxy->Capsules.Add(FDebugRenderSceneProxy::FCapsule(Center, Radius, XAxis, YAxis, ZAxis, HalfHeight, ColorWithTranslucency, DrawType))
```

<a id="sym-1272393"></a>

## FDataflowDebugDraw::DrawText3d

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 220 · function

```
void FDataflowDebugDraw::DrawText3d(const FString & String,const FVector & Location) const
```

AST · строки 220–223

```
222 Вызывает DebugRenderSceneProxy->Texts.Add(FDebugRenderSceneProxy::FText3d(String, Location, Color))
```

<a id="sym-1272394"></a>

## FDataflowDebugDraw::DrawOverlayText

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 225 · function

```
void FDataflowDebugDraw::DrawOverlayText(const FString & InString)
```

Передаёт управление OverlayStrings.Add с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает OverlayStrings.Add(InString)
```

<a id="sym-1272395"></a>

## FDataflowDebugDraw::GetOverlayText

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 230 · function

```
FString FDataflowDebugDraw::GetOverlayText() const
```

AST · строки 230–238

```
232 Если (OverlayStrings.Num() > 0)
234   Возвращает OverlayStrings[0]
237 Возвращает {}
```

<a id="sym-1272396"></a>

## FDataflowNodeDebugDrawSettings::SetDebugDrawSettings

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDraw.cpp, строка 242 · function

```
void FDataflowNodeDebugDrawSettings::SetDebugDrawSettings(IDataflowDebugDrawInterface & DataflowRenderingInterface) const
```

AST · строки 242–260

```
244 Вызывает DataflowRenderingInterface.SetWireframe(true)
245 Вызывает DataflowRenderingInterface.SetWorldPriority()
246 Вызывает DataflowRenderingInterface.SetLineWidth(LineWidthMultiplier)
247 Если (RenderType == EDataflowDebugDrawRenderType::Shaded)
249   Вызывает DataflowRenderingInterface.SetShaded(true)
250   Вызывает DataflowRenderingInterface.SetTranslucent(bTranslucent)
251   Вызывает DataflowRenderingInterface.SetWireframe(true)
253 Иначе
255   Вызывает DataflowRenderingInterface.SetShaded(false)
256   Вызывает DataflowRenderingInterface.SetWireframe(true)
258 Вызывает DataflowRenderingInterface.SetWorldPriority()
259 Вызывает DataflowRenderingInterface.SetColor(Color)
```

<a id="sym-1272397"></a>

## UDataflowDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 11 · function

```
FDebugRenderSceneProxy * UDataflowDebugDrawComponent::CreateDebugSceneProxy()
```

AST · строки 11–14

```
13 Возвращает new FDataflowDebugRenderSceneProxy(this)
```

<a id="sym-1272398"></a>

## UDataflowDebugDrawComponent::CalcBounds

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 16 · function

```
FBoxSphereBounds UDataflowDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 16–101

```
18 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
20 Обновляет BoundsBuilder операцией += с LocalToWorld.GetLocation()
22 Если (FDataflowDebugRenderSceneProxy* DebugSceneProxy = static_cast<FDataflowDebugRenderSceneProxy*>(GetSceneProxy()))
26   Перебор — for (const FDebugRenderSceneProxy::FDebugLine& Line : DebugSceneProxy->Lines)
28     Обновляет BoundsBuilder операцией += с Line.Start
29     Обновляет BoundsBuilder операцией += с Line.End
31   Перебор — for (const FDebugRenderSceneProxy::FDashedLine& DashedLine : DebugSceneProxy->DashedLines)
33     Обновляет BoundsBuilder операцией += с DashedLine.Start
34     Обновляет BoundsBuilder операцией += с DashedLine.End
36   Перебор — for (const FDebugRenderSceneProxy::FArrowLine& ArrowLine : DebugSceneProxy->ArrowLines)
38     Объявляет — FBox ArrowBox(TArray<FVector>{ ArrowLine.Start, ArrowLine.End } );
39     Записывает в ArrowBox значение ArrowBox.ExpandBy(ArrowLine.Mag)
40     Обновляет BoundsBuilder операцией += с ArrowBox
42   Перебор — for (const FDebugRenderSceneProxy::FCircle& Circle : DebugSceneProxy->Circles)
44     Обновляет BoundsBuilder операцией += с FSphere(Circle.Center, Circle.Radius)
46   Перебор — for (const FDebugRenderSceneProxy::FWireCylinder& Cyl : DebugSceneProxy->Cylinders)
48     Обновляет BoundsBuilder операцией += с FSphere(Cyl.Base, FMath::Max(Cyl.Radius, Cyl.HalfHeight))
50   Перебор — for (const FDebugRenderSceneProxy::FWireStar& Star : DebugSceneProxy->Stars)
52     Обновляет BoundsBuilder операцией += с FSphere(Star.Position, Star.Size)
54   Перебор — for (const FDebugRenderSceneProxy::FDebugBox& Box : DebugSceneProxy->Boxes)
56     Обновляет BoundsBuilder операцией += с Box.Box.TransformBy(Box.Transform).ExpandBy(Box.Thickness)
58   Перебор — for (const FDebugRenderSceneProxy::FSphere& Sphere : DebugSceneProxy->Spheres)
60     Обновляет BoundsBuilder операцией += с FSphere(Sphere.Location, Sphere.Radius)
62   Перебор — for (const FDebugRenderSceneProxy::FText3d& Text : DebugSceneProxy->Texts)
64     Обновляет BoundsBuilder операцией += с FSphere(Text.Location, 100.0f)
66   Перебор — for (const FDebugRenderSceneProxy::FCone& Cone : DebugSceneProxy->Cones)
68     Объявляет — FSphere ConeSphere(FVector(0,0,0), 1.0f);
69     Записывает в ConeSphere значение ConeSphere.TransformBy(Cone.ConeToWorld)
70     Обновляет BoundsBuilder операцией += с ConeSphere
72   Перебор — for (const FDebugRenderSceneProxy::FMesh& Mesh : DebugSceneProxy->Meshes)
74     Обновляет BoundsBuilder операцией += с Mesh.Box
76   Перебор — for (const FDebugRenderSceneProxy::FCapsule& Capsule : DebugSceneProxy->Capsules)
78     Обновляет BoundsBuilder операцией += с FSphere(Capsule.Base, FMath::Max(Capsule.Radius, Capsule.HalfHeight))
80   Перебор — for (const FDebugRenderSceneProxy::FCoordinateSystem& CoordinateSystem : DebugSceneProxy->CoordinateSystems)
82     Обновляет BoundsBuilder операцией += с FSphere(CoordinateSystem.AxisLoc, CoordinateSystem.Scale + CoordinateSystem.Thickness)
84   Перебор — for (const FDataflowDebugRenderSceneProxy::FDebugPoint& Point : DebugSceneProxy->Points)
86     Обновляет BoundsBuilder операцией += с Point.Position
88   Перебор — for (const TRefCountPtr<IDataflowDebugDrawObject>& Object : DebugSceneProxy->Objects)
90     Если (Object.IsValid() && Object->IsA(FDataflowDebugDrawBaseObject::StaticType()))
92       Обновляет BoundsBuilder операцией += с static_cast<FDataflowDebugDrawBaseObject*>(Object.GetReference())->ComputeBoundingBox()
97 Объявляет — FBoxSphereBounds ReturnBounds(BoundsBuilder);
98 Записывает в ReturnBounds значение ReturnBounds.ExpandBy(5)
99 Возвращает ReturnBounds
```

<a id="sym-1272399"></a>

## FDataflowDebugRenderSceneProxy::FDataflowDebugRenderSceneProxy

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 104 · function

```
FDataflowDebugRenderSceneProxy::FDataflowDebugRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

AST · строки 104–107

```
104 Инициализирует — : FDebugRenderSceneProxy(InComponent)
106 Пустое тело функции.
```

<a id="sym-1272400"></a>

## FDataflowDebugRenderSceneProxy::ClearAll

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 109 · function

```
void FDataflowDebugRenderSceneProxy::ClearAll()
```

AST · строки 109–126

```
111 Вызывает Lines.Reset()
112 Вызывает DashedLines.Reset()
113 Вызывает ArrowLines.Reset()
114 Вызывает Circles.Reset()
115 Вызывает Cylinders.Reset()
116 Вызывает Stars.Reset()
117 Вызывает Boxes.Reset()
118 Вызывает Spheres.Reset()
119 Вызывает Texts.Reset()
120 Вызывает Cones.Reset()
121 Вызывает Meshes.Reset()
122 Вызывает Capsules.Reset()
123 Вызывает CoordinateSystems.Reset()
124 Вызывает Points.Reset()
125 Вызывает Objects.Reset()
```

<a id="sym-1272401"></a>

## FDataflowDebugRenderSceneProxy::GetViewRelevance

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 129 · function

```
FPrimitiveViewRelevance FDataflowDebugRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 129–137

```
131 Объявляет — FPrimitiveViewRelevance Result;
132 Записывает в Result.bDrawRelevance значение IsShown(View)
133 Записывает в Result.bDynamicRelevance значение true
135 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
136 Возвращает Result
```

<a id="sym-1272402"></a>

## FDataflowDebugRenderSceneProxy::ReservePoints

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 139 · function

```
void FDataflowDebugRenderSceneProxy::ReservePoints(int32 NumAdditionalPoints)
```

AST · строки 139–142

```
141 Вызывает Points.Reserve(Points.Num() + NumAdditionalPoints)
```

<a id="sym-1272403"></a>

## FDataflowDebugRenderSceneProxy::AddPoint

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 144 · function

```
void FDataflowDebugRenderSceneProxy::AddPoint(const FDebugPoint & Point)
```

Передаёт управление Points.Add с аргументами Point. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Points.Add(Point)
```

<a id="sym-1272404"></a>

## FDataflowDebugRenderSceneProxy::AddObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 149 · function

```
void FDataflowDebugRenderSceneProxy::AddObject(const TRefCountPtr<IDataflowDebugDrawObject> & Object)
```

Передаёт управление Objects.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Objects.Add(Object)
```

<a id="sym-1272405"></a>

## FDataflowDebugRenderSceneProxy::GetDynamicMeshElementsForView

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDebugDrawComponent.cpp, строка 154 · function

```
void FDataflowDebugRenderSceneProxy::GetDynamicMeshElementsForView(const FSceneView * View,const int32 ViewIndex,const FSceneViewFamily & ViewFamily,const uint32 VisibilityMap,FMeshElementCollector & Collector,FMaterialCache & DefaultMaterialCache,FMaterialCache & SolidMeshMaterialCache) const
```

AST · строки 154–174

```
156 Вызывает FDebugRenderSceneProxy::GetDynamicMeshElementsForView(View, ViewIndex, ViewFamily, VisibilityMap, Collector, DefaultMaterialCache, SolidMeshMaterialCache)
158 Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
161 Перебор — for (const FDebugPoint& Point : Points)
163   Вызывает PDI->DrawPoint(Point.Position, Point.Color, Point.Size, Point.Priority)
167 Перебор — for (const TRefCountPtr<IDataflowDebugDrawObject>& Object : Objects)
169   Если (Object.IsValid() && Object->IsA(FDataflowDebugDrawBaseObject::StaticType()))
171     Вызывает static_cast<FDataflowDebugDrawBaseObject*>(Object.GetReference())->DrawDataflowElements(PDI)
```

<a id="sym-1272406"></a>

## FDataflowDynamicConnections::FDataflowDynamicConnections

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 9 · function

```
FDataflowDynamicConnections::FDataflowDynamicConnections()
```

AST · строки 9–13

```
10 Инициализирует — : PinDirection(UE::Dataflow::FPin::EDirection::NONE) , OwnerInterface(nullptr) , DataflowAssetWeakPtr(nullptr)
13 Пустое тело функции.
```

<a id="sym-1272407"></a>

## FDataflowDynamicConnections::FDataflowDynamicConnections

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 15 · function

```
FDataflowDynamicConnections::FDataflowDynamicConnections(UE::Dataflow::FPin::EDirection InPinDirection,IOwnerInterface * InOwnerInterface,UDataflow * InDataflowAsset)
```

AST · строки 15–19

```
16 Инициализирует — : PinDirection(InPinDirection) , OwnerInterface(InOwnerInterface) , DataflowAssetWeakPtr(InDataflowAsset)
19 Пустое тело функции.
```

<a id="sym-1272408"></a>

## FDataflowDynamicConnections::GetConnectionReference

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 22 · function

```
FDataflowDynamicConnections::FConnectionReference FDataflowDynamicConnections::GetConnectionReference(int32 Index) const
```

AST · строки 22–25

```
24 Возвращает { &DynamicProperties[Index], Index, &DynamicProperties }
```

<a id="sym-1272409"></a>

## FDataflowDynamicConnections::Refresh

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 27 · function

```
void FDataflowDynamicConnections::Refresh()
```

AST · строки 27–131

```
29 Объявляет — using namespace UE::Dataflow;
31 Если (!OwnerInterface)
33   Завершает вызов без значения
36 Объявляет — FDataflowNode* OwnerNode = OwnerInterface->GetOwner(this);
37 Если (!OwnerNode)
39   Завершает вызов без значения
42 Объявляет — TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin();
43 Если (!DataflowAsset.IsValid())
45   Завершает вызов без значения
48 Объявляет — TSharedPtr<UE::Dataflow::FGraph, ESPMode::ThreadSafe> DataflowGraph = DataflowAsset->GetDataflow();
49 Если (!DataflowGraph.IsValid())
51   Завершает вызов без значения
55 Если (bIsRefreshing)
57   Завершает вызов без значения
59 Записывает в bIsRefreshing значение true
61 Вызывает OwnerNode->PauseInvalidations()
64 Операция — using FRemoteConnections = TArray<FDataflowConnection*>;
65 Объявляет — TMap<FGuid, FRemoteConnections> RemoteConnectionsByPropertyId;
67 Перебор — for (FDataflowConnection* DynamicConnection : GetDynamicConnections())
69   Если (DynamicConnection)
71     Объявляет — const FGuid* PropertyId = ConnectionNameToPropertyId.Find(DynamicConnection->GetName());
72     Если (PropertyId)
74       Объявляет — FRemoteConnections& RemoteConnections = RemoteConnectionsByPropertyId.Emplace(*PropertyId);
75       Вызывает DynamicConnection->GetConnections(RemoteConnections)
76       Вызывает DataflowGraph->ClearConnections(DynamicConnection)
82 Объявляет — TMap<FName, FGuid> PreviousConnectionNameToPropertyId = MoveTemp(ConnectionNameToPropertyId);
83 Вызывает ClearDynamicConnections()
85 Вызывает OwnerNode->ResumeInvalidations()
88 Объявляет — const TConnectionReference<FDataflowAllTypes> NullReference(nullptr);
89 Объявляет — const FInstancedPropertyBag& PropertyBag = OwnerInterface->GetPropertyBag(this);
90 Если (const UPropertyBag* PropertyBagStruct = PropertyBag.GetPropertyBagStruct())
92   Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyBagStruct->GetPropertyDescs())
95     Если (IsSupportedType(PropertyDesc))
97       Объявляет — const FName CppType = GetCppTypeFromPropertyDesc(PropertyDesc);
98       Если (FDataflowConnection* NewConnection = AddNewConnectionFromPropertyDesc(PropertyDesc))
100         Объявляет — FRemoteConnections* RemoteConnections = RemoteConnectionsByPropertyId.Find(PropertyDesc.ID);
101         Если (!RemoteConnections)
105           Если (const FGuid* PropertyId = PreviousConnectionNameToPropertyId.Find(NewConnection->GetName()))
107             Записывает в RemoteConnections значение RemoteConnectionsByPropertyId.Find(*PropertyId)
112         Если (RemoteConnections)
114           Перебор — for (FDataflowConnection* RemoteConnection : *RemoteConnections)
116             Вызывает DataflowGraph->Connect(NewConnection, RemoteConnection)
126 Вызывает OwnerNode->Invalidate()
128 Вызывает DataflowAsset->RefreshEdNodeByGuid(OwnerNode->GetGuid())
130 Записывает в bIsRefreshing значение false
```

<a id="sym-1272410"></a>

## FDataflowDynamicConnections::AddNewConnectionFromPropertyDesc

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 133 · function

```
FDataflowConnection * FDataflowDynamicConnections::AddNewConnectionFromPropertyDesc(const FPropertyBagPropertyDesc & PropertyDesc)
```

AST · строки 133–159

```
135 Объявляет — using namespace UE::Dataflow;
137 Если (FDataflowNode* OwnerNode = OwnerInterface ? OwnerInterface->GetOwner(this) : nullptr)
139   Объявляет — const int32 Index = DynamicProperties.AddDefaulted();
140   Объявляет — TConnectionReference<FDataflowAllTypes> ConnectionReference = GetConnectionReference(Index);
141   Если (FDataflowConnection* NewConnection = CreateConnection(ConnectionReference))
143     Вызывает SetConnectionTypeFromPropertyDesc(*NewConnection, PropertyDesc)
144     Если (PinDirection == UE::Dataflow::FPin::EDirection::INPUT)
146       Вызывает OwnerNode->TryRenameInput(ConnectionReference, PropertyDesc.Name)
148     Иначе
148       Если (PinDirection == UE::Dataflow::FPin::EDirection::OUTPUT)
150         Вызывает OwnerNode->TryRenameOutput(ConnectionReference, PropertyDesc.Name)
152     Вызывает NewConnection->LockType()
154     Вызывает ConnectionNameToPropertyId.Add(NewConnection->GetName(), PropertyDesc.ID)
155     Возвращает NewConnection
158 Возвращает nullptr
```

<a id="sym-1272411"></a>

## FDataflowDynamicConnections::IsSupportedType

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 161 · function

```
bool FDataflowDynamicConnections::IsSupportedType(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 161–188

```
163 Выбор ветви — switch (Desc.ValueType)
165   Ветка EPropertyBagPropertyType::Bool
166   Ветка EPropertyBagPropertyType::Byte
167   Ветка EPropertyBagPropertyType::Int32
168   Ветка EPropertyBagPropertyType::Int64
169   Ветка EPropertyBagPropertyType::Float
170   Ветка EPropertyBagPropertyType::Double
171   Ветка EPropertyBagPropertyType::Name
172   Ветка EPropertyBagPropertyType::String
173   Ветка EPropertyBagPropertyType::Text
174   Ветка EPropertyBagPropertyType::Object
175   Ветка EPropertyBagPropertyType::Struct
176     Возвращает true
179   Ветка EPropertyBagPropertyType::Enum
180   Ветка EPropertyBagPropertyType::SoftObject
181   Ветка EPropertyBagPropertyType::Class
182   Ветка EPropertyBagPropertyType::SoftClass
183   Ветка EPropertyBagPropertyType::UInt32
184   Ветка EPropertyBagPropertyType::UInt64
185   Ветка default
186     Возвращает false
```

<a id="sym-1272412"></a>

## FDataflowDynamicConnections::GetCppTypeFromPropertyDesc

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 190 · function

```
FName FDataflowDynamicConnections::GetCppTypeFromPropertyDesc(const FPropertyBagPropertyDesc & Desc)
```

Возвращает результат FDataflowConnection::GetTypeNameFromProperty с аргументами Desc.CachedProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FDataflowConnection::GetTypeNameFromProperty(Desc.CachedProperty)
```

<a id="sym-1272413"></a>

## FDataflowDynamicConnections::SetConnectionTypeFromPropertyDesc

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 195 · function

```
bool FDataflowDynamicConnections::SetConnectionTypeFromPropertyDesc(FDataflowConnection & Connection,const FPropertyBagPropertyDesc & Desc)
```

AST · строки 195–237

```
197 Если (FDataflowNode* OwnerNode = OwnerInterface ? OwnerInterface->GetOwner(this) : nullptr)
199   Объявляет — const FName PropertyCppType(GetCppTypeFromPropertyDesc(Desc));
200   Объявляет — const bool bIsArray = (Desc.ContainerTypes.GetFirstContainerType() == EPropertyBagContainerType::Array);
202   Объявляет — FName ConcreteType = NAME_None;
203   Выбор ветви — switch (Desc.ValueType)
205     Ветка EPropertyBagPropertyType::Double
206     Ветка EPropertyBagPropertyType::Float
208       Если (bIsArray)
210         Возвращает Connection.SetConcreteType(UE::Dataflow::GetTypeName<TArray<float>>())
212       Возвращает Connection.SetConcreteType(UE::Dataflow::GetTypeName<float>())
214     Ветка EPropertyBagPropertyType::Bool
215     Ветка EPropertyBagPropertyType::Byte
216     Ветка EPropertyBagPropertyType::Int32
217     Ветка EPropertyBagPropertyType::Int64
218     Ветка EPropertyBagPropertyType::Name
219     Ветка EPropertyBagPropertyType::String
220     Ветка EPropertyBagPropertyType::Text
221     Ветка EPropertyBagPropertyType::Object
222     Ветка EPropertyBagPropertyType::Struct
223       Возвращает Connection.SetConcreteType(PropertyCppType)
226     Ветка EPropertyBagPropertyType::Enum
227     Ветка EPropertyBagPropertyType::SoftObject
228     Ветка EPropertyBagPropertyType::Class
229     Ветка EPropertyBagPropertyType::SoftClass
230     Ветка EPropertyBagPropertyType::UInt32
231     Ветка EPropertyBagPropertyType::UInt64
232     Ветка default
233       Возвращает false
236 Возвращает false
```

<a id="sym-1272414"></a>

## FDataflowDynamicConnections::CreateConnection

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 239 · function

```
FDataflowConnection * FDataflowDynamicConnections::CreateConnection(FDataflowDynamicConnections::FConnectionReference ConnectionReference)
```

AST · строки 239–253

```
241 Если (FDataflowNode* OwnerNode = OwnerInterface ? OwnerInterface->GetOwner(this) : nullptr)
243   Если (PinDirection == UE::Dataflow::FPin::EDirection::INPUT)
245     Возвращает &OwnerNode->RegisterInputArrayConnection(ConnectionReference)
247   Иначе
247     Если (PinDirection == UE::Dataflow::FPin::EDirection::OUTPUT)
249       Возвращает &OwnerNode->RegisterOutputArrayConnection(ConnectionReference)
252 Возвращает nullptr
```

<a id="sym-1272415"></a>

## FDataflowDynamicConnections::GetDynamicConnections

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 255 · function

```
TArray<FDataflowConnection * > FDataflowDynamicConnections::GetDynamicConnections() const
```

AST · строки 255–270

```
257 Объявляет — TArray<FDataflowConnection*> Connections;
258 Если (FDataflowNode* OwnerNode = OwnerInterface ? OwnerInterface->GetOwner(this) : nullptr)
260   Если (PinDirection == UE::Dataflow::FPin::EDirection::INPUT)
262     Вызывает Connections.Append(OwnerNode->GetInputs())
264   Иначе
264     Если (PinDirection == UE::Dataflow::FPin::EDirection::OUTPUT)
266       Вызывает Connections.Append(OwnerNode->GetOutputs())
269 Возвращает Connections
```

<a id="sym-1272416"></a>

## FDataflowDynamicConnections::ClearDynamicConnections

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowDynamicConnections.cpp, строка 272 · function

```
void FDataflowDynamicConnections::ClearDynamicConnections()
```

AST · строки 272–290

```
274 Если (FDataflowNode* OwnerNode = OwnerInterface ? OwnerInterface->GetOwner(this) : nullptr)
276   Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < DynamicProperties.Num(); ++ConnectionIndex)
278     Если (PinDirection == UE::Dataflow::FPin::EDirection::INPUT)
280       Вызывает OwnerNode->UnregisterInputConnection(GetConnectionReference(ConnectionIndex))
282     Иначе
282       Если (PinDirection == UE::Dataflow::FPin::EDirection::OUTPUT)
284         Вызывает OwnerNode->UnregisterOutputConnection(GetConnectionReference(ConnectionIndex))
288 Вызывает ConnectionNameToPropertyId.Reset()
289 Вызывает DynamicProperties.Reset()
```

<a id="sym-1272417"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(DATAFLOWNODE_LOG,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1272418"></a>

## UE::Dataflow::Private::EdPinDirectionToDataflowDirection

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 35 · function

```
UE::Dataflow::FPin::EDirection UE::Dataflow::Private::EdPinDirectionToDataflowDirection(EEdGraphPinDirection EdDirection)
```

AST · строки 35–46

```
37 Если (EdDirection == EEdGraphPinDirection::EGPD_Input)
39   Возвращает FPin::EDirection::INPUT
41 Если (EdDirection == EEdGraphPinDirection::EGPD_Output)
43   Возвращает FPin::EDirection::OUTPUT
45 Возвращает FPin::EDirection::NONE
```

<a id="sym-1272419"></a>

## UE::Dataflow::Private::DataflowDirectionToEdPinDirection

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 48 · function

```
EEdGraphPinDirection UE::Dataflow::Private::DataflowDirectionToEdPinDirection(UE::Dataflow::FPin::EDirection Direction)
```

AST · строки 48–59

```
50 Если (Direction == FPin::EDirection::INPUT)
52   Возвращает EEdGraphPinDirection::EGPD_Input
54 Если (Direction == FPin::EDirection::OUTPUT)
56   Возвращает EEdGraphPinDirection::EGPD_Output
58 Возвращает EEdGraphPinDirection::EGPD_MAX
```

<a id="sym-1272420"></a>

## UDataflowEdNode::UDataflowEdNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 62 · function

```
UDataflowEdNode::UDataflowEdNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–68

```
63 Инициализирует — : Super(ObjectInitializer)
65 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
66   Записывает в bCanRenameNode значение true
```

<a id="sym-1272421"></a>

## UDataflowEdNode::SetShouldRenderNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 70 · function

```
void UDataflowEdNode::SetShouldRenderNode(bool bInRender)
```

AST · строки 70–89

```
72 Записывает в bRenderInAssetEditor значение bInRender
73 Если (IsBound())
75   Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
76     Если (UDataflow* DataflowObject = Cast< UDataflow>(GetGraph()))
78       Если (bRenderInAssetEditor)
80         Вызывает DataflowObject->AddRenderTarget(this)
82       Иначе
84         Вызывает DataflowObject->RemoveRenderTarget(this)
```

<a id="sym-1272422"></a>

## UDataflowEdNode::SetShouldWireframeRenderNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 91 · function

```
void UDataflowEdNode::SetShouldWireframeRenderNode(bool bInRender)
```

AST · строки 91–110

```
93 Записывает в bRenderWireframeInAssetEditor значение bInRender
94 Если (IsBound())
96   Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
97     Если (UDataflow* const DataflowObject = UDataflow::GetDataflowAssetFromEdGraph(GetGraph()))
99       Если (bRenderWireframeInAssetEditor)
101         Вызывает DataflowObject->AddWireframeRenderTarget(this)
103       Иначе
105         Вызывает DataflowObject->RemoveWireframeRenderTarget(this)
```

<a id="sym-1272423"></a>

## UDataflowEdNode::SetCanEnableWireframeRenderNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 112 · function

```
void UDataflowEdNode::SetCanEnableWireframeRenderNode(bool bInCanEnable)
```

Выполняет присваивание bCanEnableRenderWireframe из bInCanEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в bCanEnableRenderWireframe значение bInCanEnable
```

<a id="sym-1272424"></a>

## UDataflowEdNode::CanEnableWireframeRenderNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 117 · function

```
bool UDataflowEdNode::CanEnableWireframeRenderNode() const
```

AST · строки 117–120

```
119 Возвращает bCanEnableRenderWireframe
```

<a id="sym-1272425"></a>

## UDataflowEdNode::GetDataflowNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 122 · function

```
TSharedPtr<FDataflowNode> UDataflowEdNode::GetDataflowNode()
```

AST · строки 122–129

```
124 Если (TSharedPtr<UE::Dataflow::FGraph> Dataflow = GetDataflowGraph())
126   Возвращает Dataflow->FindBaseNode(GetDataflowNodeGuid())
128 Возвращает TSharedPtr<FDataflowNode>(nullptr)
```

<a id="sym-1272426"></a>

## UDataflowEdNode::GetDataflowNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 131 · function

```
TSharedPtr<const FDataflowNode> UDataflowEdNode::GetDataflowNode() const
```

AST · строки 131–138

```
133 Если (TSharedPtr<const UE::Dataflow::FGraph> Dataflow = GetDataflowGraph())
135   Возвращает Dataflow->FindBaseNode(GetDataflowNodeGuid())
137 Возвращает TSharedPtr<FDataflowNode>(nullptr)
```

<a id="sym-1272427"></a>

## UDataflowEdNode::CreateEdPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 141 · function

```
UEdGraphPin * UDataflowEdNode::CreateEdPin(const UE::Dataflow::FPin & Pin)
```

AST · строки 141–150

```
143 Объявляет — UEdGraphPin* const EdPin = CreatePin(UE::Dataflow::Private::DataflowDirectionToEdPinDirection(Pin.Direction), Pin.Type, Pin.Name);
144 Записывает в EdPin->bHidden значение Pin.bHidden
145 Если (FDataflowArrayTypePolicy::SupportsTypeStatic(Pin.Type))
147   Записывает в EdPin->PinType.ContainerType значение EPinContainerType::Array
149 Возвращает EdPin
```

<a id="sym-1272428"></a>

## UDataflowEdNode::UpdatePinsFromDataflowNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 155 · function

```
void UDataflowEdNode::UpdatePinsFromDataflowNode()
```

AST · строки 155–263

```
157 Вызывает UE_LOGF(DATAFLOWNODE_LOG, Verbose, "UDataflowEdNode::UpdatePinsFromDataflowNode()")
160 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
161   Если (DataflowGraph)
163     Если (DataflowNodeGuid.IsValid())
165       Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
168         Объявляет — TArray<UEdGraphPin*> PinsToRemove;
169         Перебор — for (UEdGraphPin* Pin : GetAllPins())
171           Если (Pin)
173             Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
175               Объявляет — const FDataflowInput* DataflowInput = DataflowNode->FindInput(Pin->GetFName());
176               Если (!DataflowInput)
178                 Вызывает PinsToRemove.Add(Pin)
180               Иначе
180                 Если (DataflowInput->GetType() != Pin->PinType.PinCategory)
182                   Записывает в Pin->PinType значение FEdGraphPinType()
183                   Записывает в Pin->PinType.bIsReference значение false
184                   Записывает в Pin->PinType.bIsConst значение false
185                   Записывает в Pin->PinType.PinCategory значение DataflowInput->GetType()
186                   Записывает в Pin->PinType.PinSubCategory значение NAME_None
187                   Записывает в Pin->PinType.PinSubCategoryObject значение nullptr
188                   Если (FDataflowArrayTypePolicy::SupportsTypeStatic(DataflowInput->GetType()))
190                     Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
194             Иначе
194               Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
196                 Объявляет — const FDataflowOutput* DataflowOutput = DataflowNode->FindOutput(Pin->GetFName());
197                 Если (!DataflowOutput)
199                   Вызывает PinsToRemove.Add(Pin)
201                 Иначе
201                   Если (DataflowOutput->GetType() != Pin->PinType.PinCategory)
203                     Записывает в Pin->PinType значение FEdGraphPinType()
204                     Записывает в Pin->PinType.bIsReference значение false
205                     Записывает в Pin->PinType.bIsConst значение false
206                     Записывает в Pin->PinType.PinCategory значение DataflowOutput->GetType()
207                     Записывает в Pin->PinType.PinSubCategory значение NAME_None
208                     Записывает в Pin->PinType.PinSubCategoryObject значение nullptr
209                     Если (FDataflowArrayTypePolicy::SupportsTypeStatic(DataflowOutput->GetType()))
211                       Записывает в Pin->PinType.ContainerType значение EPinContainerType::Array
217         Перебор — for (UEdGraphPin* PinToRemove : PinsToRemove)
219           Вызывает RemovePin(PinToRemove)
221         Вызывает PinsToRemove.Reset()
223         Перебор — for (const UE::Dataflow::FPin& Pin : DataflowNode->GetPins())
225           Объявляет — const EEdGraphPinDirection EdDirection = UE::Dataflow::Private::DataflowDirectionToEdPinDirection(Pin.Direction);
226           Если (nullptr == FindPin(Pin.Name, EdDirection))
228             Вызывает CreateEdPin(Pin)
233         Объявляет — TArray<UEdGraphPin*> OrderedPins;
234         Вызывает OrderedPins.Reserve(GetAllPins().Num())
235         Перебор — for (const FDataflowInput* DataflowInput : DataflowNode->GetInputs())
237           Если (DataflowInput)
239             Если (UEdGraphPin* EdPin = FindPin(DataflowInput->GetName(), EEdGraphPinDirection::EGPD_Input))
241               Вызывает OrderedPins.Add(EdPin)
245         Перебор — for (const FDataflowOutput* DataflowOutput : DataflowNode->GetOutputs())
247           Если (DataflowOutput)
249             Если (UEdGraphPin* EdPin = FindPin(DataflowOutput->GetName(), EEdGraphPinDirection::EGPD_Output))
251               Вызывает OrderedPins.Add(EdPin)
255         Записывает в Pins значение MoveTemp(OrderedPins)
260   Вызывает UpdatePinsDefaultValuesFromNode()
```

<a id="sym-1272429"></a>

## UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 265 · function

```
void UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode()
```

AST · строки 265–358

```
267 Вызывает UE_LOGF(DATAFLOWNODE_LOG, Verbose, "UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode()")
270 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
271   Если (DataflowGraph && DataflowNodeGuid.IsValid())
273     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
275       Перебор — for (UEdGraphPin* Pin : GetAllPins())
277         Если (ensure(Pin))
279           Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
281             Если (const FDataflowInput* DataflowInput = DataflowNode->FindInput(Pin->GetFName()))
284               Вызывает Pin->BreakAllPinLinks()
287               Если (const FDataflowOutput* ConnectedDataflowOutput = DataflowInput->GetConnection())
289                 Объявляет — const FGuid OutputOwnerGuid = ConnectedDataflowOutput->GetOwningNodeGuid();
290                 Объявляет — auto SearchByNodeGuidPredicate = [&OutputOwnerGuid](UEdGraphNode* EdNode) { if (UDataflowEdNode* DataflowEdnode = Cast<UDataflowEdNode>(EdNode)) { return (DataflowEdnode->DataflowNodeGuid == OutputOwnerGuid); } return false; };
299                 Если (TObjectPtr<UEdGraphNode>* EdNodeToConnect = GetGraph()->Nodes.FindByPredicate(SearchByNodeGuidPredicate))
301                   Если (UDataflowEdNode* EdDataflowNodeToConnect = Cast<UDataflowEdNode>(*EdNodeToConnect))
303                     Если (UEdGraphPin* PinToConnect = EdDataflowNodeToConnect->FindPin(ConnectedDataflowOutput->GetName(), EEdGraphPinDirection::EGPD_Output))
305                       Вызывает PinToConnect->MakeLinkTo(Pin)
306                       Вызывает EdDataflowNodeToConnect->UpdatePinsFromDataflowNode()
307                       Вызывает GetGraph()->NotifyNodeChanged(EdDataflowNodeToConnect)
314           Иначе
314             Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
316               Если (const FDataflowOutput* DataflowOutput = DataflowNode->FindOutput(Pin->GetFName()))
319                 Вызывает Pin->BreakAllPinLinks()
322                 Объявляет — const TArray<const FDataflowInput*> ConnectedDataflowInputs = DataflowOutput->GetConnectedInputs();
323                 Перебор — for (const FDataflowInput* ConnectedDataflowInput : ConnectedDataflowInputs)
325                   Если (ConnectedDataflowInput)
327                     Объявляет — const FGuid InputOwnerGuid = ConnectedDataflowInput->GetOwningNodeGuid();
328                     Объявляет — auto SearchByNodeGuidPredicate = [&InputOwnerGuid](UEdGraphNode* EdNode) { if (UDataflowEdNode* DataflowEdnode = Cast<UDataflowEdNode>(EdNode)) { return (DataflowEdnode->DataflowNodeGuid == InputOwnerGuid); } return false; };
337                     Если (TObjectPtr<UEdGraphNode>* EdNodeToConnect = GetGraph()->Nodes.FindByPredicate(SearchByNodeGuidPredicate))
339                       Если (UDataflowEdNode* EdDataflowNodeToConnect = Cast<UDataflowEdNode>(*EdNodeToConnect))
341                         Если (UEdGraphPin* PinToConnect = EdDataflowNodeToConnect->FindPin(ConnectedDataflowInput->GetName(), EEdGraphPinDirection::EGPD_Input))
343                           Вызывает Pin->MakeLinkTo(PinToConnect)
344                           Вызывает EdDataflowNodeToConnect->UpdatePinsFromDataflowNode()
345                           Вызывает GetGraph()->NotifyNodeChanged(EdDataflowNodeToConnect)
```

<a id="sym-1272430"></a>

## UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode::__anon0cefc6fb0102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 291 · function

```
UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode::__anon0cefc6fb0102(UEdGraphNode* EdNode)
```

Лямбда AST · строки 291–297

```
290 Захват лямбды — [&OutputOwnerGuid]
292 Если (UDataflowEdNode* DataflowEdnode = Cast<UDataflowEdNode>(EdNode))
294   Возвращает (DataflowEdnode->DataflowNodeGuid == OutputOwnerGuid)
296 Возвращает false
```

<a id="sym-1272431"></a>

## UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode::__anon0cefc6fb0202

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 329 · function

```
UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode::__anon0cefc6fb0202(UEdGraphNode* EdNode)
```

Лямбда AST · строки 329–335

```
328 Захват лямбды — [&InputOwnerGuid]
330 Если (UDataflowEdNode* DataflowEdnode = Cast<UDataflowEdNode>(EdNode))
332   Возвращает (DataflowEdnode->DataflowNodeGuid == InputOwnerGuid)
334 Возвращает false
```

<a id="sym-1272432"></a>

## UDataflowEdNode::AllocateDefaultPins

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 362 · function

```
void UDataflowEdNode::AllocateDefaultPins()
```

AST · строки 362–384

```
364 Вызывает UE_LOGF(DATAFLOWNODE_LOG, Verbose, "UDataflowEdNode::AllocateDefaultPins()")
367 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
368   Если (DataflowGraph)
370     Если (DataflowNodeGuid.IsValid())
372       Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
374         Перебор — for (const UE::Dataflow::FPin& Pin : DataflowNode->GetPins())
376           Вызывает CreateEdPin(Pin)
382   Вызывает UpdatePinsDefaultValuesFromNode()
```

<a id="sym-1272433"></a>

## UDataflowEdNode::SupportsEditablePinType

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 386 · function

```
bool UDataflowEdNode::SupportsEditablePinType(const UEdGraphPin & Pin)
```

AST · строки 386–425

```
388 Если (const FDataflowConnection* Connection = GetConnectionFromPin(&Pin))
390   Если (const FProperty* Property = Connection->GetProperty())
393     Объявляет — static const FName Name_EditCondition("EditCondition");
394     Если (Property->HasMetaData(Name_EditCondition))
396       Возвращает false
400     Если (UStruct* OwnerStruct = Property->GetOwnerStruct())
402       Если (!OwnerStruct->IsChildOf<FDataflowNode>())
404         Возвращает false
410   Если (!Connection->IsAnyType())
412     Объявляет — const FName Pintype = Pin.PinType.PinCategory;
413     Если (Pin.PinType.IsArray())
415       Возвращает false
417     Возвращает (Pintype == TDataflowPolicyTypeName<bool>::GetName()) || (Pintype == TDataflowPolicyTypeName<int>::GetName()) || (Pintype == TDataflowPolicyTypeName<float>::GetName()) || (Pintype == TDataflowPolicyTypeName<FString>::GetName())
424 Возвращает false
```

<a id="sym-1272434"></a>

## UDataflowEdNode::GetDataflowGraphFromPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 427 · function

```
TSharedPtr<UE::Dataflow::FGraph> UDataflowEdNode::GetDataflowGraphFromPin(const UEdGraphPin & Pin)
```

AST · строки 427–434

```
429 Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin.GetOwningNode()))
431   Возвращает EdNode->DataflowGraph
433 Возвращает {}
```

<a id="sym-1272435"></a>

## UDataflowEdNode::GetDataflowNodeFromPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 436 · function

```
TSharedPtr<const FDataflowNode> UDataflowEdNode::GetDataflowNodeFromPin(const UEdGraphPin & Pin)
```

AST · строки 436–443

```
438 Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin.GetOwningNode()))
440   Возвращает EdNode->GetDataflowNode()
442 Возвращает {}
```

<a id="sym-1272436"></a>

## UDataflowEdNode::GetDataflowInputFromPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 445 · function

```
const FDataflowInput * UDataflowEdNode::GetDataflowInputFromPin(const UEdGraphPin & Pin)
```

AST · строки 445–455

```
447 Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNodeFromPin(Pin))
449   Если (Pin.Direction == EEdGraphPinDirection::EGPD_Input)
451     Возвращает DataflowNode->FindInput(Pin.PinName)
454 Возвращает nullptr
```

<a id="sym-1272437"></a>

## UDataflowEdNode::GetDataflowOutputFromPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 457 · function

```
const FDataflowOutput * UDataflowEdNode::GetDataflowOutputFromPin(const UEdGraphPin & Pin)
```

AST · строки 457–467

```
459 Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNodeFromPin(Pin))
461   Если (Pin.Direction == EEdGraphPinDirection::EGPD_Output)
463     Возвращает DataflowNode->FindOutput(Pin.PinName)
466 Возвращает nullptr
```

<a id="sym-1272438"></a>

## UDataflowEdNode::CanConnectPins

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 469 · function

```
bool UDataflowEdNode::CanConnectPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

AST · строки 469–481

```
471 Вызывает ensure(OutputPin.Direction == EEdGraphPinDirection::EGPD_Output && InputPin.Direction == EEdGraphPinDirection::EGPD_Input)
473 Объявляет — const TSharedPtr<UE::Dataflow::FGraph> Graph = GetDataflowGraphFromPin(OutputPin);
474 Объявляет — const FDataflowOutput* Output = GetDataflowOutputFromPin(OutputPin);
475 Объявляет — const FDataflowInput* Input = GetDataflowInputFromPin(InputPin);
476 Если (Graph && Output && Input)
478   Возвращает Graph->CanConnect(*Output, *Input)
480 Возвращает false
```

<a id="sym-1272439"></a>

## UDataflowEdNode::CanConvertPins

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 483 · function

```
bool UDataflowEdNode::CanConvertPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

AST · строки 483–495

```
485 Вызывает ensure(OutputPin.Direction == EEdGraphPinDirection::EGPD_Output && InputPin.Direction == EEdGraphPinDirection::EGPD_Input)
487 Объявляет — const FDataflowOutput* Output = GetDataflowOutputFromPin(OutputPin);
488 Объявляет — const FDataflowInput* Input = GetDataflowInputFromPin(InputPin);
489 Если (Output && Input)
491   Объявляет — const FName AutoConvertNodeName = UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeTypeStatic(Output->GetType(), Input->GetType());
492   Возвращает AutoConvertNodeName != NAME_None
494 Возвращает false
```

<a id="sym-1272440"></a>

## UDataflowEdNode::UpdatePinsDefaultValuesFromNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 498 · function

```
void UDataflowEdNode::UpdatePinsDefaultValuesFromNode()
```

AST · строки 498–540

```
500 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
501   Если (!DataflowGraph || !DataflowNodeGuid.IsValid())
503     Завершает вызов без значения
505   Объявляет — TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid);
506   Если (!DataflowNode)
508     Завершает вызов без значения
511   Если (bEditablePinReentranceGuard)
513     Завершает вызов без значения
516   Записывает в bEditablePinReentranceGuard значение true
518   Перебор — for (UEdGraphPin* Pin : GetAllPins())
520     Если (ensure(Pin) && Pin->Direction == EEdGraphPinDirection::EGPD_Input)
522       Если (SupportsEditablePinType(*Pin))
524         Если (const FDataflowInput* DataflowInput = DataflowNode->FindInput(Pin->GetFName()))
526           Если (const FProperty* Property = DataflowInput->GetProperty())
528             Вызывает Pin->DefaultValue.Empty()
529             Объявляет — const void* SourceValue = DataflowInput->RealAddress();
531             Вызывает Property->ExportText_Direct(Pin->DefaultValue, SourceValue, SourceValue, nullptr, PPF_None)
538   Записывает в bEditablePinReentranceGuard значение false
```

<a id="sym-1272441"></a>

## UDataflowEdNode::AddOptionPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 542 · function

```
void UDataflowEdNode::AddOptionPin()
```

AST · строки 542–574

```
544 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
545   Если (DataflowGraph && DataflowNodeGuid.IsValid())
549     Если (const TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
551       Объявляет — const TArray<UE::Dataflow::FPin> AddedPins = DataflowNode->AddPins();
552       Перебор — for (const UE::Dataflow::FPin& Pin : AddedPins)
554         Выбор ветви — switch (Pin.Direction)
556           Ветка UE::Dataflow::FPin::EDirection::INPUT
557           Ветка UE::Dataflow::FPin::EDirection::OUTPUT
558             Вызывает CreateEdPin(Pin)
559             Вызывает ReconstructNode()
560             Выходит из ближайшего цикла или switch — break;
561           Ветка default
562             Выходит из ближайшего цикла или switch — break;
568     Если (UEdGraph* const ParentGraph = GetGraph())
570       Вызывает ParentGraph->NotifyGraphChanged()
```

<a id="sym-1272442"></a>

## UDataflowEdNode::RemoveOptionPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 576 · function

```
void UDataflowEdNode::RemoveOptionPin()
```

AST · строки 576–614

```
578 Ветка препроцессора — #if WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
579   Если (DataflowGraph && DataflowNodeGuid.IsValid())
583     Если (const TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
585       Объявляет — const TArray<UE::Dataflow::FPin> RemovePins = DataflowNode->GetPinsToRemove();
586       Объявляет — UE::Dataflow::FDataflowNodePauseInvalidationScope PauseInvalidationScope(DataflowNode.Get());
587       Перебор — for (const UE::Dataflow::FPin& Pin : RemovePins)
589         Выбор ветви — switch (Pin.Direction)
591           Ветка UE::Dataflow::FPin::EDirection::INPUT
592           Ветка UE::Dataflow::FPin::EDirection::OUTPUT
593             Если (UEdGraphPin* const EdPin = FindPin(Pin.Name, UE::Dataflow::Private::DataflowDirectionToEdPinDirection(Pin.Direction)))
595               Объявляет — constexpr bool bNotifyNodes = true;
596               Вызывает EdPin->BreakAllPinLinks(bNotifyNodes)
597               Вызывает RemovePin(EdPin)
598               Вызывает ReconstructNode()
600             Выходит из ближайшего цикла или switch — break;
601           Ветка default
602             Выходит из ближайшего цикла или switch — break;
608     Если (UEdGraph* const ParentGraph = GetGraph())
610       Вызывает ParentGraph->NotifyGraphChanged()
```

<a id="sym-1272443"></a>

## UDataflowEdNode::PinIsCompatibleWithType

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 616 · function

```
bool UDataflowEdNode::PinIsCompatibleWithType(const UEdGraphPin & Pin,const FEdGraphPinType & PinType) const
```

AST · строки 616–633

```
618 Ветка препроцессора — #if WITH_EDITOR
619   Вызывает check(Pin.GetOwningNode() == this)
620   Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
622     Если (Pin.Direction == EEdGraphPinDirection::EGPD_Input)
624       Возвращает DataflowNode->InputSupportsType(Pin.GetFName(), PinType.PinCategory)
626     Если (Pin.Direction == EEdGraphPinDirection::EGPD_Output)
628       Возвращает DataflowNode->OutputSupportsType(Pin.GetFName(), PinType.PinCategory)
632 Возвращает false
```

<a id="sym-1272444"></a>

## UDataflowEdNode::HasAnyWatchedConnection

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 635 · function

```
bool UDataflowEdNode::HasAnyWatchedConnection() const
```

AST · строки 635–638

```
637 Возвращает (WatchedConnections.Num() > 0)
```

<a id="sym-1272445"></a>

## UDataflowEdNode::IsConnectionWatched

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 640 · function

```
bool UDataflowEdNode::IsConnectionWatched(const FDataflowConnection & Connection) const
```

AST · строки 640–643

```
642 Возвращает WatchedConnections.Contains(Connection.GetGuid())
```

<a id="sym-1272446"></a>

## UDataflowEdNode::WatchConnection

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 645 · function

```
void UDataflowEdNode::WatchConnection(const FDataflowConnection & Connection,bool Value)
```

AST · строки 645–655

```
647 Если (Value)
649   Вызывает WatchedConnections.AddUnique(Connection.GetGuid())
651 Иначе
653   Вызывает WatchedConnections.Remove(Connection.GetGuid())
```

<a id="sym-1272447"></a>

## UDataflowEdNode::IsPinWatched

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 657 · function

```
bool UDataflowEdNode::IsPinWatched(const UEdGraphPin * Pin) const
```

AST · строки 657–664

```
659 Если (FDataflowConnection* Connection = UDataflowEdNode::GetConnectionFromPin(Pin))
661   Возвращает IsConnectionWatched(*Connection)
663 Возвращает false
```

<a id="sym-1272448"></a>

## UDataflowEdNode::WatchPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 666 · function

```
void UDataflowEdNode::WatchPin(const UEdGraphPin * Pin,bool bWatch)
```

AST · строки 666–672

```
668 Если (FDataflowConnection* Connection = UDataflowEdNode::GetConnectionFromPin(Pin))
670   Вызывает WatchConnection(*Connection, bWatch)
```

<a id="sym-1272449"></a>

## UDataflowEdNode::PinConnectionListChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 677 · function

```
void UDataflowEdNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 677–785

```
679 Если (ensure(IsBound()))
681   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
683     Вызывает check(Pin)
686     Объявляет — auto MatchesConnection = [this](const UEdGraphPin* const Pin, const FDataflowConnection* const Connection) -> bool { if (const UDataflowEdNode* const LinkedNode = Cast<UDataflowEdNode>(Pin->GetOwningNode())) { if (ensure(LinkedNode->IsBound())) { if (const TSharedPtr<FDataflowNode> LinkedDataflowNode = DataflowGraph->FindBaseNode(LinkedNode->GetDataflowNodeGuid())) { return (Pin->Direction == EEdGraphPinDirection::EGPD_Input && Connection == LinkedDataflowNode->FindInput(FName(Pin->GetName()))) || (Pin->Direction == EEdGraphPinDirection::EGPD_Output && Connection == LinkedDataflowNode->FindOutput(FName(Pin->GetName()))); } } } return false; };
705     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
707       Если (FDataflowInput* const ConnectionInput = DataflowNode->FindInput(FName(Pin->GetName())))
710         Перебор — for (const UEdGraphPin* const LinkedCon : Pin->LinkedTo)
712           Объявляет — UDataflowEdNode* const LinkedNode = Cast<UDataflowEdNode>(LinkedCon->GetOwningNode());
713           Если (ensure(LinkedNode && LinkedNode->IsBound()))
715             Если (const TSharedPtr<FDataflowNode> LinkedDataflowNode = DataflowGraph->FindBaseNode(LinkedNode->GetDataflowNodeGuid()))
717               Если (FDataflowOutput* const LinkedConOutput = LinkedDataflowNode->FindOutput(FName(LinkedCon->GetName())))
719                 Если (ConnectionInput->GetConnectedOutputs().Find(LinkedConOutput) == INDEX_NONE)
721                   Вызывает DataflowGraph->Connect(LinkedConOutput, ConnectionInput)
722                   Вызывает UpdatePinsFromDataflowNode()
723                   Вызывает LinkedNode->UpdatePinsFromDataflowNode()
730         Если (FDataflowOutput* const ConnectedOutput = ConnectionInput->GetConnection())
732           Если (!Pin->LinkedTo.FindByPredicate( [this, ConnectedOutput, &MatchesConnection](const UEdGraphPin* const LinkedCon) -> bool { return MatchesConnection(LinkedCon, ConnectedOutput); }))
738             Вызывает DataflowGraph->Disconnect(ConnectedOutput, ConnectionInput)
743     Иначе
743       Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
746         Перебор — for (UEdGraphPin* const LinkedPin : Pin->LinkedTo)
748           Вызывает LinkedPin->GetOwningNode()->PinConnectionListChanged(LinkedPin)
752         Если (FDataflowOutput* const ConnectionOutput = DataflowNode->FindOutput(FName(Pin->GetName())))
754           Объявляет — const TArray<FDataflowInput*> InputsToDisconnect = ConnectionOutput->GetConnections().FilterByPredicate( [this, &Pin, &MatchesConnection](FDataflowInput* const ConnectedInput) -> bool { return ensure(ConnectedInput) && !Pin->LinkedTo.FindByPredicate( [this, ConnectedInput, &MatchesConnection](const UEdGraphPin* const LinkedCon) -> bool { return MatchesConnection(LinkedCon, ConnectedInput); }); });
764           Объявляет — UDataflow* const DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(GetGraph());
765           Перебор — for (FDataflowInput* const ConnectedInput : InputsToDisconnect)
767             Объявляет — const TObjectPtr<UDataflowEdNode> InputEdNode = DataflowAsset->FindEdNodeByDataflowNodeGuid(ConnectedInput->GetOwningNodeGuid());
768             Если (ensure(InputEdNode))
770               Объявляет — UEdGraphPin* const InputPin = InputEdNode->FindPin(ConnectedInput->GetName(), EEdGraphPinDirection::EGPD_Input);
771               Если (ensure(InputPin))
775                 Вызывает InputEdNode->PinConnectionListChanged(InputPin)
784 Вызывает Super::PinConnectionListChanged(Pin)
```

<a id="sym-1272450"></a>

## UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0302

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 687 · function

```
bool UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0302(const UEdGraphPin* const Pin, const FDataflowConnection* const Connection)
```

Лямбда AST · строки 687–703

```
686 Захват лямбды — [this]
688 Если (const UDataflowEdNode* const LinkedNode = Cast<UDataflowEdNode>(Pin->GetOwningNode()))
690   Если (ensure(LinkedNode->IsBound()))
692     Если (const TSharedPtr<FDataflowNode> LinkedDataflowNode = DataflowGraph->FindBaseNode(LinkedNode->GetDataflowNodeGuid()))
694       Возвращает (Pin->Direction == EEdGraphPinDirection::EGPD_Input && Connection == LinkedDataflowNode->FindInput(FName(Pin->GetName()))) || (Pin->Direction == EEdGraphPinDirection::EGPD_Output && Connection == LinkedDataflowNode->FindOutput(FName(Pin->GetName())))
702 Возвращает false
```

<a id="sym-1272451"></a>

## UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0402

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 734 · function

```
bool UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0402(const UEdGraphPin* const LinkedCon)
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — [this, ConnectedOutput, &MatchesConnection]
735 Возвращает MatchesConnection(LinkedCon, ConnectedOutput)
```

<a id="sym-1272452"></a>

## UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0502

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 757 · function

```
bool UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0502(FDataflowInput* const ConnectedInput)
```

Лямбда AST · строки 757–763

```
756 Захват лямбды — [this, &Pin, &MatchesConnection]
758 Возвращает ensure(ConnectedInput) && !Pin->LinkedTo.FindByPredicate( [this, ConnectedInput, &MatchesConnection](const UEdGraphPin* const LinkedCon) -> bool { return MatchesConnection(LinkedCon, ConnectedInput); })
```

<a id="sym-1272453"></a>

## UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0502::__anon0cefc6fb0602

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 760 · function

```
bool UDataflowEdNode::PinConnectionListChanged::__anon0cefc6fb0502::__anon0cefc6fb0602(const UEdGraphPin* const LinkedCon)
```

Лямбда AST · строки 760–762

```
759 Захват лямбды — [this, ConnectedInput, &MatchesConnection]
761 Возвращает MatchesConnection(LinkedCon, ConnectedInput)
```

<a id="sym-1272454"></a>

## UDataflowEdNode::Serialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 789 · function

```
void UDataflowEdNode::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 789–828

```
791 Вызывает Super::Serialize(Ar)
792 Операция — Ar << DataflowNodeGuid
793 Ветка препроцессора — #if WITH_EDITOR
794   Если (Ar.IsTransacting())
796     Объявляет — const UDataflow* const DataflowObject = UDataflow::GetDataflowAssetFromEdGraph(GetGraph());
797     Объявляет — bool bCanSerializeNode = !DataflowObject || DataflowObject->IsPerNodeTransactionSerializationEnabled();
799     Объявляет — TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNode();
802     Объявляет — const bool bNodeSerializable = bCanSerializeNode && DataflowNode.IsValid();
803     Если (Ar.IsLoading())
805       Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_READ_BEGIN(bNodeSerializable)
809       Вызывает DATAFLOW_OPTIONAL_BLOCK_READ_ELSE()
810       Вызывает DATAFLOW_OPTIONAL_BLOCK_READ_END()
812     Иначе
812       Если (Ar.IsSaving())
814         Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_WRITE_BEGIN()
821         Вызывает DATAFLOW_OPTIONAL_BLOCK_WRITE_END()
826   Вызывает RemoveSpacesInAllPinTypes()
```

<a id="sym-1272455"></a>

## UDataflowEdNode::RemoveSpacesInAllPinTypes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 830 · function

```
void UDataflowEdNode::RemoveSpacesInAllPinTypes()
```

AST · строки 830–846

```
832 Ветка препроцессора — #if WITH_EDITOR
833   Перебор — for (UEdGraphPin* Pin : this->GetAllPins())
835     Если (Pin)
837       Объявляет — FString PinTypeString{ Pin->PinType.PinCategory.ToString() };
838       Если (PinTypeString.Contains(TEXT(" ")))
840         Вызывает PinTypeString.RemoveSpacesInline()
841         Записывает в Pin->PinType.PinCategory значение FName(PinTypeString)
```

<a id="sym-1272456"></a>

## UDataflowEdNode::GetNodeTitle

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 850 · function

```
FText UDataflowEdNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 850–853

```
852 Возвращает FText::FromString(GetName())
```

<a id="sym-1272457"></a>

## UDataflowEdNode::GetIconFromNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 855 · function

```
FSlateIcon UDataflowEdNode::GetIconFromNode(const FDataflowNode & DataflowNode)
```

AST · строки 855–873

```
857 Объявляет — FSlateIcon Icon;
858 Если (const FString* IconName = DataflowNode.TypedScriptStruct()->FindMetaData("Icon"))
860   Объявляет — FName StyleSheetName = FAppStyle::GetAppStyleSetName();
861   Если (const FString* StyleName = DataflowNode.TypedScriptStruct()->FindMetaData("Style"))
863     Записывает в StyleSheetName значение FName(*StyleName)
865   Записывает в Icon значение FSlateIcon(StyleSheetName, FName(*IconName))
867 Иначе
870   Записывает в Icon значение UE::Dataflow::FIconCategoryRegistry::Get().GetCategoryIcon(DataflowNode.GetCategory())
872 Возвращает Icon
```

<a id="sym-1272458"></a>

## UDataflowEdNode::GetIconAndTint

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 875 · function

```
FSlateIcon UDataflowEdNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 875–883

```
877 Объявляет — FSlateIcon Icon;
878 Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
880   Записывает в Icon значение UDataflowEdNode::GetIconFromNode(*DataflowNode)
882 Возвращает Icon
```

<a id="sym-1272459"></a>

## UDataflowEdNode::ShowPaletteIconOnNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 885 · function

```
bool UDataflowEdNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 885–888

```
887 Возвращает true
```

<a id="sym-1272460"></a>

## UDataflowEdNode::GetNodeTitleColor

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 890 · function

```
FLinearColor UDataflowEdNode::GetNodeTitleColor() const
```

AST · строки 890–905

```
892 Если (const TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
894   Если (DataflowNode->IsFrozen())
896     Возвращает UE::Dataflow::Private::FrozenTitleColor
898   Иначе
898     Если (DataflowNode->IsColorOverriden())
900       Возвращает DataflowNode->GetOverrideColor()
902   Возвращает UE::Dataflow::FNodeColorsRegistry::Get().GetNodeTitleColor(DataflowNode->GetCategory())
904 Возвращает FDataflowNode::DefaultNodeTitleColor
```

<a id="sym-1272461"></a>

## UDataflowEdNode::GetNodeBodyTintColor

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 907 · function

```
FLinearColor UDataflowEdNode::GetNodeBodyTintColor() const
```

AST · строки 907–918

```
909 Если (const TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
911   Если (DataflowNode->IsFrozen())
913     Возвращает UE::Dataflow::Private::FrozenBodyTintColor
915   Возвращает UE::Dataflow::FNodeColorsRegistry::Get().GetNodeBodyTintColor(DataflowNode->GetCategory())
917 Возвращает FDataflowNode::DefaultNodeBodyTintColor
```

<a id="sym-1272462"></a>

## UDataflowEdNode::GetTooltipText

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 920 · function

```
FText UDataflowEdNode::GetTooltipText() const
```

AST · строки 920–929

```
922 Если (const TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
924   Возвращает FText::FromString(DataflowNode->GetToolTip())
927 Возвращает FText::FromString("")
```

<a id="sym-1272463"></a>

## UDataflowEdNode::GetPinDisplayName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 931 · function

```
FText UDataflowEdNode::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 931–945

```
933 Если (Pin)
935   Если (const TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
937     Объявляет — const FText DisplayName = DataflowNode->GetPinDisplayName(Pin->PinName, UE::Dataflow::Private::EdPinDirectionToDataflowDirection(Pin->Direction));
938     Если (!DisplayName.IsEmpty())
940       Возвращает DisplayName
944 Возвращает Super::GetPinDisplayName(Pin)
```

<a id="sym-1272464"></a>

## UDataflowEdNode::GetPinHoverText

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 947 · function

```
void UDataflowEdNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 947–1001

```
949 Если (const TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
951   Объявляет — const UE::Dataflow::FPin::EDirection PinDirection = UE::Dataflow::Private::EdPinDirectionToDataflowDirection(Pin.Direction);
953   Объявляет — FString MetaDataStr;
954   Объявляет — TArray<FString> PinMetaData = DataflowNode->GetPinMetaData(Pin.PinName, PinDirection);
956   Если (Pin.Direction == EGPD_Input && PinMetaData.Contains(FDataflowNode::DataflowIntrinsic.ToString()))
958     Записывает в MetaDataStr значение "[Intrinsic]"
960   Если (Pin.Direction == EGPD_Output && PinMetaData.Contains(FDataflowNode::DataflowPassthrough.ToString()))
962     Записывает в MetaDataStr значение "[Passthrough]"
965   Объявляет — FString NameStr = Pin.PinName.ToString();
966   Если (MetaDataStr.Len() > 0)
968     Вызывает NameStr.Appendf(TEXT(" %s"), *MetaDataStr)
972   Объявляет — FString TypeNameStr = Pin.PinType.PinCategory.ToString();
974   Объявляет — const FDataflowConnection* Connection = nullptr;
975   Если (Pin.Direction == EGPD_Input)
977     Записывает в Connection значение DataflowNode->FindInput(Pin.PinName)
979   Иначе
979     Если (Pin.Direction == EGPD_Output)
981       Записывает в Connection значение DataflowNode->FindOutput(Pin.PinName)
983   Если (Connection)
985     Записывает в TypeNameStr значение Connection->GetPropertyTypeNameTooltip()
988   Объявляет — const FString PropertyTooltip = DataflowNode->GetPinToolTip(Pin.PinName, PinDirection);
991   Если (PropertyTooltip.IsEmpty())
993     Вызывает HoverTextOut.Appendf(TEXT("%s\n%s"), *NameStr, *TypeNameStr)
995   Иначе
997     Вызывает HoverTextOut.Appendf(TEXT("%s\n%s\n\n%s"), *NameStr, *TypeNameStr, *PropertyTooltip)
```

<a id="sym-1272465"></a>

## UDataflowEdNode::AutowireNewNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1003 · function

```
void UDataflowEdNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 1003–1055

```
1005 Объявляет — const UEdGraph* EdGraph = this->GetGraph();
1006 Если (EdGraph == nullptr)
1008   Завершает вызов без значения
1011 Если (!DataflowGraph || !FromPin)
1013   Завершает вызов без значения
1016 Если (UEdGraphNode* FromGraphNode = FromPin->GetOwningNode())
1018   Если (FromPin->Direction == EEdGraphPinDirection::EGPD_Output)
1020     Перебор — for (UEdGraphPin* InputPin : this->GetAllPins())
1022       Если (InputPin && InputPin->Direction == EEdGraphPinDirection::EGPD_Input)
1024         Если (UDataflowEdNode::CanConnectPins(*FromPin, *InputPin))
1026           Если (EdGraph->GetSchema()->TryCreateConnection(FromPin, InputPin))
1028             Вызывает FromGraphNode->NodeConnectionListChanged()
1029             Вызывает this->NodeConnectionListChanged()
1030             Завершает вызов без значения
1036   Если (FromPin->Direction == EEdGraphPinDirection::EGPD_Input)
1038     Перебор — for (UEdGraphPin* OutputPin : this->GetAllPins())
1040       Если (OutputPin && OutputPin->Direction == EEdGraphPinDirection::EGPD_Output)
1042         Если (UDataflowEdNode::CanConnectPins(*OutputPin, *FromPin))
1044           Если (EdGraph->GetSchema()->TryCreateConnection(FromPin, OutputPin))
1046             Вызывает FromGraphNode->NodeConnectionListChanged()
1047             Вызывает this->NodeConnectionListChanged()
1048             Завершает вызов без значения
```

<a id="sym-1272466"></a>

## UDataflowEdNode::OnPinRemoved

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1057 · function

```
void UDataflowEdNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

AST · строки 1057–1083

```
1059 Если (DataflowGraph && DataflowNodeGuid.IsValid())
1061   Если (const TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(DataflowNodeGuid))
1063     Если (InRemovedPin->Direction == EEdGraphPinDirection::EGPD_Input)
1065       Если (FDataflowInput* Con = DataflowNode->FindInput(FName(InRemovedPin->GetName())))
1067         Объявляет — const UE::Dataflow::FPin Pin = { UE::Dataflow::FPin::EDirection::INPUT, Con->GetType(), Con->GetName() };
1068         Вызывает DataflowNode->OnPinRemoved(Pin)
1069         Вызывает DataflowNode->UnregisterPinConnection(Pin)
1072     Иначе
1072       Если (InRemovedPin->Direction == EEdGraphPinDirection::EGPD_Output)
1074         Если (FDataflowOutput* Con = DataflowNode->FindOutput(FName(InRemovedPin->GetName())))
1076           Объявляет — const UE::Dataflow::FPin Pin = { UE::Dataflow::FPin::EDirection::OUTPUT, Con->GetType(), Con->GetName() };
1077           Вызывает DataflowNode->OnPinRemoved(Pin)
1078           Вызывает DataflowNode->UnregisterPinConnection(Pin)
```

<a id="sym-1272467"></a>

## UDataflowEdNode::ShouldDrawNodeAsControlPointOnly

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1085 · function

```
bool UDataflowEdNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 1085–1098

```
1087 Вызывает UEdGraphNode::ShouldDrawNodeAsControlPointOnly(OutInputPinIndex, OutOutputPinIndex)
1088 Если (const TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
1090   Если (DataflowNode->GetType() == FDataflowReRouteNode::StaticType())
1092     Записывает в OutInputPinIndex значение 0
1093     Записывает в OutOutputPinIndex значение 1
1094     Возвращает true
1097 Возвращает false
```

<a id="sym-1272468"></a>

## UDataflowEdNode::PostEditUndo

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1100 · function

```
void UDataflowEdNode::PostEditUndo()
```

AST · строки 1100–1124

```
1102 Вызывает Super::PostEditUndo()
1104 Вызывает UnRegisterDelegateHandle()
1107 Если (UEdGraph* const ParentGraph = GetGraph())
1109   Если (IsValid(ParentGraph) && ParentGraph->Schema)
1111     Вызывает ParentGraph->NotifyGraphChanged()
1116 Перебор — for (UEdGraphPin* const Pin : GetAllPins())
1118   Вызывает PinConnectionListChanged(Pin)
1121 Вызывает RegisterDelegateHandle()
1123 Вызывает ScheduleNodeInvalidation()
```

<a id="sym-1272469"></a>

## UDataflowEdNode::PinDefaultValueChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1126 · function

```
void UDataflowEdNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST с фрагментами · строки 1126–1179

```
1128 Если (bEditablePinReentranceGuard)
1130   Завершает вызов без значения
1133 Если (Pin && SupportsEditablePinType(*Pin))
1135   Если (TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNode())
1137     Если (const FDataflowInput* Input = DataflowNode->FindInput(Pin->PinName))
1139       Если (FProperty* Property = const_cast<FProperty*>(Input->GetProperty()))
1141         Записывает в bEditablePinReentranceGuard значение true
1142         Операция — ON_SCOPE_EXIT{ bEditablePinReentranceGuard = false; }
1144         Объявляет — const FName PropertyType = FDataflowConnection::GetTypeNameFromProperty(Property);
1145         Объявляет — const FString PinStringValue = Pin->GetDefaultAsString();
1146         Если (PropertyType == Pin->PinType.PinCategory)
1149           Объявляет — void* TargetAddress = Input->RealAddress();
1150           Если (PropertyType == TDataflowPolicyTypeName<bool>::GetName())
1152             Объявляет — const bool bValue = PinStringValue.ToBool();
1153             Вызывает Property->CopyCompleteValue(TargetAddress, &bValue)
1155           Иначе
1155             Если (PropertyType == TDataflowPolicyTypeName<int>::GetName())
1157               Объявляет — const int32 IntValue = (PinStringValue.IsNumeric()) ? FCString::Atoi(*PinStringValue) : 0;
1158               Вызывает Property->CopyCompleteValue(TargetAddress, &IntValue)
1160             Иначе
1160               Если (PropertyType == TDataflowPolicyTypeName<float>::GetName())
1162                 Объявляет — const float FloatValue = (PinStringValue.IsNumeric()) ? FCString::Atof(*PinStringValue) : 0;
1163                 Вызывает Property->CopyCompleteValue(TargetAddress, &FloatValue)
1165               Иначе
1165                 Если (PropertyType == TDataflowPolicyTypeName<FString>::GetName())
1167                   Вызывает Property->CopyCompleteValue(TargetAddress, &PinStringValue)
1173           Вызывает ScheduleNodeInvalidation()
```

<a id="sym-1272470"></a>

## UDataflowEdNode::ScheduleNodeInvalidation

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1181 · function

```
void UDataflowEdNode::ScheduleNodeInvalidation()
```

AST · строки 1181–1193

```
1183 Если (TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNode())
1185   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakNode = DataflowNode.ToWeakPtr()]() { if (TSharedPtr<FDataflowNode> DataflowNode = WeakNode.Pin()) { DataflowNode->Invalidate(); } })
```

<a id="sym-1272471"></a>

## UDataflowEdNode::ScheduleNodeInvalidation::__anon0cefc6fb0702

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1186 · function

```
UDataflowEdNode::ScheduleNodeInvalidation::__anon0cefc6fb0702()
```

Лямбда AST · строки 1186–1191

```
1185 Захват лямбды — [WeakNode = DataflowNode.ToWeakPtr()]
1187 Если (TSharedPtr<FDataflowNode> DataflowNode = WeakNode.Pin())
1189   Вызывает DataflowNode->Invalidate()
```

<a id="sym-1272472"></a>

## UDataflowEdNode::HideAllInputPins

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1195 · function

```
void UDataflowEdNode::HideAllInputPins()
```

AST · строки 1195–1223

```
1197 Объявляет — bool bAnyHidden = false;
1198 Если (TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNode())
1200   Объявляет — TArray<FDataflowInput*> Inputs = DataflowNode->GetInputs();
1201   Перебор — for (FDataflowInput* const Input : Inputs)
1203     Если (Input->GetCanHidePin() && !Input->GetPinIsHidden())
1205       Вызывает Input->SetPinIsHidden(true)
1206       Если (!bAnyHidden)
1208         Вызывает Modify()
1209         Записывает в bAnyHidden значение true
1211       Объявляет — UEdGraphPin* const EdPin = FindPin(Input->GetName(), EEdGraphPinDirection::EGPD_Input);
1212       Вызывает check(EdPin)
1213       Вызывает EdPin->Modify()
1214       Записывает в EdPin->bHidden значение true
1219 Если (bAnyHidden)
1221   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-1272473"></a>

## UDataflowEdNode::ShowAllInputPins

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1225 · function

```
void UDataflowEdNode::ShowAllInputPins()
```

AST · строки 1225–1253

```
1227 Объявляет — bool bAnyUnhidden = false;
1228 Если (TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNode())
1230   Объявляет — TArray<FDataflowInput*> Inputs = DataflowNode->GetInputs();
1231   Перебор — for (FDataflowInput* const Input : Inputs)
1233     Если (Input->GetCanHidePin() && Input->GetPinIsHidden())
1235       Вызывает Input->SetPinIsHidden(false)
1236       Если (!bAnyUnhidden)
1238         Вызывает Modify()
1239         Записывает в bAnyUnhidden значение true
1241       Объявляет — UEdGraphPin* const EdPin = FindPin(Input->GetName(), EEdGraphPinDirection::EGPD_Input);
1242       Вызывает check(EdPin)
1243       Вызывает EdPin->Modify()
1244       Записывает в EdPin->bHidden значение false
1249 Если (bAnyUnhidden)
1251   Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-1272474"></a>

## UDataflowEdNode::ToggleHideInputPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1255 · function

```
void UDataflowEdNode::ToggleHideInputPin(FName PinName)
```

AST · строки 1255–1274

```
1257 Если (TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNode())
1259   Если (FDataflowInput* const Input = DataflowNode->FindInput(PinName))
1261     Если (ensure(Input->GetCanHidePin()))
1263       Объявляет — const bool bWasHidden = Input->GetPinIsHidden();
1264       Вызывает Input->SetPinIsHidden(!bWasHidden)
1265       Вызывает Modify()
1266       Объявляет — UEdGraphPin* const EdPin = FindPin(Input->GetName(), EEdGraphPinDirection::EGPD_Input);
1267       Вызывает check(EdPin)
1268       Вызывает EdPin->Modify()
1269       Записывает в EdPin->bHidden значение !bWasHidden
1270       Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-1272475"></a>

## UDataflowEdNode::CanToggleHideInputPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1276 · function

```
bool UDataflowEdNode::CanToggleHideInputPin(FName PinName) const
```

AST · строки 1276–1289

```
1278 Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
1280   Если (const FDataflowInput* const Input = DataflowNode->FindInput(PinName))
1282     Если (Input->GetCanHidePin() && !Input->HasAnyConnections())
1284       Возвращает true
1288 Возвращает false
```

<a id="sym-1272476"></a>

## UDataflowEdNode::IsInputPinShown

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1291 · function

```
bool UDataflowEdNode::IsInputPinShown(FName PinName) const
```

AST · строки 1291–1301

```
1293 Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
1295   Если (const FDataflowInput* const Input = DataflowNode->FindInput(PinName))
1297     Возвращает !Input->GetPinIsHidden()
1300 Возвращает false
```

<a id="sym-1272477"></a>

## UDataflowEdNode::GetRenderParameters

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1305 · function

```
TArray<UE::Dataflow::FRenderingParameter> UDataflowEdNode::GetRenderParameters() const
```

AST · строки 1305–1312

```
1307 Если (TSharedPtr<const FDataflowNode> DataflowNode = GetDataflowNode())
1309   Возвращает DataflowNode->GetRenderParameters()
1311 Возвращает TArray<UE::Dataflow::FRenderingParameter>()
```

<a id="sym-1272478"></a>

## UDataflowEdNode::RegisterDelegateHandle

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1314 · function

```
void UDataflowEdNode::RegisterDelegateHandle()
```

AST · строки 1314–1336

```
1316 Ветка препроцессора — #if WITH_EDITOR
1317   Вызывает ensure(!OnNodeInvalidatedDelegateHandle.IsValid())
1318   Записывает в OnNodeInvalidatedDelegateHandle значение FDataflowNodeDelegates::OnNodeInvalidated.AddWeakLambda(this, [this](FDataflowNode& InDataflowNode) { if (IsInGameThread() || IsInSlateThread()) { if (InDataflowNode.GetGuid() == GetDataflowNodeGuid()) { if (UEdGraph* EdGraph = GetGraph()) { EdGraph->NotifyNodeChanged(this); if (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph)) { FDataflowAssetDelegates::OnNodeInvalidated.Broadcast(*DataflowAsset, InDataflowNode); } } } } })
```

<a id="sym-1272479"></a>

## UDataflowEdNode::RegisterDelegateHandle::__anon0cefc6fb0802

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1319 · function

```
UDataflowEdNode::RegisterDelegateHandle::__anon0cefc6fb0802(FDataflowNode& InDataflowNode)
```

Лямбда AST · строки 1319–1334

```
1318 Захват лямбды — [this]
1320 Если (IsInGameThread() || IsInSlateThread())
1322   Если (InDataflowNode.GetGuid() == GetDataflowNodeGuid())
1324     Если (UEdGraph* EdGraph = GetGraph())
1326       Вызывает EdGraph->NotifyNodeChanged(this)
1327       Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph))
1329         Вызывает FDataflowAssetDelegates::OnNodeInvalidated.Broadcast(*DataflowAsset, InDataflowNode)
```

<a id="sym-1272480"></a>

## UDataflowEdNode::UnRegisterDelegateHandle

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1338 · function

```
void UDataflowEdNode::UnRegisterDelegateHandle()
```

AST · строки 1338–1347

```
1340 Ветка препроцессора — #if WITH_EDITOR
1341   Если (OnNodeInvalidatedDelegateHandle.IsValid())
1343     Вызывает FDataflowNodeDelegates::OnNodeInvalidated.Remove(OnNodeInvalidatedDelegateHandle)
1344     Вызывает OnNodeInvalidatedDelegateHandle.Reset()
```

<a id="sym-1272481"></a>

## UDataflowEdNode::SetDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1349 · function

```
void UDataflowEdNode::SetDataflowNodeGuid(FGuid InGuid)
```

AST · строки 1349–1356

```
1351 Вызывает UnRegisterDelegateHandle()
1353 Записывает в DataflowNodeGuid значение InGuid
1355 Вызывает RegisterDelegateHandle()
```

<a id="sym-1272482"></a>

## UDataflowEdNode::GetDataflowNodeFromEdNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1358 · function

```
TSharedPtr<FDataflowNode> UDataflowEdNode::GetDataflowNodeFromEdNode(UEdGraphNode * EdNode)
```

AST · строки 1358–1365

```
1360 Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
1362   Возвращает DataflowEdNode->GetDataflowNode()
1364 Возвращает {}
```

<a id="sym-1272483"></a>

## UDataflowEdNode::GetDataflowNodeFromEdNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1367 · function

```
TSharedPtr<const FDataflowNode> UDataflowEdNode::GetDataflowNodeFromEdNode(const UEdGraphNode * EdNode)
```

AST · строки 1367–1374

```
1369 Если (const UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
1371   Возвращает DataflowEdNode->GetDataflowNode()
1373 Возвращает {}
```

<a id="sym-1272484"></a>

## UDataflowEdNode::GetConnectionFromPin

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEdNode.cpp, строка 1376 · function

```
FDataflowConnection * UDataflowEdNode::GetConnectionFromPin(const UEdGraphPin * Pin)
```

AST · строки 1376–1399

```
1378 Ветка препроцессора — #if WITH_EDITOR
1379   Объявляет — FDataflowConnection* DataflowConnection = nullptr;
1380   Если (Pin)
1382     Если (TSharedPtr<FDataflowNode> DataflowNode = GetDataflowNodeFromEdNode(Pin->GetOwningNode()))
1384       Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
1386         Записывает в DataflowConnection значение DataflowNode->FindInput(Pin->PinName)
1388       Иначе
1388         Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
1390           Записывает в DataflowConnection значение DataflowNode->FindOutput(Pin->PinName)
1394   Возвращает DataflowConnection
1395   Ветка препроцессора — #else
1396     Вызывает ensure(false)
1397     Возвращает nullptr
```

<a id="sym-1272485"></a>

## FDataflowEngineModule::StartupModule

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineModule.cpp, строка 23 · function

```
void FDataflowEngineModule::StartupModule()
```

AST · строки 23–30

```
25 Вызывает UE::Dataflow::RegisterTextureAssetNodes()
26 Вызывает UE::Dataflow::RegisterAssetPathNodes()
27 Вызывает UE::Dataflow::RegisterVariableNodes()
28 Вызывает UE::Dataflow::RegisterSubGraphNodes()
29 Вызывает UE::Dataflow::RegisterSkeletonNodes()
```

<a id="sym-1272486"></a>

## FDataflowEngineModule::ShutdownModule

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineModule.cpp, строка 32 · function

```
void FDataflowEngineModule::ShutdownModule()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1272487"></a>

## FDataflowEngineModule::SupportsDynamicReloading

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineModule.cpp, строка 34 · function

```
bool FDataflowEngineModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1272488"></a>

## UE::Dataflow::Animation::GlobalTransformsInternal

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 19 · function

```
void UE::Dataflow::Animation::GlobalTransformsInternal(int32 Index,const FReferenceSkeleton & Ref,TArray<FTransform> & Mat,TArray<bool> & Visited)
```

AST · строки 19–38

```
21 Если (!Visited[Index])
23   Объявляет — const TArray<FTransform>& RefMat = Ref.GetRefBonePose();
25   Объявляет — int32 ParentIndex = Ref.GetParentIndex(Index);
26   Если (ParentIndex != INDEX_NONE && ParentIndex != Index)
28     Вызывает GlobalTransformsInternal(ParentIndex, Ref, Mat, Visited)
29     Вызывает Mat[Index].SetFromMatrix(RefMat[Index].ToMatrixWithScale() * Mat[ParentIndex].ToMatrixWithScale())
31   Иначе
33     Записывает в Mat[Index] значение RefMat[Index]
36   Записывает в Visited[Index] значение true
```

<a id="sym-1272489"></a>

## UE::Dataflow::Animation::GlobalTransforms

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 40 · function

```
void UE::Dataflow::Animation::GlobalTransforms(const FReferenceSkeleton & Ref,TArray<FTransform> & Mat)
```

AST · строки 40–52

```
42 Объявляет — TArray<bool> Visited;
43 Вызывает Visited.Init(false, Ref.GetNum())
44 Вызывает Mat.SetNum(Ref.GetNum())
46 Объявляет — int32 Index = Ref.GetNum() - 1;
47 Цикл с условием — while (Index >= 0)
49   Вызывает GlobalTransformsInternal(Index, Ref, Mat, Visited)
50   Операция — Index--
```

<a id="sym-1272490"></a>

## UE::Dataflow::Color::GetRandomColor

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 57 · function

```
FLinearColor UE::Dataflow::Color::GetRandomColor(const int32 RandomSeed,int32 Idx)
```

AST · строки 57–66

```
59 Объявляет — FRandomStream RandomStream(RandomSeed * 7 + Idx * 41);
61 Объявляет — const uint8 R = static_cast<uint8>(RandomStream.FRandRange(128, 255));
62 Объявляет — const uint8 G = static_cast<uint8>(RandomStream.FRandRange(128, 255));
63 Объявляет — const uint8 B = static_cast<uint8>(RandomStream.FRandRange(128, 255));
65 Возвращает FLinearColor(FColor(R, G, B, 255))
```

<a id="sym-1272491"></a>

## UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowType

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 71 · function

```
FPropertyBagPropertyDesc UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowType(const FName Name,const FName Type)
```

AST · строки 71–152

```
73 Если (Type == UE::Dataflow::GetTypeName<bool>())
75   Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Bool)
77 Иначе
77   Если (Type == UE::Dataflow::GetTypeName<int32>())
79     Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Int32)
81   Иначе
81     Если (Type == UE::Dataflow::GetTypeName<int64>())
83       Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Int64)
85     Иначе
85       Если (Type == UE::Dataflow::GetTypeName<uint32>())
87         Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::UInt32)
89       Иначе
89         Если (Type == UE::Dataflow::GetTypeName<uint64>())
91           Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::UInt64)
93         Иначе
93           Если (Type == UE::Dataflow::GetTypeName<float>())
95             Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Float)
97           Иначе
97             Если (Type == UE::Dataflow::GetTypeName<double>())
99               Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Double)
101             Иначе
101               Если (Type == UE::Dataflow::GetTypeName<FName>())
103                 Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Name)
105               Иначе
105                 Если (Type == UE::Dataflow::GetTypeName<FString>())
107                   Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::String)
109                 Иначе
109                   Если (Type == UE::Dataflow::GetTypeName<FText>())
111                     Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Text)
113                   Иначе
115                     Объявляет — const FString TypeStr(Type.ToString());
118                     Объявляет — FString ObjectPtrInnerType;
119                     Если (FDataflowUObjectConvertibleTypePolicy::GetObjectPtrInnerType(TypeStr, ObjectPtrInnerType))
121                       Если (const UClass* ObjectClass = FindFirstObjectSafe<UClass>(*ObjectPtrInnerType))
123                         Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Object, ObjectClass)
126                     Если (TypeStr.StartsWith("U"))
128                       Объявляет — const FString ShortTypeName = TypeStr.RightChop(1);
129                       Если (const UClass* ObjectClass = FindFirstObjectSafe<UClass>(*ShortTypeName))
131                         Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Object, ObjectClass)
134                     Иначе
134                       Если (TypeStr.StartsWith("F"))
136                         Объявляет — const FString ShortTypeName = TypeStr.RightChop(1);
137                         Если (const UScriptStruct* ScriptStruct = FindFirstObjectSafe<UScriptStruct>(*ShortTypeName))
139                           Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Struct, ScriptStruct)
142                       Иначе
142                         Если (FDataflowArrayTypePolicy::SupportsTypeStatic(Type))
144                           Объявляет — const FName ElementType = FDataflowArrayTypePolicy::GetElementType(Type);
145                           Объявляет — FPropertyBagPropertyDesc PropertyDesc = GetPropertyBagPropertyDescFromDataflowType(Name, ElementType);
146                           Записывает в PropertyDesc.ContainerTypes значение FPropertyBagContainerTypes{ EPropertyBagContainerType::Array }
147                           Возвращает PropertyDesc
151 Возвращает FPropertyBagPropertyDesc(Name, EPropertyBagPropertyType::Count)
```

<a id="sym-1272492"></a>

## UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowConnection

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 154 · function

```
FPropertyBagPropertyDesc UE::Dataflow::Type::GetPropertyBagPropertyDescFromDataflowConnection(const FDataflowConnection & Connection)
```

AST · строки 154–191

```
156 Объявляет — const FProperty* ConnectionProperty = Connection.GetProperty();
157 Вызывает check(ConnectionProperty)
160 Если (Connection.IsAnyType())
162   Если (Connection.HasConcreteType())
164     Объявляет — const FPropertyBagPropertyDesc Desc = GetPropertyBagPropertyDescFromDataflowType(Connection.GetName(), Connection.GetType());
165     Если (Desc.ValueType != EPropertyBagPropertyType::Count)
167       Возвращает Desc
171   Если (ConnectionProperty->GetClass()->IsChildOf(FStructProperty::StaticClass()))
173     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ConnectionProperty))
175       Если (const bool bInheritsFromAnyType = StructProperty->Struct->IsChildOf<FDataflowAnyType>())
177         Цикл — for (TFieldIterator<FProperty> FieldIt(StructProperty->Struct); FieldIt; ++FieldIt)
179           Объявляет — FProperty* Prop = *FieldIt;
180           Если (Prop->GetFName() == "Value")
182             Возвращает FPropertyBagPropertyDesc(Connection.GetName(), Prop)
190 Возвращает FPropertyBagPropertyDesc(Connection.GetName(), Connection.GetProperty())
```

<a id="sym-1272493"></a>

## UE::Dataflow::Type::MakeUniqueNameForPropertyBag

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 193 · function

```
FName UE::Dataflow::Type::MakeUniqueNameForPropertyBag(FName OriginalName,const FInstancedPropertyBag & PropertyBag)
```

AST · строки 193–202

```
195 Объявляет — FName NewName = OriginalName;
196 Объявляет — int32 SuffixNumber = 1;
197 Цикл с условием — while (PropertyBag.FindPropertyDescByName(NewName))
199   Вызывает NewName.SetNumber(SuffixNumber++)
201 Возвращает NewName
```

<a id="sym-1272494"></a>

## UE::Dataflow::RenderGeometry::GetDataflowBox

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 207 · function

```
UStaticMesh * UE::Dataflow::RenderGeometry::GetDataflowBox()
```

AST · строки 207–212

```
209 Объявляет — const FStringView Path = TEXT("/Engine/EditorMeshes/Dataflow/SM_Dataflow_Box.SM_Dataflow_Box");
211 Возвращает LoadObject<UStaticMesh>(nullptr, Path)
```

<a id="sym-1272495"></a>

## UE::Dataflow::RenderGeometry::GetDataflowSphere

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 214 · function

```
UStaticMesh * UE::Dataflow::RenderGeometry::GetDataflowSphere()
```

AST · строки 214–219

```
216 Объявляет — const FStringView Path = TEXT("/Engine/EditorMeshes/Dataflow/SM_Dataflow_Sphere.SM_Dataflow_Sphere");
218 Возвращает LoadObject<UStaticMesh>(nullptr, Path)
```

<a id="sym-1272496"></a>

## UE::Dataflow::RenderGeometry::GetDataflowPlane

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 221 · function

```
UStaticMesh * UE::Dataflow::RenderGeometry::GetDataflowPlane()
```

AST · строки 221–226

```
223 Объявляет — const FStringView Path = TEXT("/Engine/EditorMeshes/Dataflow/SM_Dataflow_Plane.SM_Dataflow_Plane");
225 Возвращает LoadObject<UStaticMesh>(nullptr, Path)
```

<a id="sym-1272497"></a>

## UE::Dataflow::RenderMaterial::GetDataflowColorMaterial

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 231 · function

```
UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowColorMaterial(const bool bTwoSided)
```

AST · строки 231–238

```
233 Объявляет — const FStringView Path = bTwoSided ? TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_Color_TwoSided.M_Dataflow_Color_TwoSided") : TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_Color.M_Dataflow_Color");
237 Возвращает LoadObject<UMaterialInterface>(nullptr, Path)
```

<a id="sym-1272498"></a>

## UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 240 · function

```
UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial(const bool bTwoSided)
```

AST · строки 240–247

```
242 Объявляет — const FStringView Path = bTwoSided ? TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_Color_Wireframe_TwoSided.M_Dataflow_Color_Wireframe_TwoSided") : TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_Color_Wireframe.M_Dataflow_Color_Wireframe");
246 Возвращает LoadObject<UMaterialInterface>(nullptr, Path)
```

<a id="sym-1272499"></a>

## UE::Dataflow::RenderMaterial::GetDataflowCheckerBoardMaterial

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 249 · function

```
UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowCheckerBoardMaterial(const bool bUseVertexColor)
```

AST · строки 249–256

```
251 Объявляет — const FStringView Path = bUseVertexColor ? TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_Vertex_CheckerBoard.M_Dataflow_Vertex_CheckerBoard") : TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_CheckerBoard.M_Dataflow_CheckerBoard");
255 Возвращает LoadObject<UMaterialInterface>(nullptr, Path)
```

<a id="sym-1272500"></a>

## UE::Dataflow::RenderMaterial::GetDataflowVertexColorMaterial

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 258 · function

```
UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowVertexColorMaterial()
```

AST · строки 258–263

```
260 Объявляет — const FStringView Path = TEXT("/Engine/EditorMaterials/Dataflow/DataflowVertexMaterial.DataflowVertexMaterial");
262 Возвращает LoadObject<UMaterialInterface>(nullptr, Path)
```

<a id="sym-1272501"></a>

## UE::Dataflow::RenderMaterial::GetDataflowPointsMaterial

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 265 · function

```
UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowPointsMaterial()
```

AST · строки 265–270

```
267 Объявляет — const FStringView Path = TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial");
269 Возвращает LoadObject<UMaterialInterface>(nullptr, Path)
```

<a id="sym-1272502"></a>

## UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 272 · function

```
UMaterialInterface * UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial()
```

AST · строки 272–277

```
274 Объявляет — const FStringView Path = TEXT("/MeshModelingToolsetExp/Materials/LineSetOverlaidComponentMaterial");
276 Возвращает LoadObject<UMaterialInterface>(nullptr, Path)
```

<a id="sym-1272503"></a>

## UE::Dataflow::Mesh::GetMeshVertices

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 282 · function

```
bool UE::Dataflow::Mesh::GetMeshVertices(const UE::Geometry::FDynamicMesh3 * InMeshPtr,TArray<FVector3f> & OutVertices)
```

AST · строки 282–304

```
284 Вызывает OutVertices.Reset()
286 Если (InMeshPtr)
288   Объявляет — const int32 NumVertices = InMeshPtr->VertexCount();
290   Вызывает OutVertices.Reserve(NumVertices)
292   Перебор — for (const int32 VertexID : InMeshPtr->VertexIndicesItr())
294     Если (InMeshPtr->IsVertex(VertexID))
296       Вызывает OutVertices.Add((FVector3f)InMeshPtr->GetVertex(VertexID))
300   Возвращает true
303 Возвращает false
```

<a id="sym-1272504"></a>

## UE::Dataflow::Mesh::GetMeshVertexNormals

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 306 · function

```
bool UE::Dataflow::Mesh::GetMeshVertexNormals(const UE::Geometry::FDynamicMesh3 * InMeshPtr,TArray<FVector3f> & OutVertexNormals)
```

AST · строки 306–357

```
308 Вызывает OutVertexNormals.Reset()
310 Если (InMeshPtr)
312   Объявляет — const int32 NumVertices = InMeshPtr->VertexCount();
314   Вызывает OutVertexNormals.Reserve(NumVertices)
316   Если (InMeshPtr->HasVertexNormals())
318     Перебор — for (const int32 VertexId : InMeshPtr->VertexIndicesItr())
320       Если (InMeshPtr->IsVertex(VertexId))
322         Вызывает OutVertexNormals.Add(InMeshPtr->GetVertexNormal(VertexId))
326   Иначе
326     Если (InMeshPtr->HasAttributes() && InMeshPtr->Attributes()->PrimaryNormals())
328       Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = InMeshPtr->Attributes()->PrimaryNormals();
330       Объявляет — TArray<int> OverlayElements;
331       Перебор — for (const int32 VertexId : InMeshPtr->VertexIndicesItr())
333         Если (InMeshPtr->IsVertex(VertexId))
335           Вызывает OverlayElements.Reset()
336           Вызывает NormalOverlay->GetVertexElements(VertexId, OverlayElements)
338           Объявляет — FVector3f AvgNormal(0.0f, 0.0f, 0.0f);
339           Если (OverlayElements.Num() > 0)
341             Перебор — for (int32 ElementID : OverlayElements)
343               Обновляет AvgNormal операцией += с NormalOverlay->GetElement(ElementID)
345             Обновляет AvgNormal операцией /= с (float)OverlayElements.Num()
347             Вызывает OutVertexNormals.Add(AvgNormal)
353   Возвращает true
356 Возвращает false
```

<a id="sym-1272505"></a>

## UE::Dataflow::Mesh::GetMeshUVs

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowEngineUtil.cpp, строка 359 · function

```
bool UE::Dataflow::Mesh::GetMeshUVs(const UE::Geometry::FDynamicMesh3 * InDynMeshPtr,TArray<FVector2f> & OutUVs,const int32 InUVLayer)
```

AST · строки 359–398

```
361 Если (InDynMeshPtr && InDynMeshPtr->HasAttributes() && InDynMeshPtr->Attributes()->NumUVLayers() > 0)
363   Вызывает OutUVs.Init(FVector2f::ZeroVector, InDynMeshPtr->MaxVertexID())
365   Объявляет — int32 NumUVLayers = InDynMeshPtr->Attributes()->NumUVLayers();
367   Если (InUVLayer >= NumUVLayers)
369     Возвращает false
372   Объявляет — TArray<const UE::Geometry::FDynamicMeshUVOverlay*> UVLayers;
373   Вызывает UVLayers.SetNum(NumUVLayers)
375   Цикл — for (int32 Layer = 0; Layer < NumUVLayers; ++Layer)
377     Записывает в UVLayers[Layer] значение InDynMeshPtr->Attributes()->GetUVLayer(Layer)
380   Перебор — for (const int32 TriangleIndex : InDynMeshPtr->TriangleIndicesItr())
382     Объявляет — const UE::Geometry::FIndex3i Tri = InDynMeshPtr->GetTriangle(TriangleIndex);
384     Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
386       Объявляет — const int32 VertexIndex = Tri[TriangleVertexIndex];
387       Если (InDynMeshPtr->IsVertex(VertexIndex))
389         Записывает в OutUVs[VertexIndex] значение UVLayers[InUVLayer]->GetElementAtVertex(TriangleIndex, VertexIndex)
394   Возвращает true
397 Возвращает false
```

<a id="sym-1272506"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAttachment

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 18 · function

```
UDataflowAttachment * UE::Dataflow::InstanceUtils::GetDataflowAttachment(const UObject * InAsset)
```

AST · строки 18–27

```
20 Если (const IInterface_AssetUserData* UserDataInterface = Cast<IInterface_AssetUserData>(InAsset))
23   Объявляет — IInterface_AssetUserData* MutableUserDataInterface = const_cast<IInterface_AssetUserData*>(UserDataInterface);
24   Возвращает MutableUserDataInterface->GetAssetUserData<UDataflowAttachment>()
26 Возвращает nullptr
```

<a id="sym-1272507"></a>

## UE::Dataflow::InstanceUtils::AddDataflowAttachmentIfNeeded

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 29 · function

```
void UE::Dataflow::InstanceUtils::AddDataflowAttachmentIfNeeded(UObject * InAsset)
```

AST · строки 29–47

```
31 Если (const IDataflowInstanceInterface* DataflowInstanceInterface = Cast<IDataflowInstanceInterface>(InAsset))
34   Завершает вызов без значения
37 Если (IInterface_AssetUserData* UserDataInterface = Cast<IInterface_AssetUserData>(InAsset))
39   Если (!UserDataInterface->HasAssetUserDataOfClass(UDataflowAttachment::StaticClass()))
41     Если (UDataflowAttachment* Attachement = FDataflowAttachmentFactory::Get().Create(InAsset))
43       Вызывает UserDataInterface->AddAssetUserData(Attachement)
```

<a id="sym-1272508"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAttachmentFromObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 49 · function

```
UDataflowAttachment * UE::Dataflow::InstanceUtils::GetDataflowAttachmentFromObject(const UObject * Obj)
```

Возвращает результат GetDataflowAttachment с аргументами Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GetDataflowAttachment(Obj)
```

<a id="sym-1272509"></a>

## UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 54 · function

```
IDataflowInstanceInterface * UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(UObject * Obj)
```

AST · строки 54–67

```
57 Если (IDataflowInstanceInterface* Interface = Cast<IDataflowInstanceInterface>(Obj))
59   Возвращает Interface
62 Если (UDataflowAttachment* Attachment = GetDataflowAttachment(Obj))
64   Возвращает Attachment
66 Возвращает nullptr
```

<a id="sym-1272510"></a>

## UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 69 · function

```
const IDataflowInstanceInterface * UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(const UObject * Obj)
```

AST · строки 69–82

```
72 Если (const IDataflowInstanceInterface* Interface = Cast<const IDataflowInstanceInterface>(Obj))
74   Возвращает Interface
77 Если (const UDataflowAttachment* Attachment = GetDataflowAttachment(Obj))
79   Возвращает Attachment
81 Возвращает nullptr
```

<a id="sym-1272511"></a>

## UE::Dataflow::InstanceUtils::HasValidDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 84 · function

```
bool UE::Dataflow::InstanceUtils::HasValidDataflowAsset(UObject * Obj)
```

AST · строки 84–102

```
86 Если (Obj)
89   Если (const IDataflowInstanceInterface* Interface = GetDataflowInterfaceFromObject(Obj))
91     Возвращает true
94   Если (UClass* Class = Obj->GetClass())
96     Возвращает Class->FindPropertyByName(DataflowAssetPropertyName) && Class->FindPropertyByName(DataflowTerminalPropertyName)
100 Возвращает false
```

<a id="sym-1272512"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAssetFromObjectTemplate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 105 · function

```
TDataflowType * UE::Dataflow::InstanceUtils::GetDataflowAssetFromObjectTemplate(TObjectType * Obj)
```

AST · строки 105–133

```
108 Объявляет — TDataflowType* DataflowObject = Cast<TDataflowType>(Obj);
110 Если (!DataflowObject)
113   Если (const IDataflowInstanceInterface* Interface = GetDataflowInterfaceFromObject(Obj))
115     Записывает в DataflowObject значение Interface->GetDataflowInstance().GetDataflowAsset()
120 Если (!DataflowObject && Obj)
124   Если (const UClass* Class = Obj->GetClass())
126     Если (FProperty* Property = Class->FindPropertyByName(DataflowAssetPropertyName))
128       Записывает в DataflowObject значение *Property->ContainerPtrToValuePtr<TDataflowType*>(Obj)
132 Возвращает DataflowObject
```

<a id="sym-1272513"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 135 · function

```
UDataflow * UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(UObject * Obj)
```

AST · строки 135–138

```
137 Возвращает GetDataflowAssetFromObjectTemplate<UDataflow, UObject>(Obj)
```

<a id="sym-1272514"></a>

## UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 140 · function

```
const UDataflow * UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(const UObject * Obj)
```

AST · строки 140–143

```
142 Возвращает GetDataflowAssetFromObjectTemplate<const UDataflow, const UObject>(Obj)
```

<a id="sym-1272515"></a>

## UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 145 · function

```
bool UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject(UDataflow * DataflowAsset,UObject * Obj)
```

AST · строки 145–156

```
147 Вызывает AddDataflowAttachmentIfNeeded(Obj)
150 Если (IDataflowInstanceInterface* Interface = GetDataflowInterfaceFromObject(Obj))
152   Вызывает Interface->GetDataflowInstance().SetDataflowAsset(DataflowAsset)
153   Возвращает true
155 Возвращает false
```

<a id="sym-1272516"></a>

## UE::Dataflow::InstanceUtils::GetTerminalNodeNameFromObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 158 · function

```
FName UE::Dataflow::InstanceUtils::GetTerminalNodeNameFromObject(UObject * Obj)
```

AST · строки 158–179

```
160 Если (Obj)
163   Если (IDataflowInstanceInterface* Interface = GetDataflowInterfaceFromObject(Obj))
165     Возвращает Interface->GetDataflowInstance().GetDataflowTerminal()
170   Если (UClass* Class = Obj->GetClass())
172     Если (FProperty* Property = Class->FindPropertyByName(DataflowTerminalPropertyName))
174       Возвращает *Property->ContainerPtrToValuePtr<FName>(Obj)
178 Возвращает NAME_None
```

<a id="sym-1272517"></a>

## UE::Dataflow::InstanceUtils::GetTerminalNodeNames

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 181 · function

```
TArray<FName> UE::Dataflow::InstanceUtils::GetTerminalNodeNames(const UDataflow * DataflowAsset)
```

AST · строки 181–198

```
183 Объявляет — TArray<FName> TerminalNodeNames;
184 Если (DataflowAsset)
186   Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = DataflowAsset->Dataflow)
188     Перебор — for (const TSharedPtr<FDataflowNode>& Node : DataflowGraph->GetNodes())
190       Если (Node->AsType<FDataflowTerminalNode>())
192         Вызывает TerminalNodeNames.Emplace(Node->GetName())
197 Возвращает TerminalNodeNames
```

<a id="sym-1272518"></a>

## UE::Dataflow::InstanceUtils::GetAssetRegistryTags

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 200 · function

```
void UE::Dataflow::InstanceUtils::GetAssetRegistryTags(const UObject * BoundAsset,FAssetRegistryTagsContext & Context)
```

AST · строки 200–209

```
202 Объявляет — const UDataflow* DataflowObject = UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(BoundAsset);
204 Объявляет — const bool bHasDataflow = (DataflowObject != nullptr);
205 Вызывает Context.AddTag(UObject::FAssetRegistryTag(TEXT("HasDataflow"), bHasDataflow ? TEXT("True") : TEXT("False"), UObject::FAssetRegistryTag::TT_Alphabetical))
207 Объявляет — const bool bIsDataflowEmbedded = DataflowObject ? (!DataflowObject->IsAsset()) : false;
208 Вызывает Context.AddTag(UObject::FAssetRegistryTag(TEXT("IsDataflowEmbedded"), bIsDataflowEmbedded ? TEXT("True") : TEXT("False"), UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1272519"></a>

## FDataflowVariableOverrides::FDataflowVariableOverrides

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 217 · function

```
FDataflowVariableOverrides::FDataflowVariableOverrides(FDataflowInstance * InOwner)
```

AST · строки 217–220

```
218 Инициализирует — : Owner(InOwner)
219 Пустое тело функции.
```

<a id="sym-1272520"></a>

## FDataflowVariableOverrides::operator =

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 222 · function

```
FDataflowVariableOverrides & FDataflowVariableOverrides::operator =(const FDataflowVariableOverrides & Other)
```

Границы Ctags · строки 222–242

```
224 Если (this != &Other)
226   Записывает в Variables значение Other.Variables
229   Вызывает OverriddenVariableGuids.Empty()
230   Перебор — for (const FGuid OtherOverrideGuid : Other.OverriddenVariableGuids)
232     Если (const FPropertyBagPropertyDesc* Desc = Other.Variables.FindPropertyDescByID(OtherOverrideGuid))
234       Вызывает OverriddenVariableGuids.Add(Desc->ID)
241 Возвращает *this
```

<a id="sym-1272521"></a>

## FDataflowVariableOverrides::SetVariableOverrideAndNotify

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 244 · function

```
void FDataflowVariableOverrides::SetVariableOverrideAndNotify(const FGuid & PropertyID,bool bOverrideState)
```

AST · строки 244–262

```
246 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByID(PropertyID))
248   Если (bOverrideState)
250     Вызывает OverriddenVariableGuids.AddUnique(Desc->ID)
252   Иначе
254     Вызывает OverriddenVariableGuids.Remove(Desc->ID)
256   Если (FDataflowAssetDelegates::OnVariablesOverrideStateChanged.IsBound())
258     Объявляет — const UDataflow* DataflowAsset = Owner ? Owner->GetDataflowAsset() : nullptr;
259     Вызывает FDataflowAssetDelegates::OnVariablesOverrideStateChanged.Broadcast(DataflowAsset, Desc->Name, bOverrideState)
```

<a id="sym-1272522"></a>

## FDataflowVariableOverrides::OverrideVariableBool

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 264 · function

```
bool FDataflowVariableOverrides::OverrideVariableBool(FName VariableName,bool bValue)
```

AST · строки 264–275

```
266 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
268   Если (Variables.SetValueBool(*Desc, bValue) == EPropertyBagResult::Success)
270     Вызывает SetVariableOverrideAndNotify(Desc->ID, true)
271     Возвращает true
274 Возвращает false
```

<a id="sym-1272523"></a>

## FDataflowVariableOverrides::OverrideVariableBoolArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 277 · function

```
bool FDataflowVariableOverrides::OverrideVariableBoolArray(FName VariableName,const TArray<bool> & Values)
```

AST · строки 277–287

```
279 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
281 Объявляет — auto WriteBoolValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, bool Value) { return ArrayRef.SetValueBool(Idx, Value); };
286 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteBoolValue)
```

<a id="sym-1272524"></a>

## FDataflowVariableOverrides::OverrideVariableBoolArray::__anon49070fa10102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 282 · function

```
FDataflowVariableOverrides::OverrideVariableBoolArray::__anon49070fa10102(FPropertyBagArrayRef& ArrayRef, int32 Idx, bool Value)
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — []
283 Возвращает ArrayRef.SetValueBool(Idx, Value)
```

<a id="sym-1272525"></a>

## FDataflowVariableOverrides::OverrideVariableInt

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 289 · function

```
bool FDataflowVariableOverrides::OverrideVariableInt(FName VariableName,int64 Value)
```

AST · строки 289–300

```
291 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
293   Если (Variables.SetValueInt64(*Desc, Value) == EPropertyBagResult::Success)
295     Вызывает SetVariableOverrideAndNotify(Desc->ID, true)
296     Возвращает true
299 Возвращает false
```

<a id="sym-1272526"></a>

## FDataflowVariableOverrides::OverrideVariableInt32Array

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 302 · function

```
bool FDataflowVariableOverrides::OverrideVariableInt32Array(FName VariableName,const TArray<int32> & Values)
```

AST · строки 302–312

```
304 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
306 Объявляет — auto WriteInt32Value = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, int32 Value) { return ArrayRef.SetValueInt32(Idx, Value); };
311 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteInt32Value)
```

<a id="sym-1272527"></a>

## FDataflowVariableOverrides::OverrideVariableInt32Array::__anon49070fa10202

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 307 · function

```
FDataflowVariableOverrides::OverrideVariableInt32Array::__anon49070fa10202(FPropertyBagArrayRef& ArrayRef, int32 Idx, int32 Value)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — []
308 Возвращает ArrayRef.SetValueInt32(Idx, Value)
```

<a id="sym-1272528"></a>

## FDataflowVariableOverrides::OverrideVariableInt64Array

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 314 · function

```
bool FDataflowVariableOverrides::OverrideVariableInt64Array(FName VariableName,const TArray<int64> & Values)
```

AST · строки 314–324

```
316 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
318 Объявляет — auto WriteInt64Value = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, int64 Value) { return ArrayRef.SetValueInt64(Idx, Value); };
323 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteInt64Value)
```

<a id="sym-1272529"></a>

## FDataflowVariableOverrides::OverrideVariableInt64Array::__anon49070fa10302

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 319 · function

```
FDataflowVariableOverrides::OverrideVariableInt64Array::__anon49070fa10302(FPropertyBagArrayRef& ArrayRef, int32 Idx, int64 Value)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — []
320 Возвращает ArrayRef.SetValueInt64(Idx, Value)
```

<a id="sym-1272530"></a>

## FDataflowVariableOverrides::OverrideVariableFloat

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 326 · function

```
bool FDataflowVariableOverrides::OverrideVariableFloat(FName VariableName,float Value)
```

AST · строки 326–337

```
328 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
330   Если (Variables.SetValueFloat(*Desc, Value) == EPropertyBagResult::Success)
332     Вызывает SetVariableOverrideAndNotify(Desc->ID, true)
333     Возвращает true
336 Возвращает false
```

<a id="sym-1272531"></a>

## FDataflowVariableOverrides::OverrideVariableFloatArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 339 · function

```
bool FDataflowVariableOverrides::OverrideVariableFloatArray(FName VariableName,const TArray<float> & Values)
```

AST · строки 339–349

```
341 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
343 Объявляет — auto WriteFloatValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, float Value) { return ArrayRef.SetValueFloat(Idx, Value); };
348 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteFloatValue)
```

<a id="sym-1272532"></a>

## FDataflowVariableOverrides::OverrideVariableFloatArray::__anon49070fa10402

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 344 · function

```
FDataflowVariableOverrides::OverrideVariableFloatArray::__anon49070fa10402(FPropertyBagArrayRef& ArrayRef, int32 Idx, float Value)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — []
345 Возвращает ArrayRef.SetValueFloat(Idx, Value)
```

<a id="sym-1272533"></a>

## FDataflowVariableOverrides::OverrideVariableObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 351 · function

```
bool FDataflowVariableOverrides::OverrideVariableObject(FName VariableName,const UObject * Value)
```

AST · строки 351–362

```
353 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
355   Если (Variables.SetValueObject(*Desc, Value) == EPropertyBagResult::Success)
357     Вызывает SetVariableOverrideAndNotify(Desc->ID, true)
358     Возвращает true
361 Возвращает false
```

<a id="sym-1272534"></a>

## FDataflowVariableOverrides::OverrideVariableObjectArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 364 · function

```
bool FDataflowVariableOverrides::OverrideVariableObjectArray(FName VariableName,const TArray<TObjectPtr<UObject>> & Values)
```

AST · строки 364–374

```
366 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
368 Объявляет — auto WriteObjectValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, const TObjectPtr<UObject>& Value) { return ArrayRef.SetValueObject(Idx, Value); };
373 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteObjectValue)
```

<a id="sym-1272535"></a>

## FDataflowVariableOverrides::OverrideVariableObjectArray::__anon49070fa10502

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 369 · function

```
FDataflowVariableOverrides::OverrideVariableObjectArray::__anon49070fa10502(FPropertyBagArrayRef& ArrayRef, int32 Idx, const TObjectPtr<UObject>& Value)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — []
370 Возвращает ArrayRef.SetValueObject(Idx, Value)
```

<a id="sym-1272536"></a>

## FDataflowVariableOverrides::OverrideVariableObjectArray

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 376 · function

```
bool FDataflowVariableOverrides::OverrideVariableObjectArray(FName VariableName,const TArray<UObject * > & Values)
```

AST · строки 376–386

```
378 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
380 Объявляет — auto WriteObjectValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, UObject* Value) { return ArrayRef.SetValueObject(Idx, Value); };
385 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteObjectValue)
```

<a id="sym-1272537"></a>

## FDataflowVariableOverrides::OverrideVariableObjectArray::__anon49070fa10602

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 381 · function

```
FDataflowVariableOverrides::OverrideVariableObjectArray::__anon49070fa10602(FPropertyBagArrayRef& ArrayRef, int32 Idx, UObject* Value)
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — []
382 Возвращает ArrayRef.SetValueObject(Idx, Value)
```

<a id="sym-1272538"></a>

## FDataflowVariableOverrides::OverrideVariableName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 388 · function

```
bool FDataflowVariableOverrides::OverrideVariableName(FName VariableName,FName Value)
```

AST · строки 388–399

```
390 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
392   Если (Variables.SetValueName(*Desc, Value) == EPropertyBagResult::Success)
394     Вызывает SetVariableOverrideAndNotify(Desc->ID, true)
395     Возвращает true
398 Возвращает false
```

<a id="sym-1272539"></a>

## FDataflowVariableOverrides::OverrideVariableName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 401 · function

```
bool FDataflowVariableOverrides::OverrideVariableName(FName VariableName,const TArray<FName> & Values)
```

AST · строки 401–411

```
403 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
405 Объявляет — auto WriteNameValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, const FName& Value) { return ArrayRef.SetValueName(Idx, Value); };
410 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteNameValue)
```

<a id="sym-1272540"></a>

## FDataflowVariableOverrides::OverrideVariableName::__anon49070fa10702

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 406 · function

```
FDataflowVariableOverrides::OverrideVariableName::__anon49070fa10702(FPropertyBagArrayRef& ArrayRef, int32 Idx, const FName& Value)
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — []
407 Возвращает ArrayRef.SetValueName(Idx, Value)
```

<a id="sym-1272541"></a>

## FDataflowVariableOverrides::OverrideVariableString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 413 · function

```
bool FDataflowVariableOverrides::OverrideVariableString(FName VariableName,FString Value)
```

AST · строки 413–424

```
415 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
417   Если (Variables.SetValueString(*Desc, Value) == EPropertyBagResult::Success)
419     Вызывает SetVariableOverrideAndNotify(Desc->ID, true)
420     Возвращает true
423 Возвращает false
```

<a id="sym-1272542"></a>

## FDataflowVariableOverrides::OverrideVariableString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 426 · function

```
bool FDataflowVariableOverrides::OverrideVariableString(FName VariableName,const TArray<FString> & Values)
```

AST · строки 426–436

```
428 Объявляет — using namespace UE::Dataflow::InstanceUtils::Private;
430 Объявляет — auto WriteStringValue = [](FPropertyBagArrayRef& ArrayRef, int32 Idx, const FString& Value) { return ArrayRef.SetValueString(Idx, Value); };
435 Возвращает OverrideVariableArrayAndNotify(Variables, VariableName, Values, WriteStringValue)
```

<a id="sym-1272543"></a>

## FDataflowVariableOverrides::OverrideVariableString::__anon49070fa10802

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 431 · function

```
FDataflowVariableOverrides::OverrideVariableString::__anon49070fa10802(FPropertyBagArrayRef& ArrayRef, int32 Idx, const FString& Value)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — []
432 Возвращает ArrayRef.SetValueString(Idx, Value)
```

<a id="sym-1272544"></a>

## FDataflowVariableOverrides::GetDefaultVariablesFromAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 438 · function

```
const FInstancedPropertyBag * FDataflowVariableOverrides::GetDefaultVariablesFromAsset() const
```

AST · строки 438–448

```
440 Если (Owner)
442   Если (const UDataflow* DataflowAsset = Owner->GetDataflowAsset())
444     Возвращает &DataflowAsset->Variables
447 Возвращает nullptr
```

<a id="sym-1272545"></a>

## FDataflowVariableOverrides::GetOverridenVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 450 · function

```
FInstancedPropertyBag & FDataflowVariableOverrides::GetOverridenVariables()
```

Границы Ctags · строки 450–453

```
452 Возвращает Variables
```

<a id="sym-1272546"></a>

## FDataflowVariableOverrides::RemoveAllVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 455 · function

```
void FDataflowVariableOverrides::RemoveAllVariables()
```

AST · строки 455–459

```
457 Вызывает Variables.Reset()
458 Вызывает OverriddenVariableGuids.Reset()
```

<a id="sym-1272547"></a>

## FDataflowVariableOverrides::SyncVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 461 · function

```
void FDataflowVariableOverrides::SyncVariables()
```

AST · строки 461–475

```
463 Если (const FInstancedPropertyBag* DefaultVariables = GetDefaultVariablesFromAsset())
466   Вызывает Variables.MigrateToNewBagInstanceWithOverrides(*DefaultVariables, OverriddenVariableGuids)
469   Вызывает RemoveOverridenVariablesNotInDataflowAsset()
471 Иначе
473   Вызывает RemoveAllVariables()
```

<a id="sym-1272548"></a>

## FDataflowVariableOverrides::RemoveOverridenVariablesNotInDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 477 · function

```
void FDataflowVariableOverrides::RemoveOverridenVariablesNotInDataflowAsset()
```

AST · строки 477–497

```
480 Если (!OverriddenVariableGuids.IsEmpty())
482   Если (const UPropertyBag* Bag = Variables.GetPropertyBagStruct())
484     Цикл — for (TArray<FGuid>::TIterator It = OverriddenVariableGuids.CreateIterator(); It; ++It)
486       Если (!Bag->FindPropertyDescByID(*It))
488         Вызывает It.RemoveCurrentSwap()
492   Иначе
494     Вызывает OverriddenVariableGuids.Reset()
```

<a id="sym-1272549"></a>

## FDataflowVariableOverrides::HasVariable

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 499 · function

```
bool FDataflowVariableOverrides::HasVariable(FName VariableName) const
```

AST · строки 499–502

```
501 Возвращает (Variables.FindPropertyDescByName(VariableName) != nullptr)
```

<a id="sym-1272550"></a>

## FDataflowVariableOverrides::GetVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 504 · function

```
const FInstancedPropertyBag & FDataflowVariableOverrides::GetVariables() const
```

Границы Ctags · строки 504–507

```
506 Возвращает Variables
```

<a id="sym-1272551"></a>

## FDataflowVariableOverrides::GetVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 509 · function

```
FInstancedPropertyBag & FDataflowVariableOverrides::GetVariables()
```

Границы Ctags · строки 509–512

```
511 Возвращает Variables
```

<a id="sym-1272552"></a>

## FDataflowVariableOverrides::IsVariableOverridden

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 514 · function

```
bool FDataflowVariableOverrides::IsVariableOverridden(const FGuid PropertyID) const
```

Возвращает результат OverriddenVariableGuids.Contains с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает OverriddenVariableGuids.Contains(PropertyID)
```

<a id="sym-1272553"></a>

## FDataflowVariableOverrides::IsVariableOverridden

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 519 · function

```
bool FDataflowVariableOverrides::IsVariableOverridden(FName VariableName) const
```

AST · строки 519–526

```
521 Если (const FPropertyBagPropertyDesc* Desc = Variables.FindPropertyDescByName(VariableName))
523   Возвращает IsVariableOverridden(Desc->ID)
525 Возвращает false
```

<a id="sym-1272554"></a>

## FDataflowVariableOverrides::SetVariableOverridden

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 528 · function

```
void FDataflowVariableOverrides::SetVariableOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

AST · строки 528–532

```
530 Вызывает SetVariableOverrideAndNotify(PropertyID, bIsOverridden)
531 Вызывает SyncVariables()
```

<a id="sym-1272555"></a>

## FDataflowVariableOverrides::GetVariablePropertyName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 535 · function

```
FName FDataflowVariableOverrides::GetVariablePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDataflowVariableOverrides, Variables. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает GET_MEMBER_NAME_CHECKED(FDataflowVariableOverrides, Variables)
```

<a id="sym-1272556"></a>

## FDataflowVariableOverrides::OnOwnerPostEditChangeProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 541 · function

```
void FDataflowVariableOverrides::OnOwnerPostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 541–560

```
543 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
544 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
546 Объявляет — const FName VariablePropertyName = GetVariablePropertyName();
548 Если (PropertyName == VariablePropertyName || MemberPropertyName == VariablePropertyName)
552   Вызывает SyncVariables()
554 Иначе
554   Если (HasVariable(MemberPropertyName))
558     Вызывает SyncVariables()
```

<a id="sym-1272557"></a>

## FDataflowVariableOverrides::OnDataflowVariablesChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 562 · function

```
void FDataflowVariableOverrides::OnDataflowVariablesChanged(const UDataflow * DataflowAsset,FName VariableName)
```

Передаёт управление SyncVariables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает SyncVariables()
```

<a id="sym-1272558"></a>

## FDataflowInstance::FDataflowInstance

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 572 · function

```
FDataflowInstance::FDataflowInstance(UObject * InOwner,UDataflow * InDataflowAsset,FName InTerminalNodeName)
```

AST · строки 572–585

```
573 Инициализирует — : DataflowAsset(InDataflowAsset) , DataflowTerminal(InTerminalNodeName) , VariableOverrides(this) , Owner(InOwner)
578 Ветка препроцессора — #if WITH_EDITOR
580   Если (!IsInAsyncLoadingThread())
582     Вызывает BindEditorDelegates()
```

<a id="sym-1272559"></a>

## FDataflowInstance::operator =

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 587 · function

```
FDataflowInstance & FDataflowInstance::operator =(const FDataflowInstance & Other)
```

Границы Ctags · строки 587–604

```
589 Записывает в DataflowAsset значение Other.DataflowAsset
590 Записывает в DataflowTerminal значение Other.DataflowTerminal
591 Записывает в VariableOverrides значение Other.VariableOverrides
592 Ветка препроцессора — #if WITH_EDITORONLY_DATA
593   Записывает в PreviewBlueprintVariableOverrides значение Other.PreviewBlueprintVariableOverrides
603 Возвращает *this
```

<a id="sym-1272560"></a>

## FDataflowInstance::~FDataflowInstance

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 606 · function

```
FDataflowInstance::~FDataflowInstance()
```

AST · строки 606–611

```
608 Ветка препроцессора — #if WITH_EDITOR
609   Вызывает UnbindEditorDelegates()
```

<a id="sym-1272561"></a>

## FDataflowInstance::PostLoad

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 613 · function

```
void FDataflowInstance::PostLoad()
```

AST · строки 613–618

```
615 Ветка препроцессора — #if WITH_EDITOR
616   Вызывает BindEditorDelegates()
```

<a id="sym-1272562"></a>

## FDataflowInstance::BindEditorDelegates

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 621 · function

```
void FDataflowInstance::BindEditorDelegates()
```

AST · строки 621–640

```
624 Если (Owner)
626   Если (!OnOwnerPropertyChangedHandle.IsValid())
628     Вызывает FDataflowAssetDelegates::OnVariablesChanged.AddWeakLambda(Owner.Get(), [this](const UDataflow* InDataflowAsset, FName InVariableName) { if (InDataflowAsset == DataflowAsset) { VariableOverrides.OnDataflowVariablesChanged(InDataflowAsset, InVariableName); } })
637     Записывает в OnOwnerPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FDataflowInstance::OnOwnerPostEditChangeProperty)
```

<a id="sym-1272563"></a>

## FDataflowInstance::BindEditorDelegates::__anon49070fa10902

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 630 · function

```
FDataflowInstance::BindEditorDelegates::__anon49070fa10902(const UDataflow* InDataflowAsset, FName InVariableName)
```

Лямбда AST · строки 630–635

```
629 Захват лямбды — [this]
631 Если (InDataflowAsset == DataflowAsset)
633   Вызывает VariableOverrides.OnDataflowVariablesChanged(InDataflowAsset, InVariableName)
```

<a id="sym-1272564"></a>

## FDataflowInstance::UnbindEditorDelegates

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 642 · function

```
void FDataflowInstance::UnbindEditorDelegates()
```

AST · строки 642–651

```
644 Если (Owner)
646   Вызывает FDataflowAssetDelegates::OnVariablesChanged.RemoveAll(Owner.Get())
649 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnOwnerPropertyChangedHandle)
650 Вызывает OnOwnerPropertyChangedHandle.Reset()
```

<a id="sym-1272565"></a>

## FDataflowInstance::OnOwnerPostEditChangeProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 653 · function

```
void FDataflowInstance::OnOwnerPostEditChangeProperty(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 653–666

```
655 Если (IsValid(Owner) && IsValid(InObject) && Owner == InObject)
657   Вызывает VariableOverrides.OnOwnerPostEditChangeProperty(InPropertyChangedEvent)
660   Если (InPropertyChangedEvent.GetPropertyName() == GetDataflowAssetPropertyName())
662     Вызывает SyncVariables()
```

<a id="sym-1272566"></a>

## FDataflowInstance::MakeStructOnScope

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 668 · function

```
TSharedPtr<FStructOnScope> FDataflowInstance::MakeStructOnScope() const
```

AST · строки 668–671

```
670 Возвращает MakeShared<FStructOnScope>(FDataflowInstance::StaticStruct(), (uint8*)(this))
```

<a id="sym-1272567"></a>

## FDataflowInstance::GetDataflowTerminalPropertyName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 674 · function

```
FName FDataflowInstance::GetDataflowTerminalPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDataflowInstance, DataflowTerminal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает GET_MEMBER_NAME_CHECKED(FDataflowInstance, DataflowTerminal)
```

<a id="sym-1272568"></a>

## FDataflowInstance::GetDataflowAssetPropertyName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 680 · function

```
FName FDataflowInstance::GetDataflowAssetPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDataflowInstance, DataflowAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает GET_MEMBER_NAME_CHECKED(FDataflowInstance, DataflowAsset)
```

<a id="sym-1272569"></a>

## FDataflowInstance::GetVariableOverridesPropertyName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 685 · function

```
FName FDataflowInstance::GetVariableOverridesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FDataflowInstance, VariableOverrides. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает GET_MEMBER_NAME_CHECKED(FDataflowInstance, VariableOverrides)
```

<a id="sym-1272570"></a>

## FDataflowInstance::SetDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 690 · function

```
void FDataflowInstance::SetDataflowAsset(UDataflow * InDataflowAsset)
```

AST · строки 690–697

```
692 Если (DataflowAsset != InDataflowAsset)
694   Записывает в DataflowAsset значение InDataflowAsset
695   Вызывает VariableOverrides.SyncVariables()
```

<a id="sym-1272571"></a>

## FDataflowInstance::GetDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 699 · function

```
UDataflow * FDataflowInstance::GetDataflowAsset() const
```

AST · строки 699–702

```
701 Возвращает DataflowAsset
```

<a id="sym-1272572"></a>

## FDataflowInstance::SetDataflowTerminal

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 704 · function

```
void FDataflowInstance::SetDataflowTerminal(FName TerminalNodeName)
```

Выполняет присваивание DataflowTerminal из TerminalNodeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 704–708

```
707 Записывает в DataflowTerminal значение TerminalNodeName
```

<a id="sym-1272573"></a>

## FDataflowInstance::GetDataflowTerminal

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 710 · function

```
FName FDataflowInstance::GetDataflowTerminal() const
```

AST · строки 710–713

```
712 Возвращает DataflowTerminal
```

<a id="sym-1272574"></a>

## FDataflowInstance::GetVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 715 · function

```
const FInstancedPropertyBag & FDataflowInstance::GetVariables() const
```

Возвращает результат VariableOverrides.GetVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 715–718

```
717 Возвращает VariableOverrides.GetVariables()
```

<a id="sym-1272575"></a>

## FDataflowInstance::GetVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 720 · function

```
FInstancedPropertyBag & FDataflowInstance::GetVariables()
```

Возвращает результат VariableOverrides.GetVariables без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 720–723

```
722 Возвращает VariableOverrides.GetVariables()
```

<a id="sym-1272576"></a>

## FDataflowInstance::GetVariableOverrides

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 725 · function

```
const FDataflowVariableOverrides & FDataflowInstance::GetVariableOverrides() const
```

Границы Ctags · строки 725–728

```
727 Возвращает VariableOverrides
```

<a id="sym-1272577"></a>

## FDataflowInstance::GetVariableOverrides

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 730 · function

```
FDataflowVariableOverrides & FDataflowInstance::GetVariableOverrides()
```

Границы Ctags · строки 730–733

```
732 Возвращает VariableOverrides
```

<a id="sym-1272578"></a>

## FDataflowInstance::SyncVariables

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 735 · function

```
void FDataflowInstance::SyncVariables()
```

Передаёт управление VariableOverrides.SyncVariables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает VariableOverrides.SyncVariables()
```

<a id="sym-1272579"></a>

## FDataflowInstance::UpdateOwnerAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowInstance.cpp, строка 740 · function

```
bool FDataflowInstance::UpdateOwnerAsset(bool bUpdateDependentAssets) const
```

AST · строки 740–776

```
742 Объявляет — bool bSuccess = false;
743 Если (DataflowAsset && DataflowAsset->Dataflow)
745   Объявляет — TArray<TSharedPtr<FDataflowNode>> NodesToEvaluate;
747   Если (bUpdateDependentAssets)
750     Записывает в NodesToEvaluate значение DataflowAsset->Dataflow->GetFilteredNodes(FDataflowTerminalNode::StaticType())
752   Иначе
752     Если (const TSharedPtr<FDataflowNode> Node = DataflowAsset->Dataflow->FindFilteredNode(FDataflowTerminalNode::StaticType(), DataflowTerminal))
755       Вызывает NodesToEvaluate.Add(Node)
758   Объявляет — UE::Dataflow::FEngineContext Context(Owner.Get());
759   Перебор — for (TSharedPtr<FDataflowNode> Node: NodesToEvaluate)
761     Если (const FDataflowTerminalNode* TerminalNode = Node? Node->AsType<const FDataflowTerminalNode>(): nullptr)
766       Вызывает TerminalNode->Evaluate(Context)
767       Если (TerminalNode->IsActive())
769         Вызывает TerminalNode->SetAssetValue(Owner, Context)
770         Записывает в bSuccess значение true
775 Возвращает bSuccess
```

<a id="sym-1272580"></a>

## UDataflowMesh::UDataflowMesh

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowMesh.cpp, строка 8 · function

```
UDataflowMesh::UDataflowMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer) , DynamicMesh(MakeUnique<UE::Geometry::FDynamicMesh3>())
11 Пустое тело функции.
```

<a id="sym-1272581"></a>

## UDataflowMesh::GetDynamicMesh

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowMesh.cpp, строка 14 · function

```
const UE::Geometry::FDynamicMesh3 * UDataflowMesh::GetDynamicMesh() const
```

Возвращает результат DynamicMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает DynamicMesh.Get()
```

<a id="sym-1272582"></a>

## UDataflowMesh::GetDynamicMeshRef

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowMesh.cpp, строка 19 · function

```
const UE::Geometry::FDynamicMesh3 & UDataflowMesh::GetDynamicMeshRef() const
```

Границы Ctags · строки 19–22

```
21 Возвращает *DynamicMesh
```

<a id="sym-1272583"></a>

## UDataflowMesh::GetMaterials

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowMesh.cpp, строка 24 · function

```
const TArray<TObjectPtr<UMaterialInterface>> & UDataflowMesh::GetMaterials() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Materials
```

<a id="sym-1272584"></a>

## UDataflowMesh::Serialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowMesh.cpp, строка 29 · function

```
void UDataflowMesh::Serialize(FArchive & Ar)
```

AST · строки 29–58

```
31 Вызывает Super::Serialize(Ar)
33 Если (Ar.IsSaving())
35   Объявляет — bool bValidDynamicMesh = DynamicMesh.IsValid();
36   Операция — Ar << bValidDynamicMesh
37   Если (bValidDynamicMesh)
39     Операция — Ar << *DynamicMesh
42 Иначе
42   Если (Ar.IsLoading())
44     Объявляет — bool bValidDynamicMesh = false;
45     Операция — Ar << bValidDynamicMesh
46     Если (bValidDynamicMesh)
48       Записывает в DynamicMesh значение MakeUnique<UE::Geometry::FDynamicMesh3>()
49       Операция — Ar << *DynamicMesh
51     Иначе
53       Вызывает DynamicMesh.Reset()
57 Операция — Ar << Materials
```

<a id="sym-1272585"></a>

## UE::Dataflow::Private::ForEachEdGraphNodeInEdGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 42 · function

```
bool UE::Dataflow::Private::ForEachEdGraphNodeInEdGraph(UEdGraph * EdGraph,ActionType Action)
```

AST · строки 42–59

```
44 Если (!EdGraph)
46   Возвращает false
48 Перебор — for (UEdGraphNode* EdNode : EdGraph->Nodes)
50   Если (EdNode)
52     Если (!Action(*EdGraph, *EdNode))
54       Возвращает false
58 Возвращает true
```

<a id="sym-1272586"></a>

## UE::Dataflow::Private::ForEachEdGraphNodeInEdGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 63 · function

```
bool UE::Dataflow::Private::ForEachEdGraphNodeInEdGraph(const UEdGraph * EdGraph,ActionType Action)
```

AST · строки 63–80

```
65 Если (!EdGraph)
67   Возвращает false
69 Перебор — for (const UEdGraphNode* EdNode : EdGraph->Nodes)
71   Если (EdNode)
73     Если (!Action(*EdGraph, *EdNode))
75       Возвращает false
79 Возвращает true
```

<a id="sym-1272587"></a>

## UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 85 · function

```
void UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset(UDataflow * DataflowAsset,ActionType Action)
```

AST · строки 85–97

```
87 Если (ForEachEdGraphNodeInEdGraph(DataflowAsset, Action))
89   Перебор — for (UEdGraph* SubGraph : DataflowAsset->GetSubGraphs())
91     Если (!ForEachEdGraphNodeInEdGraph(SubGraph, Action))
93       Завершает вызов без значения
```

<a id="sym-1272588"></a>

## UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 102 · function

```
void UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset(const UDataflow * DataflowAsset,ActionType Action)
```

AST · строки 102–114

```
104 Если (ForEachEdGraphNodeInEdGraph(DataflowAsset, Action))
106   Перебор — for (const UEdGraph* SubGraph : DataflowAsset->GetSubGraphs())
108     Если (!ForEachEdGraphNodeInEdGraph(SubGraph, Action))
110       Завершает вызов без значения
```

<a id="sym-1272589"></a>

## FDataflowAssetEdit::FDataflowAssetEdit

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 117 · function

```
FDataflowAssetEdit::FDataflowAssetEdit(UDataflow * InAsset,FPostEditFunctionCallback InCallback)
```

AST · строки 117–121

```
118 Инициализирует — : PostEditCallback(InCallback) , Asset(InAsset)
120 Пустое тело функции.
```

<a id="sym-1272590"></a>

## FDataflowAssetEdit::~FDataflowAssetEdit

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 123 · function

```
FDataflowAssetEdit::~FDataflowAssetEdit()
```

Передаёт управление PostEditCallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает PostEditCallback()
```

<a id="sym-1272591"></a>

## FDataflowAssetEdit::GetGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 128 · function

```
UE::Dataflow::FGraph * FDataflowAssetEdit::GetGraph()
```

AST · строки 128–135

```
130 Если (Asset)
132   Возвращает Asset->Dataflow.Get()
134 Возвращает nullptr
```

<a id="sym-1272592"></a>

## UDataflow::UDataflow

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 139 · function

```
UDataflow::UDataflow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 139–142

```
140 Инициализирует — : UEdGraph(ObjectInitializer) , Dataflow(new UE::Dataflow::FGraph())
142 Пустое тело функции.
```

<a id="sym-1272593"></a>

## UDataflow::BeginDestroy

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 144 · function

```
void UDataflow::BeginDestroy()
```

AST · строки 144–150

```
146 Вызывает BeginDestroyEvent.Broadcast(this)
147 Вызывает BeginDestroyEvent.Clear()
149 Вызывает Super::BeginDestroy()
```

<a id="sym-1272594"></a>

## UDataflow::EvaluateTerminalNodeByName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 152 · function

```
void UDataflow::EvaluateTerminalNodeByName(FName NodeName,UObject * Asset)
```

AST · строки 152–155

```
154 Вызывает ensureAlwaysMsgf(false, TEXT("Deprecated use the dataflow blueprint library from now on"))
```

<a id="sym-1272595"></a>

## UDataflow::PostEditCallback

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 157 · function

```
void UDataflow::PostEditCallback()
```

AST · строки 157–160

```
158 Пустое тело функции.
```

<a id="sym-1272596"></a>

## UDataflow::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 162 · function

```
void UDataflow::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 162–176

```
164 Объявляет — UDataflow* const This = CastChecked<UDataflow>(InThis);
166 Перебор — for(TObjectPtr<const UDataflowEdNode> Target : This->GetRenderTargets())
168   Вызывает Collector.AddReferencedObject(Target)
171 Если (This->Dataflow)
173   Вызывает This->Dataflow->AddReferencedObjects(Collector)
175 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1272597"></a>

## UDataflow::PostEditChangeProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 180 · function

```
void UDataflow::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1272598"></a>

## UDataflow::PostEditUndo

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 185 · function

```
void UDataflow::PostEditUndo()
```

AST · строки 185–197

```
187 Вызывает Super::PostEditUndo()
191 Если (Schema)
193   Вызывает NotifyGraphChanged()
196 Вызывает FDataflowAssetDelegates::OnDataflowPostEditUndo.Broadcast(*this)
```

<a id="sym-1272599"></a>

## UDataflow::PostLoad

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 201 · function

```
void UDataflow::PostLoad()
```

AST · строки 201–258

```
203 Ветка препроцессора — #if WITH_EDITOR
204   Объявляет — const TSet<FName>& DisabledNodes = Dataflow->GetDisabledNodes();
206   Вызывает UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset(this, [this, &DisabledNodes](UEdGraph& EdGraph, UEdGraphNode& EdNode) { // Not all nodes are UDataflowEdNode (There is now UDataflowEdNodeComment) if (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(&EdNode)) { DataflowEdNode->SetDataflowGraph(Dataflow); DataflowEdNode->SetDataflowNodeGuid(DataflowEdNode->DataflowNodeGuid); DataflowEdNode->UpdatePinsFromDataflowNode(); } if (DisabledNodes.Contains(FName(EdNode.GetName()))) { EdNode.SetEnabledState(ENodeEnabledState::Disabled); } return true; // visit all nodes })
225   Перебор — for (const UE::Dataflow::FLink& Link : Dataflow->GetConnections())
227     Объявляет — TSharedPtr<const FDataflowNode> OutputNode = Dataflow->FindBaseNode(Link.OutputNode);
228     Объявляет — TSharedPtr<const FDataflowNode> InputNode = Dataflow->FindBaseNode(Link.InputNode);
229     Если (ensure(OutputNode && InputNode))
231       Объявляет — const FDataflowOutput* const Output = OutputNode->FindOutput(Link.Output);
232       Объявляет — const FDataflowInput* const Input = InputNode->FindInput(Link.Input);
233       Если (Output && Input)
235         Объявляет — TObjectPtr<UDataflowEdNode> OutputEdNode = FindEdNodeByDataflowNodeGuid(Link.OutputNode);
236         Объявляет — TObjectPtr<UDataflowEdNode> InputEdNode = FindEdNodeByDataflowNodeGuid(Link.InputNode);
238         Если (ensure(OutputEdNode && InputEdNode))
240           Объявляет — UEdGraphPin* const OutputPin = OutputEdNode->FindPin(Output->GetName(), EEdGraphPinDirection::EGPD_Output);
241           Объявляет — UEdGraphPin* const InputPin = InputEdNode->FindPin(Input->GetName(), EEdGraphPinDirection::EGPD_Input);
243           Если (ensure(OutputPin && InputPin))
245             Если (OutputPin->LinkedTo.Find(InputPin) == INDEX_NONE)
247               Вызывает OutputPin->MakeLinkTo(InputPin)
256 Записывает в LastModifiedRenderTarget значение UE::Dataflow::FTimestamp::Current()
257 Вызывает UObject::PostLoad()
```

<a id="sym-1272600"></a>

## UDataflow::PostLoad::__anon2087c0430102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 208 · function

```
UDataflow::PostLoad::__anon2087c0430102(UEdGraph& EdGraph, UEdGraphNode& EdNode)
```

Лямбда AST · строки 208–222

```
207 Захват лямбды — [this, &DisabledNodes]
210 Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(&EdNode))
212   Вызывает DataflowEdNode->SetDataflowGraph(Dataflow)
213   Вызывает DataflowEdNode->SetDataflowNodeGuid(DataflowEdNode->DataflowNodeGuid)
214   Вызывает DataflowEdNode->UpdatePinsFromDataflowNode()
217 Если (DisabledNodes.Contains(FName(EdNode.GetName())))
219   Вызывает EdNode.SetEnabledState(ENodeEnabledState::Disabled)
221 Возвращает true
```

<a id="sym-1272601"></a>

## UDataflow::AddRenderTarget

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 260 · function

```
void UDataflow::AddRenderTarget(TObjectPtr<const UDataflowEdNode> InNode)
```

AST · строки 260–265

```
262 Записывает в LastModifiedRenderTarget значение UE::Dataflow::FTimestamp::Current()
263 Вызывает check(InNode->ShouldRenderNode())
264 Вызывает RenderTargets.AddUnique(InNode)
```

<a id="sym-1272602"></a>

## UDataflow::RemoveRenderTarget

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 267 · function

```
void UDataflow::RemoveRenderTarget(TObjectPtr<const UDataflowEdNode> InNode)
```

AST · строки 267–272

```
269 Записывает в LastModifiedRenderTarget значение UE::Dataflow::FTimestamp::Current()
270 Вызывает check(!InNode->ShouldRenderNode())
271 Вызывает RenderTargets.Remove(InNode)
```

<a id="sym-1272603"></a>

## UDataflow::AddWireframeRenderTarget

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 274 · function

```
void UDataflow::AddWireframeRenderTarget(TObjectPtr<const UDataflowEdNode> InNode)
```

AST · строки 274–279

```
276 Записывает в LastModifiedRenderTarget значение UE::Dataflow::FTimestamp::Current()
277 Вызывает check(InNode->ShouldWireframeRenderNode())
278 Вызывает WireframeRenderTargets.AddUnique(InNode)
```

<a id="sym-1272604"></a>

## UDataflow::RemoveWireframeRenderTarget

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 281 · function

```
void UDataflow::RemoveWireframeRenderTarget(TObjectPtr<const UDataflowEdNode> InNode)
```

AST · строки 281–286

```
283 Записывает в LastModifiedRenderTarget значение UE::Dataflow::FTimestamp::Current()
284 Вызывает check(!InNode->ShouldWireframeRenderNode())
285 Вызывает WireframeRenderTargets.Remove(InNode)
```

<a id="sym-1272605"></a>

## UDataflow::Serialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 289 · function

```
void UDataflow::Serialize(FArchive & Ar)
```

AST · строки 289–302

```
291 Ветка препроцессора — #if WITH_EDITOR
293   Записывает в bEnablePerNodeTransactionSerialization значение false
296 Вызывает Super::Serialize(Ar)
297 Вызывает Dataflow->Serialize(Ar, this)
299 Ветка препроцессора — #if WITH_EDITOR
300   Записывает в bEnablePerNodeTransactionSerialization значение true
```

<a id="sym-1272606"></a>

## UDataflow::FindEdNodeByDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 304 · function

```
TObjectPtr<const UDataflowEdNode> UDataflow::FindEdNodeByDataflowNodeGuid(const FGuid & Guid) const
```

AST · строки 304–323

```
306 Объявляет — TObjectPtr<const UDataflowEdNode> FoundNode(nullptr);
308 Вызывает UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset(this, [&Guid, &FoundNode](const UEdGraph& EdGraph, const UEdGraphNode& EdNode) { if (const UDataflowEdNode* const DataflowEdNode = Cast<UDataflowEdNode>(&EdNode)) { if (DataflowEdNode->GetDataflowNodeGuid() == Guid) { FoundNode = DataflowEdNode; return false; // early exit } } return true; // continue visiting })
322 Возвращает FoundNode
```

<a id="sym-1272607"></a>

## UDataflow::FindEdNodeByDataflowNodeGuid::__anon2087c0430202

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 310 · function

```
UDataflow::FindEdNodeByDataflowNodeGuid::__anon2087c0430202(const UEdGraph& EdGraph, const UEdGraphNode& EdNode)
```

Лямбда AST · строки 310–320

```
309 Захват лямбды — [&Guid, &FoundNode]
311 Если (const UDataflowEdNode* const DataflowEdNode = Cast<UDataflowEdNode>(&EdNode))
313   Если (DataflowEdNode->GetDataflowNodeGuid() == Guid)
315     Записывает в FoundNode значение DataflowEdNode
316     Возвращает false
319 Возвращает true
```

<a id="sym-1272608"></a>

## UDataflow::FindEdNodeByDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 325 · function

```
TObjectPtr<UDataflowEdNode> UDataflow::FindEdNodeByDataflowNodeGuid(const FGuid & Guid)
```

AST · строки 325–344

```
327 Объявляет — TObjectPtr<UDataflowEdNode> FoundNode(nullptr);
329 Вызывает UE::Dataflow::Private::ForEachEdGraphNodeInDataflowAsset(this, [&Guid, &FoundNode](UEdGraph& EdGraph, UEdGraphNode& EdNode) { if (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(&EdNode)) { if (DataflowEdNode->GetDataflowNodeGuid() == Guid) { FoundNode = DataflowEdNode; return false; // early exit } } return true; // continue visiting })
343 Возвращает FoundNode
```

<a id="sym-1272609"></a>

## UDataflow::FindEdNodeByDataflowNodeGuid::__anon2087c0430302

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 331 · function

```
UDataflow::FindEdNodeByDataflowNodeGuid::__anon2087c0430302(UEdGraph& EdGraph, UEdGraphNode& EdNode)
```

Лямбда AST · строки 331–341

```
330 Захват лямбды — [&Guid, &FoundNode]
332 Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(&EdNode))
334   Если (DataflowEdNode->GetDataflowNodeGuid() == Guid)
336     Записывает в FoundNode значение DataflowEdNode
337     Возвращает false
340 Возвращает true
```

<a id="sym-1272610"></a>

## UDataflow::GetDataflowAssetFromEdGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 346 · function

```
UDataflow * UDataflow::GetDataflowAssetFromEdGraph(UEdGraph * EdGraph)
```

AST · строки 346–356

```
349 Объявляет — UDataflow* DataflowAsset = Cast<UDataflow>(EdGraph);
350 Если (!DataflowAsset && EdGraph)
352   Объявляет — UEdGraph* EdParentGraph = Cast<UEdGraph>(EdGraph->GetOuter());
353   Записывает в DataflowAsset значение UDataflow::GetDataflowAssetFromEdGraph(EdParentGraph)
355 Возвращает DataflowAsset
```

<a id="sym-1272611"></a>

## UDataflow::GetDataflowAssetFromEdGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 358 · function

```
const UDataflow * UDataflow::GetDataflowAssetFromEdGraph(const UEdGraph * EdGraph)
```

AST · строки 358–368

```
361 Объявляет — const UDataflow* DataflowAsset = Cast<const UDataflow>(EdGraph);
362 Если (!DataflowAsset && EdGraph)
364   Объявляет — const UEdGraph* EdParentGraph = Cast<const UEdGraph>(EdGraph->GetOuter());
365   Записывает в DataflowAsset значение UDataflow::GetDataflowAssetFromEdGraph(EdParentGraph)
367 Возвращает DataflowAsset
```

<a id="sym-1272612"></a>

## UDataflow::FindSubGraphByName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 370 · function

```
const UDataflowSubGraph * UDataflow::FindSubGraphByName(FName Name) const
```

AST · строки 370–380

```
372 Перебор — for (const UDataflowSubGraph* SubGraph : DataflowSubGraphs)
374   Если (SubGraph->GetFName() == Name)
376     Возвращает SubGraph
379 Возвращает nullptr
```

<a id="sym-1272613"></a>

## UDataflow::FindSubGraphByName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 382 · function

```
UDataflowSubGraph * UDataflow::FindSubGraphByName(FName Name)
```

AST · строки 382–392

```
384 Перебор — for (UDataflowSubGraph* SubGraph : DataflowSubGraphs)
386   Если (SubGraph->GetFName() == Name)
388     Возвращает SubGraph
391 Возвращает nullptr
```

<a id="sym-1272614"></a>

## UDataflow::FindSubGraphByGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 394 · function

```
const UDataflowSubGraph * UDataflow::FindSubGraphByGuid(const FGuid & SubGraphGuid) const
```

AST · строки 394–404

```
396 Перебор — for (const UDataflowSubGraph* SubGraph : DataflowSubGraphs)
398   Если (SubGraph->GetSubGraphGuid() == SubGraphGuid)
400     Возвращает SubGraph
403 Возвращает nullptr
```

<a id="sym-1272615"></a>

## UDataflow::FindSubGraphByGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 406 · function

```
UDataflowSubGraph * UDataflow::FindSubGraphByGuid(const FGuid & SubGraphGuid)
```

AST · строки 406–416

```
408 Перебор — for (UDataflowSubGraph* SubGraph : DataflowSubGraphs)
410   Если (SubGraph->GetSubGraphGuid() == SubGraphGuid)
412     Возвращает SubGraph
415 Возвращает nullptr
```

<a id="sym-1272616"></a>

## UDataflow::AddSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 418 · function

```
void UDataflow::AddSubGraph(UDataflowSubGraph * SubGraph)
```

AST · строки 418–431

```
420 Если (ensure(SubGraph))
422   Если (ensure(SubGraph->IsInOuter(this)))
424     Ветка препроцессора — #if WITH_EDITORONLY_DATA
425       Вызывает SubGraphs.AddUnique(SubGraph)
427     Вызывает DataflowSubGraphs.AddUnique(SubGraph)
428     Вызывает Modify()
```

<a id="sym-1272617"></a>

## UDataflow::RemoveSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 433 · function

```
void UDataflow::RemoveSubGraph(UDataflowSubGraph * SubGraph)
```

AST · строки 433–443

```
435 Если (ensure(SubGraph))
437   Ветка препроцессора — #if WITH_EDITORONLY_DATA
438     Вызывает SubGraphs.Remove(SubGraph)
440   Вызывает DataflowSubGraphs.Remove(SubGraph)
441   Вызывает Modify()
```

<a id="sym-1272618"></a>

## UDataflow::GetSubGraphs

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 445 · function

```
const TArray<TObjectPtr<UDataflowSubGraph>> & UDataflow::GetSubGraphs() const
```

Границы Ctags · строки 445–448

```
447 Возвращает DataflowSubGraphs
```

<a id="sym-1272619"></a>

## UDataflow::RefreshEdNodeByGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 450 · function

```
void UDataflow::RefreshEdNodeByGuid(const FGuid NodeGuid)
```

AST · строки 450–453

```
452 Вызывает RefreshEdNode(FindEdNodeByDataflowNodeGuid(NodeGuid))
```

<a id="sym-1272620"></a>

## UDataflow::RefreshEdNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 455 · function

```
void UDataflow::RefreshEdNode(TObjectPtr<UDataflowEdNode> EdNode)
```

AST · строки 455–477

```
457 Если (EdNode)
459   Вызывает EdNode->UpdatePinsFromDataflowNode()
460   Вызывает EdNode->UpdatePinsConnectionsFromDataflowNode()
461   Если (Nodes.Contains(EdNode))
463     Вызывает NotifyNodeChanged(EdNode)
465     Завершает вызов без значения
467   Перебор — for (TObjectPtr<UDataflowSubGraph> Subgraph : DataflowSubGraphs)
469     Если (Subgraph && Subgraph->Nodes.Contains(EdNode))
471       Вызывает Subgraph->NotifyNodeChanged(EdNode)
473       Завершает вызов без значения
```

<a id="sym-1272621"></a>

## UDataflow::CompileGraphIfNeeded

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 479 · function

```
TSharedPtr<const UE::Dataflow::FCompiledGraph> UDataflow::CompileGraphIfNeeded()
```

AST · строки 479–506

```
481 Объявляет — const FGuid GraphTopolyGuid = Dataflow ? Dataflow->GetGraphTopologyGuid() : FGuid();
482 Если (LastCompiledTopologyGUID != GraphTopolyGuid)
484   Вызывает CompiledGraphs.Reset()
486   Объявляет — UE::Dataflow::FCompilerParameters Params;
487   Записывает в Params.DataflowObjectToCompile значение this
489   Объявляет — UE::Dataflow::FCompilerResults Results;
490   Если (UE::Dataflow::FCompiler::Compile(Params, Results))
492     Записывает в CompiledGraphs значение Results.GetCompiledGraphs()
493     Вызывает UE_LOGF(LogTemp, Warning, "Dataflow Compiled : time = %.3f ms (%d compiled graphs)", (float)Results.GetCompilationTimeMs(), CompiledGraphs.Num())
495   Иначе
497     Вызывает ensureMsgf(false, TEXT("Graph compilation failed, check the result error log"))
500   Записывает в LastCompiledTopologyGUID значение GraphTopolyGuid
502 Объявляет — const TSharedRef<UE::Dataflow::FCompiledGraph>* OutCompiledGraph = CompiledGraphs.Find(this);
503 Возвращает OutCompiledGraph ? OutCompiledGraph->ToSharedPtr() : nullptr
```

<a id="sym-1272622"></a>

## UDataflow::CanEditChange

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObject.cpp, строка 509 · function

```
bool UDataflow::CanEditChange(const FProperty * InProperty) const
```

AST · строки 509–524

```
511 Если (!Super::CanEditChange(InProperty))
513   Возвращает false
516 Объявляет — const FName& Name = InProperty->GetFName();
518 Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, Type))
520   Возвращает UE::Dataflow::CVars::CVarEnableSimulationDataflow.GetValueOnGameThread()
523 Возвращает true
```

<a id="sym-1272623"></a>

## UE::Dataflow::Private::UpdateAssetFromNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObjectInterface.cpp, строка 17 · function

```
void UE::Dataflow::Private::UpdateAssetFromNode(FContext & Context,const FDataflowNode & Node,UObject * Asset)
```

AST · строки 17–29

```
19 Если (const FDataflowTerminalNode* TerminalNode = Node.AsType<const FDataflowTerminalNode>())
24   Если (TerminalNode->IsActive())
26     Вызывает TerminalNode->SetAssetValue(Asset, Context)
```

<a id="sym-1272624"></a>

## UE::Dataflow::Private::EvaluateGraphInternal

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObjectInterface.cpp, строка 31 · function

```
bool UE::Dataflow::Private::EvaluateGraphInternal(TSharedRef<IDataflowEvaluator> Evaluator,UDataflow * DataflowObject,UObject * ObjectToUpdate,FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 31–54

```
33 Если (DataflowObject)
35   Если (TSharedPtr<FGraph> Graph = DataflowObject->GetDataflow())
37     Если (TSharedPtr<const UE::Dataflow::FCompiledGraph> CompiledGraph = DataflowObject->CompileGraphIfNeeded())
39       Объявляет — TWeakObjectPtr<UObject> WeakObjectToUpdate = ObjectToUpdate;
41       Объявляет — FDataflowEvaluatorParameters Params(CompiledGraph.ToSharedRef());
42       Записывает в Params.OnPostEvaluation значение OnPostEvaluation
43       Записывает в Params.OnTerminalNodeEvaluated значение [WeakObjectToUpdate](FContext& Context, const FDataflowNode& Node) { TStrongObjectPtr<UObject> ObjectToUpdate = WeakObjectToUpdate.Pin(); UpdateAssetFromNode(Context, Node, ObjectToUpdate.Get()); }
48       Вызывает Evaluator->Start(Params)
49       Возвращает true
53 Возвращает false
```

<a id="sym-1272625"></a>

## UE::Dataflow::Private::EvaluateGraphInternal::__anon2120cfd40102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObjectInterface.cpp, строка 44 · function

```
UE::Dataflow::Private::EvaluateGraphInternal::__anon2120cfd40102(FContext& Context, const FDataflowNode& Node)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [WeakObjectToUpdate]
45 Объявляет — TStrongObjectPtr<UObject> ObjectToUpdate = WeakObjectToUpdate.Pin();
46 Вызывает UpdateAssetFromNode(Context, Node, ObjectToUpdate.Get())
```

<a id="sym-1272626"></a>

## UE::Dataflow::Private::EvaluateGraphInternal

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObjectInterface.cpp, строка 56 · function

```
bool UE::Dataflow::Private::EvaluateGraphInternal(TSharedRef<IDataflowEvaluator> Evaluator,UObject * ObjectToUpdate,FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 56–63

```
58 Если (UDataflow* DataflowObject = InstanceUtils::GetDataflowAssetFromObject(ObjectToUpdate))
60   Возвращает EvaluateGraphInternal(Evaluator, DataflowObject, ObjectToUpdate, OnPostEvaluation)
62 Возвращает false
```

<a id="sym-1272627"></a>

## UE::Dataflow::Private::FindBoundAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowObjectInterface.cpp, строка 65 · function

```
UObject * UE::Dataflow::Private::FindBoundAsset(UObject * Object)
```

AST · строки 65–72

```
67 Если (UDataflowAttachment* DataflowAttachment = Cast<UDataflowAttachment>(Object))
69   Возвращает DataflowAttachment->GetOuter()
71 Возвращает Object
```

<a id="sym-1272628"></a>

## UE::Dataflow::Overlay::BuildOverlayNodeInfoString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowOverlay.cpp, строка 13 · function

```
FString UE::Dataflow::Overlay::BuildOverlayNodeInfoString(const FDataflowNode * InNode)
```

AST · строки 13–22

```
15 Объявляет — FString Path = "/Construction/";
16 Объявляет — FString NodeName = InNode->GetName().ToString();
17 Объявляет — FString NodeType = InNode->GetType().ToString();
19 Объявляет — FString OutStr;
20 Обновляет OutStr операцией += с FString::Printf(TEXT("%s\n%s\n%s\n"), *Path, *NodeName, *NodeType)
21 Возвращает OutStr
```

<a id="sym-1272629"></a>

## UE::Dataflow::Overlay::BuildOverlaySelectionEvaluateResultString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowOverlay.cpp, строка 24 · function

```
FString UE::Dataflow::Overlay::BuildOverlaySelectionEvaluateResultString(FDataflowSelection & InSelection)
```

AST · строки 24–29

```
26 Объявляет — FString OutStr;
27 Обновляет OutStr операцией += с FString::Printf(TEXT("%s\n"), *InSelection.ToString())
28 Возвращает OutStr
```

<a id="sym-1272630"></a>

## UE::Dataflow::Overlay::BuildOverlayCollectionInfoString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowOverlay.cpp, строка 31 · function

```
FString UE::Dataflow::Overlay::BuildOverlayCollectionInfoString(const FManagedArrayCollection & InCollection)
```

AST · строки 31–41

```
33 Объявляет — FString NumVertsStr = FString::FormatAsNumber(InCollection.NumElements(FGeometryCollection::VerticesGroup));
34 Объявляет — FString NumFacesStr = FString::FormatAsNumber(InCollection.NumElements(FGeometryCollection::FacesGroup));
35 Объявляет — FString NumTransformsStr = FString::FormatAsNumber(InCollection.NumElements(FGeometryCollection::TransformGroup));
36 Объявляет — FString NumGeometryStr = FString::FormatAsNumber(InCollection.NumElements(FGeometryCollection::GeometryGroup));
38 Объявляет — FString OutStr;
39 Обновляет OutStr операцией += с FString::Printf(TEXT("Vertices: %s\nFaces: %s\nTransforms: %s\nGeometry: %s\n"), *NumVertsStr, *NumFacesStr, *NumTransformsStr, *NumTransformsStr)
40 Возвращает OutStr
```

<a id="sym-1272631"></a>

## UE::Dataflow::Overlay::BuildOverlayBoundsInfoString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowOverlay.cpp, строка 43 · function

```
FString UE::Dataflow::Overlay::BuildOverlayBoundsInfoString(const FManagedArrayCollection & InCollection)
```

AST · строки 43–56

```
45 Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(InCollection);
46 Объявляет — const FBox BBox = BoundsFacade.GetBoundingBoxInCollectionSpace();
48 Объявляет — FString BBoxCenterStr = FString::Printf(TEXT("%3.3f, %3.3f, %3.3f"), BBox.GetCenter().X, BBox.GetCenter().Y, BBox.GetCenter().Z);
49 Объявляет — FString BBoxMinStr = FString::Printf(TEXT("%3.3f, %3.3f, %3.3f"), BBox.Min.X, BBox.Min.Y, BBox.Min.Z);
50 Объявляет — FString BBoxMaxStr = FString::Printf(TEXT("%3.3f, %3.3f, %3.3f"), BBox.Max.X, BBox.Max.Y, BBox.Max.Z);
51 Объявляет — FString BBoxSizeStr = FString::Printf(TEXT("%3.3f, %3.3f, %3.3f"), BBox.GetSize().X, BBox.GetSize().Y, BBox.GetSize().Z);
53 Объявляет — FString OutStr;
54 Обновляет OutStr операцией += с FString::Printf(TEXT("Center: %s\nMin: %s\nMax: %s\nSize: %s\n"), *BBoxCenterStr, *BBoxMinStr, *BBoxMaxStr, *BBoxSizeStr)
55 Возвращает OutStr
```

<a id="sym-1272632"></a>

## UE::Dataflow::Overlay::BuildOverlayMemInfoString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowOverlay.cpp, строка 58 · function

```
FString UE::Dataflow::Overlay::BuildOverlayMemInfoString(const FDataflowNode * InNode)
```

AST · строки 58–81

```
60 Объявляет — FString OutStr;
62 Объявляет — int32 SumMem = 0;
63 Цикл — for (FPropertyValueIterator PropertyIt(FProperty::StaticClass(), InNode->TypedScriptStruct(), InNode); PropertyIt; ++PropertyIt)
65   Объявляет — const FProperty* Property = PropertyIt.Key();
67   Если (const FEnumProperty* PropAsEnumProp = CastField<const FEnumProperty>(Property))
69     Обновляет SumMem операцией += с PropAsEnumProp->GetUnderlyingProperty()->GetElementSize()
71   Иначе
71     Если (Property)
73       Обновляет SumMem операцией += с Property->GetElementSize()
77 Объявляет — float MemResult = (float)SumMem / 1024.f;
78 Обновляет OutStr операцией += с FString::Printf(TEXT("Memory: %03fKB\n"), MemResult)
80 Возвращает OutStr
```

<a id="sym-1272633"></a>

## UE::Dataflow::Overlay::BuildOverlayFinalString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowOverlay.cpp, строка 83 · function

```
FString UE::Dataflow::Overlay::BuildOverlayFinalString(const TArray<FString> & InStringArr)
```

AST · строки 83–101

```
85 Объявляет — FString OutStr;
87 Объявляет — int32 Idx = 0;
88 Перебор — for (const FString& Str : InStringArr)
90   Обновляет OutStr операцией += с Str
92   Если (Idx < InStringArr.Num() - 1)
94     Обновляет OutStr операцией += с COverlaySeparator
97   Операция — Idx++
100 Возвращает OutStr
```

<a id="sym-1272634"></a>

## UDataflowSkeletalMeshAttachment::WriteDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletalMeshAttachment.cpp, строка 8 · function

```
void UDataflowSkeletalMeshAttachment::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

AST · строки 8–20

```
10 Если (const TObjectPtr<UDataflowSkeletalContent> Content = Cast<UDataflowSkeletalContent>(DataflowContent))
12   Вызывает Content->SetDataflowAsset(GetDataflowInstance().GetDataflowAsset())
13   Вызывает Content->SetDataflowTerminal(GetDataflowInstance().GetDataflowTerminal().ToString())
15   Если (USkeletalMesh* SkmAsset = GetTypedOuter<USkeletalMesh>())
17     Вызывает Content->SetSkeletalMesh(SkmAsset)
```

<a id="sym-1272635"></a>

## UDataflowSkeletalMeshAttachment::ReadDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletalMeshAttachment.cpp, строка 22 · function

```
void UDataflowSkeletalMeshAttachment::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-1272636"></a>

## UDataflowSkeletalMeshAttachment::CreateDataflowContent

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletalMeshAttachment.cpp, строка 27 · function

```
TObjectPtr<UDataflowBaseContent> UDataflowSkeletalMeshAttachment::CreateDataflowContent()
```

AST · строки 27–37

```
29 Объявляет — TObjectPtr<UDataflowBaseContent> BaseContent = NewObject<UDataflowSkeletalContent>();
31 Вызывает BaseContent->SetDataflowOwner(this)
32 Вызывает BaseContent->SetTerminalAsset(this)
34 Вызывает WriteDataflowContent(BaseContent)
36 Возвращает BaseContent
```

<a id="sym-1272637"></a>

## UDataflowSkeletalMeshAttachment::GetPreviewActorPath

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletalMeshAttachment.cpp, строка 39 · function

```
FString UDataflowSkeletalMeshAttachment::GetPreviewActorPath() const
```

Возвращает результат TEXT с аргументами "/Dataflow/BP_SkeletalMeshPreview.BP_SkeletalMeshPreview_C". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("/Dataflow/BP_SkeletalMeshPreview.BP_SkeletalMeshPreview_C")
```

<a id="sym-1272638"></a>

## FDataflowSkeleton::GetRefSkeleton

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeleton.cpp, строка 7 · function

```
const FReferenceSkeleton & FDataflowSkeleton::GetRefSkeleton() const
```

Границы Ctags · строки 7–10

```
9 Возвращает RefSkeleton
```

<a id="sym-1272639"></a>

## FDataflowSkeleton::ModifySkeleton

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeleton.cpp, строка 12 · function

```
FReferenceSkeletonModifier FDataflowSkeleton::ModifySkeleton()
```

Возвращает результат FReferenceSkeletonModifier с аргументами RefSkeleton, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FReferenceSkeletonModifier(RefSkeleton, nullptr)
```

<a id="sym-1272640"></a>

## FDataflowSkeleton::Empty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeleton.cpp, строка 17 · function

```
void FDataflowSkeleton::Empty()
```

Передаёт управление RefSkeleton.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает RefSkeleton.Empty()
```

<a id="sym-1272641"></a>

## FDataflowSkeleton::Copy

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeleton.cpp, строка 22 · function

```
void FDataflowSkeleton::Copy(const FReferenceSkeleton & ToCopy)
```

Выполняет присваивание RefSkeleton из ToCopy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в RefSkeleton значение ToCopy
```

<a id="sym-1272642"></a>

## FDataflowSkeleton::Serialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeleton.cpp, строка 27 · function

```
bool FDataflowSkeleton::Serialize(FArchive & Ar)
```

AST · строки 27–31

```
29 Операция — Ar << RefSkeleton
30 Возвращает true
```

<a id="sym-1272643"></a>

## UE::Dataflow::RegisterSkeletonNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.cpp, строка 13 · function

```
void UE::Dataflow::RegisterSkeletonNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FMergeSkeletonsDataflowNode. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMergeSkeletonsDataflowNode)
```

<a id="sym-1272644"></a>

## FMergeSkeletonsDataflowNode::FMergeSkeletonsDataflowNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.cpp, строка 19 · function

```
FMergeSkeletonsDataflowNode::FMergeSkeletonsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 19–27

```
21 Инициализирует — : FDataflowNode(InParam, InGuid)
23 Вызывает RegisterInputConnection(&Skeletons)
24 Вызывает RegisterInputConnection(&SharedRootPosition).SetCanHidePin(true).SetPinIsHidden(true)
25 Вызывает RegisterInputConnection(&bPreserveBoneNames).SetCanHidePin(true).SetPinIsHidden(true)
26 Вызывает RegisterOutputConnection(&MergedSkeleton)
```

<a id="sym-1272645"></a>

## FMergeSkeletonsDataflowNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.cpp, строка 29 · function

```
void FMergeSkeletonsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 29–97

```
32 Если (Out->IsA(&MergedSkeleton))
34   Объявляет — const TArray<FDataflowSkeleton>& InSkeletons = GetValue(Context, &Skeletons);
35   Объявляет — const FVector InRootPos = GetValue(Context, &SharedRootPosition);
36   Объявляет — const bool bInPreserveBoneNames = GetValue(Context, &bPreserveBoneNames);
38   Объявляет — FDataflowSkeleton OutSkeleton;
41   Объявляет — FReferenceSkeletonModifier Modifier = OutSkeleton.ModifySkeleton();
42   Объявляет — const FTransform SharedRootTransform(InRootPos);
43   Объявляет — FName RootName("Root");
44   Вызывает Modifier.Add(FMeshBoneInfo(RootName, RootName.ToString(), INDEX_NONE), SharedRootTransform)
46   Объявляет — TSet<FName> UsedBoneNames;
47   Вызывает UsedBoneNames.Add(RootName)
48   Объявляет — auto SetUniqueBoneName = [&UsedBoneNames](FName& NameToMakeUnique) -> bool { int32 NameInt = NameToMakeUnique.GetNumber(); bool bWasModified = false; while (UsedBoneNames.Contains(NameToMakeUnique)) { bWasModified = true; NameToMakeUnique.SetNumber(++NameInt); } UsedBoneNames.Add(NameToMakeUnique); return bWasModified; };
61   Объявляет — int32 BoneCount = 0;
62   Перебор — for (const FDataflowSkeleton& SrcSkeleton : InSkeletons)
64     Объявляет — const FReferenceSkeleton& SrcRef = SrcSkeleton.GetRefSkeleton();
65     Объявляет — const TArray<FMeshBoneInfo>& SrcInfos = SrcRef.GetRawRefBoneInfo();
66     Объявляет — const TArray<FTransform>& SrcPoses = SrcRef.GetRawRefBonePose();
68     Объявляет — const int32 Offset = Modifier.GetReferenceSkeleton().GetRawBoneNum();
70     Цикл — for (int32 BoneIdx = 0; BoneIdx < SrcInfos.Num(); ++BoneIdx)
72       Объявляет — FMeshBoneInfo BoneInfo = SrcInfos[BoneIdx];
73       Объявляет — bool bNameChanged = !bInPreserveBoneNames;
74       Если (bInPreserveBoneNames)
76         Записывает в bNameChanged значение SetUniqueBoneName(BoneInfo.Name)
78       Иначе
80         Записывает в BoneInfo.Name значение FName("Bone", BoneCount++)
82       Если (bNameChanged)
84         Ветка препроцессора — #if WITH_EDITORONLY_DATA
85           Записывает в BoneInfo.ExportName значение BoneInfo.Name.ToString()
88       Записывает в BoneInfo.ParentIndex значение (BoneInfo.ParentIndex == INDEX_NONE) ? 0 : BoneInfo.ParentIndex + Offset
90       Вызывает Modifier.Add(BoneInfo, SrcPoses[BoneIdx])
95   Вызывает SetValue(Context, OutSkeleton, &MergedSkeleton)
```

<a id="sym-1272646"></a>

## FMergeSkeletonsDataflowNode::Evaluate::__anon07b4f2aa0102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.cpp, строка 49 · function

```
bool FMergeSkeletonsDataflowNode::Evaluate::__anon07b4f2aa0102(FName& NameToMakeUnique)
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — [&UsedBoneNames]
50 Объявляет — int32 NameInt = NameToMakeUnique.GetNumber();
51 Объявляет — bool bWasModified = false;
52 Цикл с условием — while (UsedBoneNames.Contains(NameToMakeUnique))
54   Записывает в bWasModified значение true
55   Вызывает NameToMakeUnique.SetNumber(++NameInt)
57 Вызывает UsedBoneNames.Add(NameToMakeUnique)
58 Возвращает bWasModified
```

<a id="sym-1272647"></a>

## FMergeSkeletonsDataflowNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.h, строка 36 · prototype

```
void FMergeSkeletonsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272645)

<a id="sym-1272648"></a>

## FMergeSkeletonsDataflowNode::FMergeSkeletonsDataflowNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.h, строка 39 · prototype

```
FMergeSkeletonsDataflowNode::FMergeSkeletonsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272644)

<a id="sym-1272649"></a>

## UE::Dataflow::RegisterSkeletonNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSkeletonNodes.h, строка 46 · prototype

```
void UE::Dataflow::RegisterSkeletonNodes()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272643)

<a id="sym-1272650"></a>

## UE::Dataflow::DataflowSubGraph::Private::GetNodeByType

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 16 · function

```
T * UE::Dataflow::DataflowSubGraph::Private::GetNodeByType(const UEdGraph & EdGraph)
```

AST · строки 16–32

```
18 Перебор — for (UEdGraphNode* EdNode : EdGraph.Nodes)
20   Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
22     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
24       Если (T* TypedDataflowNode = DataflowNode->AsType<T>())
26         Возвращает TypedDataflowNode
31 Возвращает nullptr
```

<a id="sym-1272651"></a>

## UDataflowSubGraph::UDataflowSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 41 · function

```
UDataflowSubGraph::UDataflowSubGraph(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 41–45

```
42 Инициализирует — : UEdGraph(ObjectInitializer) , SubGraphGuid(IsTemplate() ? FGuid() : FGuid::NewGuid()) , bIsLoaded(false)
45 Пустое тело функции.
```

<a id="sym-1272652"></a>

## UDataflowSubGraph::GetInputNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 47 · function

```
FDataflowSubGraphInputNode * UDataflowSubGraph::GetInputNode() const
```

AST · строки 47–51

```
50 Возвращает UE::Dataflow::DataflowSubGraph::Private::GetNodeByType<FDataflowSubGraphInputNode>(*this)
```

<a id="sym-1272653"></a>

## UDataflowSubGraph::GetOutputNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 53 · function

```
FDataflowSubGraphOutputNode * UDataflowSubGraph::GetOutputNode() const
```

AST · строки 53–57

```
56 Возвращает UE::Dataflow::DataflowSubGraph::Private::GetNodeByType<FDataflowSubGraphOutputNode>(*this)
```

<a id="sym-1272654"></a>

## UDataflowSubGraph::IsForEachSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 59 · function

```
bool UDataflowSubGraph::IsForEachSubGraph() const
```

AST · строки 59–62

```
61 Возвращает bIsForEach
```

<a id="sym-1272655"></a>

## UDataflowSubGraph::SetForEachSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 64 · function

```
void UDataflowSubGraph::SetForEachSubGraph(bool bValue)
```

AST · строки 64–77

```
66 Если (bValue != bIsForEach)
68   Записывает в bIsForEach значение bValue
70   Вызывает Modify()
71   Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(this))
73     Вызывает DataflowAsset->Modify()
74     Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.Broadcast(DataflowAsset, SubGraphGuid, UE::Dataflow::ESubGraphChangedReason::ChangedType)
```

<a id="sym-1272656"></a>

## UDataflowSubGraph::PostLoad

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 79 · function

```
void UDataflowSubGraph::PostLoad()
```

AST · строки 79–89

```
81 Вызывает Super::PostLoad()
83 Записывает в bIsLoaded значение true
85 Если (FDataflowSubGraphDelegates::OnSubGraphLoaded.IsBound())
87   Вызывает FDataflowSubGraphDelegates::OnSubGraphLoaded.Broadcast(*this)
```

<a id="sym-1272657"></a>

## UDataflowSubGraph::PostEditUndo

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraph.cpp, строка 92 · function

```
void UDataflowSubGraph::PostEditUndo()
```

AST · строки 92–102

```
94 Вызывает Super::PostEditUndo()
98 Если (Schema)
100   Вызывает NotifyGraphChanged()
```

<a id="sym-1272658"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::DATAFLOW_CONTEXT_INTERNAL

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 27 · prototype

```
UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::DATAFLOW_CONTEXT_INTERNAL(FEngineContext,FContextSubGraph)
```

[Одноимённые определения макроса](macros.md#macro-223)

<a id="sym-1272659"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::FContextSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 29 · function

```
UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::FContextSubGraph(FContext & InParentContext,UObject * DataflowAsset,const ISubGraphContextCallback & InSubGraphCallback)
```

AST · строки 29–42

```
30 Инициализирует — : FEngineContext(DataflowAsset) , ParentContext(InParentContext) , SubGraphCallback(InSubGraphCallback)
35 Вызывает SetThreaded(ParentContext.IsThreaded())
38 Если (const FContextSubGraph* ParentSubGraphContext = ParentContext.AsType<FContextSubGraph>())
40   Записывает в SubGraphNestingDepth значение ParentSubGraphContext->SubGraphNestingDepth + 1
```

<a id="sym-1272660"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::SetDataImpl

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 44 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::SetDataImpl(FContextCacheKey Key,TUniquePtr<FContextCacheElementBase> && DataStoreEntry)
```

AST · строки 44–47

```
46 Вызывает DataStore.Emplace(Key, MoveTemp(DataStoreEntry))
```

<a id="sym-1272661"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::GetDataImpl

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 49 · function

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::GetDataImpl(FContextCacheKey Key) const
```

Возвращает результат DataStore.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает DataStore.Find(Key)
```

<a id="sym-1272662"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::HasDataImpl

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 54 · function

```
bool UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::HasDataImpl(FContextCacheKey Key,FTimestamp InTimestamp=FTimestamp::Invalid) const
```

AST · строки 54–57

```
56 Возвращает DataStore.Contains(Key) && DataStore[Key]->GetTimestamp() >= InTimestamp
```

<a id="sym-1272663"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::IsEmptyImpl

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 59 · function

```
bool UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::IsEmptyImpl() const
```

Возвращает результат DataStore.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает DataStore.IsEmpty()
```

<a id="sym-1272664"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::BroadCastLog

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 64 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::BroadCastLog(EMessageSeverity::Type Severity,const FText & InMessage,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

AST · строки 64–81

```
67 Если (Severity == EMessageSeverity::Error)
69   Вызывает ParentContext.Error(InMessage, InNode, InOutput)
71 Иначе
71   Если (Severity == EMessageSeverity::Warning)
73     Вызывает ParentContext.Warning(InMessage, InNode, InOutput)
75   Иначе
77     Вызывает ParentContext.Info(InMessage, InNode, InOutput)
80 Вызывает FEngineContext::BroadCastLog(Severity, InMessage, InNode, InOutput)
```

<a id="sym-1272665"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 83 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::Evaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

Передаёт управление BeginContextEvaluation с аргументами Node, Output. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает BeginContextEvaluation(Node, Output)
```

<a id="sym-1272666"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 88 · function

```
bool UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::Evaluate(const FDataflowOutput & Connection)
```

Возвращает результат Connection.EvaluateImpl с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Connection.EvaluateImpl(*this)
```

<a id="sym-1272667"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::EvaluateSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 93 · function

```
bool UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::EvaluateSubGraph(const FDataflowSubGraphOutputNode & SubGraphOutputNode,const FDataflowNode & CallerNode,const FDataflowOutput & CallerOutput)
```

AST · строки 93–149

```
95 Если (SubGraphNestingDepth >= MaxSubGraphNestingDepth)
97   Вызывает ParentContext.Error("Maximum nesting depth reached - skipping evaluation (Potential recursive subgraph call)", &CallerNode, &CallerOutput)
98   Вызывает CallerOutput.SetNullValue(*this)
99   Возвращает false
102 Объявляет — bool bEvaluationSuccess = false;
103 Если (const FDataflowInput* InputToPull = SubGraphOutputNode.FindInput(CallerOutput.GetName()))
105   Если (const FDataflowOutput* OutputToEvaluate = InputToPull->GetConnection())
108     Если (UE::Dataflow::AreTypesCompatible(OutputToEvaluate->GetType(), CallerOutput.GetType()))
110       Объявляет — TAtomic<bool> bHasWarning = false;
111       Объявляет — TAtomic<bool> bHasError = false;
112       Объявляет — FDelegateHandle OnLogHandle = ParentContext.GetOnContextLogMulticast().AddLambda( [&bHasWarning, &bHasError](const FLogMessage& InMessage) { if (InMessage.Severity == EMessageSeverity::Warning) { bHasWarning = true; } else if (InMessage.Severity == EMessageSeverity::Error) { bHasError = true; } });
125       Если (Evaluate(*OutputToEvaluate))
128         Записывает в bEvaluationSuccess значение CopyDataToAnotherContext(OutputToEvaluate->CacheKey(), ParentContext, CallerOutput.CacheKey(), CallerOutput.GetProperty(), CallerOutput.GetOwningNodeGuid(), CallerOutput.GetOwningNodeValueHash(), CallerOutput.GetOwningNodeTimestamp() )
133       Вызывает ParentContext.GetOnContextLogMulticast().Remove(OnLogHandle)
135       Если (bHasError)
137         Объявляет — const FText ErrorMessage(LOCTEXT("SubgraphContext_EvaluationError", "Evaluation of SubGraph returned errors : see the details above"));
138         Вызывает ParentContext.Error(ErrorMessage, &CallerNode, &CallerOutput)
140       Если (bHasWarning)
142         Объявляет — const FText WarningMessage(LOCTEXT("SubgraphContext_EvaluationWarning", "Evaluation of SubGraph returned warnings: see the details above"));
143         Вызывает ParentContext.Warning(WarningMessage, &CallerNode, &CallerOutput)
148 Возвращает bEvaluationSuccess
```

<a id="sym-1272668"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::EvaluateSubGraph::__anonda8aabc10102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 114 · function

```
UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::EvaluateSubGraph::__anonda8aabc10102(const FLogMessage& InMessage)
```

Лямбда AST · строки 114–123

```
113 Захват лямбды — [&bHasWarning, &bHasError]
115 Если (InMessage.Severity == EMessageSeverity::Warning)
117   Записывает в bHasWarning значение true
119 Иначе
119   Если (InMessage.Severity == EMessageSeverity::Error)
121     Записывает в bHasError значение true
```

<a id="sym-1272669"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::EvaluateParentContext

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 151 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::EvaluateParentContext(const FDataflowOutput & SubGraphOutput)
```

Передаёт управление SubGraphCallback.EvaluateParentContext с аргументами ParentContext, *this, SubGraphOutput. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает SubGraphCallback.EvaluateParentContext(ParentContext, *this, SubGraphOutput)
```

<a id="sym-1272670"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::SetCurrentArrayIndex

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 156 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::SetCurrentArrayIndex(int32 Index)
```

Выполняет присваивание CurrentArrayIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в CurrentArrayIndex значение Index
```

<a id="sym-1272671"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::GetCurrentArrayIndex

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 157 · function

```
int32 UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::GetCurrentArrayIndex() const
```

AST · строки 157–157

```
157 Возвращает CurrentArrayIndex
```

<a id="sym-1272672"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::TransferPerfData

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 159 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::TransferPerfData()
```

AST · строки 159–164

```
161 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
162   Вызывает ParentContext.AddExternalPerfData(GetPerfData())
```

<a id="sym-1272673"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::AddAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 166 · function

```
UObject * UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::AddAsset(const FString & AssetPath,const UClass * AssetClass)
```

Возвращает результат ParentContext.AddAsset с аргументами AssetPath, AssetClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает ParentContext.AddAsset(AssetPath, AssetClass)
```

<a id="sym-1272674"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::CommitAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 171 · function

```
UObject * UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::CommitAsset(const FString & AssetPath)
```

Возвращает результат ParentContext.CommitAsset с аргументами AssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает ParentContext.CommitAsset(AssetPath)
```

<a id="sym-1272675"></a>

## UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::ClearAssets

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 176 · function

```
void UE::Dataflow::SubGraphNodes::Private::FContextSubGraph::ClearAssets()
```

Передаёт управление ParentContext.ClearAssets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает ParentContext.ClearAssets()
```

<a id="sym-1272676"></a>

## UE::Dataflow::RegisterSubGraphNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 193 · function

```
void UE::Dataflow::RegisterSubGraphNodes()
```

AST · строки 193–199

```
195 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSubGraphInputNode)
196 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSubGraphOutputNode)
197 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSubGraphGetCurrentIndexNode)
198 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCallSubGraphNode)
```

<a id="sym-1272677"></a>

## FDataflowSubGraphInputNode::FDataflowSubGraphInputNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 204 · function

```
FDataflowSubGraphInputNode::FDataflowSubGraphInputNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 204–208

```
205 Инициализирует — : FDataflowNode(InParam, InGuid) , DynamicConnections(UE::Dataflow::FPin::EDirection::OUTPUT, this, Cast<UDataflow>(InParam.OwningObject))
207 Пустое тело функции.
```

<a id="sym-1272678"></a>

## FDataflowSubGraphInputNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 210 · function

```
void FDataflowSubGraphInputNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 210–222

```
212 Объявляет — using namespace UE::Dataflow::SubGraphNodes::Private;
214 Если (FContextSubGraph* SubGraphContext = Context.AsType<FContextSubGraph>())
216   Вызывает SubGraphContext->EvaluateParentContext(*Out)
218 Иначе
218   Если (Out)
220     Вызывает Out->SetNullValue(Context)
```

<a id="sym-1272679"></a>

## FDataflowSubGraphInputNode::PostSerialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 224 · function

```
void FDataflowSubGraphInputNode::PostSerialize(const FArchive & Ar)
```

AST · строки 224–231

```
226 Если (Ar.IsLoading())
229   Вызывает DynamicConnections.Refresh()
```

<a id="sym-1272680"></a>

## FDataflowSubGraphInputNode::OnPropertyChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 233 · function

```
void FDataflowSubGraphInputNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление DynamicConnections.Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает DynamicConnections.Refresh()
```

<a id="sym-1272681"></a>

## FDataflowSubGraphInputNode::SupportsDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 238 · function

```
bool FDataflowSubGraphInputNode::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

AST · строки 238–241

```
240 Возвращает (Direction == UE::Dataflow::FPin::EDirection::INPUT)
```

<a id="sym-1272682"></a>

## FDataflowSubGraphInputNode::OnDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 243 · function

```
const FDataflowConnection * FDataflowSubGraphInputNode::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

AST · строки 243–256

```
245 Объявляет — using namespace UE::Dataflow::SubGraphNodes;
246 Объявляет — using namespace UE::Dataflow::Type;
247 Если (SupportsDropConnectionOnNode(DroppedConnection.GetType(), DroppedConnection.GetDirection()))
249   Объявляет — FPropertyBagPropertyDesc Desc = GetPropertyBagPropertyDescFromDataflowConnection(DroppedConnection);
250   Записывает в Desc.Name значение MakeUniqueNameForPropertyBag(Desc.Name, PropertyBag)
251   Вызывает PropertyBag.AddProperties({ Desc })
252   Вызывает DynamicConnections.Refresh()
253   Возвращает FindOutput(Desc.Name)
255 Возвращает nullptr
```

<a id="sym-1272683"></a>

## FDataflowSubGraphInputNode::AddConnectionsTo

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 258 · function

```
void FDataflowSubGraphInputNode::AddConnectionsTo(TArrayView<FDataflowConnection * > Connections)
```

AST · строки 258–272

```
260 Объявляет — using namespace UE::Dataflow::SubGraphNodes;
261 Объявляет — using namespace UE::Dataflow::Type;
262 Перебор — for (const FDataflowConnection* Connection : Connections)
264   Если (Connection && SupportsDropConnectionOnNode(Connection->GetType(), Connection->GetDirection()))
266     Объявляет — FPropertyBagPropertyDesc Desc = GetPropertyBagPropertyDescFromDataflowConnection(*Connection);
267     Записывает в Desc.Name значение MakeUniqueNameForPropertyBag(Desc.Name, PropertyBag)
268     Вызывает PropertyBag.AddProperties({ Desc })
271 Вызывает DynamicConnections.Refresh()
```

<a id="sym-1272684"></a>

## FDataflowSubGraphOutputNode::FDataflowSubGraphOutputNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 276 · function

```
FDataflowSubGraphOutputNode::FDataflowSubGraphOutputNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 276–280

```
277 Инициализирует — : FDataflowNode(InParam, InGuid) , DynamicConnections(UE::Dataflow::FPin::EDirection::INPUT, this, Cast<UDataflow>(InParam.OwningObject))
279 Пустое тело функции.
```

<a id="sym-1272685"></a>

## FDataflowSubGraphOutputNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 282 · function

```
void FDataflowSubGraphOutputNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 282–286

```
283 Пустое тело функции.
```

<a id="sym-1272686"></a>

## FDataflowSubGraphOutputNode::PostSerialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 288 · function

```
void FDataflowSubGraphOutputNode::PostSerialize(const FArchive & Ar)
```

AST · строки 288–295

```
290 Если (Ar.IsLoading())
293   Вызывает DynamicConnections.Refresh()
```

<a id="sym-1272687"></a>

## FDataflowSubGraphOutputNode::OnPropertyChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 297 · function

```
void FDataflowSubGraphOutputNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление DynamicConnections.Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает DynamicConnections.Refresh()
```

<a id="sym-1272688"></a>

## FDataflowSubGraphOutputNode::SupportsDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 302 · function

```
bool FDataflowSubGraphOutputNode::SupportsDropConnectionOnNode(FName TypeName,UE::Dataflow::FPin::EDirection Direction) const
```

AST · строки 302–305

```
304 Возвращает (Direction == UE::Dataflow::FPin::EDirection::OUTPUT)
```

<a id="sym-1272689"></a>

## FDataflowSubGraphOutputNode::OnDropConnectionOnNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 308 · function

```
const FDataflowConnection * FDataflowSubGraphOutputNode::OnDropConnectionOnNode(const FDataflowConnection & DroppedConnection)
```

AST · строки 308–321

```
310 Объявляет — using namespace UE::Dataflow::SubGraphNodes;
311 Объявляет — using namespace UE::Dataflow::Type;
312 Если (SupportsDropConnectionOnNode(DroppedConnection.GetType(), DroppedConnection.GetDirection()))
314   Объявляет — FPropertyBagPropertyDesc Desc = GetPropertyBagPropertyDescFromDataflowConnection(DroppedConnection);
315   Записывает в Desc.Name значение MakeUniqueNameForPropertyBag(Desc.Name, PropertyBag)
316   Вызывает PropertyBag.AddProperties({ Desc })
317   Вызывает DynamicConnections.Refresh()
318   Возвращает FindInput(Desc.Name)
320 Возвращает nullptr
```

<a id="sym-1272690"></a>

## FDataflowSubGraphOutputNode::AddConnectionsTo

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 323 · function

```
void FDataflowSubGraphOutputNode::AddConnectionsTo(TArrayView<FDataflowConnection * > Connections)
```

AST · строки 323–337

```
325 Объявляет — using namespace UE::Dataflow::SubGraphNodes;
326 Объявляет — using namespace UE::Dataflow::Type;
327 Перебор — for (const FDataflowConnection* Connection : Connections)
329   Если (Connection && SupportsDropConnectionOnNode(Connection->GetType(), Connection->GetDirection()))
331     Объявляет — FPropertyBagPropertyDesc Desc = GetPropertyBagPropertyDescFromDataflowConnection(*Connection);
332     Записывает в Desc.Name значение MakeUniqueNameForPropertyBag(Desc.Name, PropertyBag)
333     Вызывает PropertyBag.AddProperties({ Desc })
336 Вызывает DynamicConnections.Refresh()
```

<a id="sym-1272691"></a>

## FDataflowSubGraphGetCurrentIndexNode::FDataflowSubGraphGetCurrentIndexNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 340 · function

```
FDataflowSubGraphGetCurrentIndexNode::FDataflowSubGraphGetCurrentIndexNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 340–344

```
341 Инициализирует — : FDataflowNode(Param, InGuid)
343 Вызывает RegisterOutputConnection(&Index)
```

<a id="sym-1272692"></a>

## FDataflowSubGraphGetCurrentIndexNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 346 · function

```
void FDataflowSubGraphGetCurrentIndexNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 346–358

```
348 Объявляет — using namespace UE::Dataflow::SubGraphNodes::Private;
350 Если (FContextSubGraph* SubGraphContext = Context.AsType<FContextSubGraph>())
352   Вызывает SetValue(Context, SubGraphContext->GetCurrentArrayIndex(), &Index)
354 Иначе
356   Вызывает SetValue(Context, 0, &Index)
```

<a id="sym-1272693"></a>

## FDataflowCallSubGraphNode::FDataflowCallSubGraphNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 362 · function

```
FDataflowCallSubGraphNode::FDataflowCallSubGraphNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 362–368

```
363 Инициализирует — : FDataflowNode(InParam, InGuid) , DynamicInputs(UE::Dataflow::FPin::EDirection::INPUT, this, Cast<UDataflow>(InParam.OwningObject)) , DynamicOutputs(UE::Dataflow::FPin::EDirection::OUTPUT, this, Cast<UDataflow>(InParam.OwningObject))
367 Записывает в DataflowAssetWeakPtr значение Cast<UDataflow>(InParam.OwningObject)
```

<a id="sym-1272694"></a>

## FDataflowCallSubGraphNode::~FDataflowCallSubGraphNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 370 · function

```
FDataflowCallSubGraphNode::~FDataflowCallSubGraphNode()
```

AST · строки 370–378

```
372 Объявляет — UDataflowSubGraph* SubGraph = nullptr;
373 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
375   Записывает в SubGraph значение DataflowAsset->FindSubGraphByGuid(SubGraphGuid)
377 Вызывает UnregisterHandlers(SubGraph)
```

<a id="sym-1272695"></a>

## FDataflowCallSubGraphNode::RegisterHandlers

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 380 · function

```
void FDataflowCallSubGraphNode::RegisterHandlers(UDataflowSubGraph * SubGraph)
```

AST · строки 380–392

```
382 Если (IsValid())
384   Если (SubGraph)
386     Записывает в OnGraphChangedHandle значение SubGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateRaw(this, &FDataflowCallSubGraphNode::OnSubGraphChanged))
389   Вызывает FDataflowSubGraphDelegates::OnSubGraphLoaded.AddRaw(this, &FDataflowCallSubGraphNode::OnSubGraphLoaded)
390   Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.AddRaw(this, &FDataflowCallSubGraphNode::OnSomeSubGraphsChanged)
```

<a id="sym-1272696"></a>

## FDataflowCallSubGraphNode::UnregisterHandlers

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 394 · function

```
void FDataflowCallSubGraphNode::UnregisterHandlers(UDataflowSubGraph * SubGraph)
```

AST · строки 394–403

```
396 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.RemoveAll(this)
397 Вызывает FDataflowSubGraphDelegates::OnSubGraphLoaded.RemoveAll(this)
399 Если (SubGraph)
401   Вызывает SubGraph->RemoveOnGraphChangedHandler(OnGraphChangedHandle)
```

<a id="sym-1272697"></a>

## FDataflowCallSubGraphNode::PostSerialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 405 · function

```
void FDataflowCallSubGraphNode::PostSerialize(const FArchive & Ar)
```

AST · строки 405–411

```
407 Если (Ar.IsLoading())
409   Вызывает SetSubGraphGuid(SubGraphGuid)
```

<a id="sym-1272698"></a>

## FDataflowCallSubGraphNode::SetSubGraphGuid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 413 · function

```
void FDataflowCallSubGraphNode::SetSubGraphGuid(const FGuid & InSubGraphGuid)
```

AST · строки 413–428

```
415 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
417   Вызывает UnregisterHandlers(DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
419   Записывает в SubGraphGuid значение InSubGraphGuid
421   Объявляет — UDataflowSubGraph* NewSubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid);
422   Вызывает RegisterHandlers(NewSubGraph)
423   Записывает в SubGraphName значение NewSubGraph? NewSubGraph->GetFName(): NAME_None
425   Вызывает SyncInputsPropertyBagWithSubGraph()
426   Вызывает SyncOutputsPropertyBagWithSubGraph()
```

<a id="sym-1272699"></a>

## FDataflowCallSubGraphNode::RefreshSubGraphName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 430 · function

```
void FDataflowCallSubGraphNode::RefreshSubGraphName()
```

AST · строки 430–440

```
432 Записывает в SubGraphName значение NAME_None
433 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
435   Если (UDataflowSubGraph* NewSubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
437     Записывает в SubGraphName значение NewSubGraph->GetFName()
```

<a id="sym-1272700"></a>

## FDataflowCallSubGraphNode::IsValid

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 442 · function

```
bool FDataflowCallSubGraphNode::IsValid() const
```

Возвращает результат SubGraphGuid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает SubGraphGuid.IsValid()
```

<a id="sym-1272701"></a>

## FDataflowCallSubGraphNode::OnSubGraphChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 447 · function

```
void FDataflowCallSubGraphNode::OnSubGraphChanged(const struct FEdGraphEditAction & InAction)
```

AST · строки 447–478

```
449 Объявляет — bool bInputsChanged = false;
450 Объявляет — bool bOutputsChanged = false;
452 Перебор — for (const UEdGraphNode* EdNode : InAction.Nodes)
455   Если (const UDataflowEdNode* DataflowEdNode = Cast<const UDataflowEdNode>(EdNode))
457     Если (TSharedPtr<const FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
459       Если (const FDataflowSubGraphInputNode* SubGraphInputNode = DataflowNode->AsType<FDataflowSubGraphInputNode>())
461         Записывает в bInputsChanged значение true
463       Иначе
463         Если (const FDataflowSubGraphOutputNode* SubGraphOutputNode = DataflowNode->AsType<FDataflowSubGraphOutputNode>())
465           Записывает в bOutputsChanged значение true
470 Если (bInputsChanged)
472   Вызывает SyncInputsPropertyBagWithSubGraph()
474 Если (bOutputsChanged)
476   Вызывает SyncOutputsPropertyBagWithSubGraph()
```

<a id="sym-1272702"></a>

## FDataflowCallSubGraphNode::OnSomeSubGraphsChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 480 · function

```
void FDataflowCallSubGraphNode::OnSomeSubGraphsChanged(const UDataflow * InDataflowAsset,const FGuid & InSubGraphGuid,UE::Dataflow::ESubGraphChangedReason InReason)
```

AST · строки 480–505

```
482 Если (InSubGraphGuid == SubGraphGuid && InDataflowAsset == DataflowAssetWeakPtr)
484   Выбор ветви — switch (InReason)
486     Ветка UE::Dataflow::ESubGraphChangedReason::Created
488       Выходит из ближайшего цикла или switch — break;
490     Ветка UE::Dataflow::ESubGraphChangedReason::Renamed
492       Выходит из ближайшего цикла или switch — break;
494     Ветка UE::Dataflow::ESubGraphChangedReason::Deleting
495       Вызывает SetSubGraphGuid(FGuid())
496       Выходит из ближайшего цикла или switch — break;
498     Ветка UE::Dataflow::ESubGraphChangedReason::Deleted
499       Выходит из ближайшего цикла или switch — break;
501     Ветка UE::Dataflow::ESubGraphChangedReason::ChangedType
502       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272703"></a>

## FDataflowCallSubGraphNode::OnSubGraphLoaded

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 507 · function

```
void FDataflowCallSubGraphNode::OnSubGraphLoaded(const UDataflowSubGraph & InSubGraph)
```

AST · строки 507–516

```
509 Если (InSubGraph.GetOuter() == DataflowAssetWeakPtr.Get())
511   Если (InSubGraph.GetSubGraphGuid() == SubGraphGuid)
513     Вызывает SetSubGraphGuid(SubGraphGuid)
```

<a id="sym-1272704"></a>

## FDataflowCallSubGraphNode::SyncInputsPropertyBagWithSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 518 · function

```
void FDataflowCallSubGraphNode::SyncInputsPropertyBagWithSubGraph()
```

AST · строки 518–532

```
520 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
522   Если (UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
524     Вызывает InputsPropertyBag.Reset()
525     Если (FDataflowSubGraphInputNode* SubGraphInputNode = SubGraph->GetInputNode())
527       Записывает в InputsPropertyBag значение SubGraphInputNode->GetPropertyBag(&DynamicInputs)
531 Вызывает DynamicInputs.Refresh()
```

<a id="sym-1272705"></a>

## FDataflowCallSubGraphNode::SyncOutputsPropertyBagWithSubGraph

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 534 · function

```
void FDataflowCallSubGraphNode::SyncOutputsPropertyBagWithSubGraph()
```

AST · строки 534–548

```
536 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
538   Если (UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
540     Вызывает OutputsPropertyBag.Reset()
541     Если (FDataflowSubGraphOutputNode* SubGraphOutputNode = SubGraph->GetOutputNode())
543       Записывает в OutputsPropertyBag значение SubGraphOutputNode->GetPropertyBag(&DynamicOutputs)
547 Вызывает DynamicOutputs.Refresh()
```

<a id="sym-1272706"></a>

## FDataflowCallSubGraphNode::GetPropertyBag

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 550 · function

```
const FInstancedPropertyBag & FDataflowCallSubGraphNode::GetPropertyBag(const FDataflowDynamicConnections * Caller)
```

Границы Ctags · строки 550–565

```
552 Объявляет — static FInstancedPropertyBag DefaultPropertyBag;
553 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
555   Если (Caller == &DynamicInputs)
557     Возвращает InputsPropertyBag
559   Иначе
559     Если (Caller == &DynamicOutputs)
561       Возвращает OutputsPropertyBag
564 Возвращает DefaultPropertyBag
```

<a id="sym-1272707"></a>

## FDataflowCallSubGraphNode::EvaluateParentContext

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 567 · function

```
void FDataflowCallSubGraphNode::EvaluateParentContext(UE::Dataflow::FContext & Context,UE::Dataflow::FContext & SubGraphContext,const FDataflowOutput & SubGraphOutput) const
```

AST · строки 567–612

```
569 Объявляет — using namespace UE::Dataflow::SubGraphNodes::Private;
571 Объявляет — bool bIsFirstIteration = true;
572 Если (FContextSubGraph* SubGraphContextPtr = SubGraphContext.AsType<FContextSubGraph>())
574   Записывает в bIsFirstIteration значение (SubGraphContextPtr->GetCurrentArrayIndex() == 0)
578 Объявляет — const FDataflowOutput* InternalOutput = FindOutput(SubGraphOutput.GetName());
580 Объявляет — const bool bGetDataFromExternalContext = bIsFirstIteration || (InternalOutput == nullptr);
582 Объявляет — bool bDataCopied = false;
584 Если (bGetDataFromExternalContext)
586   Если (const FDataflowInput* Input = FindInput(SubGraphOutput.GetName()))
588     Вызывает Input->PullValue(Context)
589     Если (const FDataflowOutput* Output = Input->GetConnection())
591       Записывает в bDataCopied значение Context.CopyDataToAnotherContext(Output->CacheKey(), SubGraphContext, SubGraphOutput.CacheKey(), SubGraphOutput.GetProperty(), SubGraphOutput.GetOwningNodeGuid(), SubGraphOutput.GetOwningNodeValueHash(), SubGraphOutput.GetOwningNodeTimestamp() )
597 Иначе
597   Если (InternalOutput)
602     Записывает в bDataCopied значение Context.CopyDataToAnotherContext(InternalOutput->CacheKey(), SubGraphContext, SubGraphOutput.CacheKey(), SubGraphOutput.GetProperty(), SubGraphOutput.GetOwningNodeGuid(), SubGraphOutput.GetOwningNodeValueHash(), SubGraphOutput.GetOwningNodeTimestamp() )
607 Если (!bDataCopied)
610   Вызывает SubGraphOutput.SetNullValue(SubGraphContext)
```

<a id="sym-1272708"></a>

## FDataflowCallSubGraphNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowSubGraphNodes.cpp, строка 614 · function

```
void FDataflowCallSubGraphNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 614–699

```
616 Если (Out)
618   Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
620     Если (UDataflowSubGraph* SubGraphToCall = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
622       Если (const FDataflowSubGraphOutputNode* SubGraphOutputNode = SubGraphToCall->GetOutputNode())
624         Объявляет — UObject* ContextOwner = nullptr;
625         Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
627           Записывает в ContextOwner значение EngineContext->Owner
631         Объявляет — UE::Dataflow::SubGraphNodes::Private::FContextSubGraph SubGraphContext(Context, ContextOwner, *this);
632         Объявляет — int32 NumIterations = 1;
633         Если (SubGraphToCall->IsForEachSubGraph())
635           Объявляет — FDataflowInput* FirstArrayInput = nullptr;
636           Перебор — for (FDataflowInput* Input : GetInputs())
638             Если (FDataflowArrayTypePolicy::SupportsTypeStatic(Input->GetType()))
640               Записывает в FirstArrayInput значение Input
641               Выходит из ближайшего цикла или switch — break;
644           Если (FirstArrayInput)
646             Если (!FirstArrayInput->IsConnected())
648               Записывает в NumIterations значение 0
650             Иначе
652               Вызывает FirstArrayInput->PullValue(Context)
653               Вызывает check(FirstArrayInput->GetConnection())
654               Объявляет — const TUniquePtr<UE::Dataflow::FContextCacheElementBase>* CacheEntryToClone = Context.GetDataImpl(FirstArrayInput->GetConnection()->CacheKey());
655               Если (CacheEntryToClone && CacheEntryToClone->IsValid())
657                 Записывает в NumIterations значение (*CacheEntryToClone)->GetNumArrayElements(Context)
663         Объявляет — TArray<FDataflowOutput*> OutputsToEvaluate = GetOutputs();
665         Если (NumIterations > 0)
670           Цикл — for (int32 Iteration = 0; Iteration < NumIterations; ++Iteration)
672             Вызывает SubGraphContext.SetCurrentArrayIndex(Iteration)
673             Перебор — for (const FDataflowOutput* OutToEvaluate : OutputsToEvaluate)
675               Если (OutToEvaluate)
677                 Вызывает SubGraphContext.EvaluateSubGraph(*SubGraphOutputNode, *this, *OutToEvaluate)
680             Вызывает SubGraphContext.ClearAllData()
682           Вызывает SubGraphContext.TransferPerfData()
684         Иначе
687           Перебор — for (const FDataflowOutput* OutToEvaluate : OutputsToEvaluate)
689             Если (OutToEvaluate)
691               Вызывает OutToEvaluate->SetNullValue(Context)
```

<a id="sym-1272709"></a>

## UE::Dataflow::RegisterTextureAssetNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 18 · function

```
void UE::Dataflow::RegisterTextureAssetNodes()
```

AST · строки 18–28

```
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTextureTerminalNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTexture2DTerminalNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetTextureAssetNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetTextureAssetFromPathNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTextureToImageNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowImageToTextureNode)
27 Вызывает DATAFLOW_NODE_REGISTER_GETTER_FOR_ASSET(UTexture2D, FDataflowGetTextureAssetNode)
```

<a id="sym-1272710"></a>

## DataflowTextureAssetNodes::Private::UpdateTexture2DFromImage

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 33 · function

```
void DataflowTextureAssetNodes::Private::UpdateTexture2DFromImage(UTexture2D & InTexture,const FImage & InImage)
```

AST · строки 33–51

```
36 Объявляет — FImage ConvertedImage(InImage);
37 Вызывает ConvertedImage.ChangeFormat(ERawImageFormat::Type::BGRA8, EGammaSpace::Linear)
39 Ветка препроцессора — #if WITH_EDITOR
40   Вызывает InTexture.PreEditChange(nullptr)
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Вызывает InTexture.Source.Init(ConvertedImage)
46 Вызывает InTexture.UpdateResource()
48 Ветка препроцессора — #if WITH_EDITOR
49   Вызывает InTexture.PostEditChange()
```

<a id="sym-1272711"></a>

## FDataflowTextureTerminalNode::FDataflowTextureTerminalNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 57 · function

```
FDataflowTextureTerminalNode::FDataflowTextureTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 57–64

```
58 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
60 Вызывает RegisterInputConnection(&Image)
61 Вызывает RegisterInputConnection(&TextureAsset)
62 Вызывает RegisterOutputConnection(&Image, &Image)
63 Вызывает RegisterOutputConnection(&TextureAsset, &TextureAsset)
```

<a id="sym-1272712"></a>

## FDataflowTextureTerminalNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 66 · function

```
void FDataflowTextureTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 66–71

```
68 Вызывает SafeForwardInput(Context, &Image, &Image)
69 Объявляет — TObjectPtr<UTexture2D> OutTexture = GetValue(Context, &TextureAsset);
70 Вызывает SetValue(Context, OutTexture, &TextureAsset)
```

<a id="sym-1272713"></a>

## FDataflowTextureTerminalNode::SetAssetValue

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 73 · function

```
void FDataflowTextureTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 73–90

```
75 Объявляет — UTexture2D* AssetToSet = Cast<UTexture2D>(Asset.Get());
76 Если (!AssetToSet)
79   Записывает в AssetToSet значение GetValue(Context, &TextureAsset)
82 Если (AssetToSet)
84   Объявляет — const FDataflowImage& InImage = GetValue(Context, &Image);
85   Если (InImage.GetWidth() > 0 && InImage.GetHeight() > 0)
87     Вызывает DataflowTextureAssetNodes::Private::UpdateTexture2DFromImage(*AssetToSet, InImage.GetImage())
```

<a id="sym-1272714"></a>

## FDataflowTexture2DTerminalNode::FDataflowTexture2DTerminalNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 94 · function

```
FDataflowTexture2DTerminalNode::FDataflowTexture2DTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 94–100

```
95 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
97 Вызывает RegisterInputConnection(&Image)
98 Вызывает RegisterInputConnection(&AssetPath)
99 Вызывает RegisterOutputConnection(&TextureAsset)
```

<a id="sym-1272715"></a>

## FDataflowTexture2DTerminalNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 102 · function

```
void FDataflowTexture2DTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 102–109

```
106 Объявляет — const FString& InAssetPath = GetValue(Context, &AssetPath);
107 Объявляет — TObjectPtr<UTexture2D> OutTexture = ::LoadObject<UTexture2D>(nullptr, InAssetPath);
108 Вызывает SetValue(Context, OutTexture, &TextureAsset)
```

<a id="sym-1272716"></a>

## FDataflowTexture2DTerminalNode::SetAssetValue

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 111 · function

```
void FDataflowTexture2DTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 111–173

```
113 Объявляет — TObjectPtr<UTexture2D> NullTexturePtr = nullptr;
115 Ветка препроцессора — #if WITH_EDITOR
116   Объявляет — const FString& InAssetPath = GetValue(Context, &AssetPath);
117   Если (!FPackageName::IsValidObjectPath(InAssetPath))
119     Вызывает Context.Error(FString::Format(TEXT("Asset Path input is not a valid path : {0}"), { InAssetPath }), this)
120     Вызывает SetValue(Context, NullTexturePtr, &TextureAsset)
121     Завершает вызов без значения
123   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(InAssetPath);
125   Объявляет — UPackage* Package = Cast<UPackage>(FindPackage(nullptr, *PackageName));
126   Если (Package == nullptr)
128     Записывает в Package значение CreatePackage(*PackageName)
130   Если (Package == nullptr)
132     Вызывает Context.Error(FString::Format(TEXT("Failed to find or create package {0}"), { PackageName }), this)
133     Вызывает SetValue(Context, NullTexturePtr, &TextureAsset)
134     Завершает вызов без значения
137   Объявляет — const FName AssetName = FName(FPackageName::GetLongPackageAssetName(PackageName));
138   Объявляет — UObject* ExistingObject = StaticFindObjectFastInternal( /*Class=*/ NULL, Package, AssetName, EFindObjectFlags::ExactClass);
139   Если (ExistingObject && !ExistingObject->GetClass()->IsChildOf<UTexture2D>())
141     Вызывает Context.Error(FString::Format(TEXT("Asset {0} already exists but is not a Texture2D compatible type"), { InAssetPath }), this)
142     Вызывает SetValue(Context, NullTexturePtr, &TextureAsset)
143     Завершает вызов без значения
146   Объявляет — TObjectPtr<UTexture2D> OutTexture2D = Cast<UTexture2D>(ExistingObject);
147   Если (!OutTexture2D)
149     Записывает в OutTexture2D значение NewObject<UTexture2D>(Package, UTexture2D::StaticClass(), AssetName, RF_Public | RF_Standalone | RF_Transactional)
150     Если (!OutTexture2D)
152       Вызывает Context.Error(FString::Format(TEXT("Failed to create texture asset {0}"), { InAssetPath }), this)
153       Вызывает SetValue(Context, NullTexturePtr, &TextureAsset)
154       Завершает вызов без значения
159   Вызывает OutTexture2D->MarkPackageDirty()
160   Вызывает FAssetRegistryModule::AssetCreated(OutTexture2D.Get())
163   Объявляет — const FDataflowImage& InImage = GetValue(Context, &Image);
164   Вызывает DataflowTextureAssetNodes::Private::UpdateTexture2DFromImage(*OutTexture2D, InImage.GetImage())
167   Вызывает SetValue(Context, OutTexture2D, &TextureAsset)
169   Ветка препроцессора — #else
170     Вызывает Context.Error(TEXT("Creation of texture asset only supported in Editor"), this)
171     Вызывает SetValue(Context, NullTexturePtr, &TextureAsset)
```

<a id="sym-1272717"></a>

## FDataflowGetTextureAssetNode::FDataflowGetTextureAssetNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 177 · function

```
FDataflowGetTextureAssetNode::FDataflowGetTextureAssetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 177–181

```
178 Инициализирует — : FDataflowNode(InParam, InGuid)
180 Вызывает RegisterOutputConnection(&TextureAsset)
```

<a id="sym-1272718"></a>

## FDataflowGetTextureAssetNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 183 · function

```
void FDataflowGetTextureAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 183–189

```
185 Если (Out->IsA(&TextureAsset))
187   Вызывает SetValue(Context, TextureAsset, &TextureAsset)
```

<a id="sym-1272719"></a>

## FDataflowGetTextureAssetNode::SupportsAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 191 · function

```
bool FDataflowGetTextureAssetNode::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 191–194

```
193 Возвращает (Cast<UTexture2D>(Asset) != nullptr)
```

<a id="sym-1272720"></a>

## FDataflowGetTextureAssetNode::SetAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 196 · function

```
void FDataflowGetTextureAssetNode::SetAssetProperty(UObject * Asset)
```

AST · строки 196–202

```
198 Если (UTexture2D* InMaterialAsset = Cast<UTexture2D>(Asset))
200   Записывает в TextureAsset значение InMaterialAsset
```

<a id="sym-1272721"></a>

## FDataflowGetTextureAssetFromPathNode::FDataflowGetTextureAssetFromPathNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 207 · function

```
FDataflowGetTextureAssetFromPathNode::FDataflowGetTextureAssetFromPathNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 207–212

```
208 Инициализирует — : FDataflowNode(InParam, InGuid)
210 Вызывает RegisterInputConnection(&TexturePath)
211 Вызывает RegisterOutputConnection(&TextureAsset)
```

<a id="sym-1272722"></a>

## FDataflowGetTextureAssetFromPathNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 214 · function

```
void FDataflowGetTextureAssetFromPathNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 214–227

```
216 Если (Out->IsA(&TextureAsset))
218   Объявляет — const FString& InPath = GetValue(Context, &TexturePath);
219   Объявляет — TObjectPtr<UTexture2D> OutTextureAsset = LoadObject<UTexture2D>(nullptr, InPath);
220   Если (OutTextureAsset == nullptr)
222     Вызывает Context.Error(FText::Format(LOCTEXT("TextureFromPath_NullAsset", "Failed to load asset {0}, returning null object"), FText::FromString(InPath)), this, Out)
225   Вызывает SetValue(Context, OutTextureAsset, &TextureAsset)
```

<a id="sym-1272723"></a>

## FDataflowGetTextureAssetFromPathNode::SupportsAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 229 · function

```
bool FDataflowGetTextureAssetFromPathNode::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 229–232

```
231 Возвращает (Cast<UTexture2D>(Asset) != nullptr)
```

<a id="sym-1272724"></a>

## FDataflowGetTextureAssetFromPathNode::SetAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 234 · function

```
void FDataflowGetTextureAssetFromPathNode::SetAssetProperty(UObject * Asset)
```

AST · строки 234–240

```
236 Если (UTexture2D* InMaterialAsset = Cast<UTexture2D>(Asset))
238   Записывает в TexturePath значение InMaterialAsset->GetPathName()
```

<a id="sym-1272725"></a>

## FDataflowTextureToImageNode::FDataflowTextureToImageNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 244 · function

```
FDataflowTextureToImageNode::FDataflowTextureToImageNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 244–249

```
245 Инициализирует — : FDataflowNode(InParam, InGuid)
247 Вызывает RegisterInputConnection(&TextureAsset)
248 Вызывает RegisterOutputConnection(&Image)
```

<a id="sym-1272726"></a>

## FDataflowTextureToImageNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 251 · function

```
void FDataflowTextureToImageNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST с фрагментами · строки 251–292

```
253 Если (Out->IsA(&Image))
255   Если (const TObjectPtr<UTexture2D> InTextureAsset = GetValue(Context, &TextureAsset))
257     Объявляет — FImage TempImage;
258     Если (const FSharedImageConstRef CpuCopy = InTextureAsset->GetCPUCopy())
260       Вызывает CpuCopy->CopyTo(TempImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
262     Ветка препроцессора — #if WITH_EDITORONLY_DATA
263       Объявляет — else if (InTextureAsset->Source.IsValid())
265       Объявляет — FImage MipImage;
266       Вызывает InTextureAsset->Source.GetMipImage(MipImage, 0)
267       Вызывает MipImage.CopyTo(TempImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
270     Операция — else { // TODO: Handle more ways to get image data from textures Context.Warning(TEXT("Unable to read image from texture"))
275     Объявляет — FDataflowImage EmptyImage;
276     Вызывает SetValue(Context, EmptyImage, &Image)
277     Завершает вызов без значения
280   Объявляет — const TArrayView64<FVector4f> Buffer = { (FVector4f*)TempImage.AsRGBA32F().GetData(), TempImage.AsRGBA32F().Num() };
281   Объявляет — FDataflowImage OutImage;
282   Вызывает OutImage.CreateRGBA32F(TempImage.GetWidth(), TempImage.GetHeight())
283   Вызывает OutImage.CopyRGBAPixels(Buffer)
285   Вызывает SetValue(Context, OutImage, &Image)
286   Завершает вызов без значения
289 Объявляет — FDataflowImage EmptyImage;
290 Вызывает SetValue(Context, EmptyImage, &Image)
```

<a id="sym-1272727"></a>

## FDataflowImageToTextureNode::FDataflowImageToTextureNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 296 · function

```
FDataflowImageToTextureNode::FDataflowImageToTextureNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 296–302

```
297 Инициализирует — : FDataflowNode(InParam, InGuid)
299 Вызывает RegisterInputConnection(&Image)
300 Вызывает RegisterInputConnection(&TextureName)
301 Вызывает RegisterOutputConnection(&TransientTexture)
```

<a id="sym-1272728"></a>

## FDataflowImageToTextureNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.cpp, строка 305 · function

```
void FDataflowImageToTextureNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 305–328

```
307 Если (Out->IsA(&TransientTexture))
309   Объявляет — const FName InName = GetValue(Context, &TextureName);
310   Объявляет — UObject* Package = GetTransientPackage();
311   Объявляет — const FName UniqueName = MakeUniqueObjectName(Package, UTexture2D::StaticClass(), InName);
312   Объявляет — TObjectPtr<UTexture2D> OutTexture = NewObject<UTexture2D>(Package, UniqueName, RF_Transient);
314   Объявляет — const FDataflowImage InImage = GetValue(Context, &Image);
316   Если (InImage.GetWidth() > 0 && InImage.GetHeight() > 0)
318     Вызывает DataflowTextureAssetNodes::Private::UpdateTexture2DFromImage(*OutTexture, InImage.GetImage())
320   Иначе
322     Вызывает Context.Warning(TEXT("Input image is empty"))
325   Вызывает SetValue(Context, OutTexture, &TransientTexture)
326   Завершает вызов без значения
```

<a id="sym-1272729"></a>

## FDataflowTextureTerminalNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 28 · prototype

```
void FDataflowTextureTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272712)

<a id="sym-1272730"></a>

## FDataflowTextureTerminalNode::SetAssetValue

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 29 · prototype

```
void FDataflowTextureTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272713)

<a id="sym-1272731"></a>

## FDataflowTextureTerminalNode::FDataflowTextureTerminalNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 32 · prototype

```
FDataflowTextureTerminalNode::FDataflowTextureTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272711)

<a id="sym-1272732"></a>

## FDataflowTexture2DTerminalNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 58 · prototype

```
void FDataflowTexture2DTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272715)

<a id="sym-1272733"></a>

## FDataflowTexture2DTerminalNode::SetAssetValue

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 59 · prototype

```
void FDataflowTexture2DTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272716)

<a id="sym-1272734"></a>

## FDataflowTexture2DTerminalNode::FDataflowTexture2DTerminalNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 62 · prototype

```
FDataflowTexture2DTerminalNode::FDataflowTexture2DTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272714)

<a id="sym-1272735"></a>

## FDataflowGetTextureAssetNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 78 · prototype

```
void FDataflowGetTextureAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272718)

<a id="sym-1272736"></a>

## FDataflowGetTextureAssetNode::FDataflowGetTextureAssetNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 81 · prototype

```
FDataflowGetTextureAssetNode::FDataflowGetTextureAssetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272717)

<a id="sym-1272737"></a>

## FDataflowGetTextureAssetNode::SupportsAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 83 · prototype

```
bool FDataflowGetTextureAssetNode::SupportsAssetProperty(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272719)

<a id="sym-1272738"></a>

## FDataflowGetTextureAssetNode::SetAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 84 · prototype

```
void FDataflowGetTextureAssetNode::SetAssetProperty(UObject * Asset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272720)

<a id="sym-1272739"></a>

## FDataflowGetTextureAssetFromPathNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 103 · prototype

```
void FDataflowGetTextureAssetFromPathNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272722)

<a id="sym-1272740"></a>

## FDataflowGetTextureAssetFromPathNode::FDataflowGetTextureAssetFromPathNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 106 · prototype

```
FDataflowGetTextureAssetFromPathNode::FDataflowGetTextureAssetFromPathNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272721)

<a id="sym-1272741"></a>

## FDataflowGetTextureAssetFromPathNode::SupportsAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 108 · prototype

```
bool FDataflowGetTextureAssetFromPathNode::SupportsAssetProperty(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272723)

<a id="sym-1272742"></a>

## FDataflowGetTextureAssetFromPathNode::SetAssetProperty

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 109 · prototype

```
void FDataflowGetTextureAssetFromPathNode::SetAssetProperty(UObject * Asset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272724)

<a id="sym-1272743"></a>

## FDataflowTextureToImageNode::FDataflowTextureToImageNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 123 · prototype

```
FDataflowTextureToImageNode::FDataflowTextureToImageNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272725)

<a id="sym-1272744"></a>

## FDataflowTextureToImageNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 134 · prototype

```
void FDataflowTextureToImageNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272726)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1272745"></a>

## FDataflowImageToTextureNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 158 · prototype

```
void FDataflowImageToTextureNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272728)

<a id="sym-1272746"></a>

## FDataflowImageToTextureNode::FDataflowImageToTextureNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 161 · prototype

```
FDataflowImageToTextureNode::FDataflowImageToTextureNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1273.md#sym-1272727)

<a id="sym-1272747"></a>

## UE::Dataflow::RegisterTextureAssetNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowTextureAssetNodes.h, строка 168 · prototype

```
void UE::Dataflow::RegisterTextureAssetNodes()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272709)

<a id="sym-1272748"></a>

## UE::Dataflow::RegisterVariableNodes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 15 · function

```
void UE::Dataflow::RegisterVariableNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FGetDataflowVariableNode. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetDataflowVariableNode)
```

<a id="sym-1272749"></a>

## FGetDataflowVariableNode::FGetDataflowVariableNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 28 · function

```
FGetDataflowVariableNode::FGetDataflowVariableNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 28–35

```
29 Инициализирует — : FDataflowNode(InParam, InGuid)
31 Вызывает RegisterOutputConnection(&Value)
33 Объявляет — UDataflow* DataflowAsset = Cast<UDataflow>(InParam.OwningObject);
34 Записывает в WeakDataflowPtr значение DataflowAsset
```

<a id="sym-1272750"></a>

## FGetDataflowVariableNode::~FGetDataflowVariableNode

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 37 · function

```
FGetDataflowVariableNode::~FGetDataflowVariableNode()
```

Передаёт управление UnregisterHandlers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UnregisterHandlers()
```

<a id="sym-1272751"></a>

## FGetDataflowVariableNode::RegisterHandlers

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 42 · function

```
void FGetDataflowVariableNode::RegisterHandlers()
```

AST · строки 42–66

```
44 Ветка препроцессора — #if WITH_EDITOR
46   Если (IsInGameThread())
49     Если (!FCoreUObjectDelegates::OnObjectPropertyChanged.IsBoundToObject(this))
51       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FGetDataflowVariableNode::OnObjectPropertyChanged)
54   Иначе
56     Объявляет — const TWeakPtr<FGetDataflowVariableNode> WeakNode = SharedThis(this);
57     Вызывает AsyncTask(ENamedThreads::GameThread, [WeakNode]() { if (const TSharedPtr<FGetDataflowVariableNode> Node = WeakNode.Pin()) { Node->RegisterHandlers(); } })
```

<a id="sym-1272752"></a>

## FGetDataflowVariableNode::RegisterHandlers::__anon7c01130b0102

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 58 · function

```
FGetDataflowVariableNode::RegisterHandlers::__anon7c01130b0102()
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — [WeakNode]
59 Если (const TSharedPtr<FGetDataflowVariableNode> Node = WeakNode.Pin())
61   Вызывает Node->RegisterHandlers()
```

<a id="sym-1272753"></a>

## FGetDataflowVariableNode::UnregisterHandlers

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 68 · function

```
void FGetDataflowVariableNode::UnregisterHandlers()
```

AST · строки 68–77

```
70 Ветка препроцессора — #if WITH_EDITOR
72   Если (IsInGameThread())
74     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1272754"></a>

## FGetDataflowVariableNode::PostSerialize

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 79 · function

```
void FGetDataflowVariableNode::PostSerialize(const FArchive & Ar)
```

AST · строки 79–92

```
81 Если (Ar.IsLoading())
84   Если (!VariableName.IsNone())
86     Если (UDataflow* DataflowAsset = WeakDataflowPtr.Get())
88       Вызывает SetVariable(DataflowAsset, VariableName)
```

<a id="sym-1272755"></a>

## FGetDataflowVariableNode::OnObjectPropertyChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 94 · function

```
void FGetDataflowVariableNode::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 94–112

```
96 Если (UDataflow* DataflowAsset = WeakDataflowPtr.Get())
98   Если (InObject == DataflowAsset)
100     Объявляет — const FName VariablePropertyBagMemberName = GET_MEMBER_NAME_CHECKED(UDataflow, Variables);
101     Если (InPropertyChangedEvent.GetMemberPropertyName() == VariablePropertyBagMemberName)
103       Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
104       Если (PropertyName == VariableName || PropertyName.IsNone())
107         Вызывает SetVariable(DataflowAsset, VariableName)
```

<a id="sym-1272756"></a>

## FGetDataflowVariableNode::TryAddVariableToDataflowAsset

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 114 · function

```
bool FGetDataflowVariableNode::TryAddVariableToDataflowAsset(UDataflow & DataflowAsset)
```

AST · строки 114–127

```
116 Объявляет — const FPropertyBagPropertyDesc* VariableDesc = DataflowAsset.Variables.FindPropertyDescByName(VariableName);
117 Если (VariableDesc == nullptr)
119   Если (const FPropertyBagPropertyDesc* Desc = VariablePropertyBag.FindPropertyDescByName(VariableName))
121     Вызывает DataflowAsset.Variables.AddProperties({ *Desc })
122     Вызывает DataflowAsset.Variables.SetValue(VariableName, Desc->CachedProperty, VariablePropertyBag.GetValue().GetMemory())
123     Возвращает true
126 Возвращает false
```

<a id="sym-1272757"></a>

## FGetDataflowVariableNode::SetVariable

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 129 · function

```
void FGetDataflowVariableNode::SetVariable(UDataflow * Dataflow,FName InVariableName)
```

AST · строки 129–157

```
131 Вызывает UnregisterHandlers()
133 Записывает в WeakDataflowPtr значение Dataflow
134 Записывает в EvaluateFunction значение nullptr
136 Вызывает VariablePropertyBag.Reset()
138 Если (Dataflow)
140   Если (const FPropertyBagPropertyDesc* Desc = Dataflow->Variables.FindPropertyDescByName(InVariableName))
142     Записывает в VariableName значение InVariableName
143     Ветка препроцессора — #if WITH_EDITOR
144       Записывает в Category значение Desc->GetMetaData(GetDataflowVariableNode::Private::CategoryMetaDataName)
145       Записывает в Description значение Desc->GetMetaData(GetDataflowVariableNode::Private::TooltipMetaDataName)
148     Вызывает VariablePropertyBag.AddProperties({ *Desc })
149     Вызывает VariablePropertyBag.SetValue(VariableName, Desc->CachedProperty, Dataflow->Variables.GetValue().GetMemory())
151     Вызывает UpdateOutputTypes(*Desc)
152     Вызывает Invalidate()
155   Вызывает RegisterHandlers()
```

<a id="sym-1272758"></a>

## FGetDataflowVariableNode::ChangeOutputType

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 159 · function

```
void FGetDataflowVariableNode::ChangeOutputType(FDataflowOutput * Output,FName NewType)
```

AST · строки 159–166

```
161 Если (Output && Output->GetType() != NewType)
163   Вызывает SetConnectionConcreteType(Output, NewType)
164   Вызывает Output->LockType()
```

<a id="sym-1272759"></a>

## FGetDataflowVariableNode::UpdateOutputTypes

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 168 · function

```
void FGetDataflowVariableNode::UpdateOutputTypes(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 168–248

```
170 Объявляет — using namespace UE::Dataflow;
172 Если (!Desc.CachedProperty)
174   Завершает вызов без значения
177 Объявляет — FDataflowOutput* Output = FindOutput(&Value);
178 Вызывает check(Output)
180 Записывает в ContainerType значение Desc.ContainerTypes.GetFirstContainerType()
182 Объявляет — const bool bIsArrayType = (ContainerType == EPropertyBagContainerType::Array);
183 Объявляет — const FName ConcreteType = FDataflowConnection::GetTypeNameFromProperty(Desc.CachedProperty);
185 Выбор ветви — switch (Desc.ValueType)
187   Ветка EPropertyBagPropertyType::Bool
188     Вызывает ChangeOutputType(Output, GetTypeName<bool>(bIsArrayType))
189     Записывает в EvaluateFunction значение &EvaluateBool
190     Выходит из ближайшего цикла или switch — break;
191   Ветка EPropertyBagPropertyType::Byte
192     Вызывает ChangeOutputType(Output, GetTypeName<uint8>(bIsArrayType))
193     Записывает в EvaluateFunction значение &EvaluateByte
194     Выходит из ближайшего цикла или switch — break;
195   Ветка EPropertyBagPropertyType::Int32
196     Вызывает ChangeOutputType(Output, GetTypeName<int32>(bIsArrayType))
197     Записывает в EvaluateFunction значение &EvaluateInt32
198     Выходит из ближайшего цикла или switch — break;
199   Ветка EPropertyBagPropertyType::Int64
200     Вызывает ChangeOutputType(Output, GetTypeName<int64>(bIsArrayType))
201     Записывает в EvaluateFunction значение &EvaluateInt64
202     Выходит из ближайшего цикла или switch — break;
203   Ветка EPropertyBagPropertyType::Float
204     Вызывает ChangeOutputType(Output, GetTypeName<float>(bIsArrayType))
205     Записывает в EvaluateFunction значение &EvaluateFloat
206     Выходит из ближайшего цикла или switch — break;
207   Ветка EPropertyBagPropertyType::Double
209     Вызывает ChangeOutputType(Output, GetTypeName<float>(bIsArrayType))
210     Записывает в EvaluateFunction значение &EvaluateDouble
211     Выходит из ближайшего цикла или switch — break;
212   Ветка EPropertyBagPropertyType::Name
213     Вызывает ChangeOutputType(Output, GetTypeName<FName>(bIsArrayType))
214     Записывает в EvaluateFunction значение &EvaluateName
215     Выходит из ближайшего цикла или switch — break;
216   Ветка EPropertyBagPropertyType::String
217     Вызывает ChangeOutputType(Output, GetTypeName<FString>(bIsArrayType))
218     Записывает в EvaluateFunction значение &EvaluateString
219     Выходит из ближайшего цикла или switch — break;
220   Ветка EPropertyBagPropertyType::Text
221     Вызывает ChangeOutputType(Output, GetTypeName<FText>(bIsArrayType))
222     Записывает в EvaluateFunction значение &EvaluateText
223     Выходит из ближайшего цикла или switch — break;
224   Ветка EPropertyBagPropertyType::Object
225     Вызывает ChangeOutputType(Output, ConcreteType)
226     Записывает в EvaluateFunction значение &EvaluateObject
227     Выходит из ближайшего цикла или switch — break;
228   Ветка EPropertyBagPropertyType::Struct
229     Вызывает ChangeOutputType(Output, ConcreteType)
230     Записывает в EvaluateFunction значение &EvaluateStruct
231     Выходит из ближайшего цикла или switch — break;
233   Ветка EPropertyBagPropertyType::Enum
234   Ветка EPropertyBagPropertyType::SoftObject
235   Ветка EPropertyBagPropertyType::Class
236   Ветка EPropertyBagPropertyType::SoftClass
237   Ветка EPropertyBagPropertyType::UInt32
238   Ветка EPropertyBagPropertyType::UInt64
239   Ветка default
240     Записывает в EvaluateFunction значение nullptr
241     Выходит из ближайшего цикла или switch — break;
244 Если (TStrongObjectPtr<UDataflow> DataflowAsset = WeakDataflowPtr.Pin())
246   Вызывает DataflowAsset->RefreshEdNodeByGuid(GetGuid())
```

<a id="sym-1272760"></a>

## FGetDataflowVariableNode::NotifyAssetVariablesChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 250 · function

```
void FGetDataflowVariableNode::NotifyAssetVariablesChanged(UDataflow * DataflowAsset)
```

AST · строки 250–267

```
252 Если (DataflowAsset)
254   Вызывает DataflowAsset->Modify()
255   Вызывает FDataflowAssetDelegates::OnVariablesChanged.Broadcast(DataflowAsset, VariableName)
257   Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
258   Если (UClass* DataflowClass = DataflowAsset->GetClass())
260     Объявляет — FProperty* MemberProperty = DataflowClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDataflow, Variables));
261     Вызывает PropertyChangedEvent.SetActiveMemberProperty(MemberProperty)
263   Ветка препроцессора — #if WITH_EDITOR
264     Вызывает DataflowAsset->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1272761"></a>

## FGetDataflowVariableNode::SetVariableMetaData

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 269 · function

```
void FGetDataflowVariableNode::SetVariableMetaData(FName MetaDataName,const FString & InValue)
```

AST · строки 269–294

```
271 Ветка препроцессора — #if WITH_EDITOR
272   Если (const TStrongObjectPtr<UDataflow> DataflowAsset = WeakDataflowPtr.Pin())
274     Если (const UPropertyBag* PropertyBag = DataflowAsset->Variables.GetPropertyBagStruct())
276       Объявляет — TArray<FPropertyBagPropertyDesc> Descs(PropertyBag->GetPropertyDescs());
277       Если (FPropertyBagPropertyDesc* PropertyDesc = Descs.FindByPredicate([this](const FPropertyBagPropertyDesc& Desc) { return Desc.Name == VariableName; }))
279         Если (MetaDataName == GetDataflowVariableNode::Private::CategoryMetaDataName)
281           Вызывает PropertyDesc->SetMetaData(GetDataflowVariableNode::Private::EnableCategoriesName, FString())
283         Вызывает PropertyDesc->SetMetaData(MetaDataName, InValue)
286         Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(Descs);
287         Вызывает DataflowAsset->Variables.MigrateToNewBagStruct(NewBagStruct)
289         Вызывает NotifyAssetVariablesChanged(DataflowAsset.Get())
```

<a id="sym-1272762"></a>

## FGetDataflowVariableNode::SetVariableMetaData::__anon7c01130b0202

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 277 · function

```
FGetDataflowVariableNode::SetVariableMetaData::__anon7c01130b0202(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — [this]
277 Возвращает Desc.Name == VariableName
```

<a id="sym-1272763"></a>

## FGetDataflowVariableNode::OnPropertyChanged

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 296 · function

```
void FGetDataflowVariableNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 296–333

```
298 Ветка препроцессора — #if WITH_EDITOR
299   Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
300   Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
301   Объявляет — const FName VariablePropertyBagMemberName = GET_MEMBER_NAME_CHECKED(FGetDataflowVariableNode, VariablePropertyBag);
302   Объявляет — const FName CategoryMemberName = GET_MEMBER_NAME_CHECKED(FGetDataflowVariableNode, Category);
303   Объявляет — const FName DescriptionMemberName = GET_MEMBER_NAME_CHECKED(FGetDataflowVariableNode, Description);
305   Если (PropertyName == VariablePropertyBagMemberName || MemberPropertyName == VariablePropertyBagMemberName || PropertyName == VariableName || MemberPropertyName == VariableName)
308     Если (const TStrongObjectPtr<UDataflow> DataflowAsset = WeakDataflowPtr.Pin())
310       Если (const FPropertyBagPropertyDesc* SourceDesc = VariablePropertyBag.FindPropertyDescByName(VariableName))
312         Если (SourceDesc->CachedProperty)
314           Объявляет — EPropertyBagResult Result = DataflowAsset->Variables.SetValue(VariableName, SourceDesc->CachedProperty, VariablePropertyBag.GetValue().GetMemory());
315           Если (Result == EPropertyBagResult::Success)
317             Вызывает NotifyAssetVariablesChanged(DataflowAsset.Get())
318             Вызывает Invalidate()
324   Иначе
324     Если (PropertyName == CategoryMemberName || MemberPropertyName == CategoryMemberName)
326       Вызывает SetVariableMetaData(GetDataflowVariableNode::Private::CategoryMetaDataName, Category)
328     Иначе
328       Если (PropertyName == DescriptionMemberName || MemberPropertyName == DescriptionMemberName)
330         Вызывает SetVariableMetaData(GetDataflowVariableNode::Private::TooltipMetaDataName, Description)
```

<a id="sym-1272764"></a>

## FGetDataflowVariableNode::Evaluate

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 335 · function

```
void FGetDataflowVariableNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 335–370

```
337 Если (Out->IsA(&Value))
339   Если (EvaluateFunction)
341     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
343       Если (IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(EngineContext->Owner))
345         Объявляет — const FDataflowInstance& DataflowInstance = Interface->GetDataflowInstance();
346         Если (DataflowInstance.GetVariableOverrides().IsVariableOverridden(VariableName))
348           Вызывает EvaluateFunction(*this, DataflowInstance.GetVariableOverrides().GetVariables(), Context, *Out)
349           Завершает вызов без значения
354     Если (TStrongObjectPtr<UDataflow> DataflowAsset = WeakDataflowPtr.Pin())
356       Если (DataflowAsset->Variables.FindPropertyDescByName(VariableName) != nullptr)
358         Вызывает EvaluateFunction(*this, DataflowAsset->Variables, Context, *Out)
359         Завершает вызов без значения
364   Объявляет — const FString Message = FString::Printf(TEXT("Dataflow Variable : Failed to evaluate variable [%s], returning defaut value"), *VariableName.ToString());
365   Вызывает Context.Warning(Message, this, Out)
368   Вызывает Out->SetNullValue(Context)
```

<a id="sym-1272765"></a>

## FGetDataflowVariableNode::EvaluateBool

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 372 · function

```
void FGetDataflowVariableNode::EvaluateBool(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 372–407

```
374 Выбор ветви — switch (Node.ContainerType)
376   Ветка EPropertyBagContainerType::None
378     Объявляет — bool OutBool = false;
379     Объявляет — TValueOrError<bool, EPropertyBagResult> Result = Variables.GetValueBool(Node.VariableName);
380     Если (Result.HasValue())
382       Записывает в OutBool значение Result.GetValue()
384     Вызывает Out.SetValue<bool>(MoveTemp(OutBool), Context)
385     Выходит из ближайшего цикла или switch — break;
387   Ветка EPropertyBagContainerType::Array
389     Объявляет — TArray<bool> OutBoolArray;
390     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
391     Если (Result.HasValue())
393       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
394       Если (const int32 Count = ArrayRef.Num())
396         Вызывает OutBoolArray.SetNum(Count)
397         Цикл — for (int32 Index = 0; Index < Count; Index++)
399           Записывает в OutBoolArray[Index] значение ArrayRef.GetValueBool(Index).GetValue()
403     Вызывает Out.SetValue(MoveTemp(OutBoolArray), Context)
404     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272766"></a>

## FGetDataflowVariableNode::EvaluateByte

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 409 · function

```
void FGetDataflowVariableNode::EvaluateByte(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 409–444

```
411 Выбор ветви — switch (Node.ContainerType)
413   Ветка EPropertyBagContainerType::None
415     Объявляет — uint8 OutUInt8 = 0;
416     Объявляет — TValueOrError<uint8, EPropertyBagResult> Result = Variables.GetValueByte(Node.VariableName);
417     Если (Result.HasValue())
419       Записывает в OutUInt8 значение Result.GetValue()
421     Вызывает Out.SetValue<uint8>(MoveTemp(OutUInt8), Context)
422     Выходит из ближайшего цикла или switch — break;
424   Ветка EPropertyBagContainerType::Array
426     Объявляет — TArray<uint8> OutInt8Array;
427     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
428     Если (Result.HasValue())
430       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
431       Если (const int32 Count = ArrayRef.Num())
433         Вызывает OutInt8Array.SetNum(Count)
434         Цикл — for (int32 Index = 0; Index < Count; Index++)
436           Записывает в OutInt8Array[Index] значение ArrayRef.GetValueByte(Index).GetValue()
440     Вызывает Out.SetValue(MoveTemp(OutInt8Array), Context)
441     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272767"></a>

## FGetDataflowVariableNode::EvaluateInt32

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 446 · function

```
void FGetDataflowVariableNode::EvaluateInt32(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 446–481

```
448 Выбор ветви — switch (Node.ContainerType)
450   Ветка EPropertyBagContainerType::None
452     Объявляет — int32 OutInt32 = 0;
453     Объявляет — TValueOrError<int32, EPropertyBagResult> Result = Variables.GetValueInt32(Node.VariableName);
454     Если (Result.HasValue())
456       Записывает в OutInt32 значение Result.GetValue()
458     Вызывает Out.SetValue<int32>(MoveTemp(OutInt32), Context)
459     Выходит из ближайшего цикла или switch — break;
461   Ветка EPropertyBagContainerType::Array
463     Объявляет — TArray<int32> OutInt32Array;
464     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
465     Если (Result.HasValue())
467       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
468       Если (const int32 Count = ArrayRef.Num())
470         Вызывает OutInt32Array.SetNum(Count)
471         Цикл — for (int32 Index = 0; Index < Count; Index++)
473           Записывает в OutInt32Array[Index] значение ArrayRef.GetValueInt32(Index).GetValue()
477     Вызывает Out.SetValue(MoveTemp(OutInt32Array), Context)
478     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272768"></a>

## FGetDataflowVariableNode::EvaluateInt64

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 483 · function

```
void FGetDataflowVariableNode::EvaluateInt64(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 483–518

```
485 Выбор ветви — switch (Node.ContainerType)
487   Ветка EPropertyBagContainerType::None
489     Объявляет — int64 OutInt64 = 0;
490     Объявляет — TValueOrError<int64, EPropertyBagResult> Result = Variables.GetValueInt64(Node.VariableName);
491     Если (Result.HasValue())
493       Записывает в OutInt64 значение Result.GetValue()
495     Вызывает Out.SetValue<int64>(MoveTemp(OutInt64), Context)
496     Выходит из ближайшего цикла или switch — break;
498   Ветка EPropertyBagContainerType::Array
500     Объявляет — TArray<int64> OutInt64Array;
501     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
502     Если (Result.HasValue())
504       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
505       Если (const int32 Count = ArrayRef.Num())
507         Вызывает OutInt64Array.SetNum(Count)
508         Цикл — for (int32 Index = 0; Index < Count; Index++)
510           Записывает в OutInt64Array[Index] значение ArrayRef.GetValueInt64(Index).GetValue()
514     Вызывает Out.SetValue(MoveTemp(OutInt64Array), Context)
515     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272769"></a>

## FGetDataflowVariableNode::EvaluateFloat

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 520 · function

```
void FGetDataflowVariableNode::EvaluateFloat(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 520–555

```
522 Выбор ветви — switch (Node.ContainerType)
524   Ветка EPropertyBagContainerType::None
526     Объявляет — float OutFloat = 0.0f;
527     Объявляет — TValueOrError<float, EPropertyBagResult> Result = Variables.GetValueFloat(Node.VariableName);
528     Если (Result.HasValue())
530       Записывает в OutFloat значение Result.GetValue()
532     Вызывает Out.SetValue<float>(MoveTemp(OutFloat), Context)
533     Выходит из ближайшего цикла или switch — break;
535   Ветка EPropertyBagContainerType::Array
537     Объявляет — TArray<float> OutFloatArray;
538     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
539     Если (Result.HasValue())
541       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
542       Если (const int32 Count = ArrayRef.Num())
544         Вызывает OutFloatArray.SetNum(Count)
545         Цикл — for (int32 Index = 0; Index < Count; Index++)
547           Записывает в OutFloatArray[Index] значение ArrayRef.GetValueFloat(Index).GetValue()
551     Вызывает Out.SetValue(MoveTemp(OutFloatArray), Context)
552     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272770"></a>

## FGetDataflowVariableNode::EvaluateDouble

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 557 · function

```
void FGetDataflowVariableNode::EvaluateDouble(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 557–594

```
561 Выбор ветви — switch (Node.ContainerType)
563   Ветка EPropertyBagContainerType::None
565     Объявляет — float OutFloat = 0.0;
566     Объявляет — TValueOrError<double, EPropertyBagResult> Result = Variables.GetValueDouble(Node.VariableName);
567     Если (Result.HasValue())
569       Записывает в OutFloat значение static_cast<float>(Result.GetValue())
571     Вызывает Out.SetValue<float>(MoveTemp(OutFloat), Context)
572     Выходит из ближайшего цикла или switch — break;
574   Ветка EPropertyBagContainerType::Array
576     Объявляет — TArray<float> OutFloatArray;
577     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
578     Если (Result.HasValue())
580       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
581       Если (const int32 Count = ArrayRef.Num())
583         Вызывает OutFloatArray.SetNum(Count)
584         Цикл — for (int32 Index = 0; Index < Count; Index++)
586           Записывает в OutFloatArray[Index] значение static_cast<float>(ArrayRef.GetValueDouble(Index).GetValue())
590     Вызывает Out.SetValue(MoveTemp(OutFloatArray), Context)
591     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272771"></a>

## FGetDataflowVariableNode::EvaluateName

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 596 · function

```
void FGetDataflowVariableNode::EvaluateName(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 596–631

```
598 Выбор ветви — switch (Node.ContainerType)
600   Ветка EPropertyBagContainerType::None
602     Объявляет — FName OutName;
603     Объявляет — TValueOrError<FName, EPropertyBagResult> Result = Variables.GetValueName(Node.VariableName);
604     Если (Result.HasValue())
606       Записывает в OutName значение Result.GetValue()
608     Вызывает Out.SetValue<FName>(MoveTemp(OutName), Context)
609     Выходит из ближайшего цикла или switch — break;
611   Ветка EPropertyBagContainerType::Array
613     Объявляет — TArray<FName> OutNameArray;
614     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
615     Если (Result.HasValue())
617       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
618       Если (const int32 Count = ArrayRef.Num())
620         Вызывает OutNameArray.SetNum(Count)
621         Цикл — for (int32 Index = 0; Index < Count; Index++)
623           Записывает в OutNameArray[Index] значение ArrayRef.GetValueName(Index).GetValue()
627     Вызывает Out.SetValue(MoveTemp(OutNameArray), Context)
628     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272772"></a>

## FGetDataflowVariableNode::EvaluateString

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 633 · function

```
void FGetDataflowVariableNode::EvaluateString(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 633–668

```
635 Выбор ветви — switch (Node.ContainerType)
637   Ветка EPropertyBagContainerType::None
639     Объявляет — FString OutString;
640     Объявляет — TValueOrError<FString, EPropertyBagResult> Result = Variables.GetValueString(Node.VariableName);
641     Если (Result.HasValue())
643       Записывает в OutString значение Result.GetValue()
645     Вызывает Out.SetValue<FString>(MoveTemp(OutString), Context)
646     Выходит из ближайшего цикла или switch — break;
648   Ветка EPropertyBagContainerType::Array
650     Объявляет — TArray<FString> OutStringArray;
651     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
652     Если (Result.HasValue())
654       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
655       Если (const int32 Count = ArrayRef.Num())
657         Вызывает OutStringArray.SetNum(Count)
658         Цикл — for (int32 Index = 0; Index < Count; Index++)
660           Записывает в OutStringArray[Index] значение ArrayRef.GetValueString(Index).GetValue()
664     Вызывает Out.SetValue(MoveTemp(OutStringArray), Context)
665     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272773"></a>

## FGetDataflowVariableNode::EvaluateText

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 670 · function

```
void FGetDataflowVariableNode::EvaluateText(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 670–705

```
672 Выбор ветви — switch (Node.ContainerType)
674   Ветка EPropertyBagContainerType::None
676     Объявляет — FString OutString;
677     Объявляет — TValueOrError<FText, EPropertyBagResult> Result = Variables.GetValueText(Node.VariableName);
678     Если (Result.HasValue())
680       Записывает в OutString значение Result.GetValue().ToString()
682     Вызывает Out.SetValue<FString>(MoveTemp(OutString), Context)
683     Выходит из ближайшего цикла или switch — break;
685   Ветка EPropertyBagContainerType::Array
687     Объявляет — TArray<FString> OutStringArray;
688     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
689     Если (Result.HasValue())
691       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
692       Если (const int32 Count = ArrayRef.Num())
694         Вызывает OutStringArray.SetNum(Count)
695         Цикл — for (int32 Index = 0; Index < Count; Index++)
697           Записывает в OutStringArray[Index] значение ArrayRef.GetValueText(Index).GetValue().ToString()
701     Вызывает Out.SetValue(MoveTemp(OutStringArray), Context)
702     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272774"></a>

## FGetDataflowVariableNode::EvaluateObject

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 707 · function

```
void FGetDataflowVariableNode::EvaluateObject(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 707–742

```
709 Выбор ветви — switch(Node.ContainerType)
711   Ветка EPropertyBagContainerType::None
713     Объявляет — TObjectPtr<UObject> OutObject = nullptr;
714     Объявляет — TValueOrError<UObject*, EPropertyBagResult> Result = Variables.GetValueObject(Node.VariableName);
715     Если (Result.HasValue())
717       Записывает в OutObject значение Result.GetValue()
719     Вызывает Out.SetValue<TObjectPtr<UObject>>(MoveTemp(OutObject), Context)
720     Выходит из ближайшего цикла или switch — break;
722   Ветка EPropertyBagContainerType::Array
724     Объявляет — TArray<TObjectPtr<UObject>> OutObjectArray;
725     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
726     Если (Result.HasValue())
728       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
729       Если (const int32 Count = ArrayRef.Num())
731         Вызывает OutObjectArray.SetNum(Count)
732         Цикл — for (int32 Index = 0; Index < Count; Index++)
734           Записывает в OutObjectArray[Index] значение ArrayRef.GetValueObject(Index).GetValue()
738     Вызывает Out.SetValue(MoveTemp(OutObjectArray), Context)
739     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272775"></a>

## FGetDataflowVariableNode::EvaluateStruct

Source/Runtime/Dataflow/Engine/Private/Dataflow/DataflowVariableNodes.cpp, строка 744 · function

```
void FGetDataflowVariableNode::EvaluateStruct(const FGetDataflowVariableNode & Node,const FInstancedPropertyBag & Variables,UE::Dataflow::FContext & Context,const FDataflowOutput & Out)
```

AST · строки 744–785

```
746 Выбор ветви — switch (Node.ContainerType)
748   Ветка EPropertyBagContainerType::None
750     Объявляет — FConstStructView OutStruct;
751     Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = Variables.GetValueStruct(Node.VariableName);
752     Если (Result.HasValue())
754       Записывает в OutStruct значение Result.GetValue()
756     Вызывает Out.SetValueFromStructView(OutStruct, Context)
757     Выходит из ближайшего цикла или switch — break;
759   Ветка EPropertyBagContainerType::Array
761     Объявляет — FConstStructArrayView OutStructArrayView;
762     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = Variables.GetArrayRef(Node.VariableName);
763     Если (Result.HasValue())
765       Объявляет — const FPropertyBagArrayRef ArrayRef = Result.GetValue();
766       Если (const int32 Count = ArrayRef.Num())
768         Объявляет — TValueOrError<FStructView, EPropertyBagResult> ResultElt = ArrayRef.GetValueStruct(0);
769         Если (const FStructView* const Value = ResultElt.TryGetValue())
771           Если (const UScriptStruct* const ScriptStruct = Value->GetScriptStruct())
773             Записывает в OutStructArrayView значение FConstStructArrayView( *ScriptStruct, (const void*)Value->GetMemory(), Count)
781     Вызывает Out.SetValueFromStructArrayView(OutStructArrayView, Context)
782     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1272776"></a>

## UDataflowAttachment::UDataflowAttachment

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 29 · prototype

```
UE_API UDataflowAttachment::UDataflowAttachment()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272248)

<a id="sym-1272777"></a>

## UDataflowAttachment::WriteDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 32 · prototype

```
void UDataflowAttachment::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

Комментарий исходника

```
IDataflowContentOwner
```

<a id="sym-1272778"></a>

## UDataflowAttachment::ReadDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 33 · prototype

```
void UDataflowAttachment::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1272779"></a>

## UDataflowAttachment::GetDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 37 · prototype

```
UE_API const FDataflowInstance & UDataflowAttachment::GetDataflowInstance() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272249)

Комментарий исходника

```
IDataflowInstanceInterface
```

<a id="sym-1272780"></a>

## UDataflowAttachment::GetDataflowInstance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 38 · prototype

```
UE_API FDataflowInstance & UDataflowAttachment::GetDataflowInstance()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272250)

<a id="sym-1272781"></a>

## UDataflowAttachment::PostLoad

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 42 · prototype

```
UE_API void UDataflowAttachment::PostLoad()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272251)

Комментарий исходника

```
UObject
```

<a id="sym-1272782"></a>

## UDataflowAttachment::GetPreviewActorPath

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 46 · prototype

```
UE_API FString UDataflowAttachment::GetPreviewActorPath() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272252)

Комментарий исходника

```
Provides trhe path to the preview actor to be used in the corresponding Dataflow editor
```

<a id="sym-1272783"></a>

## UDataflowAttachment::CreateDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 57 · prototype

```
TObjectPtr<UDataflowBaseContent> UDataflowAttachment::CreateDataflowContent()
```

Комментарий исходника

```
IDataflowContentOwner
```

<a id="sym-1272784"></a>

## FDataflowAttachmentFactory::Get

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 66 · prototype

```
UE_API FDataflowAttachmentFactory & FDataflowAttachmentFactory::Get()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272253)

<a id="sym-1272785"></a>

## FDataflowAttachmentFactory::Register

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 70 · prototype

```
UE_API void FDataflowAttachmentFactory::Register(FName ClassName,FCreateAttachmentFunction CreateFunction)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272254)

<a id="sym-1272786"></a>

## FDataflowAttachmentFactory::Create

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowAttachment.h, строка 72 · prototype

```
UE_API UDataflowAttachment * FDataflowAttachmentFactory::Create(UObject * Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1272787"></a>

## UDataflowBlueprintLibrary::EvaluateTerminalNodeByName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 44 · prototype

```
void UDataflowBlueprintLibrary::EvaluateTerminalNodeByName(UDataflow * Dataflow,FName TerminalNodeName,UObject * ResultAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272256)

Комментарий исходника

```
Find a specific terminal node by name evaluate it using a specific UObject
```

<a id="sym-1272788"></a>

## UDataflowBlueprintLibrary::EvaluateDataflow

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 55 · prototype

```
bool UDataflowBlueprintLibrary::EvaluateDataflow(UDataflow * Dataflow,UObject * AssetToUpdate)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272257)

Комментарий исходника

```
s
Evaluate a dataflow for a sepcific asset
This will evaluate all the terminal nodes and generate any dependent asset if necessary 
This is synchronous operation, so large dataflow may block the game thread for a while when calling it 
@param Dataflow Dataflow asset to evaluate
@param AssetToUpdate Asset to update from the Dataflow ( if a terminal exists for this type of asset ) 
@return true if the evaluate executed with no errors
```

<a id="sym-1272789"></a>

## UDataflowBlueprintLibrary::RegenerateAssetFromDataflow

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 62 · prototype

```
bool UDataflowBlueprintLibrary::RegenerateAssetFromDataflow(UObject * AssetToRegenerate,bool bRegenerateDependentAssets=false)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272259)

Комментарий исходника

```
Regenerate an asset using its corresponding dataflow
@return true if the asset was regenerated
```

<a id="sym-1272790"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableBool

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 69 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableBool(UObject * Asset,FName VariableName,bool VariableValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272260)

Комментарий исходника

```
Override a Boolean dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272791"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableBoolArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 76 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableBoolArray(UObject * Asset,FName VariableName,const TArray<bool> & VariableArrayValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272261)

Комментарий исходника

```
Override an Boolean Array dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272792"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableInt

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 83 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableInt(UObject * Asset,FName VariableName,int64 VariableValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272262)

Комментарий исходника

```
Override an Integer dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272793"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableIntArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 90 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableIntArray(UObject * Asset,FName VariableName,const TArray<int32> & VariableArrayValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272263)

Комментарий исходника

```
Override an Integer Array dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272794"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableFloat

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 97 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableFloat(UObject * Asset,FName VariableName,float VariableValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272264)

Комментарий исходника

```
Override a Float dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272795"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableFloatArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 104 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableFloatArray(UObject * Asset,FName VariableName,const TArray<float> & VariableArrayValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272265)

Комментарий исходника

```
Override a Float Array dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272796"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 111 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableObject(UObject * Asset,FName VariableName,UObject * VariableValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272266)

Комментарий исходника

```
Override an Unreal Object dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272797"></a>

## UDataflowBlueprintLibrary::OverrideDataflowVariableObjectArray

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 118 · prototype

```
bool UDataflowBlueprintLibrary::OverrideDataflowVariableObjectArray(UObject * Asset,FName VariableName,const TArray<UObject * > & VariableArrayValue)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272267)

Комментарий исходника

```
Override an Unreal Object Array dataflow variable for a specific asset
@return true if the override was successful
```

<a id="sym-1272798"></a>

## UDataflowBlueprintLibrary::GetDataflowVariableList

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowBlueprintLibrary.h, строка 121 · prototype

```
TArray<FDataflowVariable> UDataflowBlueprintLibrary::GetDataflowVariableList(UObject * Asset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272268)

<a id="sym-1272799"></a>

## FDataflowColorCurveOwner::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 16 · prototype

```
FDataflowColorCurveOwner::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColorCurveChanged,TArray<FRichCurve * >)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorCurveChanged,TArray<FRichCurve * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1272800"></a>

## FDataflowColorCurveOwner::SetColorAtTime

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 19 · prototype

```
UE_API void FDataflowColorCurveOwner::SetColorAtTime(float Time,const FLinearColor & Color,bool bOnlyRBG)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272270)

<a id="sym-1272801"></a>

## FDataflowColorCurveOwner::IsEmpty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 21 · prototype

```
UE_API bool FDataflowColorCurveOwner::IsEmpty() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272269)

<a id="sym-1272802"></a>

## FDataflowColorCurveOwner::GetCurves

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 24 · prototype

```
UE_API TArray<FRichCurveEditInfoConst> FDataflowColorCurveOwner::GetCurves() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272271)

Комментарий исходника

```
~ Begin FCurveOwnerInterface interface
```

<a id="sym-1272803"></a>

## FDataflowColorCurveOwner::GetCurves

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 25 · prototype

```
UE_API void FDataflowColorCurveOwner::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272272)

<a id="sym-1272804"></a>

## FDataflowColorCurveOwner::GetCurves

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 26 · prototype

```
UE_API TArray<FRichCurveEditInfo> FDataflowColorCurveOwner::GetCurves()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272273)

<a id="sym-1272805"></a>

## FDataflowColorCurveOwner::ModifyOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 27 · prototype

```
UE_API void FDataflowColorCurveOwner::ModifyOwner()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272274)

<a id="sym-1272806"></a>

## FDataflowColorCurveOwner::GetOwners

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 28 · prototype

```
UE_API TArray<const UObject * > FDataflowColorCurveOwner::GetOwners() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272275)

<a id="sym-1272807"></a>

## FDataflowColorCurveOwner::MakeTransactional

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 29 · prototype

```
UE_API void FDataflowColorCurveOwner::MakeTransactional()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272276)

<a id="sym-1272808"></a>

## FDataflowColorCurveOwner::OnCurveChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 30 · prototype

```
UE_API void FDataflowColorCurveOwner::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272277)

<a id="sym-1272809"></a>

## FDataflowColorCurveOwner::IsLinearColorCurve

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 31 · prototype

```
UE_API bool FDataflowColorCurveOwner::IsLinearColorCurve() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272278)

<a id="sym-1272810"></a>

## FDataflowColorCurveOwner::GetLinearColorValue

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 32 · prototype

```
UE_API FLinearColor FDataflowColorCurveOwner::GetLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272279)

<a id="sym-1272811"></a>

## FDataflowColorCurveOwner::HasAnyAlphaKeys

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 33 · prototype

```
UE_API bool FDataflowColorCurveOwner::HasAnyAlphaKeys() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272280)

<a id="sym-1272812"></a>

## FDataflowColorCurveOwner::IsValidCurve

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 34 · prototype

```
UE_API bool FDataflowColorCurveOwner::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272281)

<a id="sym-1272813"></a>

## FDataflowColorCurveOwner::GetCurveColor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 35 · prototype

```
UE_API FLinearColor FDataflowColorCurveOwner::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272282)

<a id="sym-1272814"></a>

## FDataflowColorRamp::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 47 · prototype

```
FDataflowColorRamp::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272815"></a>

## FDataflowLinearColorRamp::SetColorAtTime

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 63 · prototype

```
UE_API void FDataflowLinearColorRamp::SetColorAtTime(float Time,const FLinearColor & Color,bool bOnlyRBG)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272286)

<a id="sym-1272816"></a>

## FDataflowLinearColorRamp::IsEmpty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 64 · prototype

```
UE_API bool FDataflowLinearColorRamp::IsEmpty() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272284)

<a id="sym-1272817"></a>

## FDataflowLinearColorRamp::Reset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 65 · prototype

```
UE_API void FDataflowLinearColorRamp::Reset()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272285)

<a id="sym-1272818"></a>

## FDataflowLinearColorRamp::SetFrom

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 66 · prototype

```
UE_API void FDataflowLinearColorRamp::SetFrom(const FDataflowLinearColorRamp & Other)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272283)

<a id="sym-1272819"></a>

## FDataflowLinearColorRamp::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 68 · prototype

```
FDataflowLinearColorRamp::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColorCurveChanged,TArray<FRichCurve * >)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorCurveChanged,TArray<FRichCurve * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1272820"></a>

## FDataflowLinearColorRamp::GetCurves

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 72 · prototype

```
UE_API TArray<FRichCurveEditInfoConst> FDataflowLinearColorRamp::GetCurves() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272287)

Комментарий исходника

```
~ Begin FCurveOwnerInterface interface
```

<a id="sym-1272821"></a>

## FDataflowLinearColorRamp::GetCurves

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 73 · prototype

```
UE_API void FDataflowLinearColorRamp::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272288)

<a id="sym-1272822"></a>

## FDataflowLinearColorRamp::GetCurves

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 74 · prototype

```
UE_API TArray<FRichCurveEditInfo> FDataflowLinearColorRamp::GetCurves()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272289)

<a id="sym-1272823"></a>

## FDataflowLinearColorRamp::ModifyOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 75 · prototype

```
UE_API void FDataflowLinearColorRamp::ModifyOwner()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272290)

<a id="sym-1272824"></a>

## FDataflowLinearColorRamp::GetOwners

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 76 · prototype

```
UE_API TArray<const UObject * > FDataflowLinearColorRamp::GetOwners() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272291)

<a id="sym-1272825"></a>

## FDataflowLinearColorRamp::MakeTransactional

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 77 · prototype

```
UE_API void FDataflowLinearColorRamp::MakeTransactional()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272292)

<a id="sym-1272826"></a>

## FDataflowLinearColorRamp::OnCurveChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 78 · prototype

```
UE_API void FDataflowLinearColorRamp::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272293)

<a id="sym-1272827"></a>

## FDataflowLinearColorRamp::IsLinearColorCurve

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 79 · prototype

```
UE_API bool FDataflowLinearColorRamp::IsLinearColorCurve() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272294)

<a id="sym-1272828"></a>

## FDataflowLinearColorRamp::GetLinearColorValue

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 80 · prototype

```
UE_API FLinearColor FDataflowLinearColorRamp::GetLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272295)

<a id="sym-1272829"></a>

## FDataflowLinearColorRamp::HasAnyAlphaKeys

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 81 · prototype

```
UE_API bool FDataflowLinearColorRamp::HasAnyAlphaKeys() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272296)

<a id="sym-1272830"></a>

## FDataflowLinearColorRamp::IsValidCurve

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 82 · prototype

```
UE_API bool FDataflowLinearColorRamp::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272297)

<a id="sym-1272831"></a>

## FDataflowLinearColorRamp::GetCurveColor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowColorRamp.h, строка 83 · prototype

```
UE_API FLinearColor FDataflowLinearColorRamp::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272298)

<a id="sym-1272832"></a>

## UE::DataflowContextHelpers::CreateNewDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 27 · prototype

```
TObjectPtr<T> UE::DataflowContextHelpers::CreateNewDataflowContent(const TObjectPtr<UObject> & ContentOwner)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272345)

Комментарий исходника

```
Return a new(or saved) content that can store the execution state of the graph.
```

<a id="sym-1272833"></a>

## IDataflowContentOwner::BuildDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 46 · prototype

```
UE_API TObjectPtr<UDataflowBaseContent> IDataflowContentOwner::BuildDataflowContent()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272348)

Комментарий исходника

```
Function to build the dataflow content
```

<a id="sym-1272834"></a>

## IDataflowContentOwner::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 49 · prototype

```
IDataflowContentOwner::DECLARE_MULTICAST_DELEGATE(FOnContentOwnerChanged)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentOwnerChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1272835"></a>

## IDataflowContentOwner::InvalidateDataflowContents

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 55 · function

```
void IDataflowContentOwner::InvalidateDataflowContents() const
```

Передаёт управление OnContentOwnerChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает OnContentOwnerChanged.Broadcast()
```

<a id="sym-1272836"></a>

## IDataflowContentOwner::WriteDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 61 · prototype

```
void IDataflowContentOwner::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272837"></a>

## IDataflowContentOwner::ReadDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 64 · prototype

```
void IDataflowContentOwner::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272838"></a>

## IDataflowContentOwner::CreateDataflowContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 69 · prototype

```
TObjectPtr<UDataflowBaseContent> IDataflowContentOwner::CreateDataflowContent()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272839"></a>

## UDataflowBaseContent::UDataflowBaseContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 81 · prototype

```
UE_API UDataflowBaseContent::UDataflowBaseContent()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272351)

<a id="sym-1272840"></a>

## UDataflowBaseContent::~UDataflowBaseContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 82 · prototype

```
UE_API UDataflowBaseContent::~UDataflowBaseContent()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272352)

<a id="sym-1272841"></a>

## UDataflowBaseContent::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 85 · prototype

```
UDataflowBaseContent::DECLARE_MULTICAST_DELEGATE_OneParam(FOnContentDataChanged,TObjectPtr<AActor> & SimulationActor)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContentDataChanged,TObjectPtr<AActor> & SimulationActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1272842"></a>

## UDataflowBaseContent::IsConstructionDirty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 94 · function

```
bool UDataflowBaseContent::IsConstructionDirty() const
```

AST · строки 94–94

```
94 Возвращает bIsConstructionDirty
```

<a id="sym-1272843"></a>

## UDataflowBaseContent::SetConstructionDirty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 95 · prototype

```
UE_API void UDataflowBaseContent::SetConstructionDirty(bool InDirty)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272349)

<a id="sym-1272844"></a>

## UDataflowBaseContent::IsSimulationDirty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 97 · function

```
bool UDataflowBaseContent::IsSimulationDirty() const
```

AST · строки 97–97

```
97 Возвращает bIsSimulationDirty
```

<a id="sym-1272845"></a>

## UDataflowBaseContent::SetSimulationDirty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 98 · prototype

```
UE_API void UDataflowBaseContent::SetSimulationDirty(bool InDirty)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272350)

<a id="sym-1272846"></a>

## UDataflowBaseContent::SetLastModifiedTimestamp

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 104 · prototype

```
UE_API void UDataflowBaseContent::SetLastModifiedTimestamp(UE::Dataflow::FTimestamp InTimestamp,bool bMakeDirty=true)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272358)

Комментарий исходника

```
LastModifiedTimestamp - State Invalidation 
  Dataflow timestamp accessors can be used to see if the EvaluationContext has been invalidated.
```

<a id="sym-1272847"></a>

## UDataflowBaseContent::GetLastModifiedTimestamp

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 105 · function

```
const UE::Dataflow::FTimestamp & UDataflowBaseContent::GetLastModifiedTimestamp() const
```

Границы Ctags · строки 105–105

```
105 Возвращает LastModifiedTimestamp
```

<a id="sym-1272848"></a>

## UDataflowBaseContent::SetDataflowContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 111 · prototype

```
UE_API void UDataflowBaseContent::SetDataflowContext(const TSharedPtr<UE::Dataflow::FEngineContext> & InContext)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272359)

Комментарий исходника

```
Context - Dataflow Evaluation State
  Dataflow context stores the evaluated state of the graph.
```

<a id="sym-1272849"></a>

## UDataflowBaseContent::UpdateContentDatas

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 114 · prototype

```
UE_API void UDataflowBaseContent::UpdateContentDatas()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272353)

Комментарий исходника

```
Rebuild the owner dependent datas
```

<a id="sym-1272850"></a>

## UDataflowBaseContent::AddContentObjects

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 117 · function

```
void UDataflowBaseContent::AddContentObjects(FReferenceCollector & Collector)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1272851"></a>

## UDataflowBaseContent::SetActorProperties

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 120 · prototype

```
UE_API void UDataflowBaseContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272363)

Комментарий исходника

```
Set all the preview actor exposed properties
```

<a id="sym-1272852"></a>

## UDataflowBaseContent::SetDataflowOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 123 · prototype

```
UE_API void UDataflowBaseContent::SetDataflowOwner(const TObjectPtr<UObject> & InOwner)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272354)

Комментарий исходника

```
Data flow owner accessors (through the context)
```

<a id="sym-1272853"></a>

## UDataflowBaseContent::GetDataflowOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 124 · prototype

```
UE_API TObjectPtr<UObject> UDataflowBaseContent::GetDataflowOwner() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272355)

<a id="sym-1272854"></a>

## UDataflowBaseContent::SetDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 127 · prototype

```
UE_API void UDataflowBaseContent::SetDataflowAsset(const TObjectPtr<UDataflow> & InAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272356)

Комментарий исходника

```
Data flow asset accessors (through the context)
```

<a id="sym-1272855"></a>

## UDataflowBaseContent::SetDataflowTerminal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 130 · function

```
void UDataflowBaseContent::SetDataflowTerminal(const FString & InPath)
```

AST · строки 130–130

```
130 Записывает в DataflowTerminal значение InPath
130 Вызывает SetConstructionDirty(true)
130 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272856"></a>

## UDataflowBaseContent::GetDataflowTerminal

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 131 · function

```
const FString & UDataflowBaseContent::GetDataflowTerminal() const
```

Границы Ctags · строки 131–131

```
131 Возвращает DataflowTerminal
```

<a id="sym-1272857"></a>

## UDataflowBaseContent::SetTerminalAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 134 · function

```
void UDataflowBaseContent::SetTerminalAsset(const TObjectPtr<UObject> & InAsset)
```

AST · строки 134–134

```
134 Записывает в TerminalAsset значение InAsset
134 Вызывает SetConstructionDirty(true)
134 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272858"></a>

## UDataflowBaseContent::GetTerminalAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 135 · function

```
const TObjectPtr<UObject> & UDataflowBaseContent::GetTerminalAsset() const
```

Границы Ctags · строки 135–135

```
135 Возвращает TerminalAsset
```

<a id="sym-1272859"></a>

## UDataflowBaseContent::SetPreviewClass

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 138 · function

```
void UDataflowBaseContent::SetPreviewClass(const TSubclassOf<AActor> & InPreviewClass)
```

AST · строки 138–138

```
138 Записывает в PreviewClass значение InPreviewClass
138 Вызывает SetConstructionDirty(true)
138 Вызывает SetSimulationDirty(true)
```

<a id="sym-1272860"></a>

## UDataflowBaseContent::GetPreviewClass

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 139 · function

```
const TSubclassOf<AActor> & UDataflowBaseContent::GetPreviewClass() const
```

Границы Ctags · строки 139–139

```
139 Возвращает PreviewClass
```

<a id="sym-1272861"></a>

## UDataflowBaseContent::Serialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 142 · prototype

```
UE_API void UDataflowBaseContent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272360)

Комментарий исходника

```
Content Serialization
```

<a id="sym-1272862"></a>

## UDataflowBaseContent::IsSaved

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 145 · function

```
bool UDataflowBaseContent::IsSaved() const
```

AST · строки 145–145

```
145 Возвращает bIsSaved
```

<a id="sym-1272863"></a>

## UDataflowBaseContent::SetIsSaved

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 146 · function

```
void UDataflowBaseContent::SetIsSaved(bool bInSaved)
```

Выполняет присваивание bIsSaved из bInSaved. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в bIsSaved значение bInSaved
```

<a id="sym-1272864"></a>

## UDataflowBaseContent::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 149 · prototype

```
UE_API void UDataflowBaseContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272361)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1272865"></a>

## UDataflowBaseContent::PostEditChangeProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 152 · prototype

```
UE_API void UDataflowBaseContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272357)

<a id="sym-1272866"></a>

## UDataflowBaseContent::OverrideActorProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 183 · prototype

```
UE_API void UDataflowBaseContent::OverrideActorProperty(const TObjectPtr<AActor> & PreviewActor,TObjectPtr<UObject> PropertyValue,const FName & PropertyName)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272362)

Комментарий исходника

```
override actor properties from BP
```

<a id="sym-1272867"></a>

## UDataflowBaseContent::OverrideStructProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 187 · prototype

```
void UDataflowBaseContent::OverrideStructProperty(const TObjectPtr<AActor> & PreviewActor,const StructType & PropertyValue,const FName & PropertyName)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272868)

Комментарий исходника

```
override struct properties from BP
```

<a id="sym-1272868"></a>

## UDataflowBaseContent::OverrideStructProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 191 · function

```
void UDataflowBaseContent::OverrideStructProperty(const TObjectPtr<AActor> & PreviewActor,const StructType & PropertyValue,const FName & PropertyName)
```

AST · строки 191–209

```
193 Если (PreviewActor)
195   Если (const FProperty* DataflowProperty = PreviewActor->GetClass()->FindPropertyByName(PropertyName))
197     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(DataflowProperty))
199       Если (StructProperty->Struct == StructType::StaticStruct())
201         Если (StructType* PropertyStruct = DataflowProperty->ContainerPtrToValuePtr<StructType>(PreviewActor))
203           Записывает в (*PropertyStruct) значение PropertyValue
```

<a id="sym-1272869"></a>

## UDataflowSkeletalContent::UDataflowSkeletalContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 220 · prototype

```
UE_API UDataflowSkeletalContent::UDataflowSkeletalContent()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272364)

<a id="sym-1272870"></a>

## UDataflowSkeletalContent::~UDataflowSkeletalContent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 221 · prototype

```
UDataflowSkeletalContent::~UDataflowSkeletalContent()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272871"></a>

## UDataflowSkeletalContent::CanEditChange

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 224 · prototype

```
UE_API bool UDataflowSkeletalContent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272368)

<a id="sym-1272872"></a>

## UDataflowSkeletalContent::PostEditChangeProperty

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 225 · prototype

```
UE_API void UDataflowSkeletalContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272367)

<a id="sym-1272873"></a>

## UDataflowSkeletalContent::AddContentObjects

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 229 · prototype

```
UE_API void UDataflowSkeletalContent::AddContentObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272369)

Комментарий исходника

```
Collect reference objects for GC
```

<a id="sym-1272874"></a>

## UDataflowSkeletalContent::SetSkeletalMesh

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 232 · prototype

```
UE_API void UDataflowSkeletalContent::SetSkeletalMesh(const TObjectPtr<USkeletalMesh> & InMesh,const bool bHideAsset=false)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272365)

Комментарий исходника

```
Data flow skeletal mesh accessors
```

<a id="sym-1272875"></a>

## UDataflowSkeletalContent::GetSkeletalMesh

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 233 · function

```
const TObjectPtr<USkeletalMesh> & UDataflowSkeletalContent::GetSkeletalMesh() const
```

Границы Ctags · строки 233–233

```
233 Возвращает SkeletalMesh
```

<a id="sym-1272876"></a>

## UDataflowSkeletalContent::SetAnimationAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 236 · prototype

```
UE_API void UDataflowSkeletalContent::SetAnimationAsset(const TObjectPtr<UAnimationAsset> & InAnimation,const bool bHideAsset=false)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272366)

Комментарий исходника

```
Data flow animation asset accessors
```

<a id="sym-1272877"></a>

## UDataflowSkeletalContent::GetAnimationAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 237 · function

```
const TObjectPtr<UAnimationAsset> & UDataflowSkeletalContent::GetAnimationAsset() const
```

Границы Ctags · строки 237–237

```
237 Возвращает AnimationAsset
```

<a id="sym-1272878"></a>

## UDataflowSkeletalContent::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 240 · prototype

```
UE_API void UDataflowSkeletalContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272370)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1272879"></a>

## UDataflowSkeletalContent::SetActorProperties

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 243 · prototype

```
UE_API void UDataflowSkeletalContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272371)

Комментарий исходника

```
Set all the preview actor exposed properties
```

<a id="sym-1272880"></a>

## UDataflowSkeletalContent::ShouldFilterAnimation

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContent.h, строка 248 · prototype

```
bool UDataflowSkeletalContent::ShouldFilterAnimation(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272372)

<a id="sym-1272881"></a>

## UDataflowContextObject::SetSelectedNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 32 · function

```
void UDataflowContextObject::SetSelectedNode(TObjectPtr<UDataflowEdNode> InSelectedNode)
```

Выполняет присваивание SelectedNode из InSelectedNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в SelectedNode значение InSelectedNode
```

<a id="sym-1272882"></a>

## UDataflowContextObject::GetSelectedNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 33 · function

```
TObjectPtr<UDataflowEdNode> UDataflowContextObject::GetSelectedNode() const
```

AST · строки 33–33

```
33 Возвращает SelectedNode
```

<a id="sym-1272883"></a>

## UDataflowContextObject::GetSelectedNodeOfType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 37 · function

```
NodeType * UDataflowContextObject::GetSelectedNodeOfType() const
```

AST · строки 37–44

```
39 Если (SelectedNode && SelectedNode->GetDataflowNode())
41   Возвращает SelectedNode->GetDataflowNode()->AsType<NodeType>()
43 Возвращает nullptr
```

<a id="sym-1272884"></a>

## UDataflowContextObject::SetRenderCollection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 47 · function

```
void UDataflowContextObject::SetRenderCollection(const TSharedPtr<FManagedArrayCollection> & InCollection)
```

Выполняет присваивание RenderCollection из InCollection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в RenderCollection значение InCollection
```

<a id="sym-1272885"></a>

## UDataflowContextObject::GetRenderCollection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 48 · function

```
TSharedPtr<const FManagedArrayCollection> UDataflowContextObject::GetRenderCollection() const
```

AST · строки 48–48

```
48 Возвращает RenderCollection
```

<a id="sym-1272886"></a>

## UDataflowContextObject::SetConstructionViewMode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 51 · function

```
void UDataflowContextObject::SetConstructionViewMode(const UE::Dataflow::IDataflowConstructionViewMode * InMode)
```

Выполняет присваивание ConstructionViewMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в ConstructionViewMode значение InMode
```

<a id="sym-1272887"></a>

## UDataflowContextObject::GetConstructionViewMode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 52 · function

```
const UE::Dataflow::IDataflowConstructionViewMode * UDataflowContextObject::GetConstructionViewMode() const
```

AST · строки 52–52

```
52 Возвращает ConstructionViewMode
```

<a id="sym-1272888"></a>

## UDataflowContextObject::SetDataflowContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 58 · function

```
void UDataflowContextObject::SetDataflowContext(const TSharedPtr<UE::Dataflow::FEngineContext> & InDataflowContext)
```

Выполняет присваивание DataflowContext из InDataflowContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в DataflowContext значение InDataflowContext
```

<a id="sym-1272889"></a>

## UDataflowContextObject::GetDataflowContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 59 · function

```
const TSharedPtr<UE::Dataflow::FEngineContext> & UDataflowContextObject::GetDataflowContext() const
```

Границы Ctags · строки 59–59

```
59 Возвращает DataflowContext
```

<a id="sym-1272890"></a>

## UDataflowContextObject::GetDataflowContext

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 60 · function

```
TSharedPtr<UE::Dataflow::FEngineContext> & UDataflowContextObject::GetDataflowContext()
```

Границы Ctags · строки 60–60

```
60 Возвращает DataflowContext
```

<a id="sym-1272891"></a>

## UDataflowContextObject::SetDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 63 · function

```
void UDataflowContextObject::SetDataflowAsset(const TObjectPtr<UDataflow> & InAsset)
```

Выполняет присваивание DataflowGraph из InAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в DataflowGraph значение InAsset
```

<a id="sym-1272892"></a>

## UDataflowContextObject::GetDataflowAsset

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 64 · function

```
TObjectPtr<UDataflow> UDataflowContextObject::GetDataflowAsset() const
```

AST · строки 64–64

```
64 Возвращает DataflowGraph
```

<a id="sym-1272893"></a>

## UDataflowContextObject::GetDataflowEvalutor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 66 · function

```
TSharedPtr<UE::Dataflow::IDataflowEvaluator> UDataflowContextObject::GetDataflowEvalutor() const
```

AST · строки 66–66

```
66 Возвращает DataflowEvaluator
```

<a id="sym-1272894"></a>

## UDataflowContextObject::SetSelectedCollection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 69 · function

```
void UDataflowContextObject::SetSelectedCollection(TSharedPtr<const FManagedArrayCollection> InSelectedCollection,bool bInUsingInputCollection)
```

AST · строки 69–73

```
71 Записывает в SelectedCollection значение InSelectedCollection
72 Записывает в bUsingInputCollection значение bInUsingInputCollection
```

<a id="sym-1272895"></a>

## UDataflowContextObject::GetSelectedCollection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 74 · function

```
const TSharedPtr<const FManagedArrayCollection> UDataflowContextObject::GetSelectedCollection() const
```

AST · строки 74–74

```
74 Возвращает SelectedCollection
```

<a id="sym-1272896"></a>

## UDataflowContextObject::IsUsingInputCollection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 75 · function

```
bool UDataflowContextObject::IsUsingInputCollection() const
```

AST · строки 75–75

```
75 Возвращает bUsingInputCollection
```

<a id="sym-1272897"></a>

## UDataflowContextObject::EvaluateGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 77 · prototype

```
UE_API void UDataflowContextObject::EvaluateGraph(UE::Dataflow::FOnPostEvaluationFunction OnPostEvaluation)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272373)

<a id="sym-1272898"></a>

## UDataflowContextObject::AddReferencedObjects

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowContextObject.h, строка 80 · prototype

```
UE_API void UDataflowContextObject::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272374)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1272899"></a>

## FDataflowDebugDraw::FDataflowDebugDraw

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 22 · prototype

```
FDataflowDebugDraw::FDataflowDebugDraw(class FDataflowDebugRenderSceneProxy * DebugRenderSceneProxy,IDataflowDebugDrawInterface::FDataflowElementsType & DataflowElements)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272375)

<a id="sym-1272900"></a>

## FDataflowDebugDraw::~FDataflowDebugDraw

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 24 · prototype

```
FDataflowDebugDraw::~FDataflowDebugDraw()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1272901"></a>

## FDataflowDebugDraw::SetColor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 28 · prototype

```
void FDataflowDebugDraw::SetColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272376)

<a id="sym-1272902"></a>

## FDataflowDebugDraw::SetPointSize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 29 · prototype

```
void FDataflowDebugDraw::SetPointSize(float Size)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272377)

<a id="sym-1272903"></a>

## FDataflowDebugDraw::SetLineWidth

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 30 · prototype

```
void FDataflowDebugDraw::SetLineWidth(double Width)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272378)

<a id="sym-1272904"></a>

## FDataflowDebugDraw::SetWireframe

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 31 · prototype

```
void FDataflowDebugDraw::SetWireframe(bool bInWireframe)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272379)

<a id="sym-1272905"></a>

## FDataflowDebugDraw::SetShaded

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 32 · prototype

```
void FDataflowDebugDraw::SetShaded(bool bInShaded)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272380)

<a id="sym-1272906"></a>

## FDataflowDebugDraw::SetTranslucent

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 33 · prototype

```
void FDataflowDebugDraw::SetTranslucent(bool bInShadedTranslucent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272381)

<a id="sym-1272907"></a>

## FDataflowDebugDraw::SetForegroundPriority

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 34 · prototype

```
void FDataflowDebugDraw::SetForegroundPriority()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272382)

<a id="sym-1272908"></a>

## FDataflowDebugDraw::SetWorldPriority

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 35 · prototype

```
void FDataflowDebugDraw::SetWorldPriority()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272383)

<a id="sym-1272909"></a>

## FDataflowDebugDraw::ResetAllState

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 36 · prototype

```
void FDataflowDebugDraw::ResetAllState()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272384)

<a id="sym-1272910"></a>

## FDataflowDebugDraw::ReservePoints

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 38 · prototype

```
void FDataflowDebugDraw::ReservePoints(int32 NumAdditionalPoints)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272385)

<a id="sym-1272911"></a>

## FDataflowDebugDraw::DrawObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 39 · prototype

```
void FDataflowDebugDraw::DrawObject(const TRefCountPtr<IDataflowDebugDrawObject> & Object)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272386)

<a id="sym-1272912"></a>

## FDataflowDebugDraw::DrawPoint

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 40 · prototype

```
void FDataflowDebugDraw::DrawPoint(const FVector & Position)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272387)

<a id="sym-1272913"></a>

## FDataflowDebugDraw::DrawLine

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 41 · prototype

```
void FDataflowDebugDraw::DrawLine(const FVector & Start,const FVector & End) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272388)

<a id="sym-1272914"></a>

## FDataflowDebugDraw::DrawMesh

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 42 · prototype

```
void FDataflowDebugDraw::DrawMesh(const IDebugDrawMesh & Mesh) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272389)

<a id="sym-1272915"></a>

## FDataflowDebugDraw::DrawBox

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 44 · prototype

```
void FDataflowDebugDraw::DrawBox(const FVector & Extents,const FQuat & Rotation,const FVector & Center,double UniformScale) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272390)

<a id="sym-1272916"></a>

## FDataflowDebugDraw::DrawSphere

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 45 · prototype

```
void FDataflowDebugDraw::DrawSphere(const FVector & Center,double Radius) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272391)

<a id="sym-1272917"></a>

## FDataflowDebugDraw::DrawCapsule

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 46 · prototype

```
void FDataflowDebugDraw::DrawCapsule(const FVector & Center,const double & Radius,const double & HalfHeight,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272392)

<a id="sym-1272918"></a>

## FDataflowDebugDraw::DrawText3d

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 47 · prototype

```
void FDataflowDebugDraw::DrawText3d(const FString & String,const FVector & Location) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272393)

<a id="sym-1272919"></a>

## FDataflowDebugDraw::DrawOverlayText

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 49 · prototype

```
void FDataflowDebugDraw::DrawOverlayText(const FString & InString)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272394)

<a id="sym-1272920"></a>

## FDataflowDebugDraw::GetOverlayText

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 50 · prototype

```
FString FDataflowDebugDraw::GetOverlayText() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272395)

<a id="sym-1272921"></a>

## FDataflowDebugDraw::ModifyDataflowElements

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 53 · function

```
IDataflowDebugDrawInterface::FDataflowElementsType & FDataflowDebugDraw::ModifyDataflowElements()
```

Границы Ctags · строки 53–53

```
53 Возвращает DataflowElements
```

<a id="sym-1272922"></a>

## FDataflowDebugDraw::GetDataflowElements

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 56 · function

```
const IDataflowDebugDrawInterface::FDataflowElementsType & FDataflowDebugDraw::GetDataflowElements() const
```

Границы Ctags · строки 56–56

```
56 Возвращает DataflowElements
```

<a id="sym-1272923"></a>

## FDataflowNodeDebugDrawSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 91 · prototype

```
FDataflowNodeDebugDrawSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272924"></a>

## FDataflowNodeDebugDrawSettings::SetDebugDrawSettings

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 105 · prototype

```
void FDataflowNodeDebugDrawSettings::SetDebugDrawSettings(IDataflowDebugDrawInterface & DataflowRenderingInterface) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272396)

<a id="sym-1272925"></a>

## FDataflowNodeSphereCoveringDebugDrawSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 122 · prototype

```
FDataflowNodeSphereCoveringDebugDrawSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1272926"></a>

## SetWireframeRender

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 154 · function

```
void SetWireframeRender(IDataflowDebugDrawInterface & DataflowRenderingInterface)
```

AST · строки 154–158

```
156 Вызывает DataflowRenderingInterface.SetShaded(false)
157 Вызывает DataflowRenderingInterface.SetWireframe(true)
```

<a id="sym-1272927"></a>

## SetShadedRender

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDraw.h, строка 160 · function

```
void SetShadedRender(IDataflowDebugDrawInterface & DataflowRenderingInterface)
```

AST · строки 160–164

```
162 Вызывает DataflowRenderingInterface.SetShaded(true)
163 Вызывает DataflowRenderingInterface.SetWireframe(true)
```

<a id="sym-1272928"></a>

## UDataflowDebugDrawComponent::CreateDebugSceneProxy

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 17 · prototype

```
FDebugRenderSceneProxy * UDataflowDebugDrawComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272397)

<a id="sym-1272929"></a>

## UDataflowDebugDrawComponent::CalcBounds

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 18 · prototype

```
FBoxSphereBounds UDataflowDebugDrawComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272398)

<a id="sym-1272930"></a>

## FDataflowDebugRenderSceneProxy::FDataflowDebugRenderSceneProxy

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 25 · prototype

```
FDataflowDebugRenderSceneProxy::FDataflowDebugRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272399)

<a id="sym-1272931"></a>

## FDataflowDebugRenderSceneProxy::ClearAll

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 28 · prototype

```
void FDataflowDebugRenderSceneProxy::ClearAll()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272400)

Комментарий исходника

```
Remove all primitives stored on this proxy
```

<a id="sym-1272932"></a>

## FDataflowDebugRenderSceneProxy::AddPoint

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 39 · prototype

```
void FDataflowDebugRenderSceneProxy::AddPoint(const FDebugPoint & Point)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272403)

Комментарий исходника

```
Add point to the scene proxy
```

<a id="sym-1272933"></a>

## FDataflowDebugRenderSceneProxy::AddObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 42 · prototype

```
void FDataflowDebugRenderSceneProxy::AddObject(const TRefCountPtr<IDataflowDebugDrawObject> & Object)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272404)

Комментарий исходника

```
Add dataflow object to the scene proxy
```

<a id="sym-1272934"></a>

## FDataflowDebugRenderSceneProxy::ReservePoints

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 45 · prototype

```
void FDataflowDebugRenderSceneProxy::ReservePoints(int32 NumAdditionalPoints)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272402)

Комментарий исходника

```
Reserve the number of points to add
```

<a id="sym-1272935"></a>

## FDataflowDebugRenderSceneProxy::GetDynamicMeshElementsForView

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 56 · prototype

```
void FDataflowDebugRenderSceneProxy::GetDynamicMeshElementsForView(const FSceneView * View,const int32 ViewIndex,const FSceneViewFamily & ViewFamily,const uint32 VisibilityMap,FMeshElementCollector & Collector,FMaterialCache & DefaultMaterialCache,FMaterialCache & SolidMeshMaterialCache) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272405)

<a id="sym-1272936"></a>

## FDataflowDebugRenderSceneProxy::GetViewRelevance

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawComponent.h, строка 57 · prototype

```
FPrimitiveViewRelevance FDataflowDebugRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272401)

<a id="sym-1272937"></a>

## FDataflowDebugDrawBaseObject::StaticType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 21 · function

```
FName FDataflowDebugDrawBaseObject::StaticType()
```

Возвращает результат FName с аргументами "FDataflowDebugDrawBaseObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FName("FDataflowDebugDrawBaseObject")
```

<a id="sym-1272938"></a>

## FDataflowDebugDrawBaseObject::FDataflowDebugDrawBaseObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 23 · function

```
FDataflowDebugDrawBaseObject::FDataflowDebugDrawBaseObject(IDataflowDebugDrawInterface::FDataflowElementsType & InDataflowElements)
```

AST · строки 23–25

```
23 Инициализирует — : IDataflowDebugDrawObject(), DataflowElements(InDataflowElements)
25 Пустое тело функции.
```

<a id="sym-1272939"></a>

## FDataflowDebugDrawBaseObject::PopulateDataflowElements

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 28 · prototype

```
void FDataflowDebugDrawBaseObject::PopulateDataflowElements()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272940"></a>

## FDataflowDebugDrawBaseObject::DrawDataflowElements

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 31 · prototype

```
void FDataflowDebugDrawBaseObject::DrawDataflowElements(FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272941"></a>

## FDataflowDebugDrawBaseObject::ComputeBoundingBox

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 34 · prototype

```
FBox FDataflowDebugDrawBaseObject::ComputeBoundingBox() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272942"></a>

## FDataflowDebugDrawBaseObject::IsA

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 37 · function

```
bool FDataflowDebugDrawBaseObject::IsA(FName InType) const
```

AST · строки 37–41

```
39 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-1272943"></a>

## MakeDebugDrawObject

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 55 · function

```
TRefCountPtr<ObjectType> MakeDebugDrawObject(Args &&...args)
```

AST · строки 55–61

```
57 Объявляет — TRefCountPtr<ObjectType> DataflowObject = MakeRefCount<ObjectType>(std::forward<Args>(args)...);
58 Вызывает DataflowObject->PopulateDataflowElements()
60 Возвращает DataflowObject
```

<a id="sym-1272944"></a>

## HDataflowElementHitProxy::HDataflowElementHitProxy

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 68 · function

```
UE_API HDataflowElementHitProxy::HDataflowElementHitProxy(int32 InElementIndex,FName InElementName)
```

AST · строки 68–72

```
69 Инициализирует — : HHitProxy(HPP_Foreground) , ElementIndex(InElementIndex) , ElementName(InElementName)
72 Пустое тело функции.
```

<a id="sym-1272945"></a>

## HDataflowElementHitProxy::GetMouseCursor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 75 · function

```
EMouseCursor::Type HDataflowElementHitProxy::GetMouseCursor()
```

AST · строки 75–75

```
75 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1272946"></a>

## FDataflowProxyElement::FDataflowProxyElement

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 91 · function

```
FDataflowProxyElement::FDataflowProxyElement()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1272947"></a>

## FDataflowProxyElement::FDataflowProxyElement

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 93 · function

```
FDataflowProxyElement::FDataflowProxyElement(const FString & InElementName,FDataflowBaseElement * InParentElement,const FBox & InBoundingBox,const bool bInIsConstruction)
```

AST · строки 93–94

```
93 Инициализирует — : FDataflowBaseElement(InElementName, InParentElement, InBoundingBox, bInIsConstruction ), ElementProxy(nullptr)
94 Пустое тело функции.
```

<a id="sym-1272948"></a>

## FDataflowProxyElement::StaticType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 99 · function

```
FName FDataflowProxyElement::StaticType()
```

Возвращает результат FName с аргументами "FDatafloProxyElement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает FName("FDatafloProxyElement")
```

<a id="sym-1272949"></a>

## FDataflowProxyElement::IsA

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDebugDrawObject.h, строка 102 · function

```
bool FDataflowProxyElement::IsA(FName InType) const
```

AST · строки 102–106

```
104 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-1272950"></a>

## FDataflowDynamicConnections::IOwnerInterface::GetOwner

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 24 · prototype

```
FDataflowNode * FDataflowDynamicConnections::IOwnerInterface::GetOwner(const FDataflowDynamicConnections * Caller)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272951"></a>

## FDataflowDynamicConnections::IOwnerInterface::GetPropertyBag

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 25 · prototype

```
const FInstancedPropertyBag & FDataflowDynamicConnections::IOwnerInterface::GetPropertyBag(const FDataflowDynamicConnections * Caller)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1272952"></a>

## FDataflowDynamicConnections::FDataflowDynamicConnections

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 29 · prototype

```
FDataflowDynamicConnections::FDataflowDynamicConnections()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272406)

<a id="sym-1272953"></a>

## FDataflowDynamicConnections::FDataflowDynamicConnections

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 30 · prototype

```
FDataflowDynamicConnections::FDataflowDynamicConnections(UE::Dataflow::FPin::EDirection PInDirection,IOwnerInterface * OwnerInterface,UDataflow * DataflowAsset)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272407)

<a id="sym-1272954"></a>

## FDataflowDynamicConnections::Refresh

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 32 · prototype

```
void FDataflowDynamicConnections::Refresh()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272409)

<a id="sym-1272955"></a>

## FDataflowDynamicConnections::GetConnectionReference

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 36 · prototype

```
FConnectionReference FDataflowDynamicConnections::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272408)

<a id="sym-1272956"></a>

## FDataflowDynamicConnections::IsSupportedType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 38 · prototype

```
bool FDataflowDynamicConnections::IsSupportedType(const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272411)

<a id="sym-1272957"></a>

## FDataflowDynamicConnections::CreateConnection

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 39 · prototype

```
FDataflowConnection * FDataflowDynamicConnections::CreateConnection(FConnectionReference Connectionreference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1272958"></a>

## FDataflowDynamicConnections::GetDynamicConnections

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 40 · prototype

```
TArray<FDataflowConnection * > FDataflowDynamicConnections::GetDynamicConnections() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272415)

<a id="sym-1272959"></a>

## FDataflowDynamicConnections::ClearDynamicConnections

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 41 · prototype

```
void FDataflowDynamicConnections::ClearDynamicConnections()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272416)

<a id="sym-1272960"></a>

## FDataflowDynamicConnections::SetConnectionTypeFromPropertyDesc

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 43 · prototype

```
bool FDataflowDynamicConnections::SetConnectionTypeFromPropertyDesc(FDataflowConnection & Connection,const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272413)

<a id="sym-1272961"></a>

## FDataflowDynamicConnections::GetCppTypeFromPropertyDesc

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 44 · prototype

```
FName FDataflowDynamicConnections::GetCppTypeFromPropertyDesc(const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272412)

<a id="sym-1272962"></a>

## FDataflowDynamicConnections::AddNewConnectionFromPropertyDesc

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowDynamicConnections.h, строка 45 · prototype

```
FDataflowConnection * FDataflowDynamicConnections::AddNewConnectionFromPropertyDesc(const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272410)

<a id="sym-1272963"></a>

## UDataflowEdNode::~UDataflowEdNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 34 · function

```
UDataflowEdNode::~UDataflowEdNode()
```

Передаёт управление UnRegisterDelegateHandle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает UnRegisterDelegateHandle()
```

<a id="sym-1272964"></a>

## UDataflowEdNode::AllocateDefaultPins

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 38 · prototype

```
void UDataflowEdNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272432)

<a id="sym-1272965"></a>

## UDataflowEdNode::GetNodeTitle

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 39 · prototype

```
FText UDataflowEdNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272456)

<a id="sym-1272966"></a>

## UDataflowEdNode::PinConnectionListChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 41 · prototype

```
void UDataflowEdNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272449)

<a id="sym-1272967"></a>

## UDataflowEdNode::GetIconAndTint

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 43 · prototype

```
FSlateIcon UDataflowEdNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272458)

<a id="sym-1272968"></a>

## UDataflowEdNode::ShowPaletteIconOnNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 44 · prototype

```
bool UDataflowEdNode::ShowPaletteIconOnNode() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272459)

<a id="sym-1272969"></a>

## UDataflowEdNode::GetNodeTitleColor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 45 · prototype

```
FLinearColor UDataflowEdNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272460)

<a id="sym-1272970"></a>

## UDataflowEdNode::GetNodeBodyTintColor

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 46 · prototype

```
FLinearColor UDataflowEdNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272461)

<a id="sym-1272971"></a>

## UDataflowEdNode::GetTooltipText

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 47 · prototype

```
FText UDataflowEdNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272462)

<a id="sym-1272972"></a>

## UDataflowEdNode::GetPinHoverText

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 48 · prototype

```
void UDataflowEdNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272464)

<a id="sym-1272973"></a>

## UDataflowEdNode::GetPinDisplayName

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 49 · prototype

```
FText UDataflowEdNode::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272463)

<a id="sym-1272974"></a>

## UDataflowEdNode::AutowireNewNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 50 · prototype

```
void UDataflowEdNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272465)

<a id="sym-1272975"></a>

## UDataflowEdNode::OnPinRemoved

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 51 · prototype

```
void UDataflowEdNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272466)

<a id="sym-1272976"></a>

## UDataflowEdNode::ShouldDrawNodeAsControlPointOnly

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 52 · prototype

```
bool UDataflowEdNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272467)

<a id="sym-1272977"></a>

## UDataflowEdNode::PostEditUndo

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 53 · prototype

```
void UDataflowEdNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272468)

<a id="sym-1272978"></a>

## UDataflowEdNode::PinDefaultValueChanged

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 54 · prototype

```
void UDataflowEdNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272469)

<a id="sym-1272979"></a>

## UDataflowEdNode::Serialize

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 59 · prototype

```
void UDataflowEdNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272454)

Комментарий исходника

```
UObject interface
```

<a id="sym-1272980"></a>

## UDataflowEdNode::IsBound

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 62 · function

```
bool UDataflowEdNode::IsBound() const
```

AST · строки 62–62

```
62 Возвращает DataflowGraph && DataflowNodeGuid.IsValid()
```

<a id="sym-1272981"></a>

## UDataflowEdNode::GetDataflowGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 64 · function

```
TSharedPtr<UE::Dataflow::FGraph> UDataflowEdNode::GetDataflowGraph()
```

AST · строки 64–64

```
64 Возвращает DataflowGraph
```

<a id="sym-1272982"></a>

## UDataflowEdNode::GetDataflowGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 65 · function

```
TSharedPtr<const UE::Dataflow::FGraph> UDataflowEdNode::GetDataflowGraph() const
```

AST · строки 65–65

```
65 Возвращает DataflowGraph
```

<a id="sym-1272983"></a>

## UDataflowEdNode::SetDataflowGraph

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 66 · function

```
void UDataflowEdNode::SetDataflowGraph(TSharedPtr<UE::Dataflow::FGraph> InDataflowGraph)
```

Выполняет присваивание DataflowGraph из InDataflowGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в DataflowGraph значение InDataflowGraph
```

<a id="sym-1272984"></a>

## UDataflowEdNode::UpdatePinsFromDataflowNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 68 · prototype

```
void UDataflowEdNode::UpdatePinsFromDataflowNode()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272428)

<a id="sym-1272985"></a>

## UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 69 · prototype

```
void UDataflowEdNode::UpdatePinsConnectionsFromDataflowNode()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272429)

<a id="sym-1272986"></a>

## UDataflowEdNode::UpdatePinsDefaultValuesFromNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 70 · prototype

```
void UDataflowEdNode::UpdatePinsDefaultValuesFromNode()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272440)

<a id="sym-1272987"></a>

## UDataflowEdNode::GetDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 72 · function

```
FGuid UDataflowEdNode::GetDataflowNodeGuid() const
```

AST · строки 72–72

```
72 Возвращает DataflowNodeGuid
```

<a id="sym-1272988"></a>

## UDataflowEdNode::SetDataflowNodeGuid

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 73 · prototype

```
void UDataflowEdNode::SetDataflowNodeGuid(FGuid InGuid)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272481)

<a id="sym-1272989"></a>

## UDataflowEdNode::GetDataflowNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 75 · prototype

```
TSharedPtr<FDataflowNode> UDataflowEdNode::GetDataflowNode()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272425)

<a id="sym-1272990"></a>

## UDataflowEdNode::GetDataflowNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 76 · prototype

```
TSharedPtr<const FDataflowNode> UDataflowEdNode::GetDataflowNode() const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272426)

<a id="sym-1272991"></a>

## UDataflowEdNode::AddOptionPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 79 · prototype

```
void UDataflowEdNode::AddOptionPin()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272441)

Комментарий исходника

```
Add a new option pin if the underlying Dataflow node AddPin member is overriden.
```

<a id="sym-1272992"></a>

## UDataflowEdNode::RemoveOptionPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 81 · prototype

```
void UDataflowEdNode::RemoveOptionPin()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272442)

Комментарий исходника

```
Remove an option pin if the underlying Dataflow node RemovePin member is overriden.
```

<a id="sym-1272993"></a>

## UDataflowEdNode::PinIsCompatibleWithType

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 83 · prototype

```
bool UDataflowEdNode::PinIsCompatibleWithType(const UEdGraphPin & Pin,const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272443)

<a id="sym-1272994"></a>

## UDataflowEdNode::HideAllInputPins

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 87 · prototype

```
void UDataflowEdNode::HideAllInputPins()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272472)

Комментарий исходника

```
Pin hiding
```

<a id="sym-1272995"></a>

## UDataflowEdNode::ShowAllInputPins

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 88 · prototype

```
void UDataflowEdNode::ShowAllInputPins()
```

[Разбор связанной реализации](symbols-1273.md#sym-1272473)

<a id="sym-1272996"></a>

## UDataflowEdNode::ToggleHideInputPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 89 · prototype

```
void UDataflowEdNode::ToggleHideInputPin(FName PinName)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272474)

<a id="sym-1272997"></a>

## UDataflowEdNode::CanToggleHideInputPin

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 90 · prototype

```
bool UDataflowEdNode::CanToggleHideInputPin(FName PinName) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272475)

<a id="sym-1272998"></a>

## UDataflowEdNode::IsInputPinShown

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 91 · prototype

```
bool UDataflowEdNode::IsInputPinShown(FName PinName) const
```

[Разбор связанной реализации](symbols-1273.md#sym-1272476)

<a id="sym-1272999"></a>

## UDataflowEdNode::SetShouldRenderNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 97 · prototype

```
void UDataflowEdNode::SetShouldRenderNode(bool bInRender)
```

[Разбор связанной реализации](symbols-1273.md#sym-1272421)

Комментарий исходника

```

Node Rendering
```

<a id="sym-1273000"></a>

## UDataflowEdNode::ShouldRenderNode

Source/Runtime/Dataflow/Engine/Public/Dataflow/DataflowEdNode.h, строка 98 · function

```
bool UDataflowEdNode::ShouldRenderNode() const
```

AST · строки 98–98

```
98 Возвращает bRenderInAssetEditor
```

