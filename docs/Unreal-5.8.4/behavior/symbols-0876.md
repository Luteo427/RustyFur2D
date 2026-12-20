# Записи 875001–876000

[По модулям](README.md) · [Предыдущий том](symbols-0875.md) · [Следующий том](symbols-0877.md)

<a id="sym-875001"></a>

## FDataLinkPin::GetLinkedInputPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPin.h, строка 20 · prototype

```
const FDataLinkPin * FDataLinkPin::GetLinkedInputPin() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874821)

<a id="sym-875002"></a>

## FDataLinkPin::GetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPin.h, строка 22 · prototype

```
FText FDataLinkPin::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874822)

<a id="sym-875003"></a>

## FDataLinkPin::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPin.h, строка 24 · function

```
bool FDataLinkPin::operator ==(const FName InName) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InName.

AST · строки 24–27

```
26 Возвращает Name == InName
```

<a id="sym-875004"></a>

## FDataLinkPinParameters::FDataLinkPinParameters

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 11 · prototype

```
FDataLinkPinParameters::FDataLinkPinParameters(FDataLinkPin & InPin)
```

[Разбор связанной реализации](symbols-0875.md#sym-874823)

<a id="sym-875005"></a>

## FDataLinkPinParameters::SetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 17 · prototype

```
FDataLinkPinParameters & FDataLinkPinParameters::SetDisplayName(FText && InPinDisplayName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874824)

Комментарий исходника

```
Optionally sets the display text of the pin
If not set, it will use the pin's unique name instead.
```

<a id="sym-875006"></a>

## FDataLinkPinParameters::SetStruct

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 20 · function

```
FDataLinkPinParameters & FDataLinkPinParameters::SetStruct()
```

Границы Ctags · строки 20–23

```
22 Возвращает this->SetStruct(InStruct::StaticStruct())
```

<a id="sym-875007"></a>

## FDataLinkPinParameters::SetStruct

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 29 · prototype

```
FDataLinkPinParameters & FDataLinkPinParameters::SetStruct(const UScriptStruct * InPinStruct)
```

[Разбор связанной реализации](symbols-0875.md#sym-874825)

Комментарий исходника

```
Sets the struct of the pin.
Can be left null for cases like output pins where the struct might not be known
```

<a id="sym-875008"></a>

## FDataLinkPinBuilder::FDataLinkPinBuilder

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 38 · prototype

```
FDataLinkPinBuilder::FDataLinkPinBuilder(TArray<FDataLinkPin> & OutPins)
```

[Разбор связанной реализации](symbols-0875.md#sym-874826)

<a id="sym-875009"></a>

## FDataLinkPinBuilder::AddCapacity

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 44 · prototype

```
void FDataLinkPinBuilder::AddCapacity(int32 InNumToAdd)
```

[Разбор связанной реализации](symbols-0875.md#sym-874827)

Комментарий исходника

```
Possibly re-allocates the array to ensure its capacity can hold the number of items to add without further re-allocations
@param InNumToAdd the number of new elements to add
```

<a id="sym-875010"></a>

## FDataLinkPinBuilder::Add

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinBuilder.h, строка 51 · prototype

```
FDataLinkPinParameters FDataLinkPinBuilder::Add(FName InPinName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874828)

Комментарий исходника

```
Adds a new pin to the array with a given unique name
@param InPinName the unique name of the pin
@return parameter object to further customize the pin
```

<a id="sym-875011"></a>

## FDataLinkPinReference::FDataLinkPinReference

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPinReference.h, строка 13 · function

```
FDataLinkPinReference::FDataLinkPinReference(const UDataLinkNode * InOwningNode,const FDataLinkPin * InPin)
```

AST · строки 13–17

```
14 Инициализирует — : OwningNode(InOwningNode) , Pin(InPin)
16 Пустое тело функции.
```

<a id="sym-875012"></a>

## UDataLinkProcessor::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessor.h, строка 20 · prototype

```
void UDataLinkProcessor::Initialize(const FDataLinkExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0875.md#sym-874829)

Комментарий исходника

```
Called at the start of the data link graph execution, prior to running any data link node
```

<a id="sym-875013"></a>

## UDataLinkProcessor::ProcessOutput

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessor.h, строка 23 · prototype

```
void UDataLinkProcessor::ProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

[Разбор связанной реализации](symbols-0875.md#sym-874830)

Комментарий исходника

```
Called when the data link graph execution has output data
```

<a id="sym-875014"></a>

## UDataLinkProcessor::Finalize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessor.h, строка 26 · prototype

```
void UDataLinkProcessor::Finalize(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

[Разбор связанной реализации](symbols-0875.md#sym-874831)

Комментарий исходника

```
Called at the end of the data link graph execution
```

<a id="sym-875015"></a>

## UDataLinkProcessor::OnInitialize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessor.h, строка 29 · function

```
void UDataLinkProcessor::OnInitialize(const FDataLinkExecutor & InExecutor)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-875016"></a>

## UDataLinkProcessor::OnProcessOutput

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessor.h, строка 33 · function

```
void UDataLinkProcessor::OnProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-875017"></a>

## UDataLinkProcessor::OnFinalize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessor.h, строка 37 · function

```
void UDataLinkProcessor::OnFinalize(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-875018"></a>

## UDataLinkProcessorBlueprint::GetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 15 · prototype

```
UObject * UDataLinkProcessorBlueprint::GetContextObject() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874832)

<a id="sym-875019"></a>

## UDataLinkProcessorBlueprint::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 19 · prototype

```
void UDataLinkProcessorBlueprint::Initialize()
```

Явное объявление · строки 19–19

```
19 Объявляет событие UDataLinkProcessorBlueprint::Initialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-875020"></a>

## UDataLinkProcessorBlueprint::ProcessOutput

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 23 · prototype

```
void UDataLinkProcessorBlueprint::ProcessOutput(const FInstancedStruct & InOutputData)
```

Явное объявление · строки 23–23

```
23 Объявляет событие UDataLinkProcessorBlueprint::ProcessOutput для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-875021"></a>

## UDataLinkProcessorBlueprint::Finalize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 27 · prototype

```
void UDataLinkProcessorBlueprint::Finalize(EDataLinkExecutionResult InExecutionResult)
```

Явное объявление · строки 27–27

```
27 Объявляет событие UDataLinkProcessorBlueprint::Finalize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-875022"></a>

## UDataLinkProcessorBlueprint::OnInitialize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 31 · prototype

```
void UDataLinkProcessorBlueprint::OnInitialize(const FDataLinkExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0875.md#sym-874833)

Комментарий исходника

```
~ Begin UDataLinkProcessor
```

<a id="sym-875023"></a>

## UDataLinkProcessorBlueprint::OnProcessOutput

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 32 · prototype

```
void UDataLinkProcessorBlueprint::OnProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

[Разбор связанной реализации](symbols-0875.md#sym-874834)

<a id="sym-875024"></a>

## UDataLinkProcessorBlueprint::OnFinalize

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 33 · prototype

```
void UDataLinkProcessorBlueprint::OnFinalize(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

[Разбор связанной реализации](symbols-0875.md#sym-874835)

<a id="sym-875025"></a>

## UDataLinkProcessorBlueprint::GetWorld

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkProcessorBlueprint.h, строка 37 · prototype

```
UWorld * UDataLinkProcessorBlueprint::GetWorld() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874836)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-875026"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkRequestProxy.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnDataLinkOutputDataProxy,const FInstancedStruct &,OutputData,EDataLinkExecutionResult,ExecutionResult)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataLinkOutputDataProxy,const FInstancedStruct &,OutputData,EDataLinkExecutionResult,ExecutionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-875027"></a>

## UDataLinkRequestProxy::CreateRequestProxy

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkRequestProxy.h, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLinkRequestProxy * UDataLinkRequestProxy::CreateRequestProxy(FDataLinkInstance InDataLinkInstance,UObject * InExecutionContext,TScriptInterface<IDataLinkSinkProvider> InDataLinkSinkProvider)
```

[Разбор связанной реализации](symbols-0875.md#sym-874837)

<a id="sym-875028"></a>

## UDataLinkRequestProxy::ProcessRequest

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkRequestProxy.h, строка 33 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDataLinkRequestProxy::ProcessRequest(FDataLinkInstance && InDataLinkInstance,UObject * InExecutionContext,TScriptInterface<IDataLinkSinkProvider> InDataLinkSinkProvider)
```

[Разбор связанной реализации](symbols-0875.md#sym-874838)

<a id="sym-875029"></a>

## UDataLinkRequestProxy::OnOutputDataReceived

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkRequestProxy.h, строка 38 · prototype

```
void UDataLinkRequestProxy::OnOutputDataReceived(const FDataLinkExecutor & InExecutor,FConstStructView InOutputData)
```

[Разбор связанной реализации](symbols-0875.md#sym-874840)

<a id="sym-875030"></a>

## FDataLinkSinkKey::FDataLinkSinkKey

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSink.h, строка 17 · prototype

```
FDataLinkSinkKey::FDataLinkSinkKey()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875031"></a>

## FDataLinkSinkKey::FDataLinkSinkKey

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSink.h, строка 19 · prototype

```
FDataLinkSinkKey::FDataLinkSinkKey(TSubclassOf<UDataLinkNode> InNodeClass,const FDataLinkInputDataViewer & InInputDataViewer)
```

[Разбор связанной реализации](symbols-0875.md#sym-874842)

<a id="sym-875032"></a>

## FDataLinkSinkKey::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSink.h, строка 21 · prototype

```
bool FDataLinkSinkKey::operator ==(const FDataLinkSinkKey & InOther) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874843)

<a id="sym-875033"></a>

## FDataLinkSink::FindOrAddCachedData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSink.h, строка 43 · prototype

```
FInstancedStruct & FDataLinkSink::FindOrAddCachedData(const FDataLinkNodeInstance & InNodeInstance,TOptional<const UScriptStruct * > InDesiredStruct={})
```

[Разбор связанной реализации](symbols-0875.md#sym-874845)

Комментарий исходника

```
Returns the output data view that matches the node class and the settings within the input data view.
@return a data view to the output data
```

<a id="sym-875034"></a>

## FDataLinkSink::FindOrAddCachedData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSink.h, строка 46 · function

```
T & FDataLinkSink::FindOrAddCachedData(const FDataLinkNodeInstance & InNodeInstance)
```

Границы Ctags · строки 46–50

```
48 Объявляет — FInstancedStruct& InstancedStruct = this->FindOrAddCachedData(InNodeInstance, T::StaticStruct());
49 Возвращает InstancedStruct.GetMutable<T>()
```

<a id="sym-875035"></a>

## FDataLinkSink::AddStructReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSink.h, строка 52 · prototype

```
void FDataLinkSink::AddStructReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0875.md#sym-874846)

<a id="sym-875036"></a>

## UDataLinkSinkObject::UDataLinkSinkObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSinkObject.h, строка 17 · prototype

```
UDataLinkSinkObject::UDataLinkSinkObject()
```

[Разбор связанной реализации](symbols-0875.md#sym-874847)

<a id="sym-875037"></a>

## UDataLinkSinkObject::ResetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSinkObject.h, строка 20 · prototype

```
void UDataLinkSinkObject::ResetSink()
```

[Разбор связанной реализации](symbols-0875.md#sym-874848)

<a id="sym-875038"></a>

## UDataLinkSinkObject::GetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSinkObject.h, строка 23 · prototype

```
TSharedPtr<FDataLinkSink> UDataLinkSinkObject::GetSink() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874849)

Комментарий исходника

```
~ Begin IDataLinkSinkProvider
```

<a id="sym-875039"></a>

## UDataLinkSinkObject::GetSinkObject_Implementation

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkSinkObject.h, строка 24 · prototype

```
const UDataLinkSinkObject * UDataLinkSinkObject::GetSinkObject_Implementation() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874850)

<a id="sym-875040"></a>

## UE::DataLink::CopyDataView

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 32 · prototype

```
UE_API bool UE::DataLink::CopyDataView(FStructView InDestView,FConstStructView InSourceView)
```

[Разбор связанной реализации](symbols-0875.md#sym-874851)

Комментарий исходника

```
Copies a given source view into dest view if the script structs match
@param InDestView the struct view to copy to
@param InSourceView the struct view to copy from
@return true if the struct views were compatible and the copy was performed
```

<a id="sym-875041"></a>

## UE::DataLink::ReplaceObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 41 · prototype

```
UE_API bool UE::DataLink::ReplaceObject(UObject * & InOutObject,UObject * InOuter,UClass * InClass)
```

[Разбор связанной реализации](symbols-0875.md#sym-874852)

Комментарий исходника

```
Replaces a given Object with a new object with the same name but different class
@param InOutObject object to replace. Can come in as null
@param InOuter outer of the object. Must be valid.
@param InClass new class of the new object that will replace the older one
@return true if the operation took place, false otherwise
```

<a id="sym-875042"></a>

## UE::DataLink::TryGetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 48 · prototype

```
UE_API TSharedPtr<FDataLinkSink> UE::DataLink::TryGetSink(TScriptInterface<IDataLinkSinkProvider> InSinkProvider)
```

[Разбор связанной реализации](symbols-0875.md#sym-874853)

Комментарий исходника

```
Attempts to get the underlying Sink from the given Sink Provider
@param InSinkProvider the sink provider interface
@return the sink if found
```

<a id="sym-875043"></a>

## UE::DataLink::ResolveConstPropertyView

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 62 · prototype

```
UE_API FConstPropertyView UE::DataLink::ResolveConstPropertyView(FConstStructView InBaseStructView,const FString & InPropertyPath,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0875.md#sym-874854)

Комментарий исходника

```
Sets the input data to match the current graph's inputs
@param InBaseStructView the base struct to start looking for the property path
@param InPropertyPath the property path to look for
@param OutError optional error message if property returns null
@return the resolved property view (property and memory ptr)
```

<a id="sym-875044"></a>

## UE::DataLink::ResolvePropertyView

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 76 · prototype

```
UE_API FPropertyView UE::DataLink::ResolvePropertyView(FStructView InBaseStructView,const FString & InPropertyPath,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0875.md#sym-874855)

Комментарий исходника

```
Sets the input data to match the current graph's inputs
@param InBaseStructView the base struct to start looking for the property path
@param InPropertyPath the property path to look for
@param OutError optional error message if property returns null
@return the resolved property view (property and memory ptr)
```

<a id="sym-875045"></a>

## UE::DataLink::SetInputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 83 · prototype

```
UE_API void UE::DataLink::SetInputData(UDataLinkGraph * InGraph,TArray<FDataLinkInputData> & OutInputData)
```

[Разбор связанной реализации](symbols-0875.md#sym-874856)

Комментарий исходника

```
Sets the input data to match the current graph's inputs
@param InGraph the data link graph to get the input pins to update from
@param OutInputData the input data to update
```

<a id="sym-875046"></a>

## UE::DataLink::StructViewToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkUtils.h, строка 86 · prototype

```
UE_API FString UE::DataLink::StructViewToDebugString(FConstStructView InDataView)
```

[Разбор связанной реализации](symbols-0875.md#sym-874858)

Комментарий исходника

```
Converts the given struct data view to a debug string
```

<a id="sym-875047"></a>

## IDataLinkSinkProvider::GetSinkObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/IDataLinkSinkProvider.h, строка 23 · prototype

```
const UDataLinkSinkObject * IDataLinkSinkProvider::GetSinkObject() const
```

Явное объявление · строки 23–23

```
23 Событие IDataLinkSinkProvider::GetSinkObject допускает переопределение в Blueprint. Нативная точка реализации — GetSinkObject_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-875048"></a>

## IDataLinkSinkProvider::GetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/IDataLinkSinkProvider.h, строка 25 · function

```
TSharedPtr<FDataLinkSink> IDataLinkSinkProvider::GetSink() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-875049"></a>

## UDataLinkConstant::SetStruct

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/DataLinkConstant.h, строка 16 · prototype

```
void UDataLinkConstant::SetStruct(const UScriptStruct * InStructType)
```

[Разбор связанной реализации](symbols-0875.md#sym-874859)

<a id="sym-875050"></a>

## UDataLinkConstant::OnFixupNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/DataLinkConstant.h, строка 21 · prototype

```
void UDataLinkConstant::OnFixupNode()
```

[Разбор связанной реализации](symbols-0875.md#sym-874860)

<a id="sym-875051"></a>

## UDataLinkConstant::OnBuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/DataLinkConstant.h, строка 22 · prototype

```
void UDataLinkConstant::OnBuildMetadata(FDataLinkNodeMetadata & Metadata) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874863)

<a id="sym-875052"></a>

## UDataLinkConstant::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/DataLinkConstant.h, строка 24 · prototype

```
void UDataLinkConstant::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874864)

<a id="sym-875053"></a>

## UDataLinkConstant::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/DataLinkConstant.h, строка 25 · prototype

```
EDataLinkExecutionReply UDataLinkConstant::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874865)

<a id="sym-875054"></a>

## UDataLinkScriptNode::Execute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 38 · prototype

```
void UDataLinkScriptNode::Execute(const UDataLinkNode * InNode,FDataLinkExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0875.md#sym-874866)

<a id="sym-875055"></a>

## UDataLinkScriptNode::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 40 · prototype

```
void UDataLinkScriptNode::Stop()
```

[Разбор связанной реализации](symbols-0875.md#sym-874867)

<a id="sym-875056"></a>

## UDataLinkScriptNode::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 43 · prototype

```
void UDataLinkScriptNode::OnExecute()
```

Явное объявление · строки 43–43

```
43 Объявляет событие UDataLinkScriptNode::OnExecute для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-875057"></a>

## UDataLinkScriptNode::OnStop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 46 · prototype

```
void UDataLinkScriptNode::OnStop()
```

Явное объявление · строки 46–46

```
46 Объявляет событие UDataLinkScriptNode::OnStop для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-875058"></a>

## UDataLinkScriptNode::Succeed

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 53 · prototype

```
bool UDataLinkScriptNode::Succeed(const FInstancedStruct & OutputData,bool bPersistExecution)
```

[Разбор связанной реализации](symbols-0875.md#sym-874868)

Комментарий исходника

```
Called to move to the next node to execute (or finish if last node) providing the output data as an instanced struct
Set Persist Execution to true so that the graph does not finish, but keeps pushing data.
```

<a id="sym-875059"></a>

## UDataLinkScriptNode::SucceedWildcard

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 57 · prototype

```
bool UDataLinkScriptNode::SucceedWildcard(int32 OutputData,bool bPersistExecution)
```

Комментарий исходника

```
Called to move to the next node to execute (or finish if last node) and providing the output data as a wildcard
```

<a id="sym-875060"></a>

## UDataLinkScriptNode::Fail

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 61 · prototype

```
void UDataLinkScriptNode::Fail()
```

[Разбор связанной реализации](symbols-0875.md#sym-874869)

Комментарий исходника

```
Called to fail execution
```

<a id="sym-875061"></a>

## UDataLinkScriptNode::GetInputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 65 · prototype

```
bool UDataLinkScriptNode::GetInputData(FInstancedStruct & InputData,FName InputName) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874870)

Комментарий исходника

```
Retrieves the input data as an Instanced Struct
```

<a id="sym-875062"></a>

## UDataLinkScriptNode::GetInputDataWildcard

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 69 · prototype

```
bool UDataLinkScriptNode::GetInputDataWildcard(int32 & InputData,FName InputName) const
```

Комментарий исходника

```
Retrieves the input data as a Wildcard
```

<a id="sym-875063"></a>

## UDataLinkScriptNode::GetWorld

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 73 · prototype

```
UWorld * UDataLinkScriptNode::GetWorld() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874871)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-875064"></a>

## UDataLinkScriptNode::GetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 77 · prototype

```
UObject * UDataLinkScriptNode::GetContextObject() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874872)

<a id="sym-875065"></a>

## UDataLinkScriptNode::DECLARE_FUNCTION

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 79 · prototype

```
UDataLinkScriptNode::DECLARE_FUNCTION(execSucceedWildcard)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-875066"></a>

## UDataLinkScriptNode::DECLARE_FUNCTION

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNode.h, строка 80 · prototype

```
UDataLinkScriptNode::DECLARE_FUNCTION(execGetInputDataWildcard)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-875067"></a>

## UDataLinkScriptNodeWrapper::UDataLinkScriptNodeWrapper

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 35 · prototype

```
UE_API UDataLinkScriptNodeWrapper::UDataLinkScriptNodeWrapper()
```

[Разбор связанной реализации](symbols-0875.md#sym-874875)

<a id="sym-875068"></a>

## UDataLinkScriptNodeWrapper::GetNodeClassPropertyName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 37 · function

```
FName UDataLinkScriptNodeWrapper::GetNodeClassPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDataLinkScriptNodeWrapper, NodeClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GET_MEMBER_NAME_CHECKED(UDataLinkScriptNodeWrapper, NodeClass)
```

<a id="sym-875069"></a>

## UDataLinkScriptNodeWrapper::SetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 42 · prototype

```
UE_API void UDataLinkScriptNodeWrapper::SetNodeClass(TSubclassOf<UDataLinkScriptNode> InNodeClass)
```

[Разбор связанной реализации](symbols-0875.md#sym-874876)

<a id="sym-875070"></a>

## UDataLinkScriptNodeWrapper::OnBuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 47 · prototype

```
UE_API void UDataLinkScriptNodeWrapper::OnBuildMetadata(FDataLinkNodeMetadata & Metadata) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874877)

<a id="sym-875071"></a>

## UDataLinkScriptNodeWrapper::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 49 · prototype

```
UE_API void UDataLinkScriptNodeWrapper::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874878)

<a id="sym-875072"></a>

## UDataLinkScriptNodeWrapper::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 50 · prototype

```
UE_API EDataLinkExecutionReply UDataLinkScriptNodeWrapper::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874879)

<a id="sym-875073"></a>

## UDataLinkScriptNodeWrapper::OnStop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 51 · prototype

```
UE_API void UDataLinkScriptNodeWrapper::OnStop(const FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874880)

<a id="sym-875074"></a>

## UDataLinkScriptNodeWrapper::GetDefaultNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/Script/DataLinkScriptNodeWrapper.h, строка 55 · prototype

```
UDataLinkScriptNode * UDataLinkScriptNodeWrapper::GetDefaultNode() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874881)

<a id="sym-875075"></a>

## UDataLinkNodeStringBuilder::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkNodeStringBuilder.h, строка 17 · prototype

```
void UDataLinkNodeStringBuilder::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874882)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875076"></a>

## UDataLinkNodeStringBuilder::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkNodeStringBuilder.h, строка 18 · prototype

```
EDataLinkExecutionReply UDataLinkNodeStringBuilder::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874883)

<a id="sym-875077"></a>

## UDataLinkNodeStringBuilder::PostEditChangeProperty

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkNodeStringBuilder.h, строка 23 · prototype

```
void UDataLinkNodeStringBuilder::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0875.md#sym-874884)

<a id="sym-875078"></a>

## UDataLinkReplaceString::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkReplaceString.h, строка 47 · prototype

```
UE_API void UDataLinkReplaceString::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874887)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875079"></a>

## UDataLinkReplaceString::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkReplaceString.h, строка 48 · prototype

```
UE_API EDataLinkExecutionReply UDataLinkReplaceString::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874888)

<a id="sym-875080"></a>

## FDataLinkStringBuilder::FDataLinkStringBuilder

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkStringBuilder.h, строка 35 · function

```
FDataLinkStringBuilder::FDataLinkStringBuilder(TConstArrayView<FString> InSegments,TConstArrayView<FDataLinkStringBuilderToken> InTokens)
```

AST · строки 35–39

```
36 Инициализирует — : Segments(InSegments) , Tokens(InTokens)
38 Пустое тело функции.
```

<a id="sym-875081"></a>

## FDataLinkStringBuilder::BuildString

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkStringBuilder.h, строка 41 · prototype

```
bool FDataLinkStringBuilder::BuildString(const FDataLinkInputDataViewer & InTokenValues,FString & InOutResult) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874890)

<a id="sym-875082"></a>

## FDataLinkStringBuilder::BuildInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkStringBuilder.h, строка 43 · prototype

```
void FDataLinkStringBuilder::BuildInputPins(FDataLinkPinBuilder & Inputs) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874893)

<a id="sym-875083"></a>

## FDataLinkStringBuilder::GatherTokens

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkStringBuilder.h, строка 45 · prototype

```
void FDataLinkStringBuilder::GatherTokens(TConstArrayView<FString> InSegments,TArray<FDataLinkStringBuilderToken> & OutTokens)
```

[Разбор связанной реализации](symbols-0875.md#sym-874894)

<a id="sym-875084"></a>

## FDataLinkStringBuilder::ForEachResolvedSegment

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/Nodes/String/DataLinkStringBuilder.h, строка 48 · prototype

```
void FDataLinkStringBuilder::ForEachResolvedSegment(const FDataLinkInputDataViewer & InTokenValues,TFunctionRef<void (FStringView InResolvedSegment)> InFunction) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874895)

<a id="sym-875085"></a>

## UDataLinkDataTableSource::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkDataTable/Private/DataLinkDataTableSource.cpp, строка 11 · function

```
void UDataLinkDataTableSource::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 11–20

```
13 Вызывает Super::OnBuildPins(Inputs, Outputs)
15 Вызывает Inputs.Add(UE::DataLinkDataTable::InputRow) .SetStruct<FDataTableRowHandle>()
19 Вызывает Outputs.Add(UE::DataLink::OutputDefault)
```

<a id="sym-875086"></a>

## UDataLinkDataTableSource::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkDataTable/Private/DataLinkDataTableSource.cpp, строка 22 · function

```
EDataLinkExecutionReply UDataLinkDataTableSource::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 22–52

```
24 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
26 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
27 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
29 Объявляет — const FDataTableRowHandle& RowHandle = InputDataViewer.Get<FDataTableRowHandle>(UE::DataLinkDataTable::InputRow);
30 Если (!RowHandle.DataTable)
32   Возвращает EDataLinkExecutionReply::Unhandled
35 Объявляет — const uint8* RowMemory = RowHandle.DataTable->FindRowUnchecked(RowHandle.RowName);
36 Если (!RowMemory)
38   Возвращает EDataLinkExecutionReply::Unhandled
42 Вызывает check(RowHandle.DataTable->RowStruct != nullptr)
44 Объявляет — const FStructView OutputDataView = OutputDataViewer.Find(UE::DataLink::OutputDefault, RowHandle.DataTable->RowStruct);
45 Если (!UE::DataLink::CopyDataView(OutputDataView, FConstStructView(RowHandle.DataTable->RowStruct, RowMemory)))
47   Возвращает EDataLinkExecutionReply::Unhandled
50 Вызывает InExecutor.Next(this)
51 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875087"></a>

## UDataLinkDataTableSource::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkDataTable/Public/DataLinkDataTableSource.h, строка 21 · prototype

```
void UDataLinkDataTableSource::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875085)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875088"></a>

## UDataLinkDataTableSource::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkDataTable/Public/DataLinkDataTableSource.h, строка 22 · prototype

```
EDataLinkExecutionReply UDataLinkDataTableSource::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875086)

<a id="sym-875089"></a>

## FDataLinkGraphAction_NewNativeNode::FDataLinkGraphAction_NewNativeNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.cpp, строка 7 · function

```
FDataLinkGraphAction_NewNativeNode::FDataLinkGraphAction_NewNativeNode(TSubclassOf<UDataLinkNode> InNodeClass,int32 InGrouping)
```

AST · строки 7–16

```
8 Инициализирует — : NodeClass(InNodeClass)
10 Записывает в Grouping значение InGrouping
12 Вызывает UpdateSearchData(InNodeClass->GetDisplayNameText() , InNodeClass->GetToolTipText() , FText::GetEmpty() , FText::GetEmpty())
```

<a id="sym-875090"></a>

## FDataLinkGraphAction_NewNativeNode::GetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.cpp, строка 18 · function

```
TSubclassOf<UDataLinkNode> FDataLinkGraphAction_NewNativeNode::GetNodeClass() const
```

AST · строки 18–21

```
20 Возвращает NodeClass
```

<a id="sym-875091"></a>

## FDataLinkGraphAction_NewNativeNode::ConfigureNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.cpp, строка 23 · function

```
void FDataLinkGraphAction_NewNativeNode::ConfigureNode(const FConfigContext & InContext) const
```

AST · строки 23–35

```
25 Если (!InContext.SourcePin || !InContext.TemplateNode)
27   Завершает вызов без значения
30 Если (UDataLinkConstant* ConstantNode = Cast<UDataLinkConstant>(InContext.TemplateNode))
32   Объявляет — const UScriptStruct* Struct = Cast<UScriptStruct>(InContext.SourcePin->PinType.PinSubCategoryObject);
33   Вызывает ConstantNode->SetStruct(Struct)
```

<a id="sym-875092"></a>

## FDataLinkGraphAction_NewNativeNode::FDataLinkGraphAction_NewNativeNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.h, строка 16 · prototype

```
FDataLinkGraphAction_NewNativeNode::FDataLinkGraphAction_NewNativeNode()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875093"></a>

## FDataLinkGraphAction_NewNativeNode::FDataLinkGraphAction_NewNativeNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.h, строка 18 · prototype

```
FDataLinkGraphAction_NewNativeNode::FDataLinkGraphAction_NewNativeNode(TSubclassOf<UDataLinkNode> InNodeClass,int32 InGrouping)
```

[Разбор связанной реализации](symbols-0876.md#sym-875089)

<a id="sym-875094"></a>

## FDataLinkGraphAction_NewNativeNode::GetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.h, строка 22 · prototype

```
TSubclassOf<UDataLinkNode> FDataLinkGraphAction_NewNativeNode::GetNodeClass() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875090)

Комментарий исходника

```
~ Begin FDataLinkGraphAction_NewNode
```

<a id="sym-875095"></a>

## FDataLinkGraphAction_NewNativeNode::ConfigureNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNativeNode.h, строка 23 · prototype

```
void FDataLinkGraphAction_NewNativeNode::ConfigureNode(const FConfigContext & InContext) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875091)

<a id="sym-875096"></a>

## FDataLinkGraphAction_NewNode::PerformAction

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNode.cpp, строка 12 · function

```
UEdGraphNode * FDataLinkGraphAction_NewNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 12–61

```
14 Если (!InParentGraph)
16   Возвращает nullptr
19 Объявляет — TSubclassOf<UDataLinkNode> TemplateNodeClass = GetNodeClass();
20 Если (!TemplateNodeClass)
22   Возвращает nullptr
25 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
27 Вызывает InParentGraph->Modify()
28 Если (InSourcePin)
30   Вызывает InSourcePin->Modify()
33 Объявляет — UDataLinkEdNode* EdNode = NewObject<UDataLinkEdNode>(InParentGraph);
34 Вызывает check(EdNode)
36 Вызывает EdNode->SetFlags(RF_Transactional)
38 Вызывает InParentGraph->AddNode(EdNode, /*bUserAction*/true, bInSelectNewNode)
40 Вызывает EdNode->CreateNewGuid()
41 Вызывает EdNode->PostPlacedNewNode()
42 Вызывает EdNode->AllocateDefaultPins()
43 Вызывает EdNode->SetTemplateNodeClass(TemplateNodeClass, /*bReconstructNode*/false)
46 Объявляет — FConfigContext ConfigContext;
47 Записывает в ConfigContext.SourcePin значение InSourcePin
48 Записывает в ConfigContext.TemplateNode значение EdNode->GetTemplateNode()
49 Вызывает ConfigureNode(ConfigContext)
52 Вызывает EdNode->ReconstructNode()
53 Вызывает EdNode->AutowireNewNode(InSourcePin)
55 Записывает в EdNode->NodePosX значение static_cast<int32>(InLocation.X)
56 Записывает в EdNode->NodePosY значение static_cast<int32>(InLocation.Y)
58 Вызывает EdNode->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
60 Возвращает EdNode
```

<a id="sym-875097"></a>

## FDataLinkGraphAction_NewNode::FDataLinkGraphAction_NewNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNode.h, строка 16 · prototype

```
FDataLinkGraphAction_NewNode::FDataLinkGraphAction_NewNode()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875098"></a>

## FDataLinkGraphAction_NewNode::GetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNode.h, строка 19 · function

```
TSubclassOf<UDataLinkNode> FDataLinkGraphAction_NewNode::GetNodeClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–22

```
21 Возвращает nullptr
```

<a id="sym-875099"></a>

## FDataLinkGraphAction_NewNode::ConfigureNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNode.h, строка 29 · function

```
void FDataLinkGraphAction_NewNode::ConfigureNode(const FConfigContext & InContext) const
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-875100"></a>

## FDataLinkGraphAction_NewNode::PerformAction

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewNode.h, строка 34 · prototype

```
UEdGraphNode * FDataLinkGraphAction_NewNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0876.md#sym-875096)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-875101"></a>

## FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.cpp, строка 13 · function

```
FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode(const FAssetData & InNodeAsset,int32 InGrouping)
```

AST · строки 13–33

```
14 Инициализирует — : NodeAsset(InNodeAsset)
16 Записывает в Grouping значение InGrouping
18 Объявляет — auto GetTag = [&InNodeAsset](FName InTagKey, const FText& InDefaultValue = FText::GetEmpty()) { FString TagValue; if (InNodeAsset.GetTagValue(InTagKey, TagValue)) { return FText::FromString(TagValue); } return InDefaultValue; };
28 Объявляет — const FText AssetNameText = FText::FromName(InNodeAsset.AssetName);
29 Вызывает UpdateSearchData(GetTag(FBlueprintTags::BlueprintDisplayName, AssetNameText) , GetTag(FBlueprintTags::BlueprintDescription) , GetTag(FBlueprintTags::BlueprintCategory, LOCTEXT("DefaultBlueprintCategory", "Script Nodes")) , FText::GetEmpty())
```

<a id="sym-875102"></a>

## FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode::__anon9f415df30102

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.cpp, строка 19 · function

```
FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode::__anon9f415df30102(FName InTagKey, const FText& InDefaultValue = FText::GetEmpty())
```

Лямбда AST · строки 19–26

```
18 Захват лямбды — [&InNodeAsset]
20 Объявляет — FString TagValue;
21 Если (InNodeAsset.GetTagValue(InTagKey, TagValue))
23   Возвращает FText::FromString(TagValue)
25 Возвращает InDefaultValue
```

<a id="sym-875103"></a>

## FDataLinkGraphAction_NewScriptNode::GetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.cpp, строка 35 · function

```
TSubclassOf<UDataLinkNode> FDataLinkGraphAction_NewScriptNode::GetNodeClass() const
```

Возвращает результат UDataLinkScriptNodeWrapper::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает UDataLinkScriptNodeWrapper::StaticClass()
```

<a id="sym-875104"></a>

## FDataLinkGraphAction_NewScriptNode::ConfigureNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.cpp, строка 40 · function

```
void FDataLinkGraphAction_NewScriptNode::ConfigureNode(const FConfigContext & InContext) const
```

AST · строки 40–46

```
42 Если (UDataLinkScriptNodeWrapper* ScriptNodeWrapper = Cast<UDataLinkScriptNodeWrapper>(InContext.TemplateNode))
44   Вызывает ScriptNodeWrapper->SetNodeClass(GetScriptNodeClass())
```

<a id="sym-875105"></a>

## FDataLinkGraphAction_NewScriptNode::GetScriptNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.cpp, строка 48 · function

```
TSubclassOf<UDataLinkScriptNode> FDataLinkGraphAction_NewScriptNode::GetScriptNodeClass() const
```

AST · строки 48–67

```
50 Объявляет — UObject* NodeObject = NodeAsset.GetAsset();
51 Если (!NodeObject)
53   Возвращает nullptr
56 Если (TSubclassOf<UDataLinkScriptNode> NodeClass = Cast<UClass>(NodeObject))
58   Возвращает NodeClass
61 Если (UBlueprint* Blueprint = Cast<UBlueprint>(NodeObject))
63   Возвращает Cast<UClass>(Blueprint->GeneratedClass)
66 Возвращает nullptr
```

<a id="sym-875106"></a>

## FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.h, строка 14 · prototype

```
FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875107"></a>

## FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.h, строка 16 · prototype

```
FDataLinkGraphAction_NewScriptNode::FDataLinkGraphAction_NewScriptNode(const FAssetData & InNodeAsset,int32 InGrouping)
```

[Разбор связанной реализации](symbols-0876.md#sym-875101)

<a id="sym-875108"></a>

## FDataLinkGraphAction_NewScriptNode::GetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.h, строка 20 · prototype

```
TSubclassOf<UDataLinkNode> FDataLinkGraphAction_NewScriptNode::GetNodeClass() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875103)

Комментарий исходника

```
~ Begin FDataLinkGraphAction_NewNode
```

<a id="sym-875109"></a>

## FDataLinkGraphAction_NewScriptNode::ConfigureNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.h, строка 21 · prototype

```
void FDataLinkGraphAction_NewScriptNode::ConfigureNode(const FConfigContext & InContext) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875104)

<a id="sym-875110"></a>

## FDataLinkGraphAction_NewScriptNode::GetScriptNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Actions/DataLinkGraphAction_NewScriptNode.h, строка 25 · prototype

```
TSubclassOf<UDataLinkScriptNode> FDataLinkGraphAction_NewScriptNode::GetScriptNodeClass() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875105)

<a id="sym-875111"></a>

## UK2Node_AsyncDataLinkRequest::UK2Node_AsyncDataLinkRequest

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 6 · function

```
UK2Node_AsyncDataLinkRequest::UK2Node_AsyncDataLinkRequest()
```

AST с фрагментами · строки 6–13

```
8 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ProxyFactoryFunctionName = GET_FUNCTION_NAME_CHECKED(UDataLinkRequestProxy, CreateRequestProxy);
10 Записывает в ProxyFactoryClass значение UDataLinkRequestProxy::StaticClass()
11 Записывает в ProxyClass значение UDataLinkRequestProxy::StaticClass()
12 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-875112"></a>

## UK2Node_AsyncDataLinkRequest::GetDataLinkInstancePin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 15 · function

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetDataLinkInstancePin() const
```

AST · строки 15–18

```
17 Возвращает FindPinChecked(TEXT("InDataLinkInstance"), EGPD_Input)
```

<a id="sym-875113"></a>

## UK2Node_AsyncDataLinkRequest::GetExecutionContextPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 20 · function

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetExecutionContextPin() const
```

AST · строки 20–23

```
22 Возвращает FindPinChecked(TEXT("InExecutionContext"), EGPD_Input)
```

<a id="sym-875114"></a>

## UK2Node_AsyncDataLinkRequest::GetDataLinkSinkProviderPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 25 · function

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetDataLinkSinkProviderPin() const
```

AST · строки 25–28

```
27 Возвращает FindPinChecked(TEXT("InDataLinkSinkProvider"), EGPD_Input)
```

<a id="sym-875115"></a>

## UK2Node_AsyncDataLinkRequest::GetOutputDataPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 30 · function

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetOutputDataPin() const
```

AST · строки 30–33

```
32 Возвращает FindPinChecked(TEXT("OutputData"), EGPD_Output)
```

<a id="sym-875116"></a>

## UK2Node_AsyncDataLinkRequest::GetExecutionResultPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 35 · function

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetExecutionResultPin() const
```

AST · строки 35–38

```
37 Возвращает FindPinChecked(TEXT("ExecutionResult"), EGPD_Output)
```

<a id="sym-875117"></a>

## UK2Node_AsyncDataLinkRequest::GetOnOutputDataPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 40 · function

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetOnOutputDataPin() const
```

AST · строки 40–43

```
42 Возвращает FindPinChecked(TEXT("OnOutputData"), EGPD_Output)
```

<a id="sym-875118"></a>

## UK2Node_AsyncDataLinkRequest::GetMenuActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.cpp, строка 45 · function

```
void UK2Node_AsyncDataLinkRequest::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-875119"></a>

## UK2Node_AsyncDataLinkRequest::UK2Node_AsyncDataLinkRequest

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 14 · prototype

```
UK2Node_AsyncDataLinkRequest::UK2Node_AsyncDataLinkRequest()
```

[Разбор связанной реализации](symbols-0876.md#sym-875111)

<a id="sym-875120"></a>

## UK2Node_AsyncDataLinkRequest::GetDataLinkInstancePin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 16 · prototype

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetDataLinkInstancePin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875112)

<a id="sym-875121"></a>

## UK2Node_AsyncDataLinkRequest::GetExecutionContextPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 17 · prototype

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetExecutionContextPin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875113)

<a id="sym-875122"></a>

## UK2Node_AsyncDataLinkRequest::GetDataLinkSinkProviderPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 18 · prototype

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetDataLinkSinkProviderPin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875114)

<a id="sym-875123"></a>

## UK2Node_AsyncDataLinkRequest::GetOutputDataPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 19 · prototype

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetOutputDataPin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875115)

<a id="sym-875124"></a>

## UK2Node_AsyncDataLinkRequest::GetExecutionResultPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 20 · prototype

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetExecutionResultPin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875116)

<a id="sym-875125"></a>

## UK2Node_AsyncDataLinkRequest::GetOnOutputDataPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 21 · prototype

```
UEdGraphPin * UK2Node_AsyncDataLinkRequest::GetOnOutputDataPin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875117)

<a id="sym-875126"></a>

## UK2Node_AsyncDataLinkRequest::GetMenuActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_AsyncDataLinkRequest.h, строка 25 · prototype

```
void UK2Node_AsyncDataLinkRequest::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875118)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-875127"></a>

## UK2Node_DataLinkRequest::AllocateDefaultPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 24 · function

```
void UK2Node_DataLinkRequest::AllocateDefaultPins()
```

AST · строки 24–71

```
26 Вызывает Super::AllocateDefaultPins()
29 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
32 Объявляет — UEdGraphPin* const ThenPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
33 Записывает в ThenPin->PinToolTip значение TEXT("For execution that needs to happen immediately without waiting for a response.")
36 Объявляет — UEdGraphPin* const SuccessPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PN_Success);
37 Записывает в SuccessPin->PinFriendlyName значение LOCTEXT("SuccessPinLabel", "Output Data")
38 Записывает в SuccessPin->PinToolTip значение TEXT("Called when the execution received and processed data successfully")
41 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FInstancedStruct::StaticStruct(), UDataLinkEdNode::PN_Output)
44 Объявляет — UEdGraphPin* const FailurePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PN_Failure);
45 Записывает в FailurePin->PinFriendlyName значение LOCTEXT("FailurePinLabel", "Data Link Failed")
46 Записывает в FailurePin->PinToolTip значение TEXT("Called when the execution failed and no data will be received")
49 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FDataLinkInstance::StaticStruct(), PN_DataLinkInstance)
52 Если (UEdGraphPin* ExecutionContextPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UObject::StaticClass(), PN_ExecutionContext))
55   Записывает в ExecutionContextPin->bDefaultValueIsIgnored значение true
56   Записывает в ExecutionContextPin->bAdvancedView значение true
60 Если (UEdGraphPin* SinkProviderPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Interface, UDataLinkSinkProvider::StaticClass(), PN_DataLinkSinkProvider))
63   Записывает в SinkProviderPin->bDefaultValueIsIgnored значение true
64   Записывает в SinkProviderPin->bAdvancedView значение true
67 Если (AdvancedPinDisplay == ENodeAdvancedPins::NoPins)
69   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
```

<a id="sym-875128"></a>

## UK2Node_DataLinkRequest::IsCompatibleWithGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 73 · function

```
bool UK2Node_DataLinkRequest::IsCompatibleWithGraph(const UEdGraph * InTargetGraph) const
```

AST · строки 73–83

```
75 Объявляет — const UEdGraphSchema* Schema = InTargetGraph->GetSchema();
76 Если (!Schema)
78   Возвращает false
81 Объявляет — const EGraphType GraphType = Schema->GetGraphType(InTargetGraph);
82 Возвращает (GraphType == GT_Ubergraph || GraphType == GT_Macro) && Super::IsCompatibleWithGraph(InTargetGraph)
```

<a id="sym-875129"></a>

## UK2Node_DataLinkRequest::GetNodeTitle

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 85 · function

```
FText UK2Node_DataLinkRequest::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Execute Data Link". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает LOCTEXT("NodeTitle", "Execute Data Link")
```

<a id="sym-875130"></a>

## UK2Node_DataLinkRequest::IsDeprecated

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 90 · function

```
bool UK2Node_DataLinkRequest::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-875131"></a>

## UK2Node_DataLinkRequest::GetDeprecationResponse

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 95 · function

```
FEdGraphNodeDeprecationResponse UK2Node_DataLinkRequest::GetDeprecationResponse(EEdGraphNodeDeprecationType InDeprecationType) const
```

AST · строки 95–105

```
97 Если (InDeprecationType == EEdGraphNodeDeprecationType::NodeTypeIsDeprecated)
99   Объявляет — FEdGraphNodeDeprecationResponse Response;
100   Записывает в Response.MessageType значение EEdGraphNodeDeprecationMessageType::Warning
101   Записывает в Response.MessageText значение LOCTEXT("NodeDeprecated_Warning", "@@ is deprecated. Prefer creating a Data Link Executor Object and using that instead.")
102   Возвращает Response
104 Возвращает Super::GetDeprecationResponse(InDeprecationType)
```

<a id="sym-875132"></a>

## UK2Node_DataLinkRequest::ExpandNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 107 · function

```
void UK2Node_DataLinkRequest::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 107–145

```
109 Объявляет — UK2Node_AsyncDataLinkRequest* AsyncRequestNode = InCompilerContext.SpawnIntermediateNode<UK2Node_AsyncDataLinkRequest>(this, InSourceGraph);
110 Вызывает AsyncRequestNode->AllocateDefaultPins()
112 Вызывает InCompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *AsyncRequestNode->GetExecPin())
113 Вызывает InCompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *AsyncRequestNode->GetThenPin())
114 Вызывает InCompilerContext.MovePinLinksToIntermediate(*FindPinChecked(PN_DataLinkInstance, EGPD_Input), *AsyncRequestNode->GetDataLinkInstancePin())
115 Вызывает InCompilerContext.MovePinLinksToIntermediate(*FindPinChecked(PN_ExecutionContext, EGPD_Input), *AsyncRequestNode->GetExecutionContextPin())
116 Вызывает InCompilerContext.MovePinLinksToIntermediate(*FindPinChecked(PN_DataLinkSinkProvider, EGPD_Input), *AsyncRequestNode->GetDataLinkSinkProviderPin())
117 Вызывает InCompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UDataLinkEdNode::PN_Output, EGPD_Output), *AsyncRequestNode->GetOutputDataPin())
119 Объявляет — UEnum* const ResultEnum = StaticEnum<EDataLinkExecutionResult>();
121 Объявляет — UK2Node_SwitchEnum* SwitchNode = InCompilerContext.SpawnIntermediateNode<UK2Node_SwitchEnum>(this, InSourceGraph);
122 Записывает в SwitchNode->Enum значение ResultEnum
123 Вызывает SwitchNode->AllocateDefaultPins()
127 Объявляет — UEdGraphPin* OnOutputDataPin = AsyncRequestNode->GetOnOutputDataPin();
128 Объявляет — UEdGraphPin* ExecutionResultPin = AsyncRequestNode->GetExecutionResultPin();
129 Вызывает check(OnOutputDataPin && ExecutionResultPin)
131 Вызывает OnOutputDataPin->MakeLinkTo(SwitchNode->GetExecPin())
132 Вызывает ExecutionResultPin->MakeLinkTo(SwitchNode->GetSelectionPin())
137 Объявляет — UEdGraphPin* SuccessOutputPin = SwitchNode->FindPinChecked(ResultEnum->GetNameStringByValue(static_cast<uint64>(EDataLinkExecutionResult::Succeeded)), EGPD_Output);
138 Объявляет — UEdGraphPin* FailureOutputPin = SwitchNode->FindPinChecked(ResultEnum->GetNameStringByValue(static_cast<uint64>(EDataLinkExecutionResult::Failed)), EGPD_Output);
140 Вызывает InCompilerContext.MovePinLinksToIntermediate(*FindPinChecked(PN_Success), *SuccessOutputPin)
141 Вызывает InCompilerContext.MovePinLinksToIntermediate(*FindPinChecked(PN_Failure), *FailureOutputPin)
144 Вызывает BreakAllNodeLinks()
```

<a id="sym-875133"></a>

## UK2Node_DataLinkRequest::GetCornerIcon

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 147 · function

```
FName UK2Node_DataLinkRequest::GetCornerIcon() const
```

Возвращает результат TEXT с аргументами "Graph.Latent.LatentIcon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает TEXT("Graph.Latent.LatentIcon")
```

<a id="sym-875134"></a>

## UK2Node_DataLinkRequest::GetMenuActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 152 · function

```
void UK2Node_DataLinkRequest::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 152–162

```
154 Объявляет — UClass* ActionKey = GetClass();
156 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
158   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(ActionKey);
159   Вызывает checkf(NodeSpawner, TEXT("Node spawner failed to create a valid Node"))
160   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-875135"></a>

## UK2Node_DataLinkRequest::GetMenuCategory

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Blueprint/K2Node_DataLinkRequest.cpp, строка 164 · function

```
FText UK2Node_DataLinkRequest::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "MenuCategory", "Data Link". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LOCTEXT("MenuCategory", "Data Link")
```

<a id="sym-875136"></a>

## UDataLinkEdGraph::UDataLinkEdGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 7 · function

```
UDataLinkEdGraph::UDataLinkEdGraph()
```

AST · строки 7–10

```
9 Записывает в OnGraphCompiledHandle значение UDataLinkGraph::OnGraphCompiled().AddUObject(this, &UDataLinkEdGraph::OnGraphCompiled)
```

<a id="sym-875137"></a>

## UDataLinkEdGraph::FindOutputNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 12 · function

```
UDataLinkEdOutputNode * UDataLinkEdGraph::FindOutputNode() const
```

AST · строки 12–20

```
14 Объявляет — UDataLinkEdOutputNode* OutputNode;
15 Если (Nodes.FindItemByClass(&OutputNode))
17   Возвращает OutputNode
19 Возвращает nullptr
```

<a id="sym-875138"></a>

## UDataLinkEdGraph::InitializeNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 22 · function

```
void UDataLinkEdGraph::InitializeNodes()
```

AST · строки 22–32

```
24 Перебор — for (UEdGraphNode* Node : Nodes)
26   Если (UDataLinkEdNode* DataLinkEdNode = Cast<UDataLinkEdNode>(Node))
28     Вызывает DataLinkEdNode->UpdateMetadata()
29     Вызывает DataLinkEdNode->RefreshPins()
```

<a id="sym-875139"></a>

## UDataLinkEdGraph::BeginDestroy

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 34 · function

```
void UDataLinkEdGraph::BeginDestroy()
```

AST · строки 34–40

```
36 Вызывает Super::BeginDestroy()
38 Вызывает UDataLinkGraph::OnGraphCompiled().Remove(OnGraphCompiledHandle)
39 Вызывает OnGraphCompiledHandle.Reset()
```

<a id="sym-875140"></a>

## UDataLinkEdGraph::IsEditorOnly

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 42 · function

```
bool UDataLinkEdGraph::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-875141"></a>

## UDataLinkEdGraph::DirtyGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 47 · function

```
void UDataLinkEdGraph::DirtyGraph()
```

AST · строки 47–55

```
51 Если (ChangeId == LastCompiledChangeId)
53   Записывает в ChangeId значение FGuid::NewGuid()
```

<a id="sym-875142"></a>

## UDataLinkEdGraph::IsCompiledGraphUpToDate

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 57 · function

```
bool UDataLinkEdGraph::IsCompiledGraphUpToDate() const
```

Результат определяет оператор == для левого операнда ChangeId и правого операнда LastCompiledChangeId.

AST · строки 57–60

```
59 Возвращает ChangeId == LastCompiledChangeId
```

<a id="sym-875143"></a>

## UDataLinkEdGraph::OnGraphCompiled

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraph.cpp, строка 62 · function

```
void UDataLinkEdGraph::OnGraphCompiled(UDataLinkGraph * InCompiledGraph)
```

AST · строки 62–68

```
64 Если (InCompiledGraph && InCompiledGraph->GetEdGraph() == this)
66   Записывает в LastCompiledChangeId значение ChangeId
```

<a id="sym-875144"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLinkEdGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-875145"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLinkEdGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-875146"></a>

## UE::DataLinkEdGraph::Private::AddAction

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 28 · function

```
TSharedRef<InActionType> UE::DataLinkEdGraph::Private::AddAction(FGraphContextMenuBuilder & InContextMenuBuilder,const FString & InCategory,InArgTypes &&...InArgs)
```

AST · строки 28–34

```
30 Объявляет — TSharedRef<InActionType> Action = MakeShared<InActionType>(Forward<InArgTypes>(InArgs)...);
31 Вызывает Action->CosmeticUpdateRootCategory(FText::FromString(InCategory))
32 Вызывает InContextMenuBuilder.AddAction(Action)
33 Возвращает Action
```

<a id="sym-875147"></a>

## UDataLinkEdGraphSchema::IsConnectionLooping

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 37 · function

```
bool UDataLinkEdGraphSchema::IsConnectionLooping(const UEdGraphPin * InInputPin,const UEdGraphPin * InOutputPin) const
```

AST · строки 37–69

```
40 Объявляет — TArray<const UEdGraphNode*, TInlineAllocator<1>> NodesToCheck = { InInputPin->GetOwningNode() };
42 Объявляет — const UEdGraphNode* OutputNode = InOutputPin->GetOwningNode();
46 Цикл с условием — while (!NodesToCheck.IsEmpty())
48   Если (const UEdGraphNode* Node = NodesToCheck.Pop(EAllowShrinking::No))
50     Если (Node == OutputNode)
53       Возвращает true
56     Перебор — for (const UEdGraphPin* Pin : Node->Pins)
58       Если (Pin && Pin->Direction == EGPD_Output)
60         Перебор — for (const UEdGraphPin* LinkedPin : Pin->LinkedTo)
62           Вызывает NodesToCheck.AddUnique(LinkedPin->GetOwningNode())
68 Возвращает false
```

<a id="sym-875148"></a>

## UDataLinkEdGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 71 · function

```
void UDataLinkEdGraphSchema::CreateDefaultNodesForGraph(UEdGraph & InGraph) const
```

AST · строки 71–78

```
73 Объявляет — FGraphNodeCreator<UDataLinkEdOutputNode> NodeCreator(InGraph);
74 Объявляет — UDataLinkEdOutputNode* OutputNode = NodeCreator.CreateNode();
75 Вызывает NodeCreator.Finalize()
77 Вызывает SetNodeMetaData(OutputNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-875149"></a>

## UDataLinkEdGraphSchema::ArePinsCompatible

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 80 · function

```
bool UDataLinkEdGraphSchema::ArePinsCompatible(const UEdGraphPin * InPinA,const UEdGraphPin * InPinB,const UClass * InCallingContext,bool bInIgnoreArray) const
```

AST · строки 80–99

```
82 Если (!InPinA || !InPinB)
84   Возвращает false
87 Объявляет — auto IsDirectionCompatible = [](const UEdGraphPin* InPinA, const UEdGraphPin* InPinB) { return InPinA->Direction == EGPD_Input && InPinB->Direction == EGPD_Output; };
92 Если (!IsDirectionCompatible(InPinA, InPinB) && !IsDirectionCompatible(InPinB, InPinA))
94   Возвращает false
97 Возвращает InPinA->PinType.PinCategory == InPinB->PinType.PinCategory && InPinA->PinType.PinSubCategoryObject == InPinB->PinType.PinSubCategoryObject
```

<a id="sym-875150"></a>

## UDataLinkEdGraphSchema::ArePinsCompatible::__anon2ee5b68b0102

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 88 · function

```
UDataLinkEdGraphSchema::ArePinsCompatible::__anon2ee5b68b0102(const UEdGraphPin* InPinA, const UEdGraphPin* InPinB)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — []
89 Возвращает InPinA->Direction == EGPD_Input && InPinB->Direction == EGPD_Output
```

<a id="sym-875151"></a>

## UDataLinkEdGraphSchema::GetGraphContextActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 101 · function

```
void UDataLinkEdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

AST · строки 101–148

```
103 Объявляет — using namespace UE::DataLinkEdGraph;
105 Объявляет — constexpr int32 Grouping = 0;
107 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
109 Объявляет — const FName MD_Category = TEXT("Category");
113 Объявляет — const TMultiMap<FName, FString> TagValues = { { FBlueprintTags::NativeParentClassPath, FObjectPropertyBase::GetExportPath(UDataLinkScriptNode::StaticClass()) }, };
118 Объявляет — TArray<FAssetData> ScriptNodeAssets;
119 Вызывает AssetRegistry.GetAssetsByTagValues(TagValues, ScriptNodeAssets)
121 Перебор — for (const FAssetData& ScriptNodeAsset : ScriptNodeAssets)
123   Вызывает Private::AddAction<FDataLinkGraphAction_NewScriptNode>(InContextMenuBuilder , ScriptNodeAsset.GetTagValueRef<FString>(MD_Category) , ScriptNodeAsset , Grouping)
130 Объявляет — const FName MD_Hidden = TEXT("Hidden");
133 Перебор — for (UClass* Class : TObjectRange<UClass>())
135   Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated) || Class->HasMetaData(MD_Hidden))
137     Переходит к следующей итерации — continue;
140   Если (Class->HasAllClassFlags(CLASS_Native) && Class->IsChildOf<UDataLinkNode>())
142     Вызывает Private::AddAction<FDataLinkGraphAction_NewNativeNode>(InContextMenuBuilder , Class->GetMetaData(MD_Category) , TSubclassOf<UDataLinkNode>(Class) , Grouping)
```

<a id="sym-875152"></a>

## UDataLinkEdGraphSchema::GetContextMenuActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 150 · function

```
void UDataLinkEdGraphSchema::GetContextMenuActions(UToolMenu * InMenu,UGraphNodeContextMenuContext * InContext) const
```

Передаёт управление Super::GetContextMenuActions с аргументами InMenu, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Super::GetContextMenuActions(InMenu, InContext)
```

<a id="sym-875153"></a>

## UDataLinkEdGraphSchema::CanCreateConnection

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 155 · function

```
const FPinConnectionResponse UDataLinkEdGraphSchema::CanCreateConnection(const UEdGraphPin * InSourcePin,const UEdGraphPin * InTargetPin) const
```

AST · строки 155–202

```
158 Если (InSourcePin->GetOwningNode() == InTargetPin->GetOwningNode())
160   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
164 Если (InSourcePin->PinType.PinCategory != InTargetPin->PinType.PinCategory)
166   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("IncompatibleCategories", "Pin Types are not Compatible"))
170 Объявляет — const UEdGraphPin* InputPin = nullptr;
171 Объявляет — const UEdGraphPin* OutputPin = nullptr;
173 Если (!CategorizePinsByDirection(InSourcePin, InTargetPin, InputPin, OutputPin))
175   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("IncompatibleDirections", "Directions are not compatible"))
178 Если (IsConnectionLooping(InputPin, OutputPin))
180   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop", "Connection would cause loop"))
183 Объявляет — const bool bHasSourcePinLinks = !InSourcePin->LinkedTo.IsEmpty();
184 Объявляет — const bool bHasTargetPinLinks = !InTargetPin->LinkedTo.IsEmpty();
186 Если (bHasSourcePinLinks && bHasTargetPinLinks)
188   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, LOCTEXT("ConnectionReplaceAB", "Replace existing connections"))
191 Если (bHasSourcePinLinks)
193   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("ConnectionReplaceA", "Replace existing connections"))
196 Если (bHasTargetPinLinks)
198   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, LOCTEXT("ConnectionReplaceB", "Replace existing connections"))
201 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-875154"></a>

## UDataLinkEdGraphSchema::GetPinTypeColor

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 204 · function

```
FLinearColor UDataLinkEdGraphSchema::GetPinTypeColor(const FEdGraphPinType & InPinType) const
```

AST · строки 204–211

```
206 Если (InPinType.PinCategory == PC_Data)
208   Возвращает UDataLinkEdGraphSchema::PCC_Data
210 Возвращает Super::GetPinTypeColor(InPinType)
```

<a id="sym-875155"></a>

## UDataLinkEdGraphSchema::GetGraphDisplayInformation

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/DataLinkEdGraphSchema.cpp, строка 213 · function

```
void UDataLinkEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & InGraph,FGraphDisplayInfo & OutDisplayInfo) const
```

AST · строки 213–218

```
215 Записывает в OutDisplayInfo.PlainName значение FText::FromName(InGraph.GetFName())
216 Записывает в OutDisplayInfo.DisplayName значение OutDisplayInfo.PlainName
217 Записывает в OutDisplayInfo.Tooltip значение LOCTEXT("GraphTooltip", "Graph used to determine how data is linked and flows from a source")
```

<a id="sym-875156"></a>

## UE::DataLinkEdGraph::Private::IsMatchingPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 17 · function

```
bool UE::DataLinkEdGraph::Private::IsMatchingPin(TNotNull<const UEdGraphPin * > InPin,const FDataLinkPin & InDataLinkPin)
```

AST · строки 17–22

```
19 Возвращает InPin->PinName == InDataLinkPin.Name && InPin->PinType.PinCategory == UDataLinkEdGraphSchema::PC_Data && InPin->PinType.PinSubCategoryObject == InDataLinkPin.Struct
```

<a id="sym-875157"></a>

## UE::DataLinkEdGraph::Private::FindLinkedNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 24 · function

```
bool UE::DataLinkEdGraph::Private::FindLinkedNode(const UEdGraphPin * InPin,const UDataLinkEdNode * & OutLinkedNode,const UEdGraphPin * & OutLinkedPin)
```

AST · строки 24–44

```
26 Если (!InPin || InPin->LinkedTo.IsEmpty())
28   Возвращает false
31 Объявляет — UEdGraphPin* LinkedPin = InPin->LinkedTo[0];
32 Если (!LinkedPin)
34   Возвращает false
37 Если (const UDataLinkEdNode* EdNode = Cast<UDataLinkEdNode>(LinkedPin->GetOwningNode()))
39   Записывает в OutLinkedNode значение EdNode
40   Записывает в OutLinkedPin значение LinkedPin
41   Возвращает true
43 Возвращает false
```

<a id="sym-875158"></a>

## UE::DataLinkEdGraph::Private::GetDataPinCount

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 46 · function

```
int32 UE::DataLinkEdGraph::Private::GetDataPinCount(const UDataLinkEdNode & InEdNode)
```

AST · строки 46–57

```
48 Объявляет — int32 DataPinCount = 0;
49 Перебор — for (UEdGraphPin* Pin : InEdNode.Pins)
51   Если (Pin && Pin->PinType.PinCategory == UDataLinkEdGraphSchema::PC_Data)
53     Операция — ++DataPinCount
56 Возвращает DataPinCount
```

<a id="sym-875159"></a>

## UDataLinkEdNode::SetTemplateNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 60 · function

```
void UDataLinkEdNode::SetTemplateNodeClass(TSubclassOf<UDataLinkNode> InNodeClass,bool bInReconstructNode)
```

AST · строки 60–72

```
62 Объявляет — UObject* Node = TemplateNode;
63 Если (UE::DataLink::ReplaceObject(Node, this, InNodeClass))
65   Записывает в TemplateNode значение Cast<UDataLinkNode>(Node)
67   Если (bInReconstructNode)
69     Вызывает ReconstructNode()
```

<a id="sym-875160"></a>

## UDataLinkEdNode::ForEachPinConnection

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 74 · function

```
void UDataLinkEdNode::ForEachPinConnection(TFunctionRef<void (const UEdGraphPin &,const UDataLinkEdNode &,const UEdGraphPin &)> InFunction) const
```

AST · строки 74–86

```
76 Перебор — for (const UEdGraphPin* Pin : Pins)
78   Объявляет — const UDataLinkEdNode* LinkedNode;
79   Объявляет — const UEdGraphPin* LinkedPin;
81   Если (UE::DataLinkEdGraph::Private::FindLinkedNode(Pin, LinkedNode, LinkedPin))
83     Вызывает InFunction(*Pin, *LinkedNode, *LinkedPin)
```

<a id="sym-875161"></a>

## UDataLinkEdNode::RequiresPinRecreation

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 88 · function

```
bool UDataLinkEdNode::RequiresPinRecreation() const
```

AST · строки 88–123

```
90 Объявляет — const int32 DataPinCount = UE::DataLinkEdGraph::Private::GetDataPinCount(*this);
91 Если (!TemplateNode)
94   Возвращает DataPinCount != 0
97 Объявляет — TArray<FDataLinkPin> InputPins;
98 Объявляет — TArray<FDataLinkPin> OutputPins;
99 Вызывает TemplateNode->BuildPins(InputPins, OutputPins)
102 Если (DataPinCount != InputPins.Num() + OutputPins.Num())
104   Возвращает true
107 Объявляет — auto HasMismatchingPin = [This=this](TConstArrayView<FDataLinkPin> InTemplatePins, EEdGraphPinDirection InDirection) { for (const FDataLinkPin& TemplatePin : InTemplatePins) { const UEdGraphPin* const FoundPin = This->FindPin(TemplatePin.Name, InDirection); // Require pin recreation if there's no found pin for the template data link pin or if it mismatches from it if (!FoundPin || !UE::DataLinkEdGraph::Private::IsMatchingPin(FoundPin, TemplatePin)) { return true; } } return false; };
122 Возвращает HasMismatchingPin(InputPins, EGPD_Input) || HasMismatchingPin(OutputPins, EGPD_Output)
```

<a id="sym-875162"></a>

## UDataLinkEdNode::RequiresPinRecreation::__anond0226f760102

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 108 · function

```
UDataLinkEdNode::RequiresPinRecreation::__anond0226f760102(TConstArrayView<FDataLinkPin> InTemplatePins, EEdGraphPinDirection InDirection)
```

Лямбда AST · строки 108–120

```
107 Захват лямбды — [This=this]
109 Перебор — for (const FDataLinkPin& TemplatePin : InTemplatePins)
111   Объявляет — const UEdGraphPin* const FoundPin = This->FindPin(TemplatePin.Name, InDirection);
114   Если (!FoundPin || !UE::DataLinkEdGraph::Private::IsMatchingPin(FoundPin, TemplatePin))
116     Возвращает true
119 Возвращает false
```

<a id="sym-875163"></a>

## UDataLinkEdNode::AutowireNewNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 125 · function

```
void UDataLinkEdNode::AutowireNewNode(UEdGraphPin * InFromPin)
```

AST · строки 125–168

```
127 Если (!InFromPin)
129   Завершает вызов без значения
132 Объявляет — const UEdGraphSchema* const Schema = GetSchema();
133 Если (!Schema)
135   Завершает вызов без значения
138 Объявляет — UEdGraphPin* TargetPin = nullptr;
141 Перебор — for (UEdGraphPin* Pin : ReverseIterate(Pins))
143   Если (Pin && Schema->ArePinsCompatible(Pin, InFromPin))
145     Записывает в TargetPin значение Pin
148     Если (Pin->PinName == InFromPin->PinName)
150       Выходит из ближайшего цикла или switch — break;
155 Если (!TargetPin)
157   Завершает вызов без значения
160 Если (Schema->TryCreateConnection(InFromPin, TargetPin))
162   Вызывает InFromPin->GetOwningNode()->NodeConnectionListChanged()
164 Иначе
164   Если (Schema->TryCreateConnection(TargetPin, InFromPin))
166     Вызывает NodeConnectionListChanged()
```

<a id="sym-875164"></a>

## UDataLinkEdNode::ReconstructNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 170 · function

```
void UDataLinkEdNode::ReconstructNode()
```

AST · строки 170–175

```
172 Вызывает Super::ReconstructNode()
173 Вызывает UpdateMetadata()
174 Вызывает RefreshPins()
```

<a id="sym-875165"></a>

## UDataLinkEdNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 177 · function

```
bool UDataLinkEdNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

AST · строки 177–180

```
179 Возвращает InSchema && InSchema->IsA<UDataLinkEdGraphSchema>()
```

<a id="sym-875166"></a>

## UDataLinkEdNode::GetNodeTitle

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 182 · function

```
FText UDataLinkEdNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

Возвращает результат NodeMetadata.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает NodeMetadata.GetDisplayName()
```

<a id="sym-875167"></a>

## UDataLinkEdNode::GetTooltipText

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 187 · function

```
FText UDataLinkEdNode::GetTooltipText() const
```

Возвращает результат NodeMetadata.GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает NodeMetadata.GetTooltipText()
```

<a id="sym-875168"></a>

## UDataLinkEdNode::PinConnectionListChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 192 · function

```
void UDataLinkEdNode::PinConnectionListChanged(UEdGraphPin * InPin)
```

AST · строки 192–196

```
194 Вызывает Super::PinConnectionListChanged(InPin)
195 Вызывает NotifyNodeChanged()
```

<a id="sym-875169"></a>

## UDataLinkEdNode::PostLoad

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 198 · function

```
void UDataLinkEdNode::PostLoad()
```

AST · строки 198–202

```
200 Вызывает Super::PostLoad()
201 Вызывает UpdateMetadata()
```

<a id="sym-875170"></a>

## UDataLinkEdNode::PostEditUndo

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 204 · function

```
void UDataLinkEdNode::PostEditUndo()
```

AST · строки 204–209

```
206 Вызывает Super::PostEditUndo()
207 Вызывает UpdateMetadata()
208 Вызывает NotifyNodeChanged()
```

<a id="sym-875171"></a>

## UDataLinkEdNode::PostEditChangeChainProperty

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 211 · function

```
void UDataLinkEdNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 211–227

```
213 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
216 Перебор — for (FProperty* Property : InPropertyChangedEvent.PropertyChain)
218   Если (Property && Property->HasMetaData(UDataLinkEdNode::MD_InvalidatesNode))
220     Вызывает UpdateMetadata()
221     Вызывает RefreshPins()
222     Выходит из ближайшего цикла или switch — break;
226 Вызывает NotifyNodeChanged()
```

<a id="sym-875172"></a>

## UDataLinkEdNode::UpdateMetadata

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 229 · function

```
void UDataLinkEdNode::UpdateMetadata()
```

AST · строки 229–243

```
231 Записывает в NodeMetadata значение FDataLinkNodeMetadata()
233 Если (TemplateNode)
235   Вызывает TemplateNode->BuildMetadata(NodeMetadata)
237 Иначе
239   Вызывает NodeMetadata .SetDisplayName(GetClass()->GetDisplayNameText()) .SetTooltipText(GetClass()->GetToolTipText())
```

<a id="sym-875173"></a>

## UDataLinkEdNode::NotifyNodeChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 245 · function

```
void UDataLinkEdNode::NotifyNodeChanged()
```

AST · строки 245–251

```
247 Если (UEdGraph* Graph = GetGraph())
249   Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-875174"></a>

## UDataLinkEdNode::RefreshPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 253 · function

```
void UDataLinkEdNode::RefreshPins()
```

AST · строки 253–278

```
255 Если (!RequiresPinRecreation())
257   Завершает вызов без значения
260 Объявляет — TArray<FDataLinkPin> InputPins;
261 Объявляет — TArray<FDataLinkPin> OutputPins;
264 Если (TemplateNode)
266   Вызывает TemplateNode->BuildPins(InputPins, OutputPins)
269 Объявляет — bool bPinsChanged = false;
270 Обновляет bPinsChanged операцией |= с SyncPins(EGPD_Input, InputPins)
271 Обновляет bPinsChanged операцией |= с SyncPins(EGPD_Output, OutputPins)
274 Если (bPinsChanged)
276   Вызывает NotifyNodeChanged()
```

<a id="sym-875175"></a>

## UDataLinkEdNode::SyncPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdNode.cpp, строка 280 · function

```
bool UDataLinkEdNode::SyncPins(EEdGraphPinDirection InPinDirection,TConstArrayView<FDataLinkPin> InTemplatePins)
```

AST · строки 280–315

```
282 Объявляет — bool bPinsChanged = false;
285 Объявляет — TArray<UEdGraphPin*> PinsCopy = Pins;
286 Перебор — for (UEdGraphPin* Pin : PinsCopy)
288   Если (!Pin || Pin->Direction != InPinDirection)
290     Переходит к следующей итерации — continue;
293   Объявляет — const FDataLinkPin* const TemplatePin = InTemplatePins.FindByKey(Pin->PinName);
294   Если (!TemplatePin || !UE::DataLinkEdGraph::Private::IsMatchingPin(Pin, *TemplatePin))
296     Вызывает RemovePin(Pin)
297     Записывает в bPinsChanged значение true
302 Перебор — for (const FDataLinkPin& DataLinkPin : InTemplatePins)
305   Если (!FindPin(DataLinkPin.Name, InPinDirection))
307     Объявляет — UEdGraphPin* const Pin = CreatePin(InPinDirection, UDataLinkEdGraphSchema::PC_Data, ConstCast(DataLinkPin.Struct), DataLinkPin.Name);
308     Вызывает check(Pin)
309     Записывает в Pin->PinFriendlyName значение DataLinkPin.GetDisplayName()
310     Записывает в bPinsChanged значение true
314 Возвращает bPinsChanged
```

<a id="sym-875176"></a>

## UDataLinkEdOutputNode::GetOutputResultPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdOutputNode.cpp, строка 6 · function

```
UEdGraphPin * UDataLinkEdOutputNode::GetOutputResultPin() const
```

Возвращает результат FindPin с аргументами UDataLinkEdNode::PN_Output, EEdGraphPinDirection::EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает FindPin(UDataLinkEdNode::PN_Output, EEdGraphPinDirection::EGPD_Input)
```

<a id="sym-875177"></a>

## UDataLinkEdOutputNode::GetNodeTitleColor

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdOutputNode.cpp, строка 11 · function

```
FLinearColor UDataLinkEdOutputNode::GetNodeTitleColor() const
```

AST · строки 11–14

```
13 Возвращает FLinearColor::Red
```

<a id="sym-875178"></a>

## UDataLinkEdOutputNode::AllocateDefaultPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Private/Nodes/DataLinkEdOutputNode.cpp, строка 16 · function

```
void UDataLinkEdOutputNode::AllocateDefaultPins()
```

Передаёт управление CreatePin с аргументами EGPD_Input, UDataLinkEdGraphSchema::PC_Data, UDataLinkEdNode::PN_Output. Сам вызов записан как отдельная инструкция.

AST · строки 16–21

```
20 Вызывает CreatePin(EGPD_Input, UDataLinkEdGraphSchema::PC_Data, UDataLinkEdNode::PN_Output)
```

<a id="sym-875179"></a>

## UK2Node_DataLinkRequest::AllocateDefaultPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 23 · prototype

```
void UK2Node_DataLinkRequest::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0876.md#sym-875127)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-875180"></a>

## UK2Node_DataLinkRequest::IsCompatibleWithGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 24 · prototype

```
bool UK2Node_DataLinkRequest::IsCompatibleWithGraph(const UEdGraph * InTargetGraph) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875128)

<a id="sym-875181"></a>

## UK2Node_DataLinkRequest::GetNodeTitle

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 25 · prototype

```
FText UK2Node_DataLinkRequest::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875129)

<a id="sym-875182"></a>

## UK2Node_DataLinkRequest::IsDeprecated

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 26 · prototype

```
bool UK2Node_DataLinkRequest::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875130)

<a id="sym-875183"></a>

## UK2Node_DataLinkRequest::GetDeprecationResponse

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 27 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_DataLinkRequest::GetDeprecationResponse(EEdGraphNodeDeprecationType InDeprecationType) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875131)

<a id="sym-875184"></a>

## UK2Node_DataLinkRequest::ExpandNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 31 · prototype

```
void UK2Node_DataLinkRequest::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

[Разбор связанной реализации](symbols-0876.md#sym-875132)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-875185"></a>

## UK2Node_DataLinkRequest::GetCornerIcon

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 32 · prototype

```
FName UK2Node_DataLinkRequest::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875133)

<a id="sym-875186"></a>

## UK2Node_DataLinkRequest::GetMenuActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 33 · prototype

```
void UK2Node_DataLinkRequest::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875134)

<a id="sym-875187"></a>

## UK2Node_DataLinkRequest::GetMenuCategory

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Blueprint/K2Node_DataLinkRequest.h, строка 34 · prototype

```
FText UK2Node_DataLinkRequest::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875135)

<a id="sym-875188"></a>

## UDataLinkEdGraph::UDataLinkEdGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 17 · prototype

```
UDataLinkEdGraph::UDataLinkEdGraph()
```

[Разбор связанной реализации](symbols-0876.md#sym-875136)

<a id="sym-875189"></a>

## UDataLinkEdGraph::FindOutputNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 23 · prototype

```
UDataLinkEdOutputNode * UDataLinkEdGraph::FindOutputNode() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875137)

Комментарий исходника

```
Finds the 'cosmetic' output node
@see UDataLinkEdOutputNode
```

<a id="sym-875190"></a>

## UDataLinkEdGraph::InitializeNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 26 · prototype

```
void UDataLinkEdGraph::InitializeNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875138)

Комментарий исходника

```
Initializes all the nodes in this graph, recreating pins of outdated nodes to ensure these are up-to-date with their templates
```

<a id="sym-875191"></a>

## UDataLinkEdGraph::BeginDestroy

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 29 · prototype

```
void UDataLinkEdGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0876.md#sym-875139)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-875192"></a>

## UDataLinkEdGraph::IsEditorOnly

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 30 · prototype

```
bool UDataLinkEdGraph::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875140)

<a id="sym-875193"></a>

## UDataLinkEdGraph::DirtyGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 33 · prototype

```
void UDataLinkEdGraph::DirtyGraph()
```

[Разбор связанной реализации](symbols-0876.md#sym-875141)

<a id="sym-875194"></a>

## UDataLinkEdGraph::IsCompiledGraphUpToDate

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 35 · prototype

```
bool UDataLinkEdGraph::IsCompiledGraphUpToDate() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875142)

<a id="sym-875195"></a>

## UDataLinkEdGraph::OnGraphCompiled

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraph.h, строка 38 · prototype

```
void UDataLinkEdGraph::OnGraphCompiled(UDataLinkGraph * InCompiledGraph)
```

[Разбор связанной реализации](symbols-0876.md#sym-875143)

<a id="sym-875196"></a>

## UDataLinkEdGraphSchema::IsConnectionLooping

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 21 · prototype

```
bool UDataLinkEdGraphSchema::IsConnectionLooping(const UEdGraphPin * InInputPin,const UEdGraphPin * InOutputPin) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875147)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-875197"></a>

## UDataLinkEdGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 24 · prototype

```
void UDataLinkEdGraphSchema::CreateDefaultNodesForGraph(UEdGraph & InGraph) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875148)

Комментарий исходника

```
~ Begin UEdGraphSchema
```

<a id="sym-875198"></a>

## UDataLinkEdGraphSchema::ArePinsCompatible

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 25 · prototype

```
bool UDataLinkEdGraphSchema::ArePinsCompatible(const UEdGraphPin * InPinA,const UEdGraphPin * InPinB,const UClass * InCallingContext=nullptr,bool bInIgnoreArray=false) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875149)

<a id="sym-875199"></a>

## UDataLinkEdGraphSchema::GetGraphContextActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 26 · prototype

```
void UDataLinkEdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875151)

<a id="sym-875200"></a>

## UDataLinkEdGraphSchema::GetContextMenuActions

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 27 · prototype

```
void UDataLinkEdGraphSchema::GetContextMenuActions(UToolMenu * InMenu,UGraphNodeContextMenuContext * InContext) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875152)

<a id="sym-875201"></a>

## UDataLinkEdGraphSchema::CanCreateConnection

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 28 · prototype

```
const FPinConnectionResponse UDataLinkEdGraphSchema::CanCreateConnection(const UEdGraphPin * InSourcePin,const UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875153)

<a id="sym-875202"></a>

## UDataLinkEdGraphSchema::GetPinTypeColor

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 29 · prototype

```
FLinearColor UDataLinkEdGraphSchema::GetPinTypeColor(const FEdGraphPinType & InPinType) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875154)

<a id="sym-875203"></a>

## UDataLinkEdGraphSchema::GetGraphDisplayInformation

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/DataLinkEdGraphSchema.h, строка 30 · prototype

```
void UDataLinkEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & InGraph,FGraphDisplayInfo & OutDisplayInfo) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875155)

<a id="sym-875204"></a>

## UDataLinkEdNode::SetTemplateNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 22 · prototype

```
void UDataLinkEdNode::SetTemplateNodeClass(TSubclassOf<UDataLinkNode> InNodeClass,bool bInReconstructNode=true)
```

[Разбор связанной реализации](symbols-0876.md#sym-875159)

<a id="sym-875205"></a>

## UDataLinkEdNode::ForEachPinConnection

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 24 · prototype

```
void UDataLinkEdNode::ForEachPinConnection(TFunctionRef<void (const UEdGraphPin &,const UDataLinkEdNode &,const UEdGraphPin &)> InFunction) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875160)

<a id="sym-875206"></a>

## UDataLinkEdNode::GetTemplateNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 26 · function

```
UDataLinkNode * UDataLinkEdNode::GetTemplateNode() const
```

AST · строки 26–29

```
28 Возвращает TemplateNode
```

<a id="sym-875207"></a>

## UDataLinkEdNode::AutowireNewNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 32 · prototype

```
void UDataLinkEdNode::AutowireNewNode(UEdGraphPin * InFromPin)
```

[Разбор связанной реализации](symbols-0876.md#sym-875163)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-875208"></a>

## UDataLinkEdNode::ReconstructNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 33 · prototype

```
void UDataLinkEdNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0876.md#sym-875164)

<a id="sym-875209"></a>

## UDataLinkEdNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 34 · prototype

```
bool UDataLinkEdNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875165)

<a id="sym-875210"></a>

## UDataLinkEdNode::GetNodeTitle

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 35 · prototype

```
FText UDataLinkEdNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875166)

<a id="sym-875211"></a>

## UDataLinkEdNode::GetTooltipText

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 36 · prototype

```
FText UDataLinkEdNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875167)

<a id="sym-875212"></a>

## UDataLinkEdNode::PinConnectionListChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 37 · prototype

```
void UDataLinkEdNode::PinConnectionListChanged(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0876.md#sym-875168)

<a id="sym-875213"></a>

## UDataLinkEdNode::PostLoad

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 41 · prototype

```
void UDataLinkEdNode::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875169)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-875214"></a>

## UDataLinkEdNode::PostEditUndo

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 42 · prototype

```
void UDataLinkEdNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-0876.md#sym-875170)

<a id="sym-875215"></a>

## UDataLinkEdNode::PostEditChangeChainProperty

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 43 · prototype

```
void UDataLinkEdNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875171)

<a id="sym-875216"></a>

## UDataLinkEdNode::GetTemplateNodePropertyName

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 46 · function

```
FName UDataLinkEdNode::GetTemplateNodePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDataLinkEdNode, TemplateNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GET_MEMBER_NAME_CHECKED(UDataLinkEdNode, TemplateNode)
```

<a id="sym-875217"></a>

## UDataLinkEdNode::UpdateMetadata

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 51 · prototype

```
void UDataLinkEdNode::UpdateMetadata()
```

[Разбор связанной реализации](symbols-0876.md#sym-875172)

<a id="sym-875218"></a>

## UDataLinkEdNode::NotifyNodeChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 53 · prototype

```
void UDataLinkEdNode::NotifyNodeChanged()
```

[Разбор связанной реализации](symbols-0876.md#sym-875173)

<a id="sym-875219"></a>

## UDataLinkEdNode::RequiresPinRecreation

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 59 · prototype

```
bool UDataLinkEdNode::RequiresPinRecreation() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875161)

Комментарий исходника

```
Checks against the current Template Node to determine if the Ed Node's structure matches the Template Node's
@return true if the structures mismatch and requires node reconstruction
```

<a id="sym-875220"></a>

## UDataLinkEdNode::RefreshPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 62 · prototype

```
void UDataLinkEdNode::RefreshPins()
```

[Разбор связанной реализации](symbols-0876.md#sym-875174)

Комментарий исходника

```
Destroys existing pins and recreates new ones based on the underlying Template Node while also restoring pin links where available
```

<a id="sym-875221"></a>

## UDataLinkEdNode::SyncPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdNode.h, строка 71 · prototype

```
bool UDataLinkEdNode::SyncPins(EEdGraphPinDirection InPinDirection,TConstArrayView<FDataLinkPin> InTemplatePins)
```

[Разбор связанной реализации](symbols-0876.md#sym-875175)

Комментарий исходника

```
Syncs the node pins to match the given data link pins
@param InPinDirection the direction of pins to consider
@param InTemplatePins the pins to match
@return true if the pin structure was changed
```

<a id="sym-875222"></a>

## UDataLinkEdOutputNode::GetOutputResultPin

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 20 · prototype

```
UEdGraphPin * UDataLinkEdOutputNode::GetOutputResultPin() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875176)

Комментарий исходника

```
Retrieves the output result pin
```

<a id="sym-875223"></a>

## UDataLinkEdOutputNode::RequiresPinRecreation

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 23 · function

```
bool UDataLinkEdOutputNode::RequiresPinRecreation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-875224"></a>

## UDataLinkEdOutputNode::GetNodeTitleColor

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 27 · prototype

```
FLinearColor UDataLinkEdOutputNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875177)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-875225"></a>

## UDataLinkEdOutputNode::AllocateDefaultPins

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 28 · prototype

```
void UDataLinkEdOutputNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0876.md#sym-875178)

<a id="sym-875226"></a>

## UDataLinkEdOutputNode::CanDuplicateNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 29 · function

```
bool UDataLinkEdOutputNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-875227"></a>

## UDataLinkEdOutputNode::CanUserDeleteNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 30 · function

```
bool UDataLinkEdOutputNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-875228"></a>

## UDataLinkEdOutputNode::GetCanRenameNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/Public/Nodes/DataLinkEdOutputNode.h, строка 31 · function

```
bool UDataLinkEdOutputNode::GetCanRenameNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-875229"></a>

## UAssetDefinition_DataLinkGraph::GetAssetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.cpp, строка 9 · function

```
FText UAssetDefinition_DataLinkGraph::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Data Link Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("AssetDisplayName", "Data Link Graph")
```

<a id="sym-875230"></a>

## UAssetDefinition_DataLinkGraph::GetAssetColor

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.cpp, строка 14 · function

```
FLinearColor UAssetDefinition_DataLinkGraph::GetAssetColor() const
```

AST · строки 14–17

```
16 Возвращает FLinearColor(FColor(64, 130, 109))
```

<a id="sym-875231"></a>

## UAssetDefinition_DataLinkGraph::GetAssetClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.cpp, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataLinkGraph::GetAssetClass() const
```

Возвращает результат UDataLinkGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UDataLinkGraph::StaticClass()
```

<a id="sym-875232"></a>

## UAssetDefinition_DataLinkGraph::GetAssetCategories

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataLinkGraph::GetAssetCategories() const
```

Возвращает результат MakeArrayView с аргументами &EAssetCategoryPaths::Misc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeArrayView(&EAssetCategoryPaths::Misc, 1)
```

<a id="sym-875233"></a>

## UAssetDefinition_DataLinkGraph::OpenAssets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.cpp, строка 29 · function

```
EAssetCommandResult UAssetDefinition_DataLinkGraph::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 29–42

```
31 Вызывает check(GEditor)
32 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
33 Вызывает check(AssetEditorSubsystem)
35 Перебор — for (UDataLinkGraph* DataLinkGraph : InOpenArgs.LoadObjects<UDataLinkGraph>())
37   Объявляет — UDataLinkGraphAssetEditor* AssetEditor = NewObject<UDataLinkGraphAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
38   Вызывает AssetEditor->Initialize(DataLinkGraph)
41 Возвращает EAssetCommandResult::Handled
```

<a id="sym-875234"></a>

## UAssetDefinition_DataLinkGraph::GetAssetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.h, строка 15 · prototype

```
FText UAssetDefinition_DataLinkGraph::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875229)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-875235"></a>

## UAssetDefinition_DataLinkGraph::GetAssetColor

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_DataLinkGraph::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875230)

<a id="sym-875236"></a>

## UAssetDefinition_DataLinkGraph::GetAssetClass

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataLinkGraph::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875231)

<a id="sym-875237"></a>

## UAssetDefinition_DataLinkGraph::GetAssetCategories

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataLinkGraph::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875232)

<a id="sym-875238"></a>

## UAssetDefinition_DataLinkGraph::OpenAssets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/AssetDefinition_DataLinkGraph.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_DataLinkGraph::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875233)

<a id="sym-875239"></a>

## FDataLinkGraphCompiler::FDataLinkGraphCompiler

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 11 · function

```
FDataLinkGraphCompiler::FDataLinkGraphCompiler(UDataLinkGraph * InDataLinkGraph)
```

AST · строки 11–14

```
12 Инициализирует — : DataLinkGraph(InDataLinkGraph)
13 Пустое тело функции.
```

<a id="sym-875240"></a>

## FDataLinkGraphCompiler::Compile

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 16 · function

```
UE::DataLink::EGraphCompileStatus FDataLinkGraphCompiler::Compile()
```

AST · строки 16–44

```
18 Объявляет — using namespace UE::DataLink;
20 Если (!DataLinkGraph)
22   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Data Link Graph is invalid.")
23   Возвращает EGraphCompileStatus::Error
26 Записывает в DataLinkEdGraph значение Cast<UDataLinkEdGraph>(DataLinkGraph->GetEdGraph())
27 Если (!DataLinkEdGraph)
29   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Data Link Ed Graph is invalid in graph '%ls'", *DataLinkGraph->GetName())
30   Возвращает EGraphCompileStatus::Error
33 Вызывает CleanExistingGraph()
35 Если (!CompileNodes())
38   Вызывает CleanExistingGraph()
39   Возвращает EGraphCompileStatus::Error
42 Вызывает UDataLinkGraph::OnGraphCompiledDelegate.Broadcast(DataLinkGraph)
43 Возвращает EGraphCompileStatus::UpToDate
```

<a id="sym-875241"></a>

## FDataLinkGraphCompiler::CleanExistingGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 46 · function

```
void FDataLinkGraphCompiler::CleanExistingGraph()
```

AST · строки 46–51

```
48 Вызывает DataLinkGraph->InputNodes.Reset()
49 Записывает в DataLinkGraph->OutputNode значение nullptr
50 Вызывает DataLinkGraph->Nodes.Reset()
```

<a id="sym-875242"></a>

## FDataLinkGraphCompiler::CompileNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 53 · function

```
bool FDataLinkGraphCompiler::CompileNodes()
```

AST · строки 53–75

```
55 Если (DataLinkEdGraph->Nodes.IsEmpty())
58   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. No graph node were found! Graph: %ls", *DataLinkGraph->GetName())
59   Возвращает false
63 Если (!CreateCompiledNodes())
65   Возвращает false
69 Вызывает LinkNodes()
72 Вызывает SetInputOutputNodes()
74 Возвращает true
```

<a id="sym-875243"></a>

## FDataLinkGraphCompiler::CreateCompiledNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 77 · function

```
bool FDataLinkGraphCompiler::CreateCompiledNodes()
```

AST · строки 77–164

```
79 Объявляет — UDataLinkEdOutputNode* const OutputNode = DataLinkEdGraph->FindOutputNode();
80 Если (!OutputNode)
82   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Output Node was not valid! Graph: %ls" , *DataLinkGraph->GetName())
84   Возвращает false
87 Объявляет — const UEdGraphPin* OutputResultPin = OutputNode->GetOutputResultPin();
88 Если (!OutputResultPin || OutputResultPin->LinkedTo.IsEmpty() || !OutputResultPin->LinkedTo[0])
90   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. No output result pin was found or connected in graph '%ls'", *DataLinkGraph->GetName())
91   Возвращает false
95 Объявляет — const UEdGraphPin* OutputPin = OutputResultPin->LinkedTo[0];
96 Если (!ensure(OutputPin))
98   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Output pin connected to the output result node was invalid in graph '%ls'", *DataLinkGraph->GetName())
99   Возвращает false
102 Записывает в OutputEdNode значение Cast<UDataLinkEdNode>(OutputPin->GetOwningNode())
103 Записывает в OutputPinName значение OutputPin->PinName
105 Если (!ensure(OutputEdNode))
107   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Output node connected to the output result node was not a data link node in graph '%ls'", *DataLinkGraph->GetName())
108   Возвращает false
111 Вызывает EdToCompiledMap.Empty(DataLinkEdGraph->Nodes.Num())
113 Объявляет — TArray<const UDataLinkEdNode*, TInlineAllocator<1>> EdNodesRemaining;
114 Вызывает EdNodesRemaining.Add(OutputEdNode)
116 Объявляет — const auto AddLinkedNodes = [&EdToCompiledMap = EdToCompiledMap, &EdNodesRemaining](const UEdGraphPin& InPin, const UDataLinkEdNode& InLinkedNode, const UEdGraphPin& InLinkedPin) { // Skip pin connections that aren't input // Skip nodes that have already been compiled if (InPin.Direction == EGPD_Input && !EdToCompiledMap.Contains(&InLinkedNode)) { // Add the node only once (in cases where multiple pins are connected to one node) EdNodesRemaining.AddUnique(&InLinkedNode); } };
128 Цикл с условием — while (!EdNodesRemaining.IsEmpty())
130   Объявляет — const UDataLinkEdNode* EdNode = EdNodesRemaining.Pop();
131   Если (!EdNode)
133     Переходит к следующей итерации — continue;
136   Если (UDataLinkNode* TemplateNode = EdNode->GetTemplateNode())
138     Вызывает EdToCompiledMap.Add(EdNode, CompileNode(TemplateNode))
140   Иначе
142     Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. EdNode '%ls' did not have a valid Template Node! Graph: %ls", *EdNode->GetName(), *DataLinkGraph->GetName())
143     Возвращает false
147   Вызывает EdNode->ForEachPinConnection(AddLinkedNodes)
150 Если (EdToCompiledMap.IsEmpty())
152   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. No nodes were considered for compilation in graph '%ls'", *DataLinkGraph->GetName())
153   Возвращает false
157 Вызывает DataLinkGraph->Nodes.Reserve(EdToCompiledMap.Num())
158 Перебор — for (const TPair<const UDataLinkEdNode*, UDataLinkNode*>& Pair : EdToCompiledMap)
160   Вызывает DataLinkGraph->Nodes.Add(Pair.Value)
163 Возвращает true
```

<a id="sym-875244"></a>

## FDataLinkGraphCompiler::CreateCompiledNodes::__anonf71a29020102

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 118 · function

```
FDataLinkGraphCompiler::CreateCompiledNodes::__anonf71a29020102(const UEdGraphPin& InPin, const UDataLinkEdNode& InLinkedNode, const UEdGraphPin& InLinkedPin)
```

Лямбда AST · строки 118–126

```
117 Захват лямбды — [&EdToCompiledMap = EdToCompiledMap, &EdNodesRemaining]
121 Если (InPin.Direction == EGPD_Input && !EdToCompiledMap.Contains(&InLinkedNode))
124   Вызывает EdNodesRemaining.AddUnique(&InLinkedNode)
```

<a id="sym-875245"></a>

## FDataLinkGraphCompiler::CompileNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 166 · function

```
UDataLinkNode * FDataLinkGraphCompiler::CompileNode(UDataLinkNode * InTemplateNode)
```

AST · строки 166–189

```
168 Вызывает check(InTemplateNode)
170 Объявляет — UDataLinkNode* CompiledNode = NewObject<UDataLinkNode>(DataLinkGraph , InTemplateNode->GetClass() , NAME_None , RF_NoFlags , InTemplateNode);
178 Объявляет — TArray<FDataLinkPin> InputPins;
179 Объявляет — TArray<FDataLinkPin> OutputPins;
181 Вызывает CompiledNode->BuildPins(InputPins, OutputPins)
183 Записывает в CompiledNode->InputPins значение MoveTemp(InputPins)
184 Записывает в CompiledNode->OutputPins значение MoveTemp(OutputPins)
187 Вызывает CompiledNode->FixupNode()
188 Возвращает CompiledNode
```

<a id="sym-875246"></a>

## FDataLinkGraphCompiler::LinkNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 191 · function

```
void FDataLinkGraphCompiler::LinkNodes()
```

AST · строки 191–238

```
193 Перебор — for (UEdGraphNode* EdNodeRaw : DataLinkEdGraph->Nodes)
195   Объявляет — UDataLinkEdNode* EdNode = Cast<UDataLinkEdNode>(EdNodeRaw);
196   Если (!EdNode)
198     Переходит к следующей итерации — continue;
201   Объявляет — UDataLinkNode* CompiledNode = FindCompiledNode(EdNode);
202   Если (!CompiledNode)
204     Переходит к следующей итерации — continue;
208   Вызывает EdNode->ForEachPinConnection( [this, CompiledNode](const UEdGraphPin& InPin, const UDataLinkEdNode& InLinkedNode, const UEdGraphPin& InLinkedPin) { const bool bIsInputPin = InPin.Direction == EGPD_Input; FDataLinkPin* const Pin = bIsInputPin ? CompiledNode->InputPins.FindByKey(InPin.PinName) : CompiledNode->OutputPins.FindByKey(InPin.PinName); if (!Pin) { return; } if (UDataLinkNode* LinkedNode = FindCompiledNode(&InLinkedNode)) { Pin->LinkedNode = LinkedNode; // Link Index is the opposite since Input Pins are connected to Output Pins Pin->LinkedIndex = !bIsInputPin ? LinkedNode->InputPins.IndexOfByKey(InLinkedPin.PinName) : LinkedNode->OutputPins.IndexOfByKey(InLinkedPin.PinName); } else { Pin->LinkedNode = nullptr; Pin->LinkedIndex = INDEX_NONE; } })
```

<a id="sym-875247"></a>

## FDataLinkGraphCompiler::LinkNodes::__anonf71a29020202

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 210 · function

```
FDataLinkGraphCompiler::LinkNodes::__anonf71a29020202(const UEdGraphPin& InPin, const UDataLinkEdNode& InLinkedNode, const UEdGraphPin& InLinkedPin)
```

Лямбда AST · строки 210–236

```
209 Захват лямбды — [this, CompiledNode]
211 Объявляет — const bool bIsInputPin = InPin.Direction == EGPD_Input;
213 Объявляет — FDataLinkPin* const Pin = bIsInputPin ? CompiledNode->InputPins.FindByKey(InPin.PinName) : CompiledNode->OutputPins.FindByKey(InPin.PinName);
217 Если (!Pin)
219   Завершает вызов без значения
222 Если (UDataLinkNode* LinkedNode = FindCompiledNode(&InLinkedNode))
224   Записывает в Pin->LinkedNode значение LinkedNode
227   Записывает в Pin->LinkedIndex значение !bIsInputPin ? LinkedNode->InputPins.IndexOfByKey(InLinkedPin.PinName) : LinkedNode->OutputPins.IndexOfByKey(InLinkedPin.PinName)
231 Иначе
233   Записывает в Pin->LinkedNode значение nullptr
234   Записывает в Pin->LinkedIndex значение INDEX_NONE
```

<a id="sym-875248"></a>

## FDataLinkGraphCompiler::SetInputOutputNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 240 · function

```
bool FDataLinkGraphCompiler::SetInputOutputNodes()
```

AST с фрагментами · строки 240–266

```
243 Вызывает check(!EdToCompiledMap.IsEmpty())
245 Объявляет — UDataLinkNode* OutputNode = FindCompiledNode(OutputEdNode);
246 Если (!ensureAlways(OutputNode))
248   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Output Node was not found in graph '%ls'" , *DataLinkGraph->GetName())
250   Возвращает false
253 Записывает в DataLinkGraph->OutputNode значение OutputNode
254 Записывает в DataLinkGraph->OutputPinName значение OutputPinName
257 Вызывает AddGraphEntryNodes(OutputNode)
259 Если (DataLinkGraph->InputNodes.IsEmpty())
261   Вызывает UE_LOGF(LogDataLinkEditor, Error, "Compilation failed. Input nodes could not be determined in graph '%ls'", *DataLinkGraph->GetName())
262   Возвращает false
265 Возвращает true
```

<a id="sym-875249"></a>

## FDataLinkGraphCompiler::AddGraphEntryNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 268 · function

```
void FDataLinkGraphCompiler::AddGraphEntryNodes(const UDataLinkNode * InNode)
```

AST · строки 268–295

```
270 Объявляет — TConstArrayView<FDataLinkPin> InputPins = InNode->GetInputPins();
273 Если (InputPins.IsEmpty())
275   Вызывает DataLinkGraph->InputNodes.AddUnique(const_cast<UDataLinkNode*>(InNode))
276   Завершает вызов без значения
279 Объявляет — bool bAddedInputNode = false;
281 Перебор — for (const FDataLinkPin& InputPin : InputPins)
284   Если (InputPin.LinkedNode)
286     Вызывает AddGraphEntryNodes(InputPin.LinkedNode)
288   Иначе
288     Если (!bAddedInputNode)
291       Вызывает DataLinkGraph->InputNodes.AddUnique(const_cast<UDataLinkNode*>(InNode))
292       Записывает в bAddedInputNode значение true
```

<a id="sym-875250"></a>

## FDataLinkGraphCompiler::FindCompiledNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.cpp, строка 297 · function

```
UDataLinkNode * FDataLinkGraphCompiler::FindCompiledNode(const UDataLinkEdNode * InEdNode) const
```

AST · строки 297–304

```
299 Если (UDataLinkNode* const* FoundNode = EdToCompiledMap.Find(InEdNode))
301   Возвращает *FoundNode
303 Возвращает nullptr
```

<a id="sym-875251"></a>

## FDataLinkGraphCompiler::FDataLinkGraphCompiler

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 21 · prototype

```
FDataLinkGraphCompiler::FDataLinkGraphCompiler(UDataLinkGraph * InDataLinkGraph)
```

[Разбор связанной реализации](symbols-0876.md#sym-875239)

<a id="sym-875252"></a>

## FDataLinkGraphCompiler::Compile

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 23 · prototype

```
UE::DataLink::EGraphCompileStatus FDataLinkGraphCompiler::Compile()
```

[Разбор связанной реализации](symbols-0876.md#sym-875240)

<a id="sym-875253"></a>

## FDataLinkGraphCompiler::CleanExistingGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 26 · prototype

```
void FDataLinkGraphCompiler::CleanExistingGraph()
```

[Разбор связанной реализации](symbols-0876.md#sym-875241)

<a id="sym-875254"></a>

## FDataLinkGraphCompiler::CompileNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 28 · prototype

```
bool FDataLinkGraphCompiler::CompileNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875242)

<a id="sym-875255"></a>

## FDataLinkGraphCompiler::CreateCompiledNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 30 · prototype

```
bool FDataLinkGraphCompiler::CreateCompiledNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875243)

<a id="sym-875256"></a>

## FDataLinkGraphCompiler::CompileNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 32 · prototype

```
UDataLinkNode * FDataLinkGraphCompiler::CompileNode(UDataLinkNode * InTemplateNode)
```

[Разбор связанной реализации](symbols-0876.md#sym-875245)

<a id="sym-875257"></a>

## FDataLinkGraphCompiler::LinkNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 34 · prototype

```
void FDataLinkGraphCompiler::LinkNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875246)

<a id="sym-875258"></a>

## FDataLinkGraphCompiler::SetInputOutputNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 36 · prototype

```
bool FDataLinkGraphCompiler::SetInputOutputNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875248)

<a id="sym-875259"></a>

## FDataLinkGraphCompiler::AddGraphEntryNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 38 · prototype

```
void FDataLinkGraphCompiler::AddGraphEntryNodes(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0876.md#sym-875249)

<a id="sym-875260"></a>

## FDataLinkGraphCompiler::FindCompiledNode

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompiler.h, строка 40 · prototype

```
UDataLinkNode * FDataLinkGraphCompiler::FindCompiledNode(const UDataLinkEdNode * InEdNode) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875250)

<a id="sym-875261"></a>

## FDataLinkGraphCompilerTool::ExtendMenu

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.cpp, строка 35 · function

```
void FDataLinkGraphCompilerTool::ExtendMenu(UToolMenu * InMenu)
```

AST · строки 35–43

```
37 Объявляет — FToolMenuSection& CompilerSection = InMenu->FindOrAddSection(TEXT("Compile") , TAttribute<FText>() , FToolMenuInsert(TEXT("Asset"), EToolMenuInsertType::After));
41 Вызывает CompilerSection.AddDynamicEntry(TEXT("Compiler") , FNewToolMenuSectionDelegate::CreateStatic(&FDataLinkGraphCompilerTool::ExtendDynamicCompilerSection))
```

<a id="sym-875262"></a>

## FDataLinkGraphCompilerTool::FDataLinkGraphCompilerTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.cpp, строка 45 · function

```
FDataLinkGraphCompilerTool::FDataLinkGraphCompilerTool(UDataLinkGraphAssetEditor * InAssetEditor)
```

AST · строки 45–54

```
46 Инициализирует — : AssetEditor(InAssetEditor) , LastCompiledStatus(UE::DataLink::EGraphCompileStatus::Unknown)
49 Объявляет — UDataLinkEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph();
50 Если (EdGraph && EdGraph->IsCompiledGraphUpToDate())
52   Записывает в LastCompiledStatus значение UE::DataLink::EGraphCompileStatus::UpToDate
```

<a id="sym-875263"></a>

## FDataLinkGraphCompilerTool::BindCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.cpp, строка 56 · function

```
void FDataLinkGraphCompilerTool::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 56–60

```
58 Объявляет — const FDataLinkGraphCommands& GraphCommands = FDataLinkGraphCommands::Get();
59 Вызывает InCommandList->MapAction(GraphCommands.Compile, FExecuteAction::CreateSP(this, &FDataLinkGraphCompilerTool::Compile))
```

<a id="sym-875264"></a>

## FDataLinkGraphCompilerTool::Compile

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.cpp, строка 62 · function

```
void FDataLinkGraphCompilerTool::Compile()
```

AST · строки 62–66

```
64 Объявляет — FDataLinkGraphCompiler Compiler(AssetEditor->GetDataLinkGraph());
65 Записывает в LastCompiledStatus значение Compiler.Compile()
```

<a id="sym-875265"></a>

## FDataLinkGraphCompilerTool::ExtendDynamicCompilerSection

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.cpp, строка 68 · function

```
void FDataLinkGraphCompilerTool::ExtendDynamicCompilerSection(FToolMenuSection & InSection)
```

AST · строки 68–88

```
70 Объявляет — UDataLinkGraphEditorMenuContext* MenuContext = InSection.FindContext<UDataLinkGraphEditorMenuContext>();
71 Если (!MenuContext)
73   Завершает вызов без значения
76 Объявляет — TSharedPtr<FDataLinkGraphAssetToolkit> Toolkit = MenuContext->ToolkitWeak.Pin();
77 Если (!Toolkit.IsValid())
79   Завершает вызов без значения
82 Объявляет — const FDataLinkGraphCommands& GraphCommands = FDataLinkGraphCommands::Get();
84 Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton(GraphCommands.Compile , TAttribute<FText>() , TAttribute<FText>() , TAttribute<FSlateIcon>::CreateSP(&Toolkit->GetCompilerTool(), &FDataLinkGraphCompilerTool::GetCompileIcon)))
```

<a id="sym-875266"></a>

## FDataLinkGraphCompilerTool::GetCompileIcon

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.cpp, строка 90 · function

```
FSlateIcon FDataLinkGraphCompilerTool::GetCompileIcon() const
```

AST · строки 90–106

```
92 Объявляет — using namespace UE::DataLink;
94 Объявляет — EGraphCompileStatus CompileStatus = LastCompiledStatus;
96 Объявляет — UDataLinkEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph();
97 Если (EdGraph && !EdGraph->IsCompiledGraphUpToDate())
99   Записывает в CompileStatus значение EGraphCompileStatus::Unknown
102 Объявляет — const FName Background = Editor::Private::CompileStatusBackgrounds[CompileStatus];
103 Объявляет — const FName Overlay = Editor::Private::CompileStatusOverlays[CompileStatus];
105 Возвращает FSlateIcon(FDataLinkEditorStyle::Get().GetStyleSetName(), Background, Background, Overlay)
```

<a id="sym-875267"></a>

## FDataLinkGraphCompilerTool::ExtendMenu

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.h, строка 22 · prototype

```
void FDataLinkGraphCompilerTool::ExtendMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0876.md#sym-875261)

<a id="sym-875268"></a>

## FDataLinkGraphCompilerTool::FDataLinkGraphCompilerTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.h, строка 24 · prototype

```
FDataLinkGraphCompilerTool::FDataLinkGraphCompilerTool(UDataLinkGraphAssetEditor * InAssetEditor)
```

[Разбор связанной реализации](symbols-0876.md#sym-875262)

<a id="sym-875269"></a>

## FDataLinkGraphCompilerTool::BindCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.h, строка 26 · prototype

```
void FDataLinkGraphCompilerTool::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0876.md#sym-875263)

<a id="sym-875270"></a>

## FDataLinkGraphCompilerTool::Compile

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.h, строка 28 · prototype

```
void FDataLinkGraphCompilerTool::Compile()
```

[Разбор связанной реализации](symbols-0876.md#sym-875264)

<a id="sym-875271"></a>

## FDataLinkGraphCompilerTool::ExtendDynamicCompilerSection

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.h, строка 31 · prototype

```
void FDataLinkGraphCompilerTool::ExtendDynamicCompilerSection(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0876.md#sym-875265)

<a id="sym-875272"></a>

## FDataLinkGraphCompilerTool::GetCompileIcon

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Compiler/DataLinkGraphCompilerTool.h, строка 33 · prototype

```
FSlateIcon FDataLinkGraphCompilerTool::GetCompileIcon() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875266)

<a id="sym-875273"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLinkEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-875274"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLinkEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-875275"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.cpp, строка 16 · function

```
IMPLEMENT_MODULE(FDataLinkEditorModule,DataLinkEditor)
```

Границы Ctags · строки 16–29

```
20 Вызывает FDataLinkGraphCommands::Register()
21 Вызывает RegisterDetailCustomizations()
23 Вызывает UE::DataLink::OnRequestCompilation.BindLambda( [](UDataLinkGraph* InGraphToCompile)->UE::DataLink::EGraphCompileStatus { FDataLinkGraphCompiler GraphCompiler(InGraphToCompile); return GraphCompiler.Compile(); })
```

<a id="sym-875276"></a>

## IMPLEMENT_MODULE::__anonccbc13180102

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.cpp, строка 25 · function

```
UE::DataLink::EGraphCompileStatus IMPLEMENT_MODULE::__anonccbc13180102(UDataLinkGraph* InGraphToCompile)
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — []
26 Объявляет — FDataLinkGraphCompiler GraphCompiler(InGraphToCompile);
27 Возвращает GraphCompiler.Compile()
```

<a id="sym-875277"></a>

## FDataLinkEditorModule::ShutdownModule

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.cpp, строка 31 · function

```
void FDataLinkEditorModule::ShutdownModule()
```

AST · строки 31–37

```
33 Вызывает FDataLinkGraphCommands::Unregister()
34 Вызывает UnregisterDetailCustomizations()
36 Вызывает UE::DataLink::OnRequestCompilation.Unbind()
```

<a id="sym-875278"></a>

## FDataLinkEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.cpp, строка 39 · function

```
void FDataLinkEditorModule::RegisterDetailCustomizations()
```

AST · строки 39–48

```
41 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FDataLinkInputData::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataLinkInputDataCustomization::MakeInstance))
46 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FDataLinkInstance::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataLinkInstanceCustomization::MakeInstance, /*bGenerateHeader*/true))
```

<a id="sym-875279"></a>

## FDataLinkEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.cpp, строка 50 · function

```
void FDataLinkEditorModule::UnregisterDetailCustomizations()
```

AST · строки 50–60

```
52 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
54   Перебор — for (FName CustomizedType : CustomizedTypes)
56     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(CustomizedType)
58   Вызывает CustomizedTypes.Reset()
```

<a id="sym-875280"></a>

## FDataLinkEditorModule::StartupModule

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.h, строка 13 · prototype

```
void FDataLinkEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-875281"></a>

## FDataLinkEditorModule::ShutdownModule

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.h, строка 14 · prototype

```
void FDataLinkEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0876.md#sym-875277)

<a id="sym-875282"></a>

## FDataLinkEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.h, строка 17 · prototype

```
void FDataLinkEditorModule::RegisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0876.md#sym-875278)

<a id="sym-875283"></a>

## FDataLinkEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorModule.h, строка 18 · prototype

```
void FDataLinkEditorModule::UnregisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0876.md#sym-875279)

<a id="sym-875284"></a>

## FDataLinkEditorStyle::Get

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorStyle.cpp, строка 9 · function

```
FDataLinkEditorStyle & FDataLinkEditorStyle::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FDataLinkEditorStyle Instance;
12 Возвращает Instance
```

<a id="sym-875285"></a>

## FDataLinkEditorStyle::FDataLinkEditorStyle

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorStyle.cpp, строка 15 · function

```
FDataLinkEditorStyle::FDataLinkEditorStyle()
```

AST · строки 15–42

```
16 Инициализирует — : FSlateStyleSet(TEXT("DataLinkEditor"))
18 Записывает в ParentStyleName значение FAppStyle::Get().GetStyleSetName()
20 Объявляет — const FVector2f Icon20(20.f);
22 Записывает в ContentRootDir значение FPaths::EngineContentDir() / TEXT("Editor/Slate")
23 Записывает в CoreContentRootDir значение FPaths::EngineContentDir() / TEXT("Slate")
26 Вызывает Set("DataLinkGraph.RunPreview", new IMAGE_BRUSH_SVG("Starship/MainToolbar/simulate", Icon20))
27 Вызывает Set("DataLinkGraph.StopPreview", new CORE_IMAGE_BRUSH_SVG("Starship/Common/stop", Icon20))
28 Вызывает Set("DataLinkGraph.ClearPreviewOutput", new IMAGE_BRUSH_SVG("Starship/Common/ResetToDefault", Icon20))
29 Вызывает Set("DataLinkGraph.ClearPreviewCache", new IMAGE_BRUSH("Icons/GeneralTools/Delete_40x", Icon20))
31 Вызывает Set("CompileStatus.Background.Unknown", new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Background", Icon20, FStyleColors::AccentYellow))
32 Вызывает Set("CompileStatus.Background.Warning", new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Background", Icon20, FStyleColors::Warning))
33 Вызывает Set("CompileStatus.Background.Error" , new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Background", Icon20, FStyleColors::Error))
34 Вызывает Set("CompileStatus.Background.Good" , new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Background", Icon20, FStyleColors::AccentGreen))
36 Вызывает Set("CompileStatus.Overlay.Unknown", new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Unknown_Badge", Icon20, FStyleColors::AccentYellow))
37 Вызывает Set("CompileStatus.Overlay.Warning", new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Warning_Badge", Icon20, FStyleColors::Warning))
38 Вызывает Set("CompileStatus.Overlay.Error" , new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Fail_Badge" , Icon20, FStyleColors::Error))
39 Вызывает Set("CompileStatus.Overlay.Good" , new IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Good_Badge" , Icon20, FStyleColors::AccentGreen))
41 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-875286"></a>

## FDataLinkEditorStyle::~FDataLinkEditorStyle

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorStyle.cpp, строка 44 · function

```
FDataLinkEditorStyle::~FDataLinkEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-875287"></a>

## FDataLinkEditorStyle::Get

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorStyle.h, строка 10 · prototype

```
FDataLinkEditorStyle & FDataLinkEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0876.md#sym-875284)

<a id="sym-875288"></a>

## FDataLinkEditorStyle::FDataLinkEditorStyle

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkEditorStyle.h, строка 12 · prototype

```
FDataLinkEditorStyle::FDataLinkEditorStyle()
```

[Разбор связанной реализации](symbols-0876.md#sym-875285)

<a id="sym-875289"></a>

## UDataLinkGraphAssetEditor::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 8 · function

```
void UDataLinkGraphAssetEditor::Initialize(UDataLinkGraph * InDataLinkGraph)
```

AST · строки 8–18

```
10 Записывает в DataLinkGraph значение InDataLinkGraph
12 Если (UDataLinkEdGraph* Graph = GetDataLinkEdGraph())
14   Вызывает Graph->InitializeNodes()
17 Вызывает Super::Initialize()
```

<a id="sym-875290"></a>

## UDataLinkGraphAssetEditor::GetToolkit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 20 · function

```
TSharedPtr<FDataLinkGraphAssetToolkit> UDataLinkGraphAssetEditor::GetToolkit() const
```

AST · строки 20–27

```
22 Если (ToolkitInstance)
24   Возвращает StaticCastSharedRef<FDataLinkGraphAssetToolkit>(ToolkitInstance->AsShared())
26 Возвращает nullptr
```

<a id="sym-875291"></a>

## UDataLinkGraphAssetEditor::GetToolkitCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 29 · function

```
TSharedPtr<FUICommandList> UDataLinkGraphAssetEditor::GetToolkitCommands() const
```

AST · строки 29–36

```
31 Если (ToolkitInstance)
33   Возвращает ToolkitInstance->GetToolkitCommands()
35 Возвращает nullptr
```

<a id="sym-875292"></a>

## UDataLinkGraphAssetEditor::GetDataLinkGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 38 · function

```
UDataLinkGraph * UDataLinkGraphAssetEditor::GetDataLinkGraph() const
```

AST · строки 38–41

```
40 Возвращает DataLinkGraph
```

<a id="sym-875293"></a>

## UDataLinkGraphAssetEditor::GetDataLinkEdGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 43 · function

```
UDataLinkEdGraph * UDataLinkGraphAssetEditor::GetDataLinkEdGraph() const
```

AST · строки 43–50

```
45 Если (DataLinkGraph)
47   Возвращает Cast<UDataLinkEdGraph>(DataLinkGraph->GetEdGraph())
49 Возвращает nullptr
```

<a id="sym-875294"></a>

## UDataLinkGraphAssetEditor::GetObjectsToEdit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 52 · function

```
void UDataLinkGraphAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

AST · строки 52–56

```
54 Вызывает Super::GetObjectsToEdit(InObjectsToEdit)
55 Вызывает InObjectsToEdit.Add(GetDataLinkGraph())
```

<a id="sym-875295"></a>

## UDataLinkGraphAssetEditor::CreateToolkit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.cpp, строка 58 · function

```
TSharedPtr<FBaseAssetToolkit> UDataLinkGraphAssetEditor::CreateToolkit()
```

AST · строки 58–61

```
60 Возвращает MakeShared<FDataLinkGraphAssetToolkit>(this)
```

<a id="sym-875296"></a>

## UDataLinkGraphAssetEditor::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 18 · prototype

```
void UDataLinkGraphAssetEditor::Initialize(UDataLinkGraph * InDataLinkGraph)
```

[Разбор связанной реализации](symbols-0876.md#sym-875289)

<a id="sym-875297"></a>

## UDataLinkGraphAssetEditor::GetToolkit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 20 · prototype

```
TSharedPtr<FDataLinkGraphAssetToolkit> UDataLinkGraphAssetEditor::GetToolkit() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875290)

<a id="sym-875298"></a>

## UDataLinkGraphAssetEditor::GetToolkitCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 22 · prototype

```
TSharedPtr<FUICommandList> UDataLinkGraphAssetEditor::GetToolkitCommands() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875291)

<a id="sym-875299"></a>

## UDataLinkGraphAssetEditor::GetDataLinkGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 24 · prototype

```
UDataLinkGraph * UDataLinkGraphAssetEditor::GetDataLinkGraph() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875292)

<a id="sym-875300"></a>

## UDataLinkGraphAssetEditor::GetDataLinkEdGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 26 · prototype

```
UDataLinkEdGraph * UDataLinkGraphAssetEditor::GetDataLinkEdGraph() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875293)

<a id="sym-875301"></a>

## UDataLinkGraphAssetEditor::GetObjectsToEdit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 30 · prototype

```
void UDataLinkGraphAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0876.md#sym-875294)

Комментарий исходника

```
~ Begin UAssetEditor
```

<a id="sym-875302"></a>

## UDataLinkGraphAssetEditor::CreateToolkit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetEditor.h, строка 31 · prototype

```
TSharedPtr<FBaseAssetToolkit> UDataLinkGraphAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0876.md#sym-875295)

<a id="sym-875303"></a>

## FDataLinkGraphAssetToolkit::FDataLinkGraphAssetToolkit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 18 · function

```
FDataLinkGraphAssetToolkit::FDataLinkGraphAssetToolkit(UDataLinkGraphAssetEditor * InAssetEditor)
```

AST · строки 18–57

```
19 Инициализирует — : FBaseAssetToolkit(InAssetEditor) , AssetEditor(InAssetEditor) , GraphTool(MakeShared<FDataLinkGraphEditorTool>(InAssetEditor)) , CompilerTool(MakeShared<FDataLinkGraphCompilerTool>(InAssetEditor)) , PreviewTool(MakeShared<FDataLinkPreviewTool>(InAssetEditor))
25 Записывает в LayoutAppendix значение TEXT("DataLinkGraphAssetEditor")
27 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName(TEXT("Standalone_Layout_V_1_0_") + LayoutAppendix)) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FDataLinkGraphEditorTool::GraphEditorTabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.3f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FDataLinkPreviewTool::PreviewTabID, ETabState::OpenedTab) ) ) )
```

<a id="sym-875304"></a>

## FDataLinkGraphAssetToolkit::GetDetailsView

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 59 · function

```
TSharedPtr<IDetailsView> FDataLinkGraphAssetToolkit::GetDetailsView() const
```

AST · строки 59–62

```
61 Возвращает DetailsView
```

<a id="sym-875305"></a>

## FDataLinkGraphAssetToolkit::RegisterToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 64 · function

```
void FDataLinkGraphAssetToolkit::RegisterToolbar()
```

AST · строки 64–81

```
66 Объявляет — FName ParentName;
67 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
69 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
70 Если (!ToolMenus || ToolMenus->IsMenuRegistered(MenuName))
72   Завершает вызов без значения
75 Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
77 Объявляет — UToolMenu* const ToolbarMenu = ToolMenus->RegisterMenu(MenuName, ParentName, EMultiBoxType::ToolBar);
78 Вызывает check(ToolbarMenu)
80 Вызывает CompilerTool->ExtendMenu(ToolbarMenu)
```

<a id="sym-875306"></a>

## FDataLinkGraphAssetToolkit::InitToolMenuContext

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 83 · function

```
void FDataLinkGraphAssetToolkit::InitToolMenuContext(FToolMenuContext & InMenuContext)
```

AST · строки 83–90

```
85 Вызывает FBaseAssetToolkit::InitToolMenuContext(InMenuContext)
87 Объявляет — UDataLinkGraphEditorMenuContext* Context = NewObject<UDataLinkGraphEditorMenuContext>();
88 Записывает в Context->ToolkitWeak значение SharedThis(this)
89 Вызывает InMenuContext.AddObject(Context)
```

<a id="sym-875307"></a>

## FDataLinkGraphAssetToolkit::CreateWidgets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 92 · function

```
void FDataLinkGraphAssetToolkit::CreateWidgets()
```

AST · строки 92–104

```
95 Вызывает RegisterToolbar()
96 Вызывает CreateEditorModeManager()
98 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
100 Вызывает GraphTool->CreateWidgets()
101 Вызывает PreviewTool->CreateWidgets()
103 Записывает в DetailsView значение CreateDetailsView()
```

<a id="sym-875308"></a>

## FDataLinkGraphAssetToolkit::CreateDetailsView

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 106 · function

```
TSharedRef<IDetailsView> FDataLinkGraphAssetToolkit::CreateDetailsView()
```

AST · строки 106–116

```
108 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
110 Объявляет — FDetailsViewArgs DetailsViewArgs;
111 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
112 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
113 Записывает в DetailsViewArgs.bHideSelectionTip значение true
115 Возвращает PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-875309"></a>

## FDataLinkGraphAssetToolkit::PostInitAssetEditor

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 118 · function

```
void FDataLinkGraphAssetToolkit::PostInitAssetEditor()
```

AST · строки 118–126

```
120 Вызывает FBaseAssetToolkit::PostInitAssetEditor()
122 Если (UDataLinkEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph())
124   Вызывает EdGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &FDataLinkGraphAssetToolkit::OnGraphChanged))
```

<a id="sym-875310"></a>

## FDataLinkGraphAssetToolkit::MapToolkitCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 128 · function

```
void FDataLinkGraphAssetToolkit::MapToolkitCommands()
```

AST · строки 128–135

```
130 Вызывает FBaseAssetToolkit::MapToolkitCommands()
132 Вызывает GraphTool->BindCommands(ToolkitCommands)
133 Вызывает CompilerTool->BindCommands(ToolkitCommands)
134 Вызывает PreviewTool->BindCommands(ToolkitCommands)
```

<a id="sym-875311"></a>

## FDataLinkGraphAssetToolkit::GetToolkitFName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 137 · function

```
FName FDataLinkGraphAssetToolkit::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "FDataLinkGraphAssetToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает TEXT("FDataLinkGraphAssetToolkit")
```

<a id="sym-875312"></a>

## FDataLinkGraphAssetToolkit::RegisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 142 · function

```
void FDataLinkGraphAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 142–154

```
145 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
147 Вызывает GraphTool->RegisterTabSpawners(InTabManager, AssetEditorTabsCategory)
148 Вызывает PreviewTool->RegisterTabSpawners(InTabManager, AssetEditorTabsCategory)
150 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FDataLinkGraphAssetToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-875313"></a>

## FDataLinkGraphAssetToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 156 · function

```
void FDataLinkGraphAssetToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 156–163

```
158 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
160 Вызывает GraphTool->UnregisterTabSpawners(InTabManager)
161 Вызывает PreviewTool->UnregisterTabSpawners(InTabManager)
162 Вызывает InTabManager->UnregisterTabSpawner(DetailsTabID)
```

<a id="sym-875314"></a>

## FDataLinkGraphAssetToolkit::OnGraphChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.cpp, строка 165 · function

```
void FDataLinkGraphAssetToolkit::OnGraphChanged(const FEdGraphEditAction & InAction)
```

AST · строки 165–171

```
167 Если (UDataLinkEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph())
169   Вызывает EdGraph->DirtyGraph()
```

<a id="sym-875315"></a>

## FDataLinkGraphAssetToolkit::FDataLinkGraphAssetToolkit

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 17 · prototype

```
FDataLinkGraphAssetToolkit::FDataLinkGraphAssetToolkit(UDataLinkGraphAssetEditor * InAssetEditor)
```

[Разбор связанной реализации](symbols-0876.md#sym-875303)

<a id="sym-875316"></a>

## FDataLinkGraphAssetToolkit::GetDetailsView

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 19 · prototype

```
TSharedPtr<IDetailsView> FDataLinkGraphAssetToolkit::GetDetailsView() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875304)

<a id="sym-875317"></a>

## FDataLinkGraphAssetToolkit::RegisterToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 22 · prototype

```
void FDataLinkGraphAssetToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0876.md#sym-875305)

Комментарий исходника

```
~ Begin FBaseAssetToolkit
```

<a id="sym-875318"></a>

## FDataLinkGraphAssetToolkit::InitToolMenuContext

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 23 · prototype

```
void FDataLinkGraphAssetToolkit::InitToolMenuContext(FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0876.md#sym-875306)

<a id="sym-875319"></a>

## FDataLinkGraphAssetToolkit::CreateWidgets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 24 · prototype

```
void FDataLinkGraphAssetToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0876.md#sym-875307)

<a id="sym-875320"></a>

## FDataLinkGraphAssetToolkit::CreateDetailsView

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 25 · prototype

```
TSharedRef<IDetailsView> FDataLinkGraphAssetToolkit::CreateDetailsView()
```

[Разбор связанной реализации](symbols-0876.md#sym-875308)

<a id="sym-875321"></a>

## FDataLinkGraphAssetToolkit::PostInitAssetEditor

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 26 · prototype

```
void FDataLinkGraphAssetToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0876.md#sym-875309)

<a id="sym-875322"></a>

## FDataLinkGraphAssetToolkit::MapToolkitCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 30 · prototype

```
void FDataLinkGraphAssetToolkit::MapToolkitCommands()
```

[Разбор связанной реализации](symbols-0876.md#sym-875310)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-875323"></a>

## FDataLinkGraphAssetToolkit::GetToolkitFName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 34 · prototype

```
FName FDataLinkGraphAssetToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875311)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-875324"></a>

## FDataLinkGraphAssetToolkit::RegisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 35 · prototype

```
void FDataLinkGraphAssetToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0876.md#sym-875312)

<a id="sym-875325"></a>

## FDataLinkGraphAssetToolkit::UnregisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 36 · prototype

```
void FDataLinkGraphAssetToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0876.md#sym-875313)

<a id="sym-875326"></a>

## FDataLinkGraphAssetToolkit::GetCompilerTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 39 · function

```
const FDataLinkGraphCompilerTool & FDataLinkGraphAssetToolkit::GetCompilerTool() const
```

Возвращает результат CompilerTool.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает CompilerTool.Get()
```

<a id="sym-875327"></a>

## FDataLinkGraphAssetToolkit::GetPreviewTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 44 · function

```
const FDataLinkPreviewTool & FDataLinkGraphAssetToolkit::GetPreviewTool() const
```

Возвращает результат PreviewTool.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–47

```
46 Возвращает PreviewTool.Get()
```

<a id="sym-875328"></a>

## FDataLinkGraphAssetToolkit::OnGraphChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphAssetToolkit.h, строка 50 · prototype

```
void FDataLinkGraphAssetToolkit::OnGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0876.md#sym-875314)

<a id="sym-875329"></a>

## FDataLinkGraphCommands::FDataLinkGraphCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphCommands.cpp, строка 9 · function

```
FDataLinkGraphCommands::FDataLinkGraphCommands()
```

AST · строки 9–15

```
10 Инициализирует — : TCommands(TEXT("DataLinkGraph") , LOCTEXT("DataLinkGraph", "Data Link Graph") , NAME_None , FDataLinkEditorStyle::Get().GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-875330"></a>

## FDataLinkGraphCommands::RegisterCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphCommands.cpp, строка 17 · function

```
void FDataLinkGraphCommands::RegisterCommands()
```

AST · строки 17–48

```
19 Вызывает UI_COMMAND(Compile , "Compile" , "Compiles the data link graph" , EUserInterfaceActionType::Button , FInputChord())
25 Вызывает UI_COMMAND(RunPreview , "Preview" , "Triggers execution of the data link graph with the given input data" , EUserInterfaceActionType::Button , FInputChord())
31 Вызывает UI_COMMAND(StopPreview , "Stop" , "Stops the active preview execution" , EUserInterfaceActionType::Button , FInputChord())
37 Вызывает UI_COMMAND(ClearPreviewOutput , "Clear Output" , "Clears the output data from the last execution." , EUserInterfaceActionType::Button , FInputChord())
43 Вызывает UI_COMMAND(ClearPreviewCache , "Clear Cache" , "Clears the cached node data from previous executions." , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-875331"></a>

## FDataLinkGraphCommands::FDataLinkGraphCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphCommands.h, строка 10 · prototype

```
FDataLinkGraphCommands::FDataLinkGraphCommands()
```

[Разбор связанной реализации](symbols-0876.md#sym-875329)

<a id="sym-875332"></a>

## FDataLinkGraphCommands::RegisterCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphCommands.h, строка 13 · prototype

```
void FDataLinkGraphCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0876.md#sym-875330)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-875333"></a>

## UDataLinkGraphEditorMenuContext::FindPreviewOutputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphEditorMenuContext.cpp, строка 9 · function

```
FConstStructView UDataLinkGraphEditorMenuContext::FindPreviewOutputData() const
```

AST · строки 9–24

```
11 Объявляет — TSharedPtr<FDataLinkGraphAssetToolkit> Toolkit = ToolkitWeak.Pin();
12 Если (!Toolkit.IsValid())
14   Возвращает FConstStructView()
17 Объявляет — const UDataLinkPreviewData* const PreviewData = Toolkit->GetPreviewTool().GetPreviewData();
18 Если (!PreviewData)
20   Возвращает FConstStructView()
23 Возвращает PreviewData->OutputData
```

<a id="sym-875334"></a>

## UDataLinkGraphEditorMenuContext::GetAssetPath

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphEditorMenuContext.cpp, строка 26 · function

```
FString UDataLinkGraphEditorMenuContext::GetAssetPath() const
```

AST · строки 26–52

```
28 Объявляет — TSharedPtr<FDataLinkGraphAssetToolkit> Toolkit = ToolkitWeak.Pin();
29 Если (!Toolkit.IsValid())
31   Возвращает FString()
34 Объявляет — const TArray<UObject*>* Objects = Toolkit->GetObjectsCurrentlyBeingEdited();
35 Если (!Objects || Objects->IsEmpty())
37   Возвращает FString()
40 Объявляет — UObject* const Object = (*Objects)[0];
41 Если (!Object)
43   Возвращает FString()
46 Если (const UPackage* Package = Object->GetPackage())
48   Возвращает FPaths::GetPath(Package->GetPathName())
51 Возвращает FString()
```

<a id="sym-875335"></a>

## UDataLinkGraphEditorMenuContext::FindPreviewOutputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphEditorMenuContext.h, строка 19 · prototype

```
FConstStructView UDataLinkGraphEditorMenuContext::FindPreviewOutputData() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875333)

Комментарий исходника

```
~ Begin IDataLinkEditorMenuContext
```

<a id="sym-875336"></a>

## UDataLinkGraphEditorMenuContext::GetAssetPath

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphEditorMenuContext.h, строка 20 · prototype

```
FString UDataLinkGraphEditorMenuContext::GetAssetPath() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875334)

<a id="sym-875337"></a>

## UDataLinkGraphFactory::UDataLinkGraphFactory

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.cpp, строка 11 · function

```
UDataLinkGraphFactory::UDataLinkGraphFactory()
```

AST · строки 11–17

```
13 Записывает в SupportedClass значение UDataLinkGraph::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditorImport значение false
16 Записывает в bEditAfterNew значение true
```

<a id="sym-875338"></a>

## UDataLinkGraphFactory::GetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.cpp, строка 19 · function

```
FText UDataLinkGraphFactory::GetDisplayName() const
```

AST · строки 19–22

```
21 Возвращает SupportedClass ? SupportedClass->GetDisplayNameText() : Super::GetDisplayName()
```

<a id="sym-875339"></a>

## UDataLinkGraphFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.cpp, строка 24 · function

```
FString UDataLinkGraphFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewDataGraph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–28

```
27 Возвращает TEXT("NewDataGraph")
```

<a id="sym-875340"></a>

## UDataLinkGraphFactory::GetMenuCategories

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.cpp, строка 30 · function

```
uint32 UDataLinkGraphFactory::GetMenuCategories() const
```

AST · строки 30–34

```
32 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
33 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-875341"></a>

## UDataLinkGraphFactory::FactoryCreateNew

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.cpp, строка 36 · function

```
UObject * UDataLinkGraphFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 36–57

```
38 Если (!ensure(SupportedClass == InClass))
40   Возвращает nullptr
43 Объявляет — UDataLinkGraph* DataLinkGraph = NewObject<UDataLinkGraph>(InParent, InName, InFlags);
44 Вызывает check(DataLinkGraph)
46 Записывает в DataLinkGraph->EdGraph значение FBlueprintEditorUtils::CreateNewGraph(DataLinkGraph , NAME_None , UDataLinkEdGraph::StaticClass() , UDataLinkEdGraphSchema::StaticClass())
50 Вызывает check(DataLinkGraph->EdGraph)
52 Объявляет — const UEdGraphSchema* Schema = DataLinkGraph->EdGraph->GetSchema();
53 Вызывает check(Schema)
54 Вызывает Schema->CreateDefaultNodesForGraph(*DataLinkGraph->EdGraph)
56 Возвращает DataLinkGraph
```

<a id="sym-875342"></a>

## UDataLinkGraphFactory::UDataLinkGraphFactory

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.h, строка 14 · prototype

```
UDataLinkGraphFactory::UDataLinkGraphFactory()
```

[Разбор связанной реализации](symbols-0876.md#sym-875337)

<a id="sym-875343"></a>

## UDataLinkGraphFactory::GetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.h, строка 17 · prototype

```
FText UDataLinkGraphFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875338)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-875344"></a>

## UDataLinkGraphFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.h, строка 18 · prototype

```
FString UDataLinkGraphFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875339)

<a id="sym-875345"></a>

## UDataLinkGraphFactory::GetMenuCategories

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.h, строка 19 · prototype

```
uint32 UDataLinkGraphFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875340)

<a id="sym-875346"></a>

## UDataLinkGraphFactory::FactoryCreateNew

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DataLinkGraphFactory.h, строка 20 · prototype

```
UObject * UDataLinkGraphFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0876.md#sym-875341)

<a id="sym-875347"></a>

## UE::DataLink::Private::MakeArrayIndexWidget

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.cpp, строка 14 · function

```
TSharedRef<SWidget> UE::DataLink::Private::MakeArrayIndexWidget(int32 InArrayIndex)
```

AST · строки 14–48

```
16 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(INVTEXT("[")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(InArrayIndex)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(INVTEXT("]")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-875348"></a>

## FDataLinkInputDataCustomization::CustomizeHeader

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.cpp, строка 51 · function

```
void FDataLinkInputDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 51–87

```
53 Записывает в DisplayNameHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataLinkInputData, DisplayName)).ToSharedRef()
54 Вызывает DisplayNameHandle->MarkHiddenByCustomization()
56 Объявляет — TSharedRef<SHorizontalBox> NameBox = SNew(SHorizontalBox);
58 Объявляет — const int32 ArrayIndex = InPropertyHandle->GetArrayIndex();
59 Если (ArrayIndex != INDEX_NONE)
61   Операция — NameBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ UE::DataLink::Private::MakeArrayIndexWidget(ArrayIndex) ]
70 Операция — NameBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5, 0, 0, 0) [ SNew(STextBlock) .Text(this, &FDataLinkInputDataCustomization::GetInputDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
81 Операция — InHeaderRow .ShouldAutoExpand(true) .NameContent() [ NameBox ]
```

<a id="sym-875349"></a>

## FDataLinkInputDataCustomization::CustomizeChildren

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.cpp, строка 89 · function

```
void FDataLinkInputDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 89–94

```
91 Объявляет — const TSharedRef<IPropertyHandle> DataHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataLinkInputData, Data)).ToSharedRef();
92 Вызывает DataHandle->MarkHiddenByCustomization()
93 Вызывает InChildBuilder.AddCustomBuilder(MakeShared<FInstancedStructDataDetails>(DataHandle))
```

<a id="sym-875350"></a>

## FDataLinkInputDataCustomization::GetInputDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.cpp, строка 96 · function

```
FText FDataLinkInputDataCustomization::GetInputDisplayName() const
```

AST · строки 96–104

```
98 Объявляет — FText InputDisplayName;
99 Если (DisplayNameHandle.IsValid())
101   Вызывает DisplayNameHandle->GetValueAsDisplayText(InputDisplayName)
103 Возвращает InputDisplayName
```

<a id="sym-875351"></a>

## FDataLinkInputDataCustomization::MakeInstance

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.h, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FDataLinkInputDataCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDataLinkInputDataCustomization>()
```

<a id="sym-875352"></a>

## FDataLinkInputDataCustomization::CustomizeHeader

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.h, строка 17 · prototype

```
void FDataLinkInputDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0876.md#sym-875348)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-875353"></a>

## FDataLinkInputDataCustomization::CustomizeChildren

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.h, строка 18 · prototype

```
void FDataLinkInputDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0876.md#sym-875349)

<a id="sym-875354"></a>

## FDataLinkInputDataCustomization::GetInputDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInputDataCustomization.h, строка 22 · prototype

```
FText FDataLinkInputDataCustomization::GetInputDisplayName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875350)

Комментарий исходника

```
Returns the current value of the input display name property handle
```

<a id="sym-875355"></a>

## FDataLinkInstanceCustomization::FDataLinkInstanceCustomization

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 13 · function

```
FDataLinkInstanceCustomization::FDataLinkInstanceCustomization(bool bInGenerateHeader)
```

AST · строки 13–16

```
14 Инициализирует — : bGenerateHeader(bInGenerateHeader)
15 Пустое тело функции.
```

<a id="sym-875356"></a>

## FDataLinkInstanceCustomization::~FDataLinkInstanceCustomization

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 18 · function

```
FDataLinkInstanceCustomization::~FDataLinkInstanceCustomization()
```

AST · строки 18–21

```
20 Вызывает UDataLinkGraph::OnGraphCompiled().RemoveAll(this)
```

<a id="sym-875357"></a>

## FDataLinkInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 23 · function

```
void FDataLinkInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 23–50

```
25 Вызывает UDataLinkGraph::OnGraphCompiled().AddSP(this, &FDataLinkInstanceCustomization::OnGraphCompiled)
27 Записывает в DataLinkGraphHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataLinkInstance, DataLinkGraph))
28 Вызывает check(DataLinkGraphHandle.IsValid())
29 Вызывает DataLinkGraphHandle->MarkHiddenByCustomization()
30 Вызывает DataLinkGraphHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDataLinkInstanceCustomization::OnGraphChanged))
32 Записывает в InputDataHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataLinkInstance, InputData))
33 Вызывает check(InputDataHandle.IsValid())
34 Вызывает InputDataHandle->MarkHiddenByCustomization()
36 Если (bGenerateHeader)
38   Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ DataLinkGraphHandle->CreatePropertyValueWidget() ]
49 Вызывает UpdateInputData()
```

<a id="sym-875358"></a>

## FDataLinkInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 52 · function

```
void FDataLinkInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 52–70

```
54 Вызывает check(InputDataHandle.IsValid())
56 Вызывает UpdateInputData()
58 Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShared<FDetailArrayBuilder>(InputDataHandle.ToSharedRef() , /*bGenerateHeader*/false , /*bDisplayResetToDefault*/false , /*DisplayElementNum*/false);
63 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [](TSharedRef<IPropertyHandle> InElementHandle, int32 InIndex, IDetailChildrenBuilder& InChildBuilder) { InChildBuilder.AddProperty(InElementHandle); }))
69 Вызывает InChildBuilder.AddCustomBuilder(ArrayBuilder)
```

<a id="sym-875359"></a>

## FDataLinkInstanceCustomization::CustomizeChildren::__anon84e054090102

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 65 · function

```
FDataLinkInstanceCustomization::CustomizeChildren::__anon84e054090102(TSharedRef<IPropertyHandle> InElementHandle, int32 InIndex, IDetailChildrenBuilder& InChildBuilder)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Вызывает InChildBuilder.AddProperty(InElementHandle)
```

<a id="sym-875360"></a>

## FDataLinkInstanceCustomization::OnGraphCompiled

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 72 · function

```
void FDataLinkInstanceCustomization::OnGraphCompiled(UDataLinkGraph * InDataLinkGraph)
```

AST · строки 72–78

```
74 Если (InDataLinkGraph == GetDataLinkGraph())
76   Вызывает OnGraphChanged()
```

<a id="sym-875361"></a>

## FDataLinkInstanceCustomization::GetDataLinkGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 80 · function

```
UDataLinkGraph * FDataLinkInstanceCustomization::GetDataLinkGraph() const
```

AST · строки 80–88

```
82 Объявляет — UObject* DataLink = nullptr;
83 Если (DataLinkGraphHandle.IsValid() && DataLinkGraphHandle->GetValue(DataLink) == FPropertyAccess::Success)
85   Возвращает Cast<UDataLinkGraph>(DataLink)
87 Возвращает nullptr
```

<a id="sym-875362"></a>

## FDataLinkInstanceCustomization::GetInputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 90 · function

```
TArray<FDataLinkInputData> * FDataLinkInstanceCustomization::GetInputData() const
```

AST · строки 90–98

```
92 Объявляет — void* RawData = nullptr;
93 Если (InputDataHandle.IsValid() && InputDataHandle->GetValueData(RawData) == FPropertyAccess::Success)
95   Возвращает static_cast<TArray<FDataLinkInputData>*>(RawData)
97 Возвращает nullptr
```

<a id="sym-875363"></a>

## FDataLinkInstanceCustomization::OnGraphChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 100 · function

```
void FDataLinkInstanceCustomization::OnGraphChanged()
```

AST · строки 100–110

```
102 Если (!InputDataHandle.IsValid())
104   Завершает вызов без значения
107 Вызывает InputDataHandle->NotifyPreChange()
108 Вызывает UpdateInputData()
109 Вызывает InputDataHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-875364"></a>

## FDataLinkInstanceCustomization::UpdateInputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.cpp, строка 112 · function

```
void FDataLinkInstanceCustomization::UpdateInputData()
```

AST · строки 112–118

```
114 Если (TArray<FDataLinkInputData>* InputData = GetInputData())
116   Вызывает UE::DataLink::SetInputData(GetDataLinkGraph(), *InputData)
```

<a id="sym-875365"></a>

## FDataLinkInstanceCustomization::MakeInstance

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FDataLinkInstanceCustomization::MakeInstance(bool bInGenerateHeader)
```

AST · строки 14–17

```
16 Возвращает MakeShared<FDataLinkInstanceCustomization>(bInGenerateHeader)
```

<a id="sym-875366"></a>

## FDataLinkInstanceCustomization::FDataLinkInstanceCustomization

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 19 · prototype

```
FDataLinkInstanceCustomization::FDataLinkInstanceCustomization(bool bInGenerateHeader)
```

[Разбор связанной реализации](symbols-0876.md#sym-875355)

<a id="sym-875367"></a>

## FDataLinkInstanceCustomization::CustomizeHeader

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 25 · prototype

```
void FDataLinkInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0876.md#sym-875357)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-875368"></a>

## FDataLinkInstanceCustomization::CustomizeChildren

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 26 · prototype

```
void FDataLinkInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0876.md#sym-875358)

<a id="sym-875369"></a>

## FDataLinkInstanceCustomization::OnGraphCompiled

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 29 · prototype

```
void FDataLinkInstanceCustomization::OnGraphCompiled(UDataLinkGraph * InDataLinkGraph)
```

[Разбор связанной реализации](symbols-0876.md#sym-875360)

<a id="sym-875370"></a>

## FDataLinkInstanceCustomization::GetDataLinkGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 31 · prototype

```
UDataLinkGraph * FDataLinkInstanceCustomization::GetDataLinkGraph() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875361)

<a id="sym-875371"></a>

## FDataLinkInstanceCustomization::GetInputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 33 · prototype

```
TArray<FDataLinkInputData> * FDataLinkInstanceCustomization::GetInputData() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875362)

<a id="sym-875372"></a>

## FDataLinkInstanceCustomization::OnGraphChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 35 · prototype

```
void FDataLinkInstanceCustomization::OnGraphChanged()
```

[Разбор связанной реализации](symbols-0876.md#sym-875363)

<a id="sym-875373"></a>

## FDataLinkInstanceCustomization::UpdateInputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/DetailsView/DataLinkInstanceCustomization.h, строка 36 · prototype

```
void FDataLinkInstanceCustomization::UpdateInputData()
```

[Разбор связанной реализации](symbols-0876.md#sym-875364)

<a id="sym-875374"></a>

## FDataLinkGraphEditorTool::FDataLinkGraphEditorTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 22 · function

```
FDataLinkGraphEditorTool::FDataLinkGraphEditorTool(UDataLinkGraphAssetEditor * InAssetEditor)
```

AST · строки 22–26

```
23 Инициализирует — : AssetEditor(InAssetEditor) , GraphEditorCommands(MakeShared<FUICommandList>())
25 Пустое тело функции.
```

<a id="sym-875375"></a>

## FDataLinkGraphEditorTool::BindCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 28 · function

```
void FDataLinkGraphEditorTool::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 28–62

```
30 Вызывает GraphEditorCommands->Append(InCommandList)
32 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
34 Вызывает GraphEditorCommands->MapAction(GenericCommands.SelectAll , FExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::SelectAllNodes) )
38 Вызывает GraphEditorCommands->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::DeleteSelectedNodes) , FCanExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CanDeleteSelectedNodes) )
43 Вызывает GraphEditorCommands->MapAction(GenericCommands.Copy , FExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CopySelectedNodes) , FCanExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CanCopySelectedNodes) )
48 Вызывает GraphEditorCommands->MapAction(GenericCommands.Cut , FExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CutSelectedNodes) , FCanExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CanCutSelectedNodes) )
53 Вызывает GraphEditorCommands->MapAction(GenericCommands.Paste , FExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::PasteNodes) , FCanExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CanPasteNodes) )
58 Вызывает GraphEditorCommands->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::DuplicateSelectedNodes) , FCanExecuteAction::CreateSP(this, &FDataLinkGraphEditorTool::CanCopySelectedNodes) )
```

<a id="sym-875376"></a>

## FDataLinkGraphEditorTool::RegisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 64 · function

```
void FDataLinkGraphEditorTool::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InAssetEditorTabsCategory)
```

AST · строки 64–70

```
66 Вызывает InTabManager->RegisterTabSpawner(GraphEditorTabID, FOnSpawnTab::CreateSP(this, &FDataLinkGraphEditorTool::SpawnTab)) .SetDisplayName(LOCTEXT("Graph", "Graph")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
```

<a id="sym-875377"></a>

## FDataLinkGraphEditorTool::UnregisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 72 · function

```
void FDataLinkGraphEditorTool::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление InTabManager->UnregisterTabSpawner с аргументами GraphEditorTabID. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает InTabManager->UnregisterTabSpawner(GraphEditorTabID)
```

<a id="sym-875378"></a>

## FDataLinkGraphEditorTool::CreateWidgets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 77 · function

```
void FDataLinkGraphEditorTool::CreateWidgets()
```

AST · строки 77–93

```
79 Объявляет — FGraphAppearanceInfo AppearanceInfo;
80 Записывает в AppearanceInfo.CornerText значение LOCTEXT("GraphCornerText", "DATA LINK")
82 Объявляет — SGraphEditor::FGraphEditorEvents Events;
83 Записывает в Events.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FDataLinkGraphEditorTool::OnSelectedNodesChanged)
85 Записывает в GraphEditor значение SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(AppearanceInfo) .GraphToEdit(AssetEditor->GetDataLinkEdGraph()) .GraphEvents(Events) .AutoExpandActionMenu(true) .ShowGraphStateOverlay(false)
```

<a id="sym-875379"></a>

## FDataLinkGraphEditorTool::SelectAllNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 95 · function

```
void FDataLinkGraphEditorTool::SelectAllNodes()
```

AST · строки 95–101

```
97 Если (GraphEditor.IsValid())
99   Вызывает GraphEditor->SelectAllNodes()
```

<a id="sym-875380"></a>

## FDataLinkGraphEditorTool::CanDeleteSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 103 · function

```
bool FDataLinkGraphEditorTool::CanDeleteSelectedNodes() const
```

AST · строки 103–122

```
105 Если (!GraphEditor.IsValid())
107   Возвращает false
110 Объявляет — int32 DeletableNodes = 0;
112 Перебор — for (const UObject* SelectedNode : GraphEditor->GetSelectedNodes())
114   Объявляет — const UEdGraphNode* Node = Cast<UEdGraphNode>(SelectedNode);
115   Если (Node && Node->CanUserDeleteNode())
117     Операция — ++DeletableNodes
121 Возвращает DeletableNodes > 0
```

<a id="sym-875381"></a>

## FDataLinkGraphEditorTool::DeleteSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 124 · function

```
void FDataLinkGraphEditorTool::DeleteSelectedNodes()
```

AST · строки 124–165

```
126 Если (!GraphEditor.IsValid())
128   Завершает вызов без значения
131 Объявляет — UEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph();
132 Если (!EdGraph)
134   Завершает вызов без значения
138 Объявляет — TArray<UEdGraphNode*> NodesToDelete;
140 Объявляет — const TSet<UObject*>& SelectedNodes = GraphEditor->GetSelectedNodes();
141 Вызывает NodesToDelete.Reserve(SelectedNodes.Num())
143 Перебор — for (UObject* SelectedNode : SelectedNodes)
145   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(SelectedNode);
146   Если (Node && Node->CanUserDeleteNode())
148     Вызывает NodesToDelete.Add(Node)
153 Если (NodesToDelete.IsEmpty())
155   Завершает вызов без значения
158 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteSelectedNodes", "Delete Selected Nodes"));
159 Вызывает EdGraph->Modify()
161 Перебор — for (UEdGraphNode* Node : NodesToDelete)
163   Вызывает EdGraph->RemoveNode(Node)
```

<a id="sym-875382"></a>

## FDataLinkGraphEditorTool::CanCopySelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 167 · function

```
bool FDataLinkGraphEditorTool::CanCopySelectedNodes() const
```

Возвращает результат CanDuplicateSelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает CanDuplicateSelectedNodes()
```

<a id="sym-875383"></a>

## FDataLinkGraphEditorTool::CopySelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 172 · function

```
void FDataLinkGraphEditorTool::CopySelectedNodes()
```

Передаёт управление CopySelectedNodesInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает CopySelectedNodesInternal()
```

<a id="sym-875384"></a>

## FDataLinkGraphEditorTool::CanCutSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 177 · function

```
bool FDataLinkGraphEditorTool::CanCutSelectedNodes() const
```

AST · строки 177–180

```
179 Возвращает CanCopySelectedNodes() && CanDeleteSelectedNodes()
```

<a id="sym-875385"></a>

## FDataLinkGraphEditorTool::CutSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 182 · function

```
void FDataLinkGraphEditorTool::CutSelectedNodes()
```

AST · строки 182–203

```
184 Объявляет — UEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph();
185 Если (!EdGraph)
187   Завершает вызов без значения
190 Объявляет — TSet<UObject*> CopiedNodes = CopySelectedNodesInternal();
191 Если (CopiedNodes.IsEmpty())
193   Завершает вызов без значения
196 Объявляет — FScopedTransaction Transaction(LOCTEXT("CutSelectedNodes", "Cut Selected Nodes"));
197 Вызывает EdGraph->Modify()
199 Перебор — for (UObject* Node : CopiedNodes)
201   Вызывает EdGraph->RemoveNode(CastChecked<UEdGraphNode>(Node))
```

<a id="sym-875386"></a>

## FDataLinkGraphEditorTool::CanPasteNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 205 · function

```
bool FDataLinkGraphEditorTool::CanPasteNodes() const
```

AST · строки 205–221

```
207 Если (!GraphEditor.IsValid())
209   Возвращает false
212 Объявляет — UEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph();
213 Если (!EdGraph)
215   Возвращает false
218 Объявляет — FString ClipboardContent;
219 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
220 Возвращает FEdGraphUtilities::CanImportNodesFromText(EdGraph, ClipboardContent)
```

<a id="sym-875387"></a>

## FDataLinkGraphEditorTool::PasteNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 223 · function

```
void FDataLinkGraphEditorTool::PasteNodes()
```

AST · строки 223–284

```
225 Если (!GraphEditor.IsValid())
227   Завершает вызов без значения
230 Объявляет — UEdGraph* EdGraph = AssetEditor->GetDataLinkEdGraph();
231 Если (!EdGraph)
233   Завершает вызов без значения
236 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteNodes", "Paste Nodes"));
237 Вызывает EdGraph->Modify()
240 Вызывает GraphEditor->ClearSelectionSet()
243 Объявляет — FString TextToImport;
244 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
247 Объявляет — TSet<UEdGraphNode*> PastedNodes;
248 Вызывает FEdGraphUtilities::ImportNodesFromText(EdGraph, TextToImport, /*out*/ PastedNodes)
250 Если (PastedNodes.IsEmpty())
252   Завершает вызов без значения
256 Объявляет — FVector2f AverageNodePosition = FVector2f::ZeroVector;
258 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
260   Обновляет AverageNodePosition.X операцией += с PastedNode->NodePosX
261   Обновляет AverageNodePosition.Y операцией += с PastedNode->NodePosY
263 Обновляет AverageNodePosition операцией /= с PastedNodes.Num()
266 Объявляет — const FVector2f PasteLocation = GraphEditor->GetPasteLocation2f();
267 Объявляет — const uint32 SnapGridSize = SNodePanel::GetSnapGridSize();
269 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
272   Вызывает GraphEditor->SetNodeSelection(PastedNode, /*bSelect*/true)
274   Записывает в PastedNode->NodePosX значение (PastedNode->NodePosX - AverageNodePosition.X) + PasteLocation.X
275   Записывает в PastedNode->NodePosY значение (PastedNode->NodePosY - AverageNodePosition.Y) + PasteLocation.Y
277   Вызывает PastedNode->SnapToGrid(SnapGridSize)
280   Вызывает PastedNode->CreateNewGuid()
283 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-875388"></a>

## FDataLinkGraphEditorTool::CanDuplicateSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 286 · function

```
bool FDataLinkGraphEditorTool::CanDuplicateSelectedNodes() const
```

AST · строки 286–305

```
288 Если (!GraphEditor.IsValid())
290   Возвращает false
293 Объявляет — int32 CanDuplicateCount = 0;
295 Перебор — for (const UObject* SelectedNode : GraphEditor->GetSelectedNodes())
297   Объявляет — const UEdGraphNode* Node = Cast<UEdGraphNode>(SelectedNode);
298   Если (Node && Node->CanDuplicateNode())
300     Операция — ++CanDuplicateCount
304 Возвращает CanDuplicateCount > 0
```

<a id="sym-875389"></a>

## FDataLinkGraphEditorTool::DuplicateSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 307 · function

```
void FDataLinkGraphEditorTool::DuplicateSelectedNodes()
```

AST · строки 307–311

```
309 Вызывает CopySelectedNodes()
310 Вызывает PasteNodes()
```

<a id="sym-875390"></a>

## FDataLinkGraphEditorTool::CopySelectedNodesInternal

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 313 · function

```
TSet<UObject * > FDataLinkGraphEditorTool::CopySelectedNodesInternal()
```

AST · строки 313–342

```
315 Если (!GraphEditor.IsValid())
317   Возвращает {}
321 Объявляет — TSet<UObject*> NodesToCopy = GraphEditor->GetSelectedNodes();
324 Цикл — for (TSet<UObject*>::TIterator Iter(NodesToCopy); Iter; ++Iter)
326   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*Iter);
327   Если (Node && Node->CanDuplicateNode())
329     Вызывает Node->PrepareForCopying()
331   Иначе
333     Вызывает Iter.RemoveCurrent()
337 Объявляет — FString ExportedText;
338 Вызывает FEdGraphUtilities::ExportNodesToText(NodesToCopy, ExportedText)
339 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
341 Возвращает NodesToCopy
```

<a id="sym-875391"></a>

## FDataLinkGraphEditorTool::SpawnTab

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 344 · function

```
TSharedRef<SDockTab> FDataLinkGraphEditorTool::SpawnTab(const FSpawnTabArgs & InTabArgs) const
```

AST · строки 344–351

```
346 Возвращает SNew(SDockTab) .Label(LOCTEXT("GraphTitle", "Graph")) [ GraphEditor.ToSharedRef() ]
```

<a id="sym-875392"></a>

## FDataLinkGraphEditorTool::OnSelectedNodesChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.cpp, строка 353 · function

```
void FDataLinkGraphEditorTool::OnSelectedNodesChanged(const TSet<UObject * > & InSelectionSet)
```

AST · строки 353–362

```
355 Если (TSharedPtr<FDataLinkGraphAssetToolkit> Toolkit = AssetEditor->GetToolkit())
357   Если (TSharedPtr<IDetailsView> DetailsView = Toolkit->GetDetailsView())
359     Вызывает DetailsView->SetObjects(InSelectionSet.Array())
```

<a id="sym-875393"></a>

## FDataLinkGraphEditorTool::FDataLinkGraphEditorTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 24 · prototype

```
FDataLinkGraphEditorTool::FDataLinkGraphEditorTool(UDataLinkGraphAssetEditor * InAssetEditor)
```

[Разбор связанной реализации](symbols-0876.md#sym-875374)

<a id="sym-875394"></a>

## FDataLinkGraphEditorTool::BindCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 26 · prototype

```
void FDataLinkGraphEditorTool::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0876.md#sym-875375)

<a id="sym-875395"></a>

## FDataLinkGraphEditorTool::RegisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 28 · prototype

```
void FDataLinkGraphEditorTool::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InAssetEditorTabsCategory)
```

[Разбор связанной реализации](symbols-0876.md#sym-875376)

<a id="sym-875396"></a>

## FDataLinkGraphEditorTool::UnregisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 29 · prototype

```
void FDataLinkGraphEditorTool::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0876.md#sym-875377)

<a id="sym-875397"></a>

## FDataLinkGraphEditorTool::CreateWidgets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 31 · prototype

```
void FDataLinkGraphEditorTool::CreateWidgets()
```

[Разбор связанной реализации](symbols-0876.md#sym-875378)

<a id="sym-875398"></a>

## FDataLinkGraphEditorTool::SelectAllNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 34 · prototype

```
void FDataLinkGraphEditorTool::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875379)

<a id="sym-875399"></a>

## FDataLinkGraphEditorTool::CanDeleteSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 36 · prototype

```
bool FDataLinkGraphEditorTool::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875380)

<a id="sym-875400"></a>

## FDataLinkGraphEditorTool::DeleteSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 37 · prototype

```
void FDataLinkGraphEditorTool::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875381)

<a id="sym-875401"></a>

## FDataLinkGraphEditorTool::CanCopySelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 39 · prototype

```
bool FDataLinkGraphEditorTool::CanCopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875382)

<a id="sym-875402"></a>

## FDataLinkGraphEditorTool::CopySelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 40 · prototype

```
void FDataLinkGraphEditorTool::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875383)

<a id="sym-875403"></a>

## FDataLinkGraphEditorTool::CanCutSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 42 · prototype

```
bool FDataLinkGraphEditorTool::CanCutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875384)

<a id="sym-875404"></a>

## FDataLinkGraphEditorTool::CutSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 43 · prototype

```
void FDataLinkGraphEditorTool::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875385)

<a id="sym-875405"></a>

## FDataLinkGraphEditorTool::CanPasteNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 45 · prototype

```
bool FDataLinkGraphEditorTool::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875386)

<a id="sym-875406"></a>

## FDataLinkGraphEditorTool::PasteNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 46 · prototype

```
void FDataLinkGraphEditorTool::PasteNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875387)

<a id="sym-875407"></a>

## FDataLinkGraphEditorTool::CanDuplicateSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 48 · prototype

```
bool FDataLinkGraphEditorTool::CanDuplicateSelectedNodes() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875388)

<a id="sym-875408"></a>

## FDataLinkGraphEditorTool::DuplicateSelectedNodes

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 49 · prototype

```
void FDataLinkGraphEditorTool::DuplicateSelectedNodes()
```

[Разбор связанной реализации](symbols-0876.md#sym-875389)

<a id="sym-875409"></a>

## FDataLinkGraphEditorTool::CopySelectedNodesInternal

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 52 · prototype

```
TSet<UObject * > FDataLinkGraphEditorTool::CopySelectedNodesInternal()
```

[Разбор связанной реализации](symbols-0876.md#sym-875390)

<a id="sym-875410"></a>

## FDataLinkGraphEditorTool::SpawnTab

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 54 · prototype

```
TSharedRef<SDockTab> FDataLinkGraphEditorTool::SpawnTab(const FSpawnTabArgs & InTabArgs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875391)

<a id="sym-875411"></a>

## FDataLinkGraphEditorTool::OnSelectedNodesChanged

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Graph/DataLinkGraphEditorTool.h, строка 56 · prototype

```
void FDataLinkGraphEditorTool::OnSelectedNodesChanged(const TSet<UObject * > & InSelectionSet)
```

[Разбор связанной реализации](symbols-0876.md#sym-875392)

<a id="sym-875412"></a>

## FDataLinkPreviewTool::FDataLinkPreviewTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 28 · function

```
FDataLinkPreviewTool::FDataLinkPreviewTool(UDataLinkGraphAssetEditor * InAssetEditor)
```

AST · строки 28–31

```
29 Инициализирует — : AssetEditor(InAssetEditor)
30 Пустое тело функции.
```

<a id="sym-875413"></a>

## FDataLinkPreviewTool::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 33 · function

```
void FDataLinkPreviewTool::Initialize()
```

AST · строки 33–37

```
35 Записывает в PreviewData значение NewObject<UDataLinkPreviewData>(GetTransientPackage())
36 Записывает в PreviewData->DataLinkInstance.DataLinkGraph значение AssetEditor->GetDataLinkGraph()
```

<a id="sym-875414"></a>

## FDataLinkPreviewTool::BindCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 39 · function

```
void FDataLinkPreviewTool::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 39–58

```
41 Объявляет — const FDataLinkGraphCommands& GraphCommands = FDataLinkGraphCommands::Get();
43 Вызывает InCommandList->MapAction(GraphCommands.RunPreview , FExecuteAction::CreateSP(this, &FDataLinkPreviewTool::RunPreview) , FCanExecuteAction::CreateSP(this, &FDataLinkPreviewTool::CanRunPreview))
47 Вызывает InCommandList->MapAction(GraphCommands.StopPreview , FExecuteAction::CreateSP(this, &FDataLinkPreviewTool::StopPreview) , FCanExecuteAction::CreateSP(this, &FDataLinkPreviewTool::CanStopPreview))
51 Вызывает InCommandList->MapAction(GraphCommands.ClearPreviewOutput , FExecuteAction::CreateSP(this, &FDataLinkPreviewTool::ClearOutput) , FCanExecuteAction::CreateSP(this, &FDataLinkPreviewTool::CanClearOutput))
55 Вызывает InCommandList->MapAction(GraphCommands.ClearPreviewCache , FExecuteAction::CreateSP(this, &FDataLinkPreviewTool::ClearCache) , FCanExecuteAction::CreateSP(this, &FDataLinkPreviewTool::CanClearCache))
```

<a id="sym-875415"></a>

## FDataLinkPreviewTool::RegisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 60 · function

```
void FDataLinkPreviewTool::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InAssetEditorTabsCategory)
```

AST · строки 60–66

```
62 Вызывает InTabManager->RegisterTabSpawner(PreviewTabID, FOnSpawnTab::CreateSP(this, &FDataLinkPreviewTool::SpawnTab)) .SetDisplayName(LOCTEXT("Preview", "Preview")) .SetGroup(InAssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FDataLinkEditorStyle::Get().GetStyleSetName(), "DataLinkGraph.Preview"))
```

<a id="sym-875416"></a>

## FDataLinkPreviewTool::UnregisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 68 · function

```
void FDataLinkPreviewTool::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление InTabManager->UnregisterTabSpawner с аргументами PreviewTabID. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает InTabManager->UnregisterTabSpawner(PreviewTabID)
```

<a id="sym-875417"></a>

## FDataLinkPreviewTool::CreateWidgets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 73 · function

```
void FDataLinkPreviewTool::CreateWidgets()
```

AST · строки 73–78

```
75 Вызывает Initialize()
76 Вызывает CreateDetailsView()
77 Вызывает RegisterToolbar()
```

<a id="sym-875418"></a>

## FDataLinkPreviewTool::GetReferencerName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 80 · function

```
FString FDataLinkPreviewTool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "DataLinkPreviewTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает TEXT("DataLinkPreviewTool")
```

<a id="sym-875419"></a>

## FDataLinkPreviewTool::AddReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 85 · function

```
void FDataLinkPreviewTool::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами PreviewData. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает InCollector.AddReferencedObject(PreviewData)
```

<a id="sym-875420"></a>

## FDataLinkPreviewTool::CanRunPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 90 · function

```
bool FDataLinkPreviewTool::CanRunPreview() const
```

AST · строки 90–94

```
93 Возвращает !Executor.IsValid() || !Executor->IsRunning()
```

<a id="sym-875421"></a>

## FDataLinkPreviewTool::RunPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 96 · function

```
void FDataLinkPreviewTool::RunPreview()
```

AST с фрагментами · строки 96–117

```
98 Если (!CanRunPreview())
100   Вызывает UE_LOGF(LogDataLinkEditor, Error, "[%ls] Data Link execution is in progress!", Executor->GetContextName().GetData())
101   Завершает вызов без значения
104 Если (!Sink.IsValid())
106   Записывает в Sink значение MakeShared<FDataLinkSink>()
109 Записывает в Executor значение FDataLinkExecutor::Create(FDataLinkExecutorArguments(PreviewData->DataLinkInstance) #if WITH_DATALINK_CONTEXT .SetContextName(TEXT("Graph Editor Preview")) #endif .SetSink(Sink) .SetOnOutputData(FOnDataLinkOutputData::CreateSP(this, &FDataLinkPreviewTool::OnPreviewOutputData)))
116 Вызывает Executor->Run()
```

<a id="sym-875422"></a>

## FDataLinkPreviewTool::CanStopPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 119 · function

```
bool FDataLinkPreviewTool::CanStopPreview() const
```

AST · строки 119–123

```
122 Возвращает Executor.IsValid() && Executor->IsRunning()
```

<a id="sym-875423"></a>

## FDataLinkPreviewTool::StopPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 125 · function

```
void FDataLinkPreviewTool::StopPreview()
```

AST · строки 125–132

```
127 Если (CanStopPreview())
129   Вызывает Executor->Stop()
130   Вызывает Executor.Reset()
```

<a id="sym-875424"></a>

## FDataLinkPreviewTool::CanClearOutput

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 134 · function

```
bool FDataLinkPreviewTool::CanClearOutput() const
```

AST · строки 134–137

```
136 Возвращает PreviewData && PreviewData->OutputData.IsValid()
```

<a id="sym-875425"></a>

## FDataLinkPreviewTool::ClearOutput

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 139 · function

```
void FDataLinkPreviewTool::ClearOutput()
```

AST · строки 139–145

```
141 Если (PreviewData)
143   Вызывает PreviewData->OutputData.Reset()
```

<a id="sym-875426"></a>

## FDataLinkPreviewTool::CanClearCache

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 147 · function

```
bool FDataLinkPreviewTool::CanClearCache() const
```

AST · строки 147–153

```
152 Возвращает Sink.IsValid() && !Executor.IsValid()
```

<a id="sym-875427"></a>

## FDataLinkPreviewTool::ClearCache

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 155 · function

```
void FDataLinkPreviewTool::ClearCache()
```

Передаёт управление Sink.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Sink.Reset()
```

<a id="sym-875428"></a>

## FDataLinkPreviewTool::OnPreviewOutputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 160 · function

```
void FDataLinkPreviewTool::OnPreviewOutputData(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

AST · строки 160–176

```
162 Если (!InOutputDataView.IsValid())
164   Вызывает PreviewData->OutputData.Reset()
165   Завершает вызов без значения
168 Объявляет — const UScriptStruct* OutputDataStruct = InOutputDataView.GetScriptStruct();
169 Если (PreviewData->OutputData.GetScriptStruct() != OutputDataStruct)
171   Вызывает PreviewData->OutputData.InitializeAs(OutputDataStruct)
174 Вызывает OutputDataStruct->CopyScriptStruct(PreviewData->OutputData.GetMutableMemory(), InOutputDataView.GetMemory())
175 Вызывает PreviewDetails->ForceRefresh()
```

<a id="sym-875429"></a>

## FDataLinkPreviewTool::RegisterToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 178 · function

```
void FDataLinkPreviewTool::RegisterToolbar()
```

AST · строки 178–199

```
180 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
181 Если (!ToolMenus || ToolMenus->IsMenuRegistered(UE::DataLinkEditor::PreviewToolbarName))
183   Завершает вызов без значения
186 Объявляет — UToolMenu* const ToolbarMenu = ToolMenus->RegisterMenu(UE::DataLinkEditor::PreviewToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
187 Если (!ToolbarMenu)
189   Завершает вызов без значения
192 Объявляет — const FDataLinkGraphCommands& GraphCommands = FDataLinkGraphCommands::Get();
194 Объявляет — FToolMenuSection& PreviewSection = ToolbarMenu->FindOrAddSection(UE::DataLinkEditor::PreviewSectionName);
195 Вызывает PreviewSection.AddEntry(FToolMenuEntry::InitToolBarButton(GraphCommands.RunPreview))
196 Вызывает PreviewSection.AddEntry(FToolMenuEntry::InitToolBarButton(GraphCommands.StopPreview))
197 Вызывает PreviewSection.AddEntry(FToolMenuEntry::InitToolBarButton(GraphCommands.ClearPreviewOutput))
198 Вызывает PreviewSection.AddEntry(FToolMenuEntry::InitToolBarButton(GraphCommands.ClearPreviewCache))
```

<a id="sym-875430"></a>

## FDataLinkPreviewTool::CreateDetailsView

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 201 · function

```
void FDataLinkPreviewTool::CreateDetailsView()
```

AST · строки 201–216

```
203 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
205 Объявляет — FDetailsViewArgs DetailsViewArgs;
206 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
207 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
208 Записывает в DetailsViewArgs.bHideSelectionTip значение true
210 Записывает в PreviewDetails значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
212 Вызывает PreviewDetails->RegisterInstancedCustomPropertyTypeLayout(FDataLinkInstance::StaticStruct()->GetFName() , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataLinkInstanceCustomization::MakeInstance, /*bGenerateHeader*/false))
215 Вызывает PreviewDetails->SetObject(PreviewData)
```

<a id="sym-875431"></a>

## FDataLinkPreviewTool::CreateContentWidget

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 218 · function

```
TSharedRef<SWidget> FDataLinkPreviewTool::CreateContentWidget() const
```

AST · строки 218–231

```
220 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateToolbar() ] +SVerticalBox::Slot() .FillHeight(1.f) [ PreviewDetails.ToSharedRef() ]
```

<a id="sym-875432"></a>

## FDataLinkPreviewTool::CreateToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 233 · function

```
TSharedRef<SWidget> FDataLinkPreviewTool::CreateToolbar() const
```

AST · строки 233–245

```
235 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
236 Вызывает check(AssetEditor && ToolMenus)
238 Объявляет — FToolMenuContext Context(AssetEditor->GetToolkitCommands());
240 Объявляет — UDataLinkGraphEditorMenuContext* MenuContext = NewObject<UDataLinkGraphEditorMenuContext>();
241 Записывает в MenuContext->ToolkitWeak значение AssetEditor->GetToolkit()
242 Вызывает Context.AddObject(MenuContext)
244 Возвращает ToolMenus->GenerateWidget(UE::DataLinkEditor::PreviewToolbarName, Context)
```

<a id="sym-875433"></a>

## FDataLinkPreviewTool::SpawnTab

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.cpp, строка 247 · function

```
TSharedRef<SDockTab> FDataLinkPreviewTool::SpawnTab(const FSpawnTabArgs & InTabArgs) const
```

AST · строки 247–254

```
249 Возвращает SNew(SDockTab) .Label(LOCTEXT("PreviewTitle", "Preview")) [ CreateContentWidget() ]
```

<a id="sym-875434"></a>

## FDataLinkPreviewTool::FDataLinkPreviewTool

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 28 · prototype

```
FDataLinkPreviewTool::FDataLinkPreviewTool(UDataLinkGraphAssetEditor * InAssetEditor)
```

[Разбор связанной реализации](symbols-0876.md#sym-875412)

<a id="sym-875435"></a>

## FDataLinkPreviewTool::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 30 · prototype

```
void FDataLinkPreviewTool::Initialize()
```

[Разбор связанной реализации](symbols-0876.md#sym-875413)

<a id="sym-875436"></a>

## FDataLinkPreviewTool::BindCommands

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 32 · prototype

```
void FDataLinkPreviewTool::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0876.md#sym-875414)

<a id="sym-875437"></a>

## FDataLinkPreviewTool::RegisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 34 · prototype

```
void FDataLinkPreviewTool::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InAssetEditorTabsCategory)
```

[Разбор связанной реализации](symbols-0876.md#sym-875415)

<a id="sym-875438"></a>

## FDataLinkPreviewTool::UnregisterTabSpawners

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 36 · prototype

```
void FDataLinkPreviewTool::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0876.md#sym-875416)

<a id="sym-875439"></a>

## FDataLinkPreviewTool::CreateWidgets

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 38 · prototype

```
void FDataLinkPreviewTool::CreateWidgets()
```

[Разбор связанной реализации](symbols-0876.md#sym-875417)

<a id="sym-875440"></a>

## FDataLinkPreviewTool::GetPreviewData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 40 · function

```
const UDataLinkPreviewData * FDataLinkPreviewTool::GetPreviewData() const
```

AST · строки 40–43

```
42 Возвращает PreviewData
```

<a id="sym-875441"></a>

## FDataLinkPreviewTool::GetReferencerName

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 47 · prototype

```
FString FDataLinkPreviewTool::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875418)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-875442"></a>

## FDataLinkPreviewTool::AddReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 48 · prototype

```
void FDataLinkPreviewTool::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0876.md#sym-875419)

<a id="sym-875443"></a>

## FDataLinkPreviewTool::CanRunPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 52 · prototype

```
bool FDataLinkPreviewTool::CanRunPreview() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875420)

<a id="sym-875444"></a>

## FDataLinkPreviewTool::RunPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 53 · prototype

```
void FDataLinkPreviewTool::RunPreview()
```

[Разбор связанной реализации](symbols-0876.md#sym-875421)

<a id="sym-875445"></a>

## FDataLinkPreviewTool::CanStopPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 55 · prototype

```
bool FDataLinkPreviewTool::CanStopPreview() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875422)

<a id="sym-875446"></a>

## FDataLinkPreviewTool::StopPreview

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 56 · prototype

```
void FDataLinkPreviewTool::StopPreview()
```

[Разбор связанной реализации](symbols-0876.md#sym-875423)

<a id="sym-875447"></a>

## FDataLinkPreviewTool::CanClearOutput

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 58 · prototype

```
bool FDataLinkPreviewTool::CanClearOutput() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875424)

<a id="sym-875448"></a>

## FDataLinkPreviewTool::ClearOutput

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 59 · prototype

```
void FDataLinkPreviewTool::ClearOutput()
```

[Разбор связанной реализации](symbols-0876.md#sym-875425)

<a id="sym-875449"></a>

## FDataLinkPreviewTool::CanClearCache

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 61 · prototype

```
bool FDataLinkPreviewTool::CanClearCache() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875426)

<a id="sym-875450"></a>

## FDataLinkPreviewTool::ClearCache

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 62 · prototype

```
void FDataLinkPreviewTool::ClearCache()
```

[Разбор связанной реализации](symbols-0876.md#sym-875427)

<a id="sym-875451"></a>

## FDataLinkPreviewTool::OnPreviewOutputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 64 · prototype

```
void FDataLinkPreviewTool::OnPreviewOutputData(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

[Разбор связанной реализации](symbols-0876.md#sym-875428)

<a id="sym-875452"></a>

## FDataLinkPreviewTool::RegisterToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 66 · prototype

```
void FDataLinkPreviewTool::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0876.md#sym-875429)

<a id="sym-875453"></a>

## FDataLinkPreviewTool::CreateDetailsView

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 68 · prototype

```
void FDataLinkPreviewTool::CreateDetailsView()
```

[Разбор связанной реализации](symbols-0876.md#sym-875430)

<a id="sym-875454"></a>

## FDataLinkPreviewTool::CreateContentWidget

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 70 · prototype

```
TSharedRef<SWidget> FDataLinkPreviewTool::CreateContentWidget() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875431)

<a id="sym-875455"></a>

## FDataLinkPreviewTool::CreateToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 72 · prototype

```
TSharedRef<SWidget> FDataLinkPreviewTool::CreateToolbar() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875432)

<a id="sym-875456"></a>

## FDataLinkPreviewTool::SpawnTab

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Private/Preview/DataLinkPreviewTool.h, строка 74 · prototype

```
TSharedRef<SDockTab> FDataLinkPreviewTool::SpawnTab(const FSpawnTabArgs & InTabArgs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875433)

<a id="sym-875457"></a>

## IDataLinkEditorMenuContext::FindPreviewOutputData

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Public/IDataLinkEditorMenuContext.h, строка 25 · prototype

```
FConstStructView IDataLinkEditorMenuContext::FindPreviewOutputData() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-875458"></a>

## IDataLinkEditorMenuContext::GetAssetPath

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/Public/IDataLinkEditorMenuContext.h, строка 28 · prototype

```
FString IDataLinkEditorMenuContext::GetAssetPath() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-875459"></a>

## UDataLinkHttpSource::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Private/DataLinkHttpSource.cpp, строка 17 · function

```
void UDataLinkHttpSource::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 17–28

```
19 Вызывает Super::OnBuildPins(Inputs, Outputs)
21 Вызывает Inputs.Add(UE::DataLinkHttp::InputHttpSettings) .SetDisplayName(LOCTEXT("HttpSettingsDisplay", "Http Settings")) .SetStruct<FDataLinkHttpSettings>()
25 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("OutputDisplay", "Response String")) .SetStruct<FDataLinkString>()
```

<a id="sym-875460"></a>

## UDataLinkHttpSource::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Private/DataLinkHttpSource.cpp, строка 30 · function

```
EDataLinkExecutionReply UDataLinkHttpSource::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 30–82

```
32 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
34 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
36 Объявляет — const FDataLinkHttpSettings& InputData = InputDataViewer.Get<FDataLinkHttpSettings>(UE::DataLinkHttp::InputHttpSettings);
38 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
39 Вызывает HttpRequest->SetURL(InputData.URL)
40 Вызывает HttpRequest->SetVerb(InputData.Verb)
42 Перебор — for (const TPair<FString, FString>& HeaderPair : InputData.Headers)
44   Вызывает HttpRequest->SetHeader(HeaderPair.Key, HeaderPair.Value)
47 Вызывает HttpRequest->SetContentAsString(InputData.Body)
48 Вызывает HttpRequest->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
50 Вызывает HttpRequest->OnProcessRequestComplete().BindWeakLambda(this, [this, ExecutorWeak = InExecutor.AsWeak()](FHttpRequestPtr InRequest, FHttpResponsePtr InResponse, bool bInProcessedSuccessfully) { // Delegate Thread Policy set to Complete on Game Thread check(IsInGameThread()); TSharedPtr<FDataLinkExecutor> Executor = ExecutorWeak.Pin(); if (!Executor.IsValid()) { return; } if (bInProcessedSuccessfully) { const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(this); const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer(); FDataLinkString& OutputDataView = OutputDataViewer.Get<FDataLinkString>(UE::DataLink::OutputDefault); OutputDataView.Value = InResponse->GetContentAsString(); Executor->Next(this); } else { Executor->Fail(this); } })
80 Вызывает HttpRequest->ProcessRequest()
81 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875461"></a>

## UDataLinkHttpSource::OnExecute::__anonce47f2b50102

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Private/DataLinkHttpSource.cpp, строка 52 · function

```
UDataLinkHttpSource::OnExecute::__anonce47f2b50102(FHttpRequestPtr InRequest, FHttpResponsePtr InResponse, bool bInProcessedSuccessfully)
```

Лямбда AST · строки 52–77

```
51 Захват лямбды — [this, ExecutorWeak = InExecutor.AsWeak()]
54 Вызывает check(IsInGameThread())
56 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = ExecutorWeak.Pin();
57 Если (!Executor.IsValid())
59   Завершает вызов без значения
62 Если (bInProcessedSuccessfully)
64   Объявляет — const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(this);
66   Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
68   Объявляет — FDataLinkString& OutputDataView = OutputDataViewer.Get<FDataLinkString>(UE::DataLink::OutputDefault);
69   Записывает в OutputDataView.Value значение InResponse->GetContentAsString()
71   Вызывает Executor->Next(this)
73 Иначе
75   Вызывает Executor->Fail(this)
```

<a id="sym-875462"></a>

## UDataLinkNodeHttpSettingsBuilder::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Private/DataLinkNodeHttpSettingsBuilder.cpp, строка 13 · function

```
void UDataLinkNodeHttpSettingsBuilder::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 13–21

```
15 Вызывает FDataLinkStringBuilder(URLSegments, Tokens) .BuildInputPins(Inputs)
18 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("HttpSettings", "Http Settings")) .SetStruct<FDataLinkHttpSettings>()
```

<a id="sym-875463"></a>

## UDataLinkNodeHttpSettingsBuilder::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Private/DataLinkNodeHttpSettingsBuilder.cpp, строка 23 · function

```
EDataLinkExecutionReply UDataLinkNodeHttpSettingsBuilder::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 23–44

```
25 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
27 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
29 Объявляет — FDataLinkHttpSettings& HttpSettings = OutputDataViewer.Get<FDataLinkHttpSettings>(UE::DataLink::OutputDefault);
31 Объявляет — const FDataLinkStringBuilder URLBuilder(URLSegments, Tokens);
32 Если (!URLBuilder.BuildString(NodeInstance.GetInputDataViewer(), HttpSettings.URL))
34   Вызывает InExecutor.Fail(this)
35   Возвращает EDataLinkExecutionReply::Handled
38 Записывает в HttpSettings.Verb значение Verb
39 Записывает в HttpSettings.Headers значение Headers
40 Записывает в HttpSettings.Body значение Body
42 Вызывает InExecutor.Next(this)
43 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875464"></a>

## UDataLinkNodeHttpSettingsBuilder::PostEditChangeProperty

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Private/DataLinkNodeHttpSettingsBuilder.cpp, строка 47 · function

```
void UDataLinkNodeHttpSettingsBuilder::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 47–55

```
49 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
51 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UDataLinkNodeHttpSettingsBuilder, URLSegments))
53   Вызывает FDataLinkStringBuilder::GatherTokens(URLSegments, Tokens)
```

<a id="sym-875465"></a>

## UDataLinkHttpSource::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Public/DataLinkHttpSource.h, строка 15 · prototype

```
void UDataLinkHttpSource::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875459)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875466"></a>

## UDataLinkHttpSource::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Public/DataLinkHttpSource.h, строка 16 · prototype

```
EDataLinkExecutionReply UDataLinkHttpSource::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875460)

<a id="sym-875467"></a>

## UDataLinkNodeHttpSettingsBuilder::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Public/DataLinkNodeHttpSettingsBuilder.h, строка 20 · prototype

```
void UDataLinkNodeHttpSettingsBuilder::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875462)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875468"></a>

## UDataLinkNodeHttpSettingsBuilder::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Public/DataLinkNodeHttpSettingsBuilder.h, строка 21 · prototype

```
EDataLinkExecutionReply UDataLinkNodeHttpSettingsBuilder::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875463)

<a id="sym-875469"></a>

## UDataLinkNodeHttpSettingsBuilder::PostEditChangeProperty

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/Public/DataLinkNodeHttpSettingsBuilder.h, строка 26 · prototype

```
void UDataLinkNodeHttpSettingsBuilder::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875464)

<a id="sym-875470"></a>

## UDataLinkJsonFromStruct::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonFromStruct.cpp, строка 14 · function

```
void UDataLinkJsonFromStruct::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 14–25

```
16 Вызывает Super::OnBuildPins(Inputs, Outputs)
19 Вызывает Inputs.Add(UE::DataLinkJson::InputStruct) .SetDisplayName(LOCTEXT("InputStructDisplay", "Struct"))
22 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("InputJsonObjectDisplay", "Json")) .SetStruct<FJsonObjectWrapper>()
```

<a id="sym-875471"></a>

## UDataLinkJsonFromStruct::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonFromStruct.cpp, строка 27 · function

```
EDataLinkExecutionReply UDataLinkJsonFromStruct::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 27–57

```
29 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
31 Объявляет — FConstStructView InputStruct = NodeInstance.GetInputDataViewer().Find(UE::DataLinkJson::InputStruct);
32 Если (!InputStruct.IsValid())
34   Возвращает EDataLinkExecutionReply::Unhandled
37 Объявляет — FJsonObjectWrapper& Wrapper = NodeInstance.GetOutputDataViewer().Get<FJsonObjectWrapper>(UE::DataLink::OutputDefault);
38 Если (!Wrapper.JsonObject.IsValid())
40   Возвращает EDataLinkExecutionReply::Unhandled
43 Объявляет — const bool bResult = FJsonObjectConverter::UStructToJsonObject(InputStruct.GetScriptStruct() , InputStruct.GetMemory() , Wrapper.JsonObject.ToSharedRef());
47 Если (!bResult)
49   Возвращает EDataLinkExecutionReply::Unhandled
53 Вызывает Wrapper.JsonObjectToString(Wrapper.JsonString)
55 Вызывает InExecutor.Next(this)
56 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875472"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLinkJson)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-875473"></a>

## UDataLinkJsonStructSimpleMapping::Apply

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonStructSimpleMapping.cpp, строка 10 · function

```
bool UDataLinkJsonStructSimpleMapping::Apply(const TSharedRef<FJsonObject> & InSourceJson,const FStructView & InTargetStructView) const
```

AST · строки 10–42

```
12 Перебор — for (const TPair<FString, FName>& FieldMapping : FieldMappings)
14   Объявляет — FString ErrorMessage;
15   Объявляет — const UE::DataLink::FPropertyView TargetPropertyView = UE::DataLink::ResolvePropertyView(InTargetStructView, FieldMapping.Value.ToString(), &ErrorMessage);
16   Если (!TargetPropertyView.Property)
18     Вызывает UE_LOGF(LogDataLinkJson, Error, "Field '%ls' not found. %ls" , *FieldMapping.Value.ToString() , *ErrorMessage)
21     Переходит к следующей итерации — continue;
24   Объявляет — const TSharedPtr<FJsonValue> JsonValue = UE::DataLinkJson::FindJsonValue(InSourceJson, FieldMapping.Key);
25   Если (!JsonValue.IsValid())
27     Вызывает UE_LOGF(LogDataLinkJson, Error, "Field '%ls' not found in json" , *FieldMapping.Key)
29     Переходит к следующей итерации — continue;
32   Если (!FJsonObjectConverter::JsonValueToUProperty(JsonValue, TargetPropertyView.Property, TargetPropertyView.Memory))
34     Вызывает UE_LOGF(LogDataLinkJson, Error, "Could not copy Json Value with key '%ls' to property '%ls' in struct '%ls'" , *FieldMapping.Key , *TargetPropertyView.Property->GetName() , *GetNameSafe(InTargetStructView.GetScriptStruct()))
41 Возвращает true
```

<a id="sym-875474"></a>

## UDataLinkJsonToStruct::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonToStruct.cpp, строка 16 · function

```
void UDataLinkJsonToStruct::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 16–31

```
18 Вызывает Super::OnBuildPins(Inputs, Outputs)
20 Вызывает Inputs.Add(UE::DataLinkJson::InputJsonObject) .SetDisplayName(LOCTEXT("InputJsonObjectDisplay", "Json")) .SetStruct<FJsonObjectWrapper>()
24 Вызывает Inputs.Add(UE::DataLinkJson::InputMappingConfig) .SetDisplayName(LOCTEXT("InputJsonStructMappingConfigDisplay", "Mapping Config")) .SetStruct<FDataLinkJsonStructMappingConfig>()
29 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("OutputDisplay", "Struct"))
```

<a id="sym-875475"></a>

## UDataLinkJsonToStruct::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonToStruct.cpp, строка 33 · function

```
EDataLinkExecutionReply UDataLinkJsonToStruct::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 33–70

```
35 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
37 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
39 Объявляет — const FJsonObjectWrapper& InputData = InputDataViewer.Get<FJsonObjectWrapper>(UE::DataLinkJson::InputJsonObject);
41 Объявляет — const FDataLinkJsonStructMappingConfig& MappingConfig = InputDataViewer.Get<FDataLinkJsonStructMappingConfig>(UE::DataLinkJson::InputMappingConfig);
43 Если (!InputData.JsonObject.IsValid() || !MappingConfig.OutputStruct)
45   Возвращает EDataLinkExecutionReply::Unhandled
48 Объявляет — bool bResult;
50 Объявляет — const FStructView OutputDataView = NodeInstance.GetOutputDataViewer().Find(UE::DataLink::OutputDefault, MappingConfig.OutputStruct);
52 Если (MappingConfig.CustomMapping)
54   Записывает в bResult значение MappingConfig.CustomMapping->Apply(InputData.JsonObject.ToSharedRef(), OutputDataView)
56 Иначе
58   Записывает в bResult значение FJsonObjectConverter::JsonObjectToUStruct(InputData.JsonObject.ToSharedRef() , OutputDataView.GetScriptStruct() , OutputDataView.GetMemory())
63 Если (!bResult)
65   Возвращает EDataLinkExecutionReply::Unhandled
68 Вызывает InExecutor.Next(this)
69 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875476"></a>

## UE::DataLinkJson::Private::FindArraySubscripts

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonUtils.cpp, строка 13 · function

```
void UE::DataLinkJson::Private::FindArraySubscripts(FStringView InStringView,TArray<FStringView> & OutSubscriptViews)
```

AST · строки 13–39

```
15 Цикл с условием — while (!InStringView.IsEmpty())
17   Объявляет — const int32 StartIndex = UE::String::FindFirst(InStringView, LeftArrayDelimiter, ESearchCase::CaseSensitive);
18   Если (StartIndex == INDEX_NONE)
20     Завершает вызов без значения
24   Вызывает InStringView.RightChopInline(StartIndex + LeftArrayDelimiter.Len())
25   Если (InStringView.IsEmpty())
27     Завершает вызов без значения
30   Объявляет — const int32 EndIndex = UE::String::FindFirst(InStringView, RightArrayDelimiter, ESearchCase::CaseSensitive);
31   Если (EndIndex == INDEX_NONE)
33     Завершает вызов без значения
36   Вызывает OutSubscriptViews.Add(InStringView.Left(EndIndex))
37   Вызывает InStringView.RightChopInline(EndIndex + RightArrayDelimiter.Len())
```

<a id="sym-875477"></a>

## UE::DataLinkJson::Private::IterateArraySubscripts

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonUtils.cpp, строка 41 · function

```
bool UE::DataLinkJson::Private::IterateArraySubscripts(TSharedPtr<FJsonValue> & InOutValue,TConstArrayView<FStringView> InArraySubscripts,const FString & InFieldName)
```

AST · строки 41–79

```
43 Объявляет — constexpr const TCHAR* ErrorPrefix = TEXT("Error while iterating Array Subscripts -");
45 Перебор — for (const FStringView& ArraySubscript : InArraySubscripts)
47   Если (!InOutValue.IsValid())
49     Вызывает UE_LOGF(LogDataLinkJson, Log, "%ls '%ls' Json Value is null.", ErrorPrefix, *InFieldName)
50     Возвращает false
53   Объявляет — TArray<TSharedPtr<FJsonValue>>* ValueArray;
54   Если (!InOutValue->TryGetArray(ValueArray))
56     Вызывает UE_LOGF(LogDataLinkJson, Log, "%ls '%ls' is not an array!", ErrorPrefix, *InFieldName)
57     Возвращает false
60   Вызывает check(ValueArray)
61   Объявляет — FStringView::ElementType* End = nullptr;
62   Объявляет — const int32 ArrayIndex = FCString::Strtoi(ArraySubscript.GetData(), &End, /*Base*/10);
64   Если (End != ArraySubscript.end())
66     Вызывает UE_LOGF(LogDataLinkJson, Log, "%ls Array '%ls' with non-numeric subscript '%ls'.", ErrorPrefix, *InFieldName, *FString(ArraySubscript))
67     Возвращает false
70   Если (!ValueArray->IsValidIndex(ArrayIndex))
72     Вызывает UE_LOGF(LogDataLinkJson, Log, "%ls Array '%ls' does not have a valid index %d.", ErrorPrefix, *InFieldName, ArrayIndex)
73     Возвращает false
76   Записывает в InOutValue значение (*ValueArray)[ArrayIndex]
78 Возвращает true
```

<a id="sym-875478"></a>

## UE::DataLinkJson::FindJsonValue

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkJsonUtils.cpp, строка 82 · function

```
TSharedPtr<FJsonValue> UE::DataLinkJson::FindJsonValue(const TSharedRef<FJsonObject> & InJsonObject,const FString & InFieldName)
```

Границы Ctags · строки 82–132

```
84 Объявляет — TArray<FString> FieldPath;
85 Вызывает InFieldName.ParseIntoArray(FieldPath, TEXT("."))
88 Вызывает Algo::Reverse(FieldPath)
90 Объявляет — TSharedPtr<FJsonObject> CurrentObject = InJsonObject;
91 Цикл с условием — while (!FieldPath.IsEmpty() && CurrentObject.IsValid())
93   Объявляет — const FString FieldName = FieldPath.Pop();
95   Объявляет — FStringView FieldNameView = FieldName;
97   Объявляет — TArray<FStringView> ArraySubscripts;
98   Вызывает Private::FindArraySubscripts(FieldName, ArraySubscripts)
101   Если (!ArraySubscripts.IsEmpty())
103     Объявляет — const int32 FirstSubscriptIndex = ArraySubscripts[0].GetData() - FieldNameView.GetData();
104     Вызывает FieldNameView.LeftInline(FirstSubscriptIndex - Private::LeftArrayDelimiter.Len())
107   Объявляет — TSharedPtr<FJsonValue> Value = CurrentObject->TryGetField(FieldNameView);
108   Если (!Value.IsValid())
110     Вызывает UE_LOGF(LogDataLinkJson, Log, "Failed to find Json Value %ls.", *FieldName)
111     Возвращает nullptr
115   Если (!Private::IterateArraySubscripts(Value, ArraySubscripts, FieldName))
117     Возвращает nullptr
121   Если (FieldPath.IsEmpty())
123     Возвращает Value
128   Записывает в CurrentObject значение Value->AsObject()
131 Возвращает nullptr
```

<a id="sym-875479"></a>

## UDataLinkStringToJson::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkStringToJson.cpp, строка 18 · function

```
void UDataLinkStringToJson::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 18–29

```
20 Вызывает Super::OnBuildPins(Inputs, Outputs)
22 Вызывает Inputs.Add(UE::DataLinkJson::InputString) .SetDisplayName(LOCTEXT("InputString", "String")) .SetStruct<FDataLinkString>()
26 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("OutputDisplay", "Json")) .SetStruct<FJsonObjectWrapper>()
```

<a id="sym-875480"></a>

## UDataLinkStringToJson::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Private/DataLinkStringToJson.cpp, строка 31 · function

```
EDataLinkExecutionReply UDataLinkStringToJson::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 31–97

```
33 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
35 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
36 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
38 Объявляет — const FDataLinkString& InputData = InputDataViewer.Get<FDataLinkString>(UE::DataLinkJson::InputString);
40 Объявляет — FJsonObjectWrapper& OutputData = OutputDataViewer.Get<FJsonObjectWrapper>(UE::DataLink::OutputDefault);
43 Если (OutputData.JsonString == InputData.Value)
45   Вызывает InExecutor.Next(this)
46   Возвращает EDataLinkExecutionReply::Handled
49 Объявляет — TSharedPtr<FJsonValue> JsonValue;
53 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(InputData.Value);
54 Если (!FJsonSerializer::Deserialize(JsonReader, JsonValue))
56   Вызывает UE_LOGF(LogDataLinkJson, Error, "[%.*ls] Failed to deserialize JSON from string %ls" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InputData.Value)
60   Возвращает EDataLinkExecutionReply::Unhandled
64 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArray;
65 Если (JsonValue->TryGetArray(JsonArray) && ensure(JsonArray))
67   Если (JsonArray->Num() != 1 || !(*JsonArray)[0].IsValid())
69     Вызывает UE_LOGF(LogDataLinkJson, Error, "[%.*ls] Failed to find a valid JSON object from string %ls. Expected 1 valid json object in top level array. Found %d" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InputData.Value , JsonArray->Num())
74     Возвращает EDataLinkExecutionReply::Unhandled
77   Записывает в OutputData.JsonObject значение (*JsonArray)[0]->AsObject()
79 Иначе
81   Записывает в OutputData.JsonObject значение JsonValue->AsObject()
84 Если (!OutputData.JsonObject.IsValid())
86   Вызывает UE_LOGF(LogDataLinkJson, Error, "[%.*ls] Failed to find a valid JSON object from string %ls" , InExecutor.GetContextName().Len() , InExecutor.GetContextName().GetData() , *InputData.Value)
90   Возвращает EDataLinkExecutionReply::Unhandled
94 Записывает в OutputData.JsonString значение InputData.Value
95 Вызывает InExecutor.Next(this)
96 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875481"></a>

## UDataLinkJsonFromStruct::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonFromStruct.h, строка 16 · prototype

```
void UDataLinkJsonFromStruct::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875470)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875482"></a>

## UDataLinkJsonFromStruct::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonFromStruct.h, строка 17 · prototype

```
EDataLinkExecutionReply UDataLinkJsonFromStruct::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875471)

<a id="sym-875483"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLinkJson,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-875484"></a>

## UDataLinkJsonStructMapping::Apply

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonStructMapping.h, строка 25 · function

```
bool UDataLinkJsonStructMapping::Apply(const TSharedRef<FJsonObject> & InSourceJson,const FStructView & InTargetStructView) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-875485"></a>

## UDataLinkJsonStructSimpleMapping::Apply

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonStructSimpleMapping.h, строка 15 · prototype

```
bool UDataLinkJsonStructSimpleMapping::Apply(const TSharedRef<FJsonObject> & InSourceJson,const FStructView & InTargetStructView) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875473)

Комментарий исходника

```
~ Begin UDataLinkJsonStructMapping
```

<a id="sym-875486"></a>

## UDataLinkJsonToStruct::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonToStruct.h, строка 36 · prototype

```
void UDataLinkJsonToStruct::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875474)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875487"></a>

## UDataLinkJsonToStruct::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonToStruct.h, строка 37 · prototype

```
EDataLinkExecutionReply UDataLinkJsonToStruct::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875475)

<a id="sym-875488"></a>

## UE::DataLinkJson::FindJsonValue

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkJsonUtils.h, строка 19 · prototype

```
TSharedPtr<FJsonValue> UE::DataLinkJson::FindJsonValue(const TSharedRef<FJsonObject> & InJsonObject,const FString & InFieldName)
```

[Разбор связанной реализации](symbols-0876.md#sym-875478)

Комментарий исходника

```
Finds the json value that corresponds to the given field name in the given json object.
@param InJsonObject the json object to look into
@param InFieldName the field name to match. Can be in the format "A.B[2].C" to return nested values and array elements
@return the json value if found
```

<a id="sym-875489"></a>

## UDataLinkStringToJson::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkStringToJson.h, строка 16 · prototype

```
void UDataLinkStringToJson::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875479)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875490"></a>

## UDataLinkStringToJson::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/Public/DataLinkStringToJson.h, строка 17 · prototype

```
EDataLinkExecutionReply UDataLinkStringToJson::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875480)

<a id="sym-875491"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLinkJsonEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-875492"></a>

## UE::DataLinkJsonEditor::RegisterMenus

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.cpp, строка 19 · function

```
void UE::DataLinkJsonEditor::RegisterMenus()
```

Границы Ctags · строки 19–30

```
21 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(UE::DataLinkEditor::PreviewToolbarName);
22 Если (!ToolMenu)
24   Завершает вызов без значения
27 Вызывает ToolMenu->AddDynamicSection(TEXT("JsonEditor") , FNewToolMenuDelegate::CreateStatic(&UE::DataLinkJsonEditor::PopulateToolbar) , FToolMenuInsert(UE::DataLinkEditor::PreviewSectionName, EToolMenuInsertType::After))
```

<a id="sym-875493"></a>

## UE::DataLinkJsonEditor::PopulateToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.cpp, строка 32 · function

```
void UE::DataLinkJsonEditor::PopulateToolbar(UToolMenu * InToolMenu)
```

Границы Ctags · строки 32–44

```
34 Объявляет — FToolUIAction MakeStructsAction;
35 Вызывает MakeStructsAction.ExecuteAction.BindStatic(&UE::DataLinkJsonEditor::MakeStructsFromJson)
36 Вызывает MakeStructsAction.CanExecuteAction.BindStatic(&UE::DataLinkJsonEditor::CanMakeStructsFromJson)
38 Объявляет — FToolMenuSection& Section = InToolMenu->AddSection(TEXT("Json"));
39 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(TEXT("MakeStructs") , MakeStructsAction , LOCTEXT("MakeStructsDisplayName", "Make Structs from Json") , LOCTEXT("Tooltip", "Makes struct assets matching the Json hierarchy of the Output Data (needs to be Json)") , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Export"))))
```

<a id="sym-875494"></a>

## UE::DataLinkJsonEditor::GetPreviewOutputDataView

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.cpp, строка 46 · function

```
TConstStructView<FJsonObjectWrapper> UE::DataLinkJsonEditor::GetPreviewOutputDataView(const IDataLinkEditorMenuContext & InMenuContext)
```

Границы Ctags · строки 46–55

```
48 Объявляет — FConstStructView PreviewOutputData = InMenuContext.FindPreviewOutputData();
49 Если (!PreviewOutputData.IsValid() || PreviewOutputData.GetScriptStruct() != FJsonObjectWrapper::StaticStruct())
51   Возвращает TConstStructView<FJsonObjectWrapper>()
54 Возвращает TConstStructView<FJsonObjectWrapper>(PreviewOutputData.GetMemory())
```

<a id="sym-875495"></a>

## UE::DataLinkJsonEditor::CanMakeStructsFromJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.cpp, строка 57 · function

```
bool UE::DataLinkJsonEditor::CanMakeStructsFromJson(const FToolMenuContext & InMenuContext)
```

Границы Ctags · строки 57–67

```
59 Объявляет — IDataLinkEditorMenuContext* const MenuContext = InMenuContext.FindContext<IDataLinkEditorMenuContext>();
60 Если (!MenuContext)
62   Возвращает false
65 Объявляет — TConstStructView<FJsonObjectWrapper> JsonWrapper = GetPreviewOutputDataView(*MenuContext);
66 Возвращает JsonWrapper.IsValid() && JsonWrapper.Get().JsonObject.IsValid()
```

<a id="sym-875496"></a>

## UE::DataLinkJsonEditor::MakeStructsFromJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.cpp, строка 69 · function

```
void UE::DataLinkJsonEditor::MakeStructsFromJson(const FToolMenuContext & InMenuContext)
```

Границы Ctags · строки 69–102

```
71 Объявляет — IDataLinkEditorMenuContext* const MenuContext = InMenuContext.FindContext<IDataLinkEditorMenuContext>();
72 Если (!MenuContext)
74   Завершает вызов без значения
77 Объявляет — TConstStructView<FJsonObjectWrapper> JsonWrapper = GetPreviewOutputDataView(*MenuContext);
78 Если (!JsonWrapper.IsValid())
80   Завершает вызов без значения
83 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonWrapper.Get().JsonObject;
84 Если (!JsonObject.IsValid())
86   Завершает вызов без значения
89 Вызывает FSlateApplication::Get().AddWindow(SNew(SDataLinkJsonEditorStructGeneratorConfig) .Title(LOCTEXT("ChooseTargetContentPath", "Choose Location for the Structs")) .DefaultPath(MenuContext->GetAssetPath()) .OnCommit_Lambda( [JsonObject = MoveTemp(JsonObject)](const SDataLinkJsonEditorStructGeneratorConfig& InConfig) { FStructGenerator::FParams Params; Params.JsonObject = JsonObject; Params.BasePath = InConfig.GetPath(); Params.StructPrefix = InConfig.GetPrefix(); Params.RootStructName = InConfig.GetRootStructName(); FStructGenerator::GenerateFromJson(Params); }))
```

<a id="sym-875497"></a>

## UE::DataLinkJsonEditor::MakeStructsFromJson::__anon1b566a3b0102

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.cpp, строка 94 · function

```
UE::DataLinkJsonEditor::MakeStructsFromJson::__anon1b566a3b0102(const SDataLinkJsonEditorStructGeneratorConfig& InConfig)
```

Лямбда AST · строки 94–101

```
93 Захват лямбды — [JsonObject = MoveTemp(JsonObject)]
95 Объявляет — FStructGenerator::FParams Params;
96 Записывает в Params.JsonObject значение JsonObject
97 Записывает в Params.BasePath значение InConfig.GetPath()
98 Записывает в Params.StructPrefix значение InConfig.GetPrefix()
99 Записывает в Params.RootStructName значение InConfig.GetRootStructName()
100 Вызывает FStructGenerator::GenerateFromJson(Params)
```

<a id="sym-875498"></a>

## UE::DataLinkJsonEditor::RegisterMenus

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.h, строка 14 · prototype

```
void UE::DataLinkJsonEditor::RegisterMenus()
```

[Разбор связанной реализации](symbols-0876.md#sym-875492)

<a id="sym-875499"></a>

## UE::DataLinkJsonEditor::PopulateToolbar

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.h, строка 16 · prototype

```
void UE::DataLinkJsonEditor::PopulateToolbar(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0876.md#sym-875493)

<a id="sym-875500"></a>

## UE::DataLinkJsonEditor::GetPreviewOutputDataView

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.h, строка 18 · prototype

```
TConstStructView<FJsonObjectWrapper> UE::DataLinkJsonEditor::GetPreviewOutputDataView(const IDataLinkEditorMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0876.md#sym-875494)

<a id="sym-875501"></a>

## UE::DataLinkJsonEditor::CanMakeStructsFromJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.h, строка 20 · prototype

```
bool UE::DataLinkJsonEditor::CanMakeStructsFromJson(const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0876.md#sym-875495)

<a id="sym-875502"></a>

## UE::DataLinkJsonEditor::MakeStructsFromJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorMenu.h, строка 22 · prototype

```
void UE::DataLinkJsonEditor::MakeStructsFromJson(const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0876.md#sym-875496)

<a id="sym-875503"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLinkJsonEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-875504"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FDataLinkJsonEditorModule,DataLinkJsonEditor)
```

Границы Ctags · строки 12–20

```
16 Объявляет — FSimpleMulticastDelegate::FDelegate OnToolMenusStartup;
17 Вызывает OnToolMenusStartup.BindStatic(&UE::DataLinkJsonEditor::RegisterMenus)
19 Записывает в OnToolMenusStartupHandle значение UToolMenus::RegisterStartupCallback(OnToolMenusStartup)
```

<a id="sym-875505"></a>

## FDataLinkJsonEditorModule::ShutdownModule

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorModule.cpp, строка 22 · function

```
void FDataLinkJsonEditorModule::ShutdownModule()
```

AST · строки 22–26

```
24 Вызывает UToolMenus::UnRegisterStartupCallback(OnToolMenusStartupHandle)
25 Вызывает OnToolMenusStartupHandle.Reset()
```

<a id="sym-875506"></a>

## FDataLinkJsonEditorModule::StartupModule

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorModule.h, строка 12 · prototype

```
void FDataLinkJsonEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-875507"></a>

## FDataLinkJsonEditorModule::ShutdownModule

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorModule.h, строка 13 · prototype

```
void FDataLinkJsonEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0876.md#sym-875505)

<a id="sym-875508"></a>

## UE::DataLinkJsonEditor::FStructKey::FStructKey

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 19 · function

```
UE::DataLinkJsonEditor::FStructKey::FStructKey(FStructGenerator & InStructGenerator,const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & InJsonEntries)
```

Границы Ctags · строки 19–37

```
21 Записывает в Hash значение 0
22 Вызывает JsonTypeMap.Reserve(InJsonEntries.Num())
23 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonEntry : InJsonEntries)
25   Объявляет — FEdGraphPinType Type;
26   Объявляет — FString Key(JsonEntry.Key);
27   Если (InStructGenerator.FromJsonValue(JsonEntry.Value, Type, Key))
29     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key))
30     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Type.PinCategory))
31     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Type.PinSubCategoryObject))
32     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Type.ContainerType))
34     Вызывает JsonTypeMap.Add(Key, Type)
```

<a id="sym-875509"></a>

## UE::DataLinkJsonEditor::FStructGenerator::GenerateFromJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 39 · function

```
void UE::DataLinkJsonEditor::FStructGenerator::GenerateFromJson(const FParams & InParams)
```

Границы Ctags · строки 39–57

```
41 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("SlowTaskText", "Generating structs from Json..."));
42 Вызывает SlowTask.MakeDialog()
47 Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction", "Generate Structs from Json"));
49 Объявляет — FStructGenerator Generator;
50 Записывает в Generator.BasePath значение InParams.BasePath
51 Записывает в Generator.StructPrefix значение InParams.StructPrefix
52 Вызывает Generator.GetOrCreateStruct(InParams.JsonObject, InParams.RootStructName)
54 Вызывает Transaction.Cancel()
56 Вызывает IContentBrowserSingleton::Get().SyncBrowserToAssets(Generator.GetGeneratedStructs())
```

<a id="sym-875510"></a>

## UE::DataLinkJsonEditor::FStructGenerator::FromJsonValue

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 59 · function

```
bool UE::DataLinkJsonEditor::FStructGenerator::FromJsonValue(const TSharedPtr<FJsonValue> & InJsonValue,FEdGraphPinType & OutPinType,const FString & InNameToUse)
```

Границы Ctags · строки 59–123

```
61 Если (!InJsonValue.IsValid())
63   Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Invalid Json Value '%ls'", *InNameToUse)
64   Возвращает false
67 Выбор ветви — switch (InJsonValue->Type)
69   Ветка EJson::String
70     Записывает в OutPinType.PinCategory значение UEdGraphSchema_K2::PC_String
71     Возвращает true
73   Ветка EJson::Number
75     Записывает в OutPinType.PinCategory значение UEdGraphSchema_K2::PC_Real
76     Записывает в OutPinType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
77     Возвращает true
79   Ветка EJson::Boolean
80     Записывает в OutPinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
81     Возвращает true
83   Ветка EJson::Array
85     Объявляет — const TArray<TSharedPtr<FJsonValue>>& JsonArray = InJsonValue->AsArray();
86     Если (JsonArray.IsEmpty() || !JsonArray[0].IsValid())
88       Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Empty array '%ls' is not supported!", *InNameToUse)
89       Возвращает false
94     Если (JsonArray[0]->Type == EJson::Array)
96       Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Nested array '%ls' is not supported!", *InNameToUse)
97       Возвращает false
101     Если (FromJsonValue(JsonArray[0], OutPinType, InNameToUse))
103       Записывает в OutPinType.ContainerType значение EPinContainerType::Array
104       Возвращает true
107     Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Could not create a valid pin array type for '%ls'", *InNameToUse)
108     Возвращает false
110   Ветка EJson::Object
111     Если (UUserDefinedStruct* Struct = GetOrCreateStruct(InJsonValue->AsObject(), InNameToUse))
113       Записывает в OutPinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
114       Записывает в OutPinType.PinSubCategoryObject значение Struct
115       Возвращает true
117     Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Could not create a valid struct type for '%ls'", *InNameToUse)
118     Возвращает false
121 Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Unsupported Json type encountered at '%ls'", *InNameToUse)
122 Возвращает false
```

<a id="sym-875511"></a>

## UE::DataLinkJsonEditor::FStructGenerator::AddVariable

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 125 · function

```
void UE::DataLinkJsonEditor::FStructGenerator::AddVariable(UUserDefinedStruct * InStruct,const FString & InName,const TSharedPtr<FJsonValue> & InValue)
```

Границы Ctags · строки 125–142

```
127 Объявляет — FEdGraphPinType PinType;
128 Если (!FromJsonValue(InValue, PinType, InName))
130   Завершает вызов без значения
133 Объявляет — const FGuid Guid = FGuid::NewGuid();
135 Объявляет — FStructVariableDescription VarDesc;
136 Записывает в VarDesc.VarName значение *FString::Printf(TEXT("%s_%s"), *InName, *Guid.ToString(EGuidFormats::Digits))
137 Записывает в VarDesc.VarGuid значение Guid
138 Записывает в VarDesc.FriendlyName значение InName
139 Вызывает VarDesc.SetPinType(PinType)
141 Вызывает FStructureEditorUtils::GetVarDesc(InStruct).Add(MoveTemp(VarDesc))
```

<a id="sym-875512"></a>

## UE::DataLinkJsonEditor::FStructGenerator::CreateEmptyStruct

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 144 · function

```
UUserDefinedStruct * UE::DataLinkJsonEditor::FStructGenerator::CreateEmptyStruct(const FString & InNameToUse)
```

Границы Ctags · строки 144–175

```
146 Если (InNameToUse.IsEmpty())
148   Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Could not create a valid struct. Empty name!")
149   Возвращает nullptr
152 Если (!StructureFactory)
154   Записывает в StructureFactory значение NewObject<UStructureFactory>()
157 Если (!FName::IsValidXName(InNameToUse, INVALID_OBJECTNAME_CHARACTERS))
159   Объявляет — const FString CleanName = MakeObjectNameFromDisplayLabel(InNameToUse, NAME_None).GetPlainNameString();
160   Вызывает UE_LOGF(LogDataLinkJsonEditor, Log, "Input Struct name '%ls' is not valid. Cleaned name to '%ls'", *InNameToUse, *CleanName)
161   Возвращает CreateEmptyStruct(CleanName)
164 Объявляет — UUserDefinedStruct* const Struct = Cast<UUserDefinedStruct>(IAssetTools::Get().CreateAsset(InNameToUse , BasePath , UUserDefinedStruct::StaticClass() , StructureFactory));
169 Если (Struct)
171   Вызывает FStructureEditorUtils::GetVarDesc(Struct).Empty()
174 Возвращает Struct
```

<a id="sym-875513"></a>

## UE::DataLinkJsonEditor::FStructGenerator::GetOrCreateStruct

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 177 · function

```
UUserDefinedStruct * UE::DataLinkJsonEditor::FStructGenerator::GetOrCreateStruct(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InNameToUse)
```

Границы Ctags · строки 177–210

```
179 Если (!InJsonObject.IsValid() || InJsonObject->Values.IsEmpty())
181   Вызывает UE_LOGF(LogDataLinkJsonEditor, Error, "Could not create a valid struct. Json Object: '%ls'", *InNameToUse)
182   Возвращает nullptr
185 Объявляет — const FStructKey StructKey(*this, InJsonObject->Values);
186 Если (const TObjectPtr<UUserDefinedStruct>* FoundStruct = GeneratedStructs.Find(StructKey))
189   Возвращает *FoundStruct
192 Объявляет — UUserDefinedStruct* Struct = CreateEmptyStruct(StructPrefix + InNameToUse);
196 Вызывает GeneratedStructs.Add(StructKey, Struct)
198 Если (!Struct)
200   Возвращает nullptr
203 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonEntry : InJsonObject->Values)
205   Вызывает AddVariable(Struct, FString(JsonEntry.Key), JsonEntry.Value)
208 Вызывает FStructureEditorUtils::CompileStructure(Struct)
209 Возвращает Struct
```

<a id="sym-875514"></a>

## UE::DataLinkJsonEditor::FStructGenerator::GetGeneratedStructs

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.cpp, строка 212 · function

```
TArray<UObject * > UE::DataLinkJsonEditor::FStructGenerator::GetGeneratedStructs() const
```

Границы Ctags · строки 212–223

```
214 Объявляет — TArray<UObject*> Structs;
215 Вызывает Structs.Reserve(GeneratedStructs.Num())
217 Перебор — for (const TPair<FStructKey, TObjectPtr<UUserDefinedStruct>>& Pair : GeneratedStructs)
219   Вызывает Structs.Add(Pair.Value)
222 Возвращает Structs
```

<a id="sym-875515"></a>

## UE::DataLinkJsonEditor::FStructKey::FStructKey

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 22 · prototype

```
UE::DataLinkJsonEditor::FStructKey::FStructKey(FStructGenerator & InStructGenerator,const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & InJsonEntries)
```

[Разбор связанной реализации](symbols-0876.md#sym-875508)

<a id="sym-875516"></a>

## UE::DataLinkJsonEditor::FStructKey::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 24 · function

```
bool UE::DataLinkJsonEditor::FStructKey::operator ==(const FStructKey & InOther) const
```

AST · строки 24–27

```
26 Возвращает Hash == InOther.Hash && JsonTypeMap.OrderIndependentCompareEqual(InOther.JsonTypeMap)
```

<a id="sym-875517"></a>

## UE::DataLinkJsonEditor::GetTypeHash

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 29 · function

```
uint32 UE::DataLinkJsonEditor::GetTypeHash(const FStructKey & InKey)
```

AST · строки 29–32

```
31 Возвращает InKey.Hash
```

<a id="sym-875518"></a>

## UE::DataLinkJsonEditor::FStructGenerator::GenerateFromJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 52 · prototype

```
void UE::DataLinkJsonEditor::FStructGenerator::GenerateFromJson(const FParams & InParams)
```

[Разбор связанной реализации](symbols-0876.md#sym-875509)

<a id="sym-875519"></a>

## UE::DataLinkJsonEditor::FStructGenerator::FromJsonValue

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 55 · prototype

```
bool UE::DataLinkJsonEditor::FStructGenerator::FromJsonValue(const TSharedPtr<FJsonValue> & InJsonValue,FEdGraphPinType & OutPinType,const FString & InNameToUse)
```

[Разбор связанной реализации](symbols-0876.md#sym-875510)

<a id="sym-875520"></a>

## UE::DataLinkJsonEditor::FStructGenerator::AddVariable

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 57 · prototype

```
void UE::DataLinkJsonEditor::FStructGenerator::AddVariable(UUserDefinedStruct * InStruct,const FString & InName,const TSharedPtr<FJsonValue> & InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875511)

<a id="sym-875521"></a>

## UE::DataLinkJsonEditor::FStructGenerator::CreateEmptyStruct

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 59 · prototype

```
UUserDefinedStruct * UE::DataLinkJsonEditor::FStructGenerator::CreateEmptyStruct(const FString & InNameToUse)
```

[Разбор связанной реализации](symbols-0876.md#sym-875512)

<a id="sym-875522"></a>

## UE::DataLinkJsonEditor::FStructGenerator::GetOrCreateStruct

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 61 · prototype

```
UUserDefinedStruct * UE::DataLinkJsonEditor::FStructGenerator::GetOrCreateStruct(const TSharedPtr<FJsonObject> & InJsonObject,const FString & InNameToUse)
```

[Разбор связанной реализации](symbols-0876.md#sym-875513)

<a id="sym-875523"></a>

## UE::DataLinkJsonEditor::FStructGenerator::GetGeneratedStructs

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/DataLinkJsonEditorStructGenerator.h, строка 63 · prototype

```
TArray<UObject * > UE::DataLinkJsonEditor::FStructGenerator::GetGeneratedStructs() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875514)

<a id="sym-875524"></a>

## SDataLinkJsonEditorStructGeneratorConfig::Construct

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 17 · function

```
void SDataLinkJsonEditorStructGeneratorConfig::Construct(const FArguments & InArgs)
```

AST · строки 17–127

```
19 Записывает в Path значение InArgs._DefaultPath
20 Записывает в RootStructName значение TEXT("RootStruct")
21 Записывает в OnCommitDelegate значение InArgs._OnCommit
23 Объявляет — FPathPickerConfig PathPickerConfig;
24 Записывает в PathPickerConfig.DefaultPath значение Path
25 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SDataLinkJsonEditorStructGeneratorConfig::OnPathChange)
26 Записывает в PathPickerConfig.bAddDefaultPath значение true
27 Записывает в PathPickerConfig.bAllowReadOnlyFolders значение false
29 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
31 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._Title) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(450,450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2,2,2,4) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PrefixLabel", "Prefix")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .HintText(LOCTEXT("PrefixHint", "Enter the string to use as prefix for each struct name.")) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnTextChanged(this, &SDataLinkJsonEditorStructGeneratorConfig::OnPrefixChange) ] ] ] + SVerticalBox::Slot() .Padding(2,2,2,4) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RootStructLabel", "Root Struct Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(RootStructName)) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnTextChanged(this, &SDataLinkJsonEditorStructGeneratorConfig::OnRootStructNameChange) ] ] ] + SVerticalBox::Slot() .Padding(2,2,2,4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(3.f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDataLinkJsonEditorStructGeneratorConfig::OnCommit) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDataLinkJsonEditorStructGeneratorConfig::OnCancel) ] ] ])
```

<a id="sym-875525"></a>

## SDataLinkJsonEditorStructGeneratorConfig::GetPath

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 129 · function

```
const FString & SDataLinkJsonEditorStructGeneratorConfig::GetPath() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Path
```

<a id="sym-875526"></a>

## SDataLinkJsonEditorStructGeneratorConfig::GetPrefix

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 134 · function

```
const FString & SDataLinkJsonEditorStructGeneratorConfig::GetPrefix() const
```

Границы Ctags · строки 134–137

```
136 Возвращает Prefix
```

<a id="sym-875527"></a>

## SDataLinkJsonEditorStructGeneratorConfig::GetRootStructName

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 139 · function

```
const FString & SDataLinkJsonEditorStructGeneratorConfig::GetRootStructName() const
```

Границы Ctags · строки 139–142

```
141 Возвращает RootStructName
```

<a id="sym-875528"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnCommit

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 144 · function

```
FReply SDataLinkJsonEditorStructGeneratorConfig::OnCommit()
```

AST · строки 144–152

```
146 Если (ValidateConfiguration())
148   Вызывает OnCommitDelegate.ExecuteIfBound(*this)
149   Вызывает RequestDestroyWindow()
151 Возвращает FReply::Handled()
```

<a id="sym-875529"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnCancel

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 154 · function

```
FReply SDataLinkJsonEditorStructGeneratorConfig::OnCancel()
```

AST · строки 154–158

```
156 Вызывает RequestDestroyWindow()
157 Возвращает FReply::Handled()
```

<a id="sym-875530"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnPathChange

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 160 · function

```
void SDataLinkJsonEditorStructGeneratorConfig::OnPathChange(const FString & InNewPath)
```

Выполняет присваивание Path из InNewPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в Path значение InNewPath
```

<a id="sym-875531"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnPrefixChange

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 165 · function

```
void SDataLinkJsonEditorStructGeneratorConfig::OnPrefixChange(const FText & InNewPrefix)
```

AST · строки 165–168

```
167 Записывает в Prefix значение InNewPrefix.ToString()
```

<a id="sym-875532"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnRootStructNameChange

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 170 · function

```
void SDataLinkJsonEditorStructGeneratorConfig::OnRootStructNameChange(const FText & InNewRootName)
```

AST · строки 170–173

```
172 Записывает в RootStructName значение InNewRootName.ToString()
```

<a id="sym-875533"></a>

## SDataLinkJsonEditorStructGeneratorConfig::ValidateConfiguration

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.cpp, строка 175 · function

```
bool SDataLinkJsonEditorStructGeneratorConfig::ValidateConfiguration()
```

AST · строки 175–184

```
177 Если (Path.IsEmpty())
179   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("EmptyPath", "You must select a path."))
180   Возвращает false
183 Возвращает true
```

<a id="sym-875534"></a>

## SDataLinkJsonEditorStructGeneratorConfig::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 10 · prototype

```
SDataLinkJsonEditorStructGeneratorConfig::DECLARE_DELEGATE_OneParam(FOnCommit,const SDataLinkJsonEditorStructGeneratorConfig &)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCommit,const SDataLinkJsonEditorStructGeneratorConfig &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-875535"></a>

## SDataLinkJsonEditorStructGeneratorConfig::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 12 · function

```
SDataLinkJsonEditorStructGeneratorConfig::SLATE_BEGIN_ARGS(SDataLinkJsonEditorStructGeneratorConfig)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-875536"></a>

## SDataLinkJsonEditorStructGeneratorConfig::SLATE_ARGUMENT

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 13 · prototype

```
SDataLinkJsonEditorStructGeneratorConfig::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-875537"></a>

## SDataLinkJsonEditorStructGeneratorConfig::GetPath

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 20 · prototype

```
const FString & SDataLinkJsonEditorStructGeneratorConfig::GetPath() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875525)

<a id="sym-875538"></a>

## SDataLinkJsonEditorStructGeneratorConfig::GetPrefix

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 21 · prototype

```
const FString & SDataLinkJsonEditorStructGeneratorConfig::GetPrefix() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875526)

<a id="sym-875539"></a>

## SDataLinkJsonEditorStructGeneratorConfig::GetRootStructName

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 22 · prototype

```
const FString & SDataLinkJsonEditorStructGeneratorConfig::GetRootStructName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875527)

<a id="sym-875540"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnCommit

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 25 · prototype

```
FReply SDataLinkJsonEditorStructGeneratorConfig::OnCommit()
```

[Разбор связанной реализации](symbols-0876.md#sym-875528)

<a id="sym-875541"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnCancel

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 26 · prototype

```
FReply SDataLinkJsonEditorStructGeneratorConfig::OnCancel()
```

[Разбор связанной реализации](symbols-0876.md#sym-875529)

<a id="sym-875542"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnPathChange

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 28 · prototype

```
void SDataLinkJsonEditorStructGeneratorConfig::OnPathChange(const FString & InNewPath)
```

[Разбор связанной реализации](symbols-0876.md#sym-875530)

<a id="sym-875543"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnPrefixChange

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 30 · prototype

```
void SDataLinkJsonEditorStructGeneratorConfig::OnPrefixChange(const FText & InNewPrefix)
```

[Разбор связанной реализации](symbols-0876.md#sym-875531)

<a id="sym-875544"></a>

## SDataLinkJsonEditorStructGeneratorConfig::OnRootStructNameChange

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 32 · prototype

```
void SDataLinkJsonEditorStructGeneratorConfig::OnRootStructNameChange(const FText & InNewRootName)
```

[Разбор связанной реализации](symbols-0876.md#sym-875532)

<a id="sym-875545"></a>

## SDataLinkJsonEditorStructGeneratorConfig::ValidateConfiguration

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/Private/Widgets/SDataLinkJsonEditorStructGeneratorConfig.h, строка 34 · prototype

```
bool SDataLinkJsonEditorStructGeneratorConfig::ValidateConfiguration()
```

[Разбор связанной реализации](symbols-0876.md#sym-875533)

<a id="sym-875546"></a>

## UDataLinkWebSocket::UDataLinkWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 17 · function

```
UDataLinkWebSocket::UDataLinkWebSocket()
```

AST · строки 17–20

```
19 Записывает в InstanceStruct значение FDataLinkWebSocketInstanceData::StaticStruct()
```

<a id="sym-875547"></a>

## UDataLinkWebSocket::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 22 · function

```
void UDataLinkWebSocket::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 22–37

```
24 Вызывает Super::OnBuildPins(Inputs, Outputs)
26 Вызывает Inputs.Add(UE::DataLink::InputWebSocketSettings) .SetDisplayName(LOCTEXT("WebSocketSettingsDisplay", "Web Socket Settings")) .SetStruct<FDataLinkWebSocketSettings>()
30 Вызывает Inputs.Add(UE::DataLink::InputWebSocketMessages) .SetDisplayName(LOCTEXT("WebSocketMessagesDisplay", "Connect Messages")) .SetStruct<FDataLinkWebSocketMessages>()
34 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("OutputDisplay", "Message Received")) .SetStruct<FDataLinkString>()
```

<a id="sym-875548"></a>

## UDataLinkWebSocket::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 39 · function

```
EDataLinkExecutionReply UDataLinkWebSocket::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 39–99

```
41 Объявляет — UDataLinkWebSocketSubsystem* WebSocketSubsystem = UDataLinkWebSocketSubsystem::TryGet();
42 Если (!WebSocketSubsystem)
44   Возвращает EDataLinkExecutionReply::Unhandled
47 Объявляет — FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstanceMutable(this);
48 Объявляет — FDataLinkWebSocketInstanceData& InstanceData = NodeInstance.GetInstanceDataMutable().Get<FDataLinkWebSocketInstanceData>();
50 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
52 Объявляет — const FDataLinkWebSocketSettings& WebSocketSettings = InputDataViewer.Get<FDataLinkWebSocketSettings>(UE::DataLink::InputWebSocketSettings);
54 Объявляет — TSharedPtr<IWebSocket> WebSocket = WebSocketSubsystem->FindWebSocket(InstanceData.WebSocketHandle);
56 Если (WebSocket.IsValid() && WebSocket->IsConnected())
59   Если (InstanceData.WebSocketSettings.Equals(WebSocketSettings))
61     Возвращает EDataLinkExecutionReply::Handled
64   Вызывает UE_LOGF(LogDataLinkWebSocket, Verbose, "[%.*ls] Existing Web Socket found but connection settings differ from requested. Closing web socket." , InExecutor.GetContextName().Len(), InExecutor.GetContextName().GetData())
69 Если (InstanceData.WebSocketHandle.IsValid())
71   Вызывает WebSocketSubsystem->CloseWebSocket(InstanceData.WebSocketHandle)
72   Вызывает InstanceData.WebSocketHandle.Reset()
75 Вызывает InstanceData.WebSocketSettings.Reset()
79 Объявляет — UDataLinkWebSocketSubsystem::FCreateWebSocketResult CreateWebSocketResult;
80 Если (!WebSocketSubsystem->CreateWebSocket(WebSocketSettings, CreateWebSocketResult))
82   Вызывает UE_LOGF(LogDataLinkWebSocket, Error, "[%.*ls] Failed to create web socket", InExecutor.GetContextName().Len(), InExecutor.GetContextName().GetData())
83   Возвращает EDataLinkExecutionReply::Unhandled
86 Записывает в WebSocket значение MoveTemp(CreateWebSocketResult.WebSocket)
87 Записывает в InstanceData.WebSocketHandle значение MoveTemp(CreateWebSocketResult.Handle)
90 Объявляет — const TWeakPtr<FDataLinkExecutor> ExecutorWeak = InExecutor.AsWeak();
92 Вызывает WebSocket->OnConnected().AddUObject(this, &UDataLinkWebSocket::OnConnected, ExecutorWeak)
93 Вызывает WebSocket->OnConnectionError().AddUObject(this, &UDataLinkWebSocket::OnConnectionError, ExecutorWeak)
94 Вызывает WebSocket->OnClosed().AddUObject(this, &UDataLinkWebSocket::OnClosed, ExecutorWeak)
95 Вызывает WebSocket->OnMessage().AddUObject(this, &UDataLinkWebSocket::OnMessageReceived, ExecutorWeak)
96 Вызывает WebSocket->Connect()
98 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875549"></a>

## UDataLinkWebSocket::OnStop

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 101 · function

```
void UDataLinkWebSocket::OnStop(const FDataLinkExecutor & InExecutor) const
```

AST · строки 101–119

```
103 Объявляет — UDataLinkWebSocketSubsystem* WebSocketSubsystem = UDataLinkWebSocketSubsystem::TryGet();
104 Если (!WebSocketSubsystem)
106   Завершает вызов без значения
109 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
111 Объявляет — const FDataLinkWebSocketInstanceData& InstanceData = NodeInstance.GetInstanceData().Get<const FDataLinkWebSocketInstanceData>();
113 Если (TSharedPtr<IWebSocket> WebSocket = WebSocketSubsystem->FindWebSocket(InstanceData.WebSocketHandle))
115   Вызывает WebSocket->OnClosed().RemoveAll(this)
118 Вызывает WebSocketSubsystem->CloseWebSocket(InstanceData.WebSocketHandle)
```

<a id="sym-875550"></a>

## UDataLinkWebSocket::OnConnected

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 121 · function

```
void UDataLinkWebSocket::OnConnected(TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

AST · строки 121–152

```
123 Объявляет — UDataLinkWebSocketSubsystem* WebSocketSubsystem = UDataLinkWebSocketSubsystem::TryGet();
124 Если (!WebSocketSubsystem)
126   Завершает вызов без значения
129 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = InExecutorWeak.Pin();
130 Если (!Executor.IsValid())
132   Завершает вызов без значения
135 Объявляет — const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(this);
136 Объявляет — const FDataLinkWebSocketInstanceData& InstanceData = NodeInstance.GetInstanceData().Get<const FDataLinkWebSocketInstanceData>();
138 Объявляет — TSharedPtr<IWebSocket> WebSocket = WebSocketSubsystem->FindWebSocket(InstanceData.WebSocketHandle);
139 Если (!WebSocket.IsValid())
141   Вызывает Executor->Fail(this)
142   Завершает вызов без значения
145 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
146 Объявляет — const FDataLinkWebSocketMessages& WebSocketMessages = InputDataViewer.Get<FDataLinkWebSocketMessages>(UE::DataLink::InputWebSocketMessages);
148 Перебор — for (const FString& Message : WebSocketMessages.ConnectMessages)
150   Вызывает WebSocket->Send(Message)
```

<a id="sym-875551"></a>

## UDataLinkWebSocket::OnConnectionError

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 154 · function

```
void UDataLinkWebSocket::OnConnectionError(const FString & InError,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

AST · строки 154–167

```
156 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = InExecutorWeak.Pin();
157 Если (!Executor.IsValid())
159   Завершает вызов без значения
162 Вызывает UE_LOGF(LogDataLinkWebSocket, Error, "[%.*ls] Connection Error: %ls" , Executor->GetContextName().Len(), Executor->GetContextName().GetData() , *InError)
166 Вызывает Executor->Fail(this)
```

<a id="sym-875552"></a>

## UDataLinkWebSocket::OnClosed

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 169 · function

```
void UDataLinkWebSocket::OnClosed(int32 InStatusCode,const FString & InReason,bool bInWasClean,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

AST · строки 169–183

```
171 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = InExecutorWeak.Pin();
172 Если (!Executor.IsValid())
174   Завершает вызов без значения
177 Вызывает UE_LOGF(LogDataLinkWebSocket, Error, "[%.*ls] Web Socket Closed Status: %d --- %ls" , Executor->GetContextName().Len(), Executor->GetContextName().GetData() , InStatusCode , *InReason)
182 Вызывает Executor->Fail(this)
```

<a id="sym-875553"></a>

## UDataLinkWebSocket::OnMessageReceived

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocket.cpp, строка 185 · function

```
void UDataLinkWebSocket::OnMessageReceived(const FString & InMessage,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

AST · строки 185–201

```
187 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = InExecutorWeak.Pin();
188 Если (!Executor.IsValid())
190   Завершает вызов без значения
193 Объявляет — const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(this);
194 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
196 Объявляет — FDataLinkString& OutputDataView = OutputDataViewer.Get<FDataLinkString>(UE::DataLink::OutputDefault);
197 Записывает в OutputDataView.Value значение InMessage
200 Вызывает Executor->NextPersist(this)
```

<a id="sym-875554"></a>

## UE::DataLink::FWebSocketHandle::GenerateNewHandle

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketHandle.cpp, строка 8 · function

```
FWebSocketHandle UE::DataLink::FWebSocketHandle::GenerateNewHandle()
```

AST · строки 8–25

```
10 Объявляет — static uint32 NextId = 0;
12 Объявляет — FWebSocketHandle Handle;
15 Записывает в Handle.Id значение ++NextId
19 Если (Handle.Id == 0)
21   Записывает в Handle.Id значение ++NextId
24 Возвращает Handle
```

<a id="sym-875555"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLinkWebSocket,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-875556"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLinkWebSocket)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-875557"></a>

## FDataLinkWebSocketSettings::Reset

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSettings.cpp, строка 5 · function

```
void FDataLinkWebSocketSettings::Reset()
```

AST · строки 5–10

```
7 Вызывает URL.Reset()
8 Вызывает Protocols.Reset()
9 Вызывает UpgradeHeaders.Reset()
```

<a id="sym-875558"></a>

## FDataLinkWebSocketSettings::Equals

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSettings.cpp, строка 12 · function

```
bool FDataLinkWebSocketSettings::Equals(const FDataLinkWebSocketSettings & InOther) const
```

AST · строки 12–44

```
14 Объявляет — constexpr ESearchCase::Type SearchCase = ESearchCase::CaseSensitive;
16 Если (!URL.Equals(InOther.URL, SearchCase))
18   Возвращает false
21 Если (Protocols.Num() != InOther.Protocols.Num() || UpgradeHeaders.Num() != InOther.UpgradeHeaders.Num())
23   Возвращает false
26 Цикл — for (int32 Index = 0; Index < Protocols.Num(); ++Index)
28   Если (!Protocols[Index].Equals(InOther.Protocols[Index], SearchCase))
30     Возвращает false
34 Перебор — for (const TPair<FString, FString>& HeaderPair : UpgradeHeaders)
36   Объявляет — const FString* HeaderValue = InOther.UpgradeHeaders.Find(HeaderPair.Key);
37   Если (!HeaderValue || !HeaderPair.Value.Equals(*HeaderValue, SearchCase))
39     Возвращает false
43 Возвращает true
```

<a id="sym-875559"></a>

## UDataLinkWebSocketSubsystem::TryGet

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 10 · function

```
UDataLinkWebSocketSubsystem * UDataLinkWebSocketSubsystem::TryGet()
```

AST · строки 10–17

```
12 Если (GEngine)
14   Возвращает GEngine->GetEngineSubsystem<UDataLinkWebSocketSubsystem>()
16 Возвращает nullptr
```

<a id="sym-875560"></a>

## UDataLinkWebSocketSubsystem::CreateWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 19 · function

```
bool UDataLinkWebSocketSubsystem::CreateWebSocket(const FDataLinkWebSocketSettings & InSettings,FCreateWebSocketResult & OutResult)
```

AST · строки 19–34

```
21 Ветка препроцессора — #if WITH_WEBSOCKETS
22   Объявляет — const UE::DataLink::FWebSocketHandle WebSocketHandle = UE::DataLink::FWebSocketHandle::GenerateNewHandle();
24   Объявляет — TSharedRef<IWebSocket> WebSocket = FWebSocketsModule::Get().CreateWebSocket(InSettings.URL, InSettings.Protocols, InSettings.UpgradeHeaders);
25   Вызывает WebSockets.Add(WebSocketHandle, WebSocket)
27   Записывает в OutResult.WebSocket значение WebSocket
28   Записывает в OutResult.Handle значение WebSocketHandle
29   Возвращает true
30   Ветка препроцессора — #else
31     Вызывает UE_LOGF(LogDataLinkWebSocket, Error, "Failed to create web socket. Web Sockets are disabled.")
32     Возвращает false
```

<a id="sym-875561"></a>

## UDataLinkWebSocketSubsystem::CloseWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 36 · function

```
void UDataLinkWebSocketSubsystem::CloseWebSocket(UE::DataLink::FWebSocketHandle InHandle)
```

AST · строки 36–67

```
38 Объявляет — TSharedPtr<IWebSocket> WebSocket = FindWebSocket(InHandle);
39 Если (!WebSocket.IsValid())
41   Завершает вызов без значения
44 Вызывает WebSocket->OnClosed().AddWeakLambda(this, [this, InHandle](int32 /*StatusCode*/, const FString& /*Reason*/, bool /*bWasClean*/) { check(IsInGameThread()); InvalidWebSockets.Add(WebSockets[InHandle]); WebSockets.Remove(InHandle); if (!CleanupHandle.IsValid()) { constexpr float CleanupDelay = 1.f; CleanupHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [This=this](float) { This->CleanupInvalidWebSockets(); return false; // one time call }) , CleanupDelay); } })
66 Вызывает WebSocket->Close()
```

<a id="sym-875562"></a>

## UDataLinkWebSocketSubsystem::CloseWebSocket::__anona70b97010102

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 46 · function

```
UDataLinkWebSocketSubsystem::CloseWebSocket::__anona70b97010102(int32 , const FString& , bool )
```

Лямбда AST · строки 46–64

```
45 Захват лямбды — [this, InHandle]
47 Вызывает check(IsInGameThread())
49 Вызывает InvalidWebSockets.Add(WebSockets[InHandle])
50 Вызывает WebSockets.Remove(InHandle)
52 Если (!CleanupHandle.IsValid())
54   Объявляет — constexpr float CleanupDelay = 1.f;
56   Записывает в CleanupHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [This=this](float) { This->CleanupInvalidWebSockets(); return false; // one time call }) , CleanupDelay)
```

<a id="sym-875563"></a>

## UDataLinkWebSocketSubsystem::CloseWebSocket::__anona70b97010102::__anona70b97010202

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 58 · function

```
UDataLinkWebSocketSubsystem::CloseWebSocket::__anona70b97010102::__anona70b97010202(float)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [This=this]
59 Вызывает This->CleanupInvalidWebSockets()
60 Возвращает false
```

<a id="sym-875564"></a>

## UDataLinkWebSocketSubsystem::FindWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 69 · function

```
TSharedPtr<IWebSocket> UDataLinkWebSocketSubsystem::FindWebSocket(UE::DataLink::FWebSocketHandle InHandle) const
```

AST · строки 69–82

```
71 Если (!InHandle.IsValid())
73   Возвращает nullptr
76 Если (const TSharedRef<IWebSocket>* WebSocket = WebSockets.Find(InHandle))
78   Возвращает *WebSocket
81 Возвращает nullptr
```

<a id="sym-875565"></a>

## UDataLinkWebSocketSubsystem::CleanupInvalidWebSockets

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.cpp, строка 84 · function

```
void UDataLinkWebSocketSubsystem::CleanupInvalidWebSockets()
```

AST · строки 84–94

```
86 Вызывает check(IsInGameThread())
90 Вызывает FTSTicker::RemoveTicker(CleanupHandle)
91 Вызывает CleanupHandle.Reset()
93 Вызывает InvalidWebSockets.Reset()
```

<a id="sym-875566"></a>

## UDataLinkWebSocketSubsystem::TryGet

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.h, строка 19 · prototype

```
UDataLinkWebSocketSubsystem * UDataLinkWebSocketSubsystem::TryGet()
```

[Разбор связанной реализации](symbols-0876.md#sym-875559)

<a id="sym-875567"></a>

## UDataLinkWebSocketSubsystem::CreateWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.h, строка 26 · prototype

```
bool UDataLinkWebSocketSubsystem::CreateWebSocket(const FDataLinkWebSocketSettings & InSettings,FCreateWebSocketResult & OutResult)
```

[Разбор связанной реализации](symbols-0876.md#sym-875560)

<a id="sym-875568"></a>

## UDataLinkWebSocketSubsystem::CloseWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.h, строка 28 · prototype

```
void UDataLinkWebSocketSubsystem::CloseWebSocket(UE::DataLink::FWebSocketHandle InHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875561)

<a id="sym-875569"></a>

## UDataLinkWebSocketSubsystem::FindWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.h, строка 31 · prototype

```
TSharedPtr<IWebSocket> UDataLinkWebSocketSubsystem::FindWebSocket(UE::DataLink::FWebSocketHandle InHandle) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875564)

Комментарий исходника

```
Returns the web socket mapped to the handle if valid
```

<a id="sym-875570"></a>

## UDataLinkWebSocketSubsystem::CleanupInvalidWebSockets

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Private/DataLinkWebSocketSubsystem.h, строка 34 · prototype

```
void UDataLinkWebSocketSubsystem::CleanupInvalidWebSockets()
```

[Разбор связанной реализации](symbols-0876.md#sym-875565)

<a id="sym-875571"></a>

## UDataLinkWebSocket::UDataLinkWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 45 · prototype

```
UDataLinkWebSocket::UDataLinkWebSocket()
```

[Разбор связанной реализации](symbols-0876.md#sym-875546)

<a id="sym-875572"></a>

## UDataLinkWebSocket::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 49 · prototype

```
UE_API void UDataLinkWebSocket::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875547)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875573"></a>

## UDataLinkWebSocket::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 50 · prototype

```
UE_API EDataLinkExecutionReply UDataLinkWebSocket::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875548)

<a id="sym-875574"></a>

## UDataLinkWebSocket::OnStop

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 51 · prototype

```
UE_API void UDataLinkWebSocket::OnStop(const FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875549)

<a id="sym-875575"></a>

## UDataLinkWebSocket::OnConnected

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 56 · prototype

```
void UDataLinkWebSocket::OnConnected(TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875550)

Комментарий исходника

```
Called when the web socket has connected
```

<a id="sym-875576"></a>

## UDataLinkWebSocket::OnConnectionError

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 59 · prototype

```
void UDataLinkWebSocket::OnConnectionError(const FString & InError,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875551)

Комментарий исходника

```
Called when the web socket encountered a connection error
```

<a id="sym-875577"></a>

## UDataLinkWebSocket::OnClosed

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 62 · prototype

```
void UDataLinkWebSocket::OnClosed(int32 InStatusCode,const FString & InReason,bool bInWasClean,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875552)

Комментарий исходника

```
Called when the web socket has closed
```

<a id="sym-875578"></a>

## UDataLinkWebSocket::OnMessageReceived

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocket.h, строка 65 · prototype

```
void UDataLinkWebSocket::OnMessageReceived(const FString & InMessage,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875553)

Комментарий исходника

```
Called when the web socket has a received a message
```

<a id="sym-875579"></a>

## UE::DataLink::FWebSocketHandle::GenerateNewHandle

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketHandle.h, строка 14 · prototype

```
FWebSocketHandle UE::DataLink::FWebSocketHandle::GenerateNewHandle()
```

[Разбор связанной реализации](symbols-0876.md#sym-875554)

<a id="sym-875580"></a>

## UE::DataLink::FWebSocketHandle::Reset

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketHandle.h, строка 16 · function

```
void UE::DataLink::FWebSocketHandle::Reset()
```

Выполняет присваивание Id из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в Id значение 0
```

<a id="sym-875581"></a>

## UE::DataLink::FWebSocketHandle::IsValid

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketHandle.h, строка 21 · function

```
bool UE::DataLink::FWebSocketHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 21–24

```
23 Возвращает Id != 0
```

<a id="sym-875582"></a>

## UE::DataLink::FWebSocketHandle::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketHandle.h, строка 26 · function

```
bool UE::DataLink::FWebSocketHandle::operator ==(const FWebSocketHandle & InOther) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InOther.Id.

AST · строки 26–29

```
28 Возвращает Id == InOther.Id
```

<a id="sym-875583"></a>

## UE::DataLink::GetTypeHash

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketHandle.h, строка 31 · function

```
uint32 UE::DataLink::GetTypeHash(const FWebSocketHandle & InHandle)
```

AST · строки 31–34

```
33 Возвращает ::GetTypeHash(InHandle.Id)
```

<a id="sym-875584"></a>

## FDataLinkWebSocketSettings::Reset

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketSettings.h, строка 18 · prototype

```
UE_API void FDataLinkWebSocketSettings::Reset()
```

[Разбор связанной реализации](symbols-0876.md#sym-875557)

Комментарий исходника

```
Resets all the settings
```

<a id="sym-875585"></a>

## FDataLinkWebSocketSettings::Equals

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/Public/DataLinkWebSocketSettings.h, строка 21 · prototype

```
UE_API bool FDataLinkWebSocketSettings::Equals(const FDataLinkWebSocketSettings & InOther) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875558)

Комментарий исходника

```
Returns true if the settings matches the given other settings
```

<a id="sym-875586"></a>

## UDataLinkNodeOAuth::UDataLinkNodeOAuth

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkNodeOAuth.cpp, строка 21 · function

```
UDataLinkNodeOAuth::UDataLinkNodeOAuth()
```

AST · строки 21–24

```
23 Записывает в InstanceStruct значение FDataLinkNodeOAuthInstance::StaticStruct()
```

<a id="sym-875587"></a>

## UDataLinkNodeOAuth::OnBuildPins

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkNodeOAuth.cpp, строка 26 · function

```
void UDataLinkNodeOAuth::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 26–39

```
28 Вызывает Inputs.Add(UE::DataLinkOAuth::InputHttp) .SetDisplayName(LOCTEXT("HttpSettingsDisplay", "Http Settings")) .SetStruct<FDataLinkHttpSettings>()
32 Вызывает Inputs.Add(UE::DataLinkOAuth::InputOAuth) .SetDisplayName(LOCTEXT("OAuthSettingsDisplay", "OAuth Settings")) .SetStruct<FDataLinkOAuthSettingsWrapper>()
36 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("OutputDisplay", "Http Settings")) .SetStruct<FDataLinkHttpSettings>()
```

<a id="sym-875588"></a>

## UDataLinkNodeOAuth::OnExecute

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkNodeOAuth.cpp, строка 41 · function

```
EDataLinkExecutionReply UDataLinkNodeOAuth::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 41–89

```
43 Объявляет — FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstanceMutable(this);
45 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
46 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
48 Объявляет — UDataLinkOAuthSettings* const OAuthSettings = InputDataViewer.Get<FDataLinkOAuthSettingsWrapper>(UE::DataLinkOAuth::InputOAuth).OAuthSettings;
49 Если (!OAuthSettings)
51   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - Invalid OAuth settings.", InExecutor.GetContextName().GetData())
52   Возвращает EDataLinkExecutionReply::Unhandled
56 Если (UDataLinkOAuthSubsystem* OAuthSubsystem = UDataLinkOAuthSubsystem::Get())
58   Вызывает OAuthSubsystem->CleanExpiredTokens()
60   Если (const FDataLinkOAuthToken* OAuthToken = OAuthSubsystem->FindToken(OAuthSettings))
63     Объявляет — FDataLinkHttpSettings& OutputHttpSettings = OutputDataViewer.Get<FDataLinkHttpSettings>(UE::DataLink::OutputDefault);
64     Записывает в OutputHttpSettings значение InputDataViewer.Get<FDataLinkHttpSettings>(UE::DataLinkOAuth::InputHttp)
66     Если (OAuthSettings->AuthorizeHttpRequest(*OAuthToken, OutputHttpSettings))
68       Вызывает InExecutor.Next(this)
69       Возвращает EDataLinkExecutionReply::Handled
74 Объявляет — FDataLinkNodeOAuthInstance& OAuthInstance = NodeInstance.GetInstanceDataMutable().Get<FDataLinkNodeOAuthInstance>();
75 Записывает в OAuthInstance.SharedData значение OAuthSettings->MakeSharedData()
77 Объявляет — UE::DataLinkOAuth::FAuthRequestParams AuthRequestParams;
78 Записывает в AuthRequestParams.OAuthSettings значение OAuthSettings
79 Записывает в AuthRequestParams.OAuthInstanceView значение OAuthInstance
80 Вызывает AuthRequestParams.OnAuthResponse.BindUObject(this, &UDataLinkNodeOAuth::OnAuthResponse, InExecutor.AsWeak())
82 Если (!UE::DataLinkOAuth::RequestAuthorization(AuthRequestParams))
84   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - Authorization request failed.", InExecutor.GetContextName().GetData())
85   Возвращает EDataLinkExecutionReply::Unhandled
88 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-875589"></a>

## UDataLinkNodeOAuth::OnAuthResponse

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkNodeOAuth.cpp, строка 91 · function

```
void UDataLinkNodeOAuth::OnAuthResponse(const FHttpServerRequest & InRequest,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

AST · строки 91–142

```
93 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = InExecutorWeak.Pin();
94 Если (!Executor.IsValid())
96   Завершает вызов без значения
99 Объявляет — FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstanceMutable(this);
101 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
103 Объявляет — UDataLinkOAuthSettings* const OAuthSettings = InputDataViewer.Get<FDataLinkOAuthSettingsWrapper>(UE::DataLinkOAuth::InputOAuth).OAuthSettings;
104 Вызывает check(OAuthSettings)
106 Объявляет — FDataLinkNodeOAuthInstance& OAuthInstance = NodeInstance.GetInstanceDataMutable().Get<FDataLinkNodeOAuthInstance>();
107 Если (!OAuthSettings->ValidateRequest(InRequest, OAuthInstance))
111   Завершает вызов без значения
115 Вызывает OAuthInstance.StopListening()
117 Объявляет — FStringView AuthCodeView;
118 Если (!OAuthSettings->FindAuthCode(InRequest, OAuthInstance, AuthCodeView) || AuthCodeView.IsEmpty())
120   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - Invalid Authorization Code (Settings: %ls)" , Executor->GetContextName().GetData() , *OAuthSettings->GetName())
124   Вызывает Executor->Fail(this)
125   Завершает вызов без значения
128 Объявляет — UE::DataLinkOAuth::FExchangeAuthCodeParams ExchangeAuthCodeParams;
129 Записывает в ExchangeAuthCodeParams.OAuthSettings значение OAuthSettings
130 Записывает в ExchangeAuthCodeParams.AuthCodeView значение AuthCodeView
131 Записывает в ExchangeAuthCodeParams.OAuthInstanceView значение OAuthInstance
132 Вызывает ExchangeAuthCodeParams.OnResponse.BindUObject(this, &UDataLinkNodeOAuth::OnExchangeCodeResponse, InExecutorWeak)
134 Если (!UE::DataLinkOAuth::ExchangeAuthCodeForAccess(ExchangeAuthCodeParams))
136   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - Failed to Exchange Auth Code For Access (Settings: %ls)" , Executor->GetContextName().GetData() , *OAuthSettings->GetName())
140   Вызывает Executor->Fail(this)
```

<a id="sym-875590"></a>

## UDataLinkNodeOAuth::OnExchangeCodeResponse

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkNodeOAuth.cpp, строка 144 · function

```
void UDataLinkNodeOAuth::OnExchangeCodeResponse(FStringView InResponse,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

AST · строки 144–204

```
146 Объявляет — TSharedPtr<FDataLinkExecutor> Executor = InExecutorWeak.Pin();
147 Если (!Executor.IsValid())
149   Завершает вызов без значения
152 Объявляет — const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(this);
154 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
156 Объявляет — UDataLinkOAuthSettings* const OAuthSettings = InputDataViewer.Get<FDataLinkOAuthSettingsWrapper>(UE::DataLinkOAuth::InputOAuth).OAuthSettings;
157 Вызывает check(OAuthSettings)
159 Если (InResponse.IsEmpty())
161   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - Failed to get a valid response with Access Token (Settings: %ls)" , Executor->GetContextName().GetData() , *OAuthSettings->GetName())
165   Вызывает Executor->Fail(this)
166   Завершает вызов без значения
169 Объявляет — FDataLinkOAuthToken OAuthToken;
170 Если (!OAuthSettings->BuildAuthToken(InResponse, OAuthToken))
172   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - Failed to build OAuth Token. (Settings: %ls) Exchange Code Response: %ls" , Executor->GetContextName().GetData() , *OAuthSettings->GetName() , InResponse.GetData())
177   Вызывает Executor->Fail(this)
178   Завершает вызов без значения
181 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
184 Объявляет — FDataLinkHttpSettings& OutputHttpSettings = OutputDataViewer.Get<FDataLinkHttpSettings>(UE::DataLink::OutputDefault);
185 Записывает в OutputHttpSettings значение InputDataViewer.Get<FDataLinkHttpSettings>(UE::DataLinkOAuth::InputHttp)
187 Если (!OAuthSettings->AuthorizeHttpRequest(OAuthToken, OutputHttpSettings))
189   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "[%ls] Data Link OAuth - OAuth Token unexpectedly failed to authorize the Http Request. (Settings: %ls) Exchange Code Response: %ls" , Executor->GetContextName().GetData() , *OAuthSettings->GetName() , InResponse.GetData())
194   Вызывает Executor->Fail(this)
195   Завершает вызов без значения
198 Если (UDataLinkOAuthSubsystem* OAuthSubsystem = UDataLinkOAuthSubsystem::Get())
200   Вызывает OAuthSubsystem->RegisterToken(OAuthSettings, OAuthToken)
203 Вызывает Executor->Next(this)
```

<a id="sym-875591"></a>

## UE::DataLinkOAuth::Private::CreateSuccessResponse

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthAuthRequest.cpp, строка 17 · function

```
TUniquePtr<FHttpServerResponse> UE::DataLinkOAuth::Private::CreateSuccessResponse()
```

AST · строки 17–30

```
19 Объявляет — constexpr const TCHAR* ResponseString = TEXT("<html>"\ "<head><meta http-equiv='refresh' content='3;url=http://unrealengine.com/'>""</head>"\ "<body>Please return to the App.</body>"\ "</html>");
24 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
25 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
27 Объявляет — const FTCHARToUTF8 ConvertToUtf8(ResponseString);
28 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(ConvertToUtf8.Get()), ConvertToUtf8.Length())
29 Возвращает Response
```

<a id="sym-875592"></a>

## UE::DataLinkOAuth::Private::FindUnusedPort

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthAuthRequest.cpp, строка 32 · function

```
bool UE::DataLinkOAuth::Private::FindUnusedPort(int32 & OutPort)
```

AST · строки 32–69

```
34 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
35 Если (!SocketSubsystem)
37   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Find Unused Port failed. Invalid Socket Subsystem")
38   Возвращает false
42 Объявляет — TSharedRef<FInternetAddr> InternetAddress = SocketSubsystem->CreateInternetAddr();
43 Вызывает InternetAddress->SetLoopbackAddress()
44 Вызывает InternetAddress->SetPort(0)
46 Объявляет — constexpr const TCHAR* SocketDescription = TEXT("Data Link OAuth - FindUnusedPort");
47 Объявляет — FSocket* Socket = SocketSubsystem->CreateSocket(NAME_Stream, SocketDescription, InternetAddress->GetProtocolType());
48 Если (!Socket)
50   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Find Unused Port failed. Could not create Socket [%ls, %ls]" , SocketDescription , *InternetAddress->ToString(/*bAppendPort*/false))
53   Возвращает false
56 Если (!Socket->Bind(*InternetAddress))
58   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Find Unused Port failed. Failed to Bind Socket [%ls, %ls]" , SocketDescription , *InternetAddress->ToString(/*bAppendPort*/false))
61   Возвращает false
65 Вызывает Socket->GetAddress(*InternetAddress)
66 Записывает в OutPort значение InternetAddress->GetPort()
67 Вызывает Socket->Close()
68 Возвращает true
```

<a id="sym-875593"></a>

## UE::DataLinkOAuth::Private::StartListening

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthAuthRequest.cpp, строка 71 · function

```
FDataLinkOAuthHandle UE::DataLinkOAuth::Private::StartListening(int32 InListenPort,const FOnAuthResponse & InOnAuthResponse)
```

AST · строки 71–91

```
73 Объявляет — const TSharedPtr<IHttpRouter> Router = FHttpServerModule::Get().GetHttpRouter(InListenPort, /*bFailOnBindFailure*/true);
74 Если (!Router.IsValid())
76   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Start Listening failed. Could not get HTTP Router for port %d.", InListenPort)
77   Возвращает FDataLinkOAuthHandle()
80 Объявляет — UDataLinkOAuthSubsystem::FListenInstance ListenInstance;
81 Записывает в ListenInstance.RouterWeak значение Router
82 Записывает в ListenInstance.RequestPreprocessorHandle значение Router->RegisterRequestPreprocessor(FHttpRequestHandler::CreateLambda( [OnAuthResponse = InOnAuthResponse](const FHttpServerRequest& InRequest, const FHttpResultCallback& InOnComplete)->bool { InOnComplete(CreateSuccessResponse()); OnAuthResponse.ExecuteIfBound(InRequest); return true; }))
90 Возвращает UDataLinkOAuthSubsystem::Get()->RegisterListenInstance(MoveTemp(ListenInstance))
```

<a id="sym-875594"></a>

## UE::DataLinkOAuth::Private::StartListening::__anon30100d820102

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthAuthRequest.cpp, строка 84 · function

```
bool UE::DataLinkOAuth::Private::StartListening::__anon30100d820102(const FHttpServerRequest& InRequest, const FHttpResultCallback& InOnComplete)
```

Лямбда AST · строки 84–88

```
83 Захват лямбды — [OnAuthResponse = InOnAuthResponse]
85 Вызывает InOnComplete(CreateSuccessResponse())
86 Вызывает OnAuthResponse.ExecuteIfBound(InRequest)
87 Возвращает true
```

<a id="sym-875595"></a>

## UE::DataLinkOAuth::RequestAuthorization

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthAuthRequest.cpp, строка 94 · function

```
bool UE::DataLinkOAuth::RequestAuthorization(const FAuthRequestParams & InParams)
```

Границы Ctags · строки 94–128

```
96 Объявляет — UDataLinkOAuthSubsystem* OAuthSubsystem = UDataLinkOAuthSubsystem::Get();
97 Если (!OAuthSubsystem)
99   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Start Listening failed. Invalid OAuth Subsystem.")
100   Возвращает false
103 Объявляет — int32 ListenPort;
104 Если (! Private::FindUnusedPort(ListenPort))
106   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Start Listening failed. Could not find unused port.")
107   Возвращает false
110 Объявляет — const FDataLinkOAuthHandle ListenHandle = Private::StartListening(ListenPort, InParams.OnAuthResponse);
111 Если (!ListenHandle.IsValid())
113   Возвращает false
116 Объявляет — FDataLinkNodeOAuthInstance& OAuthInstance = InParams.OAuthInstanceView.Get();
117 Записывает в OAuthInstance.ListenHandle значение ListenHandle
118 Записывает в OAuthInstance.ListenPort значение ListenPort
120 Объявляет — UDataLinkOAuthSettings::FUrlBuilder RequestUrl;
121 Вызывает check(InParams.OAuthSettings)
122 Вызывает InParams.OAuthSettings->BuildAuthRequestUrl(RequestUrl, OAuthInstance)
124 Вызывает FHttpServerModule::Get().StartAllListeners()
126 Вызывает FPlatformProcess::LaunchURL(*RequestUrl, nullptr, nullptr)
127 Возвращает true
```

<a id="sym-875596"></a>

## UE::DataLinkOAuth::RequestAuthorization

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthAuthRequest.h, строка 29 · prototype

```
bool UE::DataLinkOAuth::RequestAuthorization(const FAuthRequestParams & InParams)
```

[Разбор связанной реализации](symbols-0876.md#sym-875595)

<a id="sym-875597"></a>

## UE::DataLinkOAuth::Private::GetResponseString

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthCodeAccessExchange.cpp, строка 14 · function

```
FString UE::DataLinkOAuth::Private::GetResponseString(FHttpResponsePtr InResponse,bool bInProcessedSuccessfully)
```

AST · строки 14–30

```
16 Если (!bInProcessedSuccessfully || !InResponse.IsValid())
18   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "OAuth Code Exchange failed to be processed.")
19   Возвращает FString()
22 Объявляет — const int32 ResponseCode = InResponse->GetResponseCode();
23 Если (!EHttpResponseCodes::IsOk(ResponseCode))
25   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "OAuth Code Exchange failed with response code %d", ResponseCode)
26   Возвращает FString()
29 Возвращает InResponse->GetContentAsString()
```

<a id="sym-875598"></a>

## UE::DataLinkOAuth::ExchangeAuthCodeForAccess

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthCodeAccessExchange.cpp, строка 33 · function

```
bool UE::DataLinkOAuth::ExchangeAuthCodeForAccess(const FExchangeAuthCodeParams & InParams)
```

Границы Ctags · строки 33–68

```
35 Если (InParams.AuthCodeView.IsEmpty())
37   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "OAuth Code Exchange Failed. Invalid Auth Code.")
38   Возвращает false
41 Объявляет — const TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
43 Объявляет — FDataLinkNodeOAuthInstance& OAuthInstance = InParams.OAuthInstanceView.Get();
45 Объявляет — UDataLinkOAuthSettings::FUrlBuilder RequestUrl;
46 Вызывает check(InParams.OAuthSettings)
48 Если (!InParams.OAuthSettings->BuildExchangeCodeTokenUrl(RequestUrl, OAuthInstance, InParams.AuthCodeView))
50   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "OAuth Code Exchange Failed. Could not build request URL. (Settings: %ls)" , *InParams.OAuthSettings->GetName())
52   Возвращает false
55 Вызывает HttpRequest->SetVerb(TEXT("POST"))
56 Вызывает HttpRequest->SetURL(*RequestUrl)
57 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/x-www-form-urlencoded"))
58 Вызывает HttpRequest->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
60 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [OnResponse = InParams.OnResponse](FHttpRequestPtr InRequest, FHttpResponsePtr InResponse, bool bInProcessedSuccessfully) { const FString ResponseString = Private::GetResponseString(InResponse, bInProcessedSuccessfully); OnResponse.ExecuteIfBound(ResponseString); })
67 Возвращает HttpRequest->ProcessRequest()
```

<a id="sym-875599"></a>

## UE::DataLinkOAuth::ExchangeAuthCodeForAccess::__anon81b59fb70102

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthCodeAccessExchange.cpp, строка 62 · function

```
UE::DataLinkOAuth::ExchangeAuthCodeForAccess::__anon81b59fb70102(FHttpRequestPtr InRequest, FHttpResponsePtr InResponse, bool bInProcessedSuccessfully)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [OnResponse = InParams.OnResponse]
63 Объявляет — const FString ResponseString = Private::GetResponseString(InResponse, bInProcessedSuccessfully);
64 Вызывает OnResponse.ExecuteIfBound(ResponseString)
```

<a id="sym-875600"></a>

## UE::DataLinkOAuth::ExchangeAuthCodeForAccess

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthCodeAccessExchange.h, строка 31 · prototype

```
bool UE::DataLinkOAuth::ExchangeAuthCodeForAccess(const FExchangeAuthCodeParams & InParams)
```

[Разбор связанной реализации](symbols-0876.md#sym-875598)

<a id="sym-875601"></a>

## UDataLinkOAuthDefaultSettings::UDataLinkOAuthDefaultSettings

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthDefaultSettings.cpp, строка 11 · function

```
UDataLinkOAuthDefaultSettings::UDataLinkOAuthDefaultSettings()
```

AST · строки 11–14

```
13 Записывает в SharedDataType значение FDataLinkOAuthDefaultSharedData::StaticStruct()
```

<a id="sym-875602"></a>

## UDataLinkOAuthDefaultSettings::BuildAuthRequestUrl

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthDefaultSettings.cpp, строка 16 · function

```
bool UDataLinkOAuthDefaultSettings::BuildAuthRequestUrl(FUrlBuilder & OutRequestUrl,FDataLinkNodeOAuthInstance & InOAuthInstance) const
```

AST · строки 16–42

```
18 Объявляет — FDataLinkOAuthDefaultSharedData& SharedData = InOAuthInstance.SharedData.GetMutable<FDataLinkOAuthDefaultSharedData>();
20 Объявляет — const FString RedirectUriWithPort = FString::Printf(TEXT("%s:%s"), LoopbackAddress, *FString::FromInt(InOAuthInstance.ListenPort));
22 Операция — OutRequestUrl << AuthorizationURL << TEXT("?prompt=consent"\ "&response_type=code"\ "&access_type=offline") << TEXT("&redirect_uri=") << FPlatformHttp::UrlEncode(RedirectUriWithPort) << TEXT("&state=") << SharedData.State << TEXT("&client_id=") << ClientId
30 Если (!Scopes.IsEmpty())
32   Операция — OutRequestUrl << TEXT("&scope=")
33   Перебор — for (const FString& Scope : Scopes)
35     Операция — OutRequestUrl << FPlatformHttp::UrlEncode(Scope) << TEXT("+")
38   Вызывает OutRequestUrl.RemoveAt(OutRequestUrl.Len() - 1, 1)
41 Возвращает true
```

<a id="sym-875603"></a>

## UDataLinkOAuthDefaultSettings::ValidateRequest

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthDefaultSettings.cpp, строка 44 · function

```
bool UDataLinkOAuthDefaultSettings::ValidateRequest(const FHttpServerRequest & InRequest,FDataLinkNodeOAuthInstance & InOAuthInstance) const
```

AST · строки 44–52

```
46 Объявляет — FDataLinkOAuthDefaultSharedData& SharedData = InOAuthInstance.SharedData.GetMutable<FDataLinkOAuthDefaultSharedData>();
50 Объявляет — const FString* FoundState = InRequest.QueryParams.Find(TEXT("state"));
51 Возвращает FoundState && *FoundState == SharedData.State
```

<a id="sym-875604"></a>

## UDataLinkOAuthDefaultSettings::BuildExchangeCodeTokenUrl

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthDefaultSettings.cpp, строка 54 · function

```
bool UDataLinkOAuthDefaultSettings::BuildExchangeCodeTokenUrl(FUrlBuilder & OutRequestUrl,FDataLinkNodeOAuthInstance & InOAuthInstance,FStringView InAuthCode) const
```

AST · строки 54–66

```
56 Объявляет — const FString RedirectUriWithPort = FString::Printf(TEXT("%s:%s"), LoopbackAddress, *FString::FromInt(InOAuthInstance.ListenPort));
58 Операция — OutRequestUrl << TokenExchangeEndpoint << TEXT("?grant_type=authorization_code") << TEXT("&redirect_uri=") << FPlatformHttp::UrlEncode(RedirectUriWithPort) << TEXT("&client_id=") << ClientId << TEXT("&client_secret=") << ClientSecret << TEXT("&code=") << InAuthCode
65 Возвращает true
```

<a id="sym-875605"></a>

## FDataLinkOAuthDefaultSharedData::FDataLinkOAuthDefaultSharedData

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthDefaultSharedData.cpp, строка 5 · function

```
FDataLinkOAuthDefaultSharedData::FDataLinkOAuthDefaultSharedData()
```

AST · строки 5–8

```
6 Инициализирует — : State(FGuid::NewGuid().ToString())
7 Пустое тело функции.
```

<a id="sym-875606"></a>

## UE::DataLinkOAuth::Private::GenerateNewId

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthHandle.cpp, строка 10 · function

```
uint64 UE::DataLinkOAuth::Private::GenerateNewId()
```

AST · строки 10–21

```
12 Объявляет — uint64 NewId = ++GNextId;
15 Если (NewId == 0)
17   Записывает в NewId значение ++GNextId
20 Возвращает NewId
```

<a id="sym-875607"></a>

## FDataLinkOAuthHandle::GenerateHandle

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthHandle.cpp, строка 24 · function

```
FDataLinkOAuthHandle FDataLinkOAuthHandle::GenerateHandle()
```

AST · строки 24–29

```
26 Объявляет — FDataLinkOAuthHandle Handle;
27 Записывает в Handle.Id значение UE::DataLinkOAuth::Private::GenerateNewId()
28 Возвращает Handle
```

<a id="sym-875608"></a>

## FDataLinkOAuthHandle::IsValid

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthHandle.cpp, строка 31 · function

```
bool FDataLinkOAuthHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 31–34

```
33 Возвращает Id != 0
```

<a id="sym-875609"></a>

## FDataLinkOAuthHandle::Reset

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthHandle.cpp, строка 36 · function

```
void FDataLinkOAuthHandle::Reset()
```

Выполняет присваивание Id из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в Id значение 0
```

<a id="sym-875610"></a>

## FDataLinkNodeOAuthInstance::~FDataLinkNodeOAuthInstance

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthInstance.cpp, строка 6 · function

```
FDataLinkNodeOAuthInstance::~FDataLinkNodeOAuthInstance()
```

Передаёт управление StopListening без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает StopListening()
```

<a id="sym-875611"></a>

## FDataLinkNodeOAuthInstance::StopListening

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthInstance.cpp, строка 11 · function

```
void FDataLinkNodeOAuthInstance::StopListening()
```

AST · строки 11–21

```
13 Если (ListenHandle.IsValid())
15   Если (UDataLinkOAuthSubsystem* const OAuthSubsystem = UDataLinkOAuthSubsystem::Get())
17     Вызывает OAuthSubsystem->UnregisterListenInstance(ListenHandle)
20 Вызывает ListenHandle.Reset()
```

<a id="sym-875612"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLinkOAuth,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-875613"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLinkOAuth)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-875614"></a>

## UDataLinkOAuthSettings::MakeSharedData

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSettings.cpp, строка 13 · function

```
FInstancedStruct UDataLinkOAuthSettings::MakeSharedData() const
```

AST · строки 13–18

```
15 Объявляет — FInstancedStruct InstanceData;
16 Вызывает InstanceData.InitializeAs(SharedDataType)
17 Возвращает InstanceData
```

<a id="sym-875615"></a>

## UDataLinkOAuthSettings::FindAuthCode

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSettings.cpp, строка 20 · function

```
bool UDataLinkOAuthSettings::FindAuthCode(const FHttpServerRequest & InRequest,FDataLinkNodeOAuthInstance & InOAuthInstance,FStringView & OutAuthCodeView) const
```

AST · строки 20–28

```
22 Если (const FString* FoundCode = InRequest.QueryParams.Find(TEXT("code")))
24   Записывает в OutAuthCodeView значение *FoundCode
25   Возвращает true
27 Возвращает false
```

<a id="sym-875616"></a>

## UDataLinkOAuthSettings::BuildAuthToken

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSettings.cpp, строка 30 · function

```
bool UDataLinkOAuthSettings::BuildAuthToken(FStringView InAccessResponse,FDataLinkOAuthToken & OutAuthToken) const
```

AST · строки 30–67

```
32 Объявляет — const TSharedPtr<FJsonObject> ResponseJson = UE::DataLinkOAuth::ResponseStringToJsonObject(InAccessResponse);
33 Если (!ResponseJson.IsValid())
35   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Response %ls could not be converted to a Json Object", InAccessResponse.GetData())
36   Возвращает false
39 Если (!ResponseJson->TryGetStringField(TEXT("token_type"), OutAuthToken.TokenType))
41   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Response %ls did not have a valid 'token_type' entry", InAccessResponse.GetData())
42   Возвращает false
45 Если (!ResponseJson->TryGetStringField(TEXT("access_token"), OutAuthToken.AccessToken))
47   Вызывает UE_LOGF(LogDataLinkOAuth, Error, "Response %ls did not have a valid 'access_token' entry", InAccessResponse.GetData())
48   Возвращает false
51 Если (!ResponseJson->TryGetStringField(TEXT("refresh_token"), OutAuthToken.RefreshToken))
53   Вызывает UE_LOGF(LogDataLinkOAuth, Warning, "Response %ls did not have a valid 'refresh_token' entry", InAccessResponse.GetData())
56 Объявляет — uint32 ExpiresInSeconds = 0;
57 Если (ResponseJson->TryGetNumberField(TEXT("expires_in"), ExpiresInSeconds))
59   Записывает в OutAuthToken.ExpirationDate значение FDateTime::UtcNow() + FTimespan(0, 0, ExpiresInSeconds)
61 Иначе
63   Вызывает UE_LOGF(LogDataLinkOAuth, Warning, "Response %ls did not have a valid 'expires_in' entry", InAccessResponse.GetData())
66 Возвращает true
```

<a id="sym-875617"></a>

## UDataLinkOAuthSettings::AuthorizeHttpRequest

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSettings.cpp, строка 69 · function

```
bool UDataLinkOAuthSettings::AuthorizeHttpRequest(const FDataLinkOAuthToken & InAuthToken,FDataLinkHttpSettings & InOutHttpSettings) const
```

AST · строки 69–73

```
71 Вызывает InOutHttpSettings.Headers.Add(TEXT("Authorization"), FString::Printf(TEXT("%s %s"), *InAuthToken.TokenType, *InAuthToken.AccessToken))
72 Возвращает true
```

<a id="sym-875618"></a>

## UE::DataLinkOAuth::Private::GetPaddedNow

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 10 · function

```
FDateTime UE::DataLinkOAuth::Private::GetPaddedNow()
```

AST · строки 10–14

```
12 Объявляет — constexpr int32 PaddingSeconds = 5;
13 Возвращает FDateTime::UtcNow() + FTimespan(0, 0, PaddingSeconds)
```

<a id="sym-875619"></a>

## UDataLinkOAuthSubsystem::Get

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 17 · function

```
UDataLinkOAuthSubsystem * UDataLinkOAuthSubsystem::Get()
```

AST · строки 17–29

```
19 Если (!UObjectInitialized())
21   Возвращает nullptr
24 Если (GEngine)
26   Возвращает GEngine->GetEngineSubsystem<UDataLinkOAuthSubsystem>()
28 Возвращает nullptr
```

<a id="sym-875620"></a>

## UDataLinkOAuthSubsystem::RegisterListenInstance

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 31 · function

```
FDataLinkOAuthHandle UDataLinkOAuthSubsystem::RegisterListenInstance(FListenInstance && InInstance)
```

AST · строки 31–36

```
33 Объявляет — FDataLinkOAuthHandle NewHandle = FDataLinkOAuthHandle::GenerateHandle();
34 Вызывает ListeningInstances.Add(NewHandle, MoveTemp(InInstance))
35 Возвращает NewHandle
```

<a id="sym-875621"></a>

## UDataLinkOAuthSubsystem::UnregisterListenInstance

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 38 · function

```
void UDataLinkOAuthSubsystem::UnregisterListenInstance(FDataLinkOAuthHandle InHandle)
```

AST · строки 38–53

```
40 Объявляет — FListenInstance ListenInstance;
41 Если (!ListeningInstances.RemoveAndCopyValue(InHandle, ListenInstance))
43   Завершает вызов без значения
46 Объявляет — TSharedPtr<IHttpRouter> Router = ListenInstance.RouterWeak.Pin();
47 Если (!Router.IsValid())
49   Завершает вызов без значения
52 Вызывает Router->UnregisterRequestPreprocessor(ListenInstance.RequestPreprocessorHandle)
```

<a id="sym-875622"></a>

## UDataLinkOAuthSubsystem::FindToken

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 55 · function

```
const FDataLinkOAuthToken * UDataLinkOAuthSubsystem::FindToken(const UDataLinkOAuthSettings * InOAuthSettings) const
```

AST · строки 55–66

```
57 Объявляет — const FDateTime Now = UE::DataLinkOAuth::Private::GetPaddedNow();
59 Объявляет — const FDataLinkOAuthToken* Token = Tokens.Find(FDataLinkOAuthTokenHandle(InOAuthSettings));
60 Если (Token && Now < Token->ExpirationDate)
62   Возвращает Token
65 Возвращает nullptr
```

<a id="sym-875623"></a>

## UDataLinkOAuthSubsystem::RegisterToken

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 68 · function

```
void UDataLinkOAuthSubsystem::RegisterToken(const UDataLinkOAuthSettings * InOAuthSettings,const FDataLinkOAuthToken & InToken)
```

AST · строки 68–74

```
71 Объявляет — const UDataLinkOAuthSettings* DuplicateOAuthSettings = DuplicateObject(InOAuthSettings, this);
73 Вызывает Tokens.Add(FDataLinkOAuthTokenHandle(DuplicateOAuthSettings), InToken)
```

<a id="sym-875624"></a>

## UDataLinkOAuthSubsystem::CleanExpiredTokens

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthSubsystem.cpp, строка 76 · function

```
void UDataLinkOAuthSubsystem::CleanExpiredTokens()
```

AST · строки 76–88

```
78 Объявляет — const FDateTime Now = UE::DataLinkOAuth::Private::GetPaddedNow();
80 Цикл — for (decltype(Tokens)::TIterator Iter(Tokens); Iter; ++Iter)
82   Объявляет — const FDataLinkOAuthToken& Token = Iter.Value();
83   Если (Now >= Token.ExpirationDate)
85     Вызывает Iter.RemoveCurrent()
```

<a id="sym-875625"></a>

## UE::DataLinkOAuth::Private::IsTokenIndifferent

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthTokenHandle.cpp, строка 9 · function

```
bool UE::DataLinkOAuth::Private::IsTokenIndifferent(const FProperty * InProperty)
```

Возвращает результат InProperty->HasAllPropertyFlags с аргументами CPF_Transient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает InProperty->HasAllPropertyFlags(CPF_Transient)
```

<a id="sym-875626"></a>

## FDataLinkOAuthTokenHandle::FDataLinkOAuthTokenHandle

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthTokenHandle.cpp, строка 15 · function

```
FDataLinkOAuthTokenHandle::FDataLinkOAuthTokenHandle(const UDataLinkOAuthSettings * InOAuthSettings)
```

AST · строки 15–19

```
16 Инициализирует — : OAuthSettings(InOAuthSettings)
18 Вызывает RecalculateHash()
```

<a id="sym-875627"></a>

## FDataLinkOAuthTokenHandle::operator ==

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthTokenHandle.cpp, строка 21 · function

```
bool FDataLinkOAuthTokenHandle::operator ==(const FDataLinkOAuthTokenHandle & InOther) const
```

AST · строки 21–64

```
23 Если (CachedHash != InOther.CachedHash)
25   Возвращает false
29 Если (OAuthSettings == InOther.OAuthSettings)
31   Возвращает true
34 Если (!OAuthSettings || !InOther.OAuthSettings)
36   Возвращает false
39 Объявляет — const UClass* const OAuthSettingsClass = OAuthSettings->GetClass();
40 Если (OAuthSettingsClass != InOther.OAuthSettings->GetClass())
42   Возвращает false
45 Объявляет — constexpr EPropertyPortFlags PortFlags = PPF_DeepComparison;
47 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(OAuthSettingsClass))
49   Если (UE::DataLinkOAuth::Private::IsTokenIndifferent(Property))
51     Переходит к следующей итерации — continue;
54   Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
56     Если (!Property->Identical_InContainer(OAuthSettings, InOther.OAuthSettings, Index, PortFlags))
58       Возвращает false
63 Возвращает true
```

<a id="sym-875628"></a>

## FDataLinkOAuthTokenHandle::RecalculateHash

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthTokenHandle.cpp, строка 66 · function

```
void FDataLinkOAuthTokenHandle::RecalculateHash()
```

AST · строки 66–83

```
68 Если (!OAuthSettings)
70   Записывает в CachedHash значение 0
71   Завершает вызов без значения
74 Объявляет — class : public FArchiveObjectCrc32 { virtual bool ShouldSkipProperty(const FProperty* InProperty) const override { return UE::DataLinkOAuth::Private::IsTokenIndifferent(InProperty); } } Archive;
82 Записывает в CachedHash значение Archive.Crc32(ConstCast(OAuthSettings), 0)
```

<a id="sym-875629"></a>

## FDataLinkOAuthTokenHandle::RecalculateHash::__anon92aa22d40110::ShouldSkipProperty

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthTokenHandle.cpp, строка 76 · function

```
bool FDataLinkOAuthTokenHandle::RecalculateHash::__anon92aa22d40110::ShouldSkipProperty(const FProperty * InProperty) const
```

Возвращает результат UE::DataLinkOAuth::Private::IsTokenIndifferent с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает UE::DataLinkOAuth::Private::IsTokenIndifferent(InProperty)
```

<a id="sym-875630"></a>

## UE::DataLinkOAuth::ResponseStringToJsonObject

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Private/DataLinkOAuthUtils.cpp, строка 10 · function

```
TSharedPtr<FJsonObject> UE::DataLinkOAuth::ResponseStringToJsonObject(FStringView InResponseString)
```

Границы Ctags · строки 10–25

```
12 Объявляет — TSharedPtr<FJsonValue> ResponseJson;
13 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(InResponseString.GetData()), ResponseJson))
15   Возвращает nullptr
18 Объявляет — TSharedPtr<FJsonObject>* JsonObject;
19 Если (!ResponseJson->TryGetObject(JsonObject))
21   Возвращает nullptr
24 Возвращает *JsonObject
```

<a id="sym-875631"></a>

## UDataLinkNodeOAuth::UDataLinkNodeOAuth

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkNodeOAuth.h, строка 33 · prototype

```
UDataLinkNodeOAuth::UDataLinkNodeOAuth()
```

[Разбор связанной реализации](symbols-0876.md#sym-875586)

<a id="sym-875632"></a>

## UDataLinkNodeOAuth::OnBuildPins

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkNodeOAuth.h, строка 37 · prototype

```
void UDataLinkNodeOAuth::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875587)

Комментарий исходника

```
~ Begin UDataLinkNode
```

<a id="sym-875633"></a>

## UDataLinkNodeOAuth::OnExecute

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkNodeOAuth.h, строка 38 · prototype

```
EDataLinkExecutionReply UDataLinkNodeOAuth::OnExecute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875588)

<a id="sym-875634"></a>

## UDataLinkNodeOAuth::OnAuthResponse

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkNodeOAuth.h, строка 42 · prototype

```
void UDataLinkNodeOAuth::OnAuthResponse(const FHttpServerRequest & InRequest,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875589)

<a id="sym-875635"></a>

## UDataLinkNodeOAuth::OnExchangeCodeResponse

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkNodeOAuth.h, строка 44 · prototype

```
void UDataLinkNodeOAuth::OnExchangeCodeResponse(FStringView InResponse,TWeakPtr<FDataLinkExecutor> InExecutorWeak) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875590)

<a id="sym-875636"></a>

## UDataLinkOAuthDefaultSettings::UDataLinkOAuthDefaultSettings

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthDefaultSettings.h, строка 14 · prototype

```
UDataLinkOAuthDefaultSettings::UDataLinkOAuthDefaultSettings()
```

[Разбор связанной реализации](symbols-0876.md#sym-875601)

<a id="sym-875637"></a>

## UDataLinkOAuthDefaultSettings::BuildAuthRequestUrl

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthDefaultSettings.h, строка 17 · prototype

```
bool UDataLinkOAuthDefaultSettings::BuildAuthRequestUrl(FUrlBuilder & OutRequestUrl,FDataLinkNodeOAuthInstance & InOAuthInstance) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875602)

Комментарий исходника

```
~ Begin UDataLinkOAuthSettings
```

<a id="sym-875638"></a>

## UDataLinkOAuthDefaultSettings::ValidateRequest

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthDefaultSettings.h, строка 18 · prototype

```
bool UDataLinkOAuthDefaultSettings::ValidateRequest(const FHttpServerRequest & InRequest,FDataLinkNodeOAuthInstance & InOAuthInstance) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875603)

<a id="sym-875639"></a>

## UDataLinkOAuthDefaultSettings::BuildExchangeCodeTokenUrl

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthDefaultSettings.h, строка 19 · prototype

```
bool UDataLinkOAuthDefaultSettings::BuildExchangeCodeTokenUrl(FUrlBuilder & OutRequestUrl,FDataLinkNodeOAuthInstance & InOAuthInstance,FStringView InAuthCode) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875604)

<a id="sym-875640"></a>

## FDataLinkOAuthDefaultSharedData::FDataLinkOAuthDefaultSharedData

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthDefaultSharedData.h, строка 13 · prototype

```
FDataLinkOAuthDefaultSharedData::FDataLinkOAuthDefaultSharedData()
```

[Разбор связанной реализации](symbols-0876.md#sym-875605)

<a id="sym-875641"></a>

## FDataLinkOAuthHandle::FDataLinkOAuthHandle

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthHandle.h, строка 11 · prototype

```
FDataLinkOAuthHandle::FDataLinkOAuthHandle()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875642"></a>

## FDataLinkOAuthHandle::GenerateHandle

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthHandle.h, строка 13 · prototype

```
FDataLinkOAuthHandle FDataLinkOAuthHandle::GenerateHandle()
```

[Разбор связанной реализации](symbols-0876.md#sym-875607)

<a id="sym-875643"></a>

## FDataLinkOAuthHandle::IsValid

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthHandle.h, строка 16 · prototype

```
bool FDataLinkOAuthHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875608)

Комментарий исходника

```
Whether this handle was ever initialized
```

<a id="sym-875644"></a>

## FDataLinkOAuthHandle::Reset

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthHandle.h, строка 19 · prototype

```
void FDataLinkOAuthHandle::Reset()
```

[Разбор связанной реализации](symbols-0876.md#sym-875609)

Комментарий исходника

```
Clear handle to indicate it is no longer used
```

<a id="sym-875645"></a>

## FDataLinkOAuthHandle::operator ==

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthHandle.h, строка 21 · function

```
bool FDataLinkOAuthHandle::operator ==(const FDataLinkOAuthHandle & InOther) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InOther.Id.

AST · строки 21–24

```
23 Возвращает Id == InOther.Id
```

<a id="sym-875646"></a>

## GetTypeHash

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthHandle.h, строка 26 · function

```
uint32 GetTypeHash(const FDataLinkOAuthHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает GetTypeHash(InHandle.Id)
```

<a id="sym-875647"></a>

## FDataLinkNodeOAuthInstance::~FDataLinkNodeOAuthInstance

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthInstance.h, строка 14 · prototype

```
FDataLinkNodeOAuthInstance::~FDataLinkNodeOAuthInstance()
```

[Разбор связанной реализации](symbols-0876.md#sym-875610)

<a id="sym-875648"></a>

## FDataLinkNodeOAuthInstance::StopListening

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthInstance.h, строка 16 · prototype

```
void FDataLinkNodeOAuthInstance::StopListening()
```

[Разбор связанной реализации](symbols-0876.md#sym-875611)

<a id="sym-875649"></a>

## UDataLinkOAuthSettings::MakeSharedData

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 27 · prototype

```
FInstancedStruct UDataLinkOAuthSettings::MakeSharedData() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875614)

Комментарий исходника

```
Instantiated data of type that matches the 'SharedDataType'.
This is data that will live throughout the OAuth process and used by stages to read from/write to
```

<a id="sym-875650"></a>

## UDataLinkOAuthSettings::BuildAuthRequestUrl

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 35 · function

```
bool UDataLinkOAuthSettings::BuildAuthRequestUrl(FUrlBuilder & OutRequestUrl,FDataLinkNodeOAuthInstance & InOAuthInstance) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–38

```
37 Возвращает false
```

<a id="sym-875651"></a>

## UDataLinkOAuthSettings::ValidateRequest

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 46 · function

```
bool UDataLinkOAuthSettings::ValidateRequest(const FHttpServerRequest & InRequest,FDataLinkNodeOAuthInstance & InOAuthInstance) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-875652"></a>

## UDataLinkOAuthSettings::FindAuthCode

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 58 · prototype

```
bool UDataLinkOAuthSettings::FindAuthCode(const FHttpServerRequest & InRequest,FDataLinkNodeOAuthInstance & InOAuthInstance,FStringView & OutAuthCodeView) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875615)

Комментарий исходника

```
Attempts to find the Auth Code within the given Request
@param InRequest the request potentially containing the authorization code to retrieve
@param InOAuthInstance oauth instance data allowing different stages of OAuth to read from/write to
@param OutAuthCodeView the auth code string view if it was found
@return true if the Auth Code was found
```

<a id="sym-875653"></a>

## UDataLinkOAuthSettings::BuildExchangeCodeTokenUrl

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 67 · function

```
bool UDataLinkOAuthSettings::BuildExchangeCodeTokenUrl(FUrlBuilder & OutRequestUrl,FDataLinkNodeOAuthInstance & InOAuthInstance,FStringView InAuthCode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-875654"></a>

## UDataLinkOAuthSettings::BuildAuthToken

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 78 · prototype

```
bool UDataLinkOAuthSettings::BuildAuthToken(FStringView InAccessResponse,FDataLinkOAuthToken & OutAuthToken) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875616)

Комментарий исходника

```
Builds an Auth Token based on the Access Response String
@param InAccessResponse the access response
@param OutAuthToken the auth token to build
@return true if the token was built
```

<a id="sym-875655"></a>

## UDataLinkOAuthSettings::AuthorizeHttpRequest

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSettings.h, строка 86 · prototype

```
bool UDataLinkOAuthSettings::AuthorizeHttpRequest(const FDataLinkOAuthToken & InAuthToken,FDataLinkHttpSettings & InOutHttpSettings) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875617)

Комментарий исходника

```
Adds Authorization header to the given Http Settings if the Access Response is valid
@param InAuthToken the auth token containing the authorization parameters
@param InOutHttpSettings the http settings to add authorization to
@return true if the authorization was added
```

<a id="sym-875656"></a>

## UDataLinkOAuthSubsystem::Get

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSubsystem.h, строка 21 · prototype

```
UDataLinkOAuthSubsystem * UDataLinkOAuthSubsystem::Get()
```

[Разбор связанной реализации](symbols-0876.md#sym-875619)

<a id="sym-875657"></a>

## UDataLinkOAuthSubsystem::RegisterListenInstance

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSubsystem.h, строка 28 · prototype

```
FDataLinkOAuthHandle UDataLinkOAuthSubsystem::RegisterListenInstance(FListenInstance && InInstance)
```

[Разбор связанной реализации](symbols-0876.md#sym-875620)

<a id="sym-875658"></a>

## UDataLinkOAuthSubsystem::UnregisterListenInstance

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSubsystem.h, строка 30 · prototype

```
void UDataLinkOAuthSubsystem::UnregisterListenInstance(FDataLinkOAuthHandle InHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875621)

<a id="sym-875659"></a>

## UDataLinkOAuthSubsystem::FindToken

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSubsystem.h, строка 32 · prototype

```
const FDataLinkOAuthToken * UDataLinkOAuthSubsystem::FindToken(const UDataLinkOAuthSettings * InOAuthSettings) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875622)

<a id="sym-875660"></a>

## UDataLinkOAuthSubsystem::RegisterToken

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSubsystem.h, строка 34 · prototype

```
void UDataLinkOAuthSubsystem::RegisterToken(const UDataLinkOAuthSettings * InOAuthSettings,const FDataLinkOAuthToken & InToken)
```

[Разбор связанной реализации](symbols-0876.md#sym-875623)

<a id="sym-875661"></a>

## UDataLinkOAuthSubsystem::CleanExpiredTokens

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthSubsystem.h, строка 36 · prototype

```
void UDataLinkOAuthSubsystem::CleanExpiredTokens()
```

[Разбор связанной реализации](symbols-0876.md#sym-875624)

<a id="sym-875662"></a>

## FDataLinkOAuthTokenHandle::FDataLinkOAuthTokenHandle

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthTokenHandle.h, строка 14 · prototype

```
FDataLinkOAuthTokenHandle::FDataLinkOAuthTokenHandle()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875663"></a>

## FDataLinkOAuthTokenHandle::FDataLinkOAuthTokenHandle

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthTokenHandle.h, строка 16 · prototype

```
FDataLinkOAuthTokenHandle::FDataLinkOAuthTokenHandle(const UDataLinkOAuthSettings * InOAuthSettings)
```

[Разбор связанной реализации](symbols-0876.md#sym-875626)

<a id="sym-875664"></a>

## FDataLinkOAuthTokenHandle::operator ==

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthTokenHandle.h, строка 18 · prototype

```
bool FDataLinkOAuthTokenHandle::operator ==(const FDataLinkOAuthTokenHandle & InOther) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875627)

<a id="sym-875665"></a>

## GetTypeHash

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthTokenHandle.h, строка 20 · function

```
uint32 GetTypeHash(const FDataLinkOAuthTokenHandle & InHandle)
```

AST · строки 20–23

```
22 Возвращает InHandle.CachedHash
```

<a id="sym-875666"></a>

## FDataLinkOAuthTokenHandle::RecalculateHash

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthTokenHandle.h, строка 26 · prototype

```
void FDataLinkOAuthTokenHandle::RecalculateHash()
```

[Разбор связанной реализации](symbols-0876.md#sym-875628)

<a id="sym-875667"></a>

## UE::DataLinkOAuth::ResponseStringToJsonObject

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/Public/DataLinkOAuthUtils.h, строка 12 · prototype

```
TSharedPtr<FJsonObject> UE::DataLinkOAuth::ResponseStringToJsonObject(FStringView InResponseString)
```

[Разбор связанной реализации](symbols-0876.md#sym-875630)

<a id="sym-875668"></a>

## UAssetDefinition_DataLinkOAuthSettings::GetAssetDisplayName

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/AssetDefinition_DataLinkOAuthSettings.cpp, строка 8 · function

```
FText UAssetDefinition_DataLinkOAuthSettings::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Data Link OAuth Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("AssetDisplayName", "Data Link OAuth Settings")
```

<a id="sym-875669"></a>

## UAssetDefinition_DataLinkOAuthSettings::GetAssetColor

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/AssetDefinition_DataLinkOAuthSettings.cpp, строка 13 · function

```
FLinearColor UAssetDefinition_DataLinkOAuthSettings::GetAssetColor() const
```

AST · строки 13–16

```
15 Возвращает FLinearColor(FColor(30,144,255))
```

<a id="sym-875670"></a>

## UAssetDefinition_DataLinkOAuthSettings::GetAssetClass

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/AssetDefinition_DataLinkOAuthSettings.cpp, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataLinkOAuthSettings::GetAssetClass() const
```

Возвращает результат UDataLinkOAuthSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UDataLinkOAuthSettings::StaticClass()
```

<a id="sym-875671"></a>

## UAssetDefinition_DataLinkOAuthSettings::GetAssetDisplayName

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/AssetDefinition_DataLinkOAuthSettings.h, строка 15 · prototype

```
FText UAssetDefinition_DataLinkOAuthSettings::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875668)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-875672"></a>

## UAssetDefinition_DataLinkOAuthSettings::GetAssetColor

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/AssetDefinition_DataLinkOAuthSettings.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_DataLinkOAuthSettings::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875669)

<a id="sym-875673"></a>

## UAssetDefinition_DataLinkOAuthSettings::GetAssetClass

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/AssetDefinition_DataLinkOAuthSettings.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataLinkOAuthSettings::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875670)

<a id="sym-875674"></a>

## UE::DataLinkOAuthEditor::Private::FAssetClassParentFilter::IsClassAllowed

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 26 · function

```
bool UE::DataLinkOAuthEditor::Private::FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFunctions)
```

AST · строки 26–30

```
28 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFunctions->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-875675"></a>

## UE::DataLinkOAuthEditor::Private::FAssetClassParentFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 31 · function

```
bool UE::DataLinkOAuthEditor::Private::FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFunctions)
```

AST · строки 31–35

```
33 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFunctions->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-875676"></a>

## UDataLinkOAuthSettingsFactory::UDataLinkOAuthSettingsFactory

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 40 · function

```
UDataLinkOAuthSettingsFactory::UDataLinkOAuthSettingsFactory()
```

AST · строки 40–46

```
42 Записывает в SupportedClass значение UDataLinkOAuthSettings::StaticClass()
43 Записывает в bCreateNew значение true
44 Записывает в bEditorImport значение false
45 Записывает в bEditAfterNew значение true
```

<a id="sym-875677"></a>

## UDataLinkOAuthSettingsFactory::GetDisplayName

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 48 · function

```
FText UDataLinkOAuthSettingsFactory::GetDisplayName() const
```

AST · строки 48–51

```
50 Возвращает SupportedClass ? SupportedClass->GetDisplayNameText() : Super::GetDisplayName()
```

<a id="sym-875678"></a>

## UDataLinkOAuthSettingsFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 53 · function

```
FString UDataLinkOAuthSettingsFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewOAuthSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–57

```
56 Возвращает TEXT("NewOAuthSettings")
```

<a id="sym-875679"></a>

## UDataLinkOAuthSettingsFactory::GetMenuCategories

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 59 · function

```
uint32 UDataLinkOAuthSettingsFactory::GetMenuCategories() const
```

AST · строки 59–63

```
61 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
62 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-875680"></a>

## UDataLinkOAuthSettingsFactory::ConfigureProperties

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 65 · function

```
bool UDataLinkOAuthSettingsFactory::ConfigureProperties()
```

AST · строки 65–92

```
67 Объявляет — using namespace UE::DataLinkOAuthEditor;
69 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
71 Объявляет — const TSharedRef<Private::FAssetClassParentFilter> Filter = MakeShared<Private::FAssetClassParentFilter>();
72 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown
73 Вызывает Filter->AllowedChildrenOfClasses.Add(UDataLinkOAuthSettings::StaticClass())
75 Объявляет — FClassViewerInitializationOptions Options;
76 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
77 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
78 Вызывает Options.ClassFilters.Add(Filter)
80 Объявляет — const FText TitleText = LOCTEXT("OAuthSettingsPickerTitle", "Pick OAuth Settings Class");
82 Записывает в OAuthSettingsClass значение nullptr
84 Объявляет — UClass* ChosenClass = nullptr;
85 Если (SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UDataLinkOAuthSettings::StaticClass()))
87   Записывает в OAuthSettingsClass значение ChosenClass
88   Возвращает true
91 Возвращает false
```

<a id="sym-875681"></a>

## UDataLinkOAuthSettingsFactory::FactoryCreateNew

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.cpp, строка 94 · function

```
UObject * UDataLinkOAuthSettingsFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 94–107

```
96 Если (OAuthSettingsClass)
98   Возвращает NewObject<UDataLinkOAuthSettings>(InParent, OAuthSettingsClass, InName, InFlags)
101 Если (ensureAlways(InClass && InClass->IsChildOf<UDataLinkOAuthSettings>()))
103   Возвращает NewObject<UDataLinkOAuthSettings>(InParent, InClass, InName, InFlags)
106 Возвращает nullptr
```

<a id="sym-875682"></a>

## UDataLinkOAuthSettingsFactory::UDataLinkOAuthSettingsFactory

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.h, строка 16 · prototype

```
UDataLinkOAuthSettingsFactory::UDataLinkOAuthSettingsFactory()
```

[Разбор связанной реализации](symbols-0876.md#sym-875676)

<a id="sym-875683"></a>

## UDataLinkOAuthSettingsFactory::GetDisplayName

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.h, строка 19 · prototype

```
FText UDataLinkOAuthSettingsFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875677)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-875684"></a>

## UDataLinkOAuthSettingsFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.h, строка 20 · prototype

```
FString UDataLinkOAuthSettingsFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875678)

<a id="sym-875685"></a>

## UDataLinkOAuthSettingsFactory::GetMenuCategories

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.h, строка 21 · prototype

```
uint32 UDataLinkOAuthSettingsFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875679)

<a id="sym-875686"></a>

## UDataLinkOAuthSettingsFactory::ConfigureProperties

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.h, строка 22 · prototype

```
bool UDataLinkOAuthSettingsFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0876.md#sym-875680)

<a id="sym-875687"></a>

## UDataLinkOAuthSettingsFactory::FactoryCreateNew

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/Private/DataLinkOAuthSettingsFactory.h, строка 23 · prototype

```
UObject * UDataLinkOAuthSettingsFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

[Разбор связанной реализации](symbols-0876.md#sym-875681)

<a id="sym-875688"></a>

## UDMMaterialComponent::UDMMaterialComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 20 · function

```
UDMMaterialComponent::UDMMaterialComponent()
```

Границы Ctags · строки 20–26

```
25 Пустое тело функции.
```

<a id="sym-875689"></a>

## UDMMaterialComponent::GetOuterSafe

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 28 · function

```
UObject * UDMMaterialComponent::GetOuterSafe() const
```

AST · строки 28–43

```
30 Если (!FDynamicMaterialModule::AreUObjectsSafe())
32   Возвращает nullptr
35 Объявляет — UObject* Outer = GetOuter();
37 Если (!Outer || !Outer->IsValidLowLevelFast())
39   Возвращает nullptr
42 Возвращает Outer
```

<a id="sym-875690"></a>

## UDMMaterialComponent::IsComponentValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 45 · function

```
bool UDMMaterialComponent::IsComponentValid() const
```

AST с фрагментами · строки 45–54

```
47 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bValid = IsThisNotNull(this,"UDMMaterialComponent::IsComponentValid")
49 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS && IsValidChecked(this) && !HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed)
53 Возвращает bValid
```

<a id="sym-875691"></a>

## UDMMaterialComponent::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 56 · function

```
UDMMaterialComponent * UDMMaterialComponent::GetComponentByPath(const FString & InPath) const
```

AST · строки 56–60

```
58 Объявляет — FDMComponentPath Path(InPath);
59 Возвращает GetComponentByPath(Path)
```

<a id="sym-875692"></a>

## UDMMaterialComponent::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 62 · function

```
UDMMaterialComponent * UDMMaterialComponent::GetComponentByPath(FDMComponentPath & InPath) const
```

AST · строки 62–78

```
64 Если (InPath.IsLeaf())
66   Возвращает const_cast<UDMMaterialComponent*>(this)
70 Объявляет — const FDMComponentPathSegment FirstComponent = InPath.GetFirstSegment();
72 Если (UDMMaterialComponent* SubComponent = GetSubComponentByPath(InPath, FirstComponent))
74   Возвращает SubComponent->GetComponentByPath(InPath)
77 Возвращает nullptr
```

<a id="sym-875693"></a>

## UDMMaterialComponent::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 80 · function

```
UDMMaterialComponent * UDMMaterialComponent::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–84

```
83 Возвращает nullptr
```

<a id="sym-875694"></a>

## UDMMaterialComponent::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 86 · function

```
void UDMMaterialComponent::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 86–104

```
88 Если (!FDMUpdateGuard::CanUpdate())
90   Завершает вызов без значения
93 Ветка препроцессора — #if WITH_EDITOR
94   Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::RefreshDetailView))
96     Если (UDMMaterialComponent* ParentComponent = GetParentComponent())
98       Вызывает ParentComponent->Update(InSource, InUpdateType)
102   Вызывает OnUpdate.Broadcast(this, InSource, InUpdateType)
```

<a id="sym-875695"></a>

## UDMMaterialComponent::GetComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 107 · function

```
FString UDMMaterialComponent::GetComponentPath() const
```

AST · строки 107–127

```
109 Объявляет — TArray<FString> ComponentPaths;
110 Вызывает GetComponentPathInternal(ComponentPaths)
112 Объявляет — FString OutPath = "";
114 Перебор — for (const FString& ComponentPath : ComponentPaths)
116   Если (OutPath.IsEmpty())
118     Записывает в OutPath значение ComponentPath
120   Иначе
122     Записывает в OutPath значение ComponentPath + TEXT(".") + OutPath
126 Возвращает OutPath
```

<a id="sym-875696"></a>

## UDMMaterialComponent::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 129 · function

```
FString UDMMaterialComponent::GetComponentPathComponent() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает GetName()
```

<a id="sym-875697"></a>

## UDMMaterialComponent::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 134 · function

```
void UDMMaterialComponent::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

AST · строки 134–142

```
136 Вызывает OutChildComponentPathComponents.Add(GetComponentPathComponent())
138 Если (UDMMaterialComponent* ParentComponent = GetParentComponent())
140   Вызывает ParentComponent->GetComponentPathInternal(OutChildComponentPathComponents)
```

<a id="sym-875698"></a>

## UDMMaterialComponent::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 144 · function

```
UDMMaterialComponent * UDMMaterialComponent::GetParentComponent() const
```

AST · строки 144–147

```
146 Возвращает Cast<UDMMaterialComponent>(GetOuterSafe())
```

<a id="sym-875699"></a>

## UDMMaterialComponent::GetTypedParent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 149 · function

```
UDMMaterialComponent * UDMMaterialComponent::GetTypedParent(UClass * InParentClass,bool bInAllowSubclasses) const
```

AST · строки 149–169

```
151 Если (UDMMaterialComponent* Parent = GetParentComponent())
153   Объявляет — UClass* ParentClass = Parent->GetClass();
155   Если (ParentClass == InParentClass)
157     Возвращает Parent
160   Если (bInAllowSubclasses && ParentClass->IsChildOf(InParentClass))
162     Возвращает Parent
165   Возвращает Parent->GetTypedParent(InParentClass, bInAllowSubclasses)
168 Возвращает nullptr
```

<a id="sym-875700"></a>

## UDMMaterialComponent::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 171 · function

```
FText UDMMaterialComponent::GetComponentDescription() const
```

AST · строки 171–174

```
173 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-875701"></a>

## UDMMaterialComponent::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 176 · function

```
FSlateIcon UDMMaterialComponent::GetComponentIcon() const
```

AST · строки 176–187

```
178 Объявляет — FSlateIcon Icon = FSlateIconFinder::FindIconForClass(GetClass());
180 Если (Icon.IsSet())
182   Возвращает Icon
186 Возвращает FSlateIconFinder::FindIconForClass(UDMMaterialComponent::StaticClass())
```

<a id="sym-875702"></a>

## UDMMaterialComponent::CanClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 189 · function

```
bool UDMMaterialComponent::CanClean()
```

AST · строки 189–192

```
191 Возвращает (FPlatformTime::Seconds() >= MinCleanTime)
```

<a id="sym-875703"></a>

## UDMMaterialComponent::PreventClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 194 · function

```
void UDMMaterialComponent::PreventClean(double InDelayFor)
```

AST · строки 194–197

```
196 Записывает в MinCleanTime значение FMath::Max(MinCleanTime, FPlatformTime::Seconds() + InDelayFor)
```

<a id="sym-875704"></a>

## UDMMaterialComponent::NeedsClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 199 · function

```
bool UDMMaterialComponent::NeedsClean()
```

AST · строки 199–207

```
201 Если (!IsComponentValid())
203   Возвращает false
206 Возвращает bComponentDirty
```

<a id="sym-875705"></a>

## UDMMaterialComponent::DoClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 209 · function

```
void UDMMaterialComponent::DoClean()
```

AST · строки 209–222

```
211 Записывает в bComponentDirty значение false
213 Если (!IsComponentValid())
215   Завершает вызов без значения
218 Объявляет — static const double VeryShortTime = 0.0001;
221 Вызывает PreventClean(VeryShortTime)
```

<a id="sym-875706"></a>

## UDMMaterialComponent::SetComponentState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 224 · function

```
void UDMMaterialComponent::SetComponentState(EDMComponentLifetimeState InNewState)
```

AST · строки 224–238

```
226 Если (ComponentState == InNewState)
228   Завершает вызов без значения
231 Если (!IsComponentValid())
233   Завершает вызов без значения
236 Записывает в ComponentState значение InNewState
237 Вызывает OnComponentStateChange(InNewState)
```

<a id="sym-875707"></a>

## UDMMaterialComponent::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 240 · function

```
void UDMMaterialComponent::PostLoad()
```

AST · строки 240–248

```
242 Вызывает Super::PostLoad()
244 Вызывает SetFlags(RF_Transactional)
246 Записывает в ComponentState значение EDMComponentLifetimeState::Added
247 Вызывает MarkComponentDirty()
```

<a id="sym-875708"></a>

## UDMMaterialComponent::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 250 · function

```
void UDMMaterialComponent::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 250–255

```
252 Вызывает SetFlags(RF_Transactional)
253 Записывает в ComponentState значение EDMComponentLifetimeState::Added
254 Вызывает MarkComponentDirty()
```

<a id="sym-875709"></a>

## UDMMaterialComponent::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 257 · function

```
bool UDMMaterialComponent::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 257–264

```
259 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
261 Вызывает MarkComponentDirty()
263 Возвращает bSaved
```

<a id="sym-875710"></a>

## UDMMaterialComponent::OnComponentStateChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 266 · function

```
void UDMMaterialComponent::OnComponentStateChange(EDMComponentLifetimeState InNewState)
```

AST · строки 266–287

```
268 Если (!IsComponentValid())
270   Завершает вызов без значения
273 Выбор ветви — switch (InNewState)
275   Ветка EDMComponentLifetimeState::Added
276     Вызывает OnComponentAdded()
277     Выходит из ближайшего цикла или switch — break;
279   Ветка EDMComponentLifetimeState::Removed
280     Вызывает OnComponentRemoved()
281     Выходит из ближайшего цикла или switch — break;
283   Ветка default
285     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-875711"></a>

## UDMMaterialComponent::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 289 · function

```
void UDMMaterialComponent::OnComponentAdded()
```

Передаёт управление OnAdded.Broadcast с аргументами this, EDMComponentLifetimeState::Added. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает OnAdded.Broadcast(this, EDMComponentLifetimeState::Added)
```

<a id="sym-875712"></a>

## UDMMaterialComponent::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 294 · function

```
void UDMMaterialComponent::OnComponentRemoved()
```

Передаёт управление OnAdded.Broadcast с аргументами this, EDMComponentLifetimeState::Removed. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает OnAdded.Broadcast(this, EDMComponentLifetimeState::Removed)
```

<a id="sym-875713"></a>

## UDMMaterialComponent::MarkComponentDirty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponent.cpp, строка 300 · function

```
void UDMMaterialComponent::MarkComponentDirty()
```

AST · строки 300–306

```
302 Ветка препроцессора — #if WITH_EDITOR
303   Записывает в bComponentDirty значение true
304   Вызывает PreventClean()
```

<a id="sym-875714"></a>

## UDMMaterialComponentDynamic::UDMMaterialComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 14 · function

```
UDMMaterialComponentDynamic::UDMMaterialComponentDynamic()
```

AST · строки 14–18

```
15 Инициализирует — : ParentComponentName(NAME_None) , ParentComponent(nullptr)
17 Пустое тело функции.
```

<a id="sym-875715"></a>

## UDMMaterialComponentDynamic::GetMaterialModelDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 20 · function

```
UDynamicMaterialModelDynamic * UDMMaterialComponentDynamic::GetMaterialModelDynamic() const
```

AST · строки 20–23

```
22 Возвращает Cast<UDynamicMaterialModelDynamic>(GetOuterSafe())
```

<a id="sym-875716"></a>

## UDMMaterialComponentDynamic::GetParentComponentName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 25 · function

```
FName UDMMaterialComponentDynamic::GetParentComponentName() const
```

AST · строки 25–28

```
27 Возвращает ParentComponentName
```

<a id="sym-875717"></a>

## UDMMaterialComponentDynamic::GeResolvedParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 30 · function

```
UDMMaterialComponent * UDMMaterialComponentDynamic::GeResolvedParentComponent() const
```

AST · строки 30–38

```
32 Если (!ParentComponent && !ParentComponentName.IsNone())
34   Вызывает const_cast<UDMMaterialComponentDynamic*>(this)->ResolveParentComponent()
37 Возвращает ParentComponent
```

<a id="sym-875718"></a>

## UDMMaterialComponentDynamic::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 41 · function

```
void UDMMaterialComponentDynamic::PostEditorDuplicate(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 41–49

```
43 Вызывает Super::PostEditorDuplicate(InMaterialModelDynamic->GetParentModel(), nullptr)
45 Если (GetOuter() != InMaterialModelDynamic)
47   Вызывает Rename(nullptr, InMaterialModelDynamic, UE::DynamicMaterial::RenameFlags)
```

<a id="sym-875719"></a>

## UDMMaterialComponentDynamic::BeginDestroy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 51 · function

```
void UDMMaterialComponentDynamic::BeginDestroy()
```

AST · строки 51–68

```
53 Вызывает Super::BeginDestroy()
55 Если (!FDynamicMaterialModule::AreUObjectsSafe())
57   Завершает вызов без значения
60 Объявляет — UDynamicMaterialModelDynamic* MaterialModelDynamic = GetMaterialModelDynamic();
62 Если (!MaterialModelDynamic)
64   Завершает вызов без значения
67 Вызывает MaterialModelDynamic->RemoveComponentDynamic(this)
```

<a id="sym-875720"></a>

## UDMMaterialComponentDynamic::ResolveParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 71 · function

```
void UDMMaterialComponentDynamic::ResolveParentComponent()
```

AST · строки 71–93

```
73 Если (ParentComponentName.IsNone())
75   Завершает вызов без значения
78 Объявляет — UDynamicMaterialModelDynamic* MaterialModelDynamic = GetMaterialModelDynamic();
80 Если (!MaterialModelDynamic)
82   Завершает вызов без значения
85 Объявляет — UDynamicMaterialModel* MaterialModel = MaterialModelDynamic->GetParentModel();
87 Если (!MaterialModel)
89   Завершает вызов без значения
92 Записывает в ParentComponent значение FindObjectFast<UDMMaterialComponent>(MaterialModel, ParentComponentName)
```

<a id="sym-875721"></a>

## UDMMaterialComponentDynamic::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialComponentDynamic.cpp, строка 95 · function

```
UDMMaterialComponent * UDMMaterialComponentDynamic::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 95–103

```
97 Если (InPathSegment.GetToken() == ParentValuePathToken)
99   Возвращает GeResolvedParentComponent()
102 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-875722"></a>

## UDMMaterialLinkedComponent::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialLinkedComponent.cpp, строка 8 · function

```
UDMMaterialComponent * UDMMaterialLinkedComponent::GetParentComponent() const
```

Возвращает результат ParentComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает ParentComponent.Get()
```

<a id="sym-875723"></a>

## UDMMaterialLinkedComponent::SetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialLinkedComponent.cpp, строка 13 · function

```
void UDMMaterialLinkedComponent::SetParentComponent(UDMMaterialComponent * InParentComponent)
```

Выполняет присваивание ParentComponent из InParentComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в ParentComponent значение InParentComponent
```

<a id="sym-875724"></a>

## UDMMaterialLinkedComponent::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialLinkedComponent.cpp, строка 18 · function

```
void UDMMaterialLinkedComponent::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 18–23

```
20 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
22 Записывает в ParentComponent значение InParent
```

<a id="sym-875725"></a>

## UDMMaterialParameter::UDMMaterialParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialParameter.cpp, строка 12 · function

```
UDMMaterialParameter::UDMMaterialParameter()
```

Выполняет присваивание ParameterName из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в ParameterName значение NAME_None
```

<a id="sym-875726"></a>

## UDMMaterialParameter::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialParameter.cpp, строка 17 · function

```
UDynamicMaterialModel * UDMMaterialParameter::GetMaterialModel() const
```

AST · строки 17–20

```
19 Возвращает Cast<UDynamicMaterialModel>(GetOuterSafe())
```

<a id="sym-875727"></a>

## UDMMaterialParameter::RenameParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialParameter.cpp, строка 23 · function

```
void UDMMaterialParameter::RenameParameter(FName InBaseParameterName)
```

AST · строки 23–46

```
25 Если (ParameterName == InBaseParameterName)
27   Завершает вызов без значения
30 Если (!IsComponentValid())
32   Завершает вызов без значения
35 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
36 Вызывает check(MaterialModel)
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (GUndo)
41     Вызывает MaterialModel->Modify()
45 Вызывает MaterialModel->RenameParameter(this, InBaseParameterName)
```

<a id="sym-875728"></a>

## UDMMaterialParameter::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialParameter.cpp, строка 48 · function

```
void UDMMaterialParameter::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 48–56

```
50 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
52 Если (GetOuter() != InMaterialModel)
54   Вызывает Rename(nullptr, InMaterialModel, UE::DynamicMaterial::RenameFlags)
```

<a id="sym-875729"></a>

## UDMMaterialParameter::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialParameter.cpp, строка 58 · function

```
void UDMMaterialParameter::OnComponentRemoved()
```

AST · строки 58–76

```
60 Если (ParameterName.IsNone() == false)
62   Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
64     Ветка препроцессора — #if WITH_EDITOR
65       Если (GUndo)
67         Вызывает MaterialModel->Modify()
71     Вызывает MaterialModel->FreeParameter(this)
75 Вызывает Super::OnComponentRemoved()
```

<a id="sym-875730"></a>

## UDMMaterialParameter::BeginDestroy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialParameter.cpp, строка 78 · function

```
void UDMMaterialParameter::BeginDestroy()
```

AST · строки 78–98

```
80 Если (FDynamicMaterialModule::AreUObjectsSafe() && ParameterName.IsNone() == false)
82   Объявляет — UDynamicMaterialModel* const MaterialModel = GetMaterialModel();
84   Если (MaterialModel && !MaterialModel->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
86     Ветка препроцессора — #if WITH_EDITOR
87       Если (GUndo)
89         Вызывает MaterialModel->Modify()
93     Вызывает MaterialModel->FreeParameter(this)
97 Вызывает Super::BeginDestroy()
```

<a id="sym-875731"></a>

## UDMMaterialValue::CreateMaterialValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 29 · function

```
UDMMaterialValue * UDMMaterialValue::CreateMaterialValue(UDynamicMaterialModel * InMaterialModel,const FString & InName,TSubclassOf<UDMMaterialValue> InValueClass,bool bInLocal)
```

AST · строки 29–53

```
32 Вызывает check(InMaterialModel)
34 Объявляет — UDMMaterialValue* NewValue = NewObject<UDMMaterialValue>(InMaterialModel, InValueClass, NAME_None, RF_Transactional);
35 Вызывает check(NewValue)
36 Записывает в NewValue->bLocal значение bInLocal
37 Вызывает NewValue->ResetDefaultValue()
38 Вызывает NewValue->ApplyDefaultValue()
40 Если (InName.IsEmpty() == false)
42   Если (GUndo)
44     Вызывает InMaterialModel->Modify()
47   Записывает в NewValue->Parameter значение InMaterialModel->CreateUniqueParameter(*InName)
48   Вызывает NewValue->Parameter->SetParentComponent(NewValue)
49   Записывает в NewValue->CachedParameterName значение *InName
52 Возвращает NewValue
```

<a id="sym-875732"></a>

## UDMMaterialValue::UDMMaterialValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 56 · function

```
UDMMaterialValue::UDMMaterialValue()
```

AST · строки 56–59

```
57 Инициализирует — : UDMMaterialValue(EDMValueType::VT_None)
58 Пустое тело функции.
```

<a id="sym-875733"></a>

## UDMMaterialValue::UDMMaterialValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 61 · function

```
UDMMaterialValue::UDMMaterialValue(EDMValueType InType)
```

AST · строки 61–73

```
62 Инициализирует — : Type(InType) , bLocal(false) , Parameter(nullptr) , CachedParameterName(NAME_None) #if WITH_EDITORONLY_DATA , bExposeParameter(false)
70 Ветка препроцессора — #if WITH_EDITORONLY_DATA
71   Вызывает EditableProperties.Add(ValueName)
```

<a id="sym-875734"></a>

## UDMMaterialValue::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 75 · function

```
UDynamicMaterialModel * UDMMaterialValue::GetMaterialModel() const
```

AST · строки 75–78

```
77 Возвращает Cast<UDynamicMaterialModel>(GetOuterSafe())
```

<a id="sym-875735"></a>

## UDMMaterialValue::GetTypeName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 81 · function

```
FText UDMMaterialValue::GetTypeName() const
```

AST · строки 81–84

```
83 Возвращает UDMValueDefinitionLibrary::GetValueDefinition(Type).GetDisplayName()
```

<a id="sym-875736"></a>

## UDMMaterialValue::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 86 · function

```
FText UDMMaterialValue::GetDescription() const
```

AST · строки 86–93

```
88 Возвращает FText::Format( LOCTEXT("ValueDescriptionTemplate", "{0} ({1})"), FText::FromName(GetMaterialParameterName()), GetTypeName() )
```

<a id="sym-875737"></a>

## UDMMaterialValue::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 95 · function

```
void UDMMaterialValue::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 95–102

```
98 Если (InPropertyHandle->GetPropertyPath().Find(TEXT("->")) == INDEX_NONE)
100   Вызывает ApplyDefaultValue()
```

<a id="sym-875738"></a>

## UDMMaterialValue::PostCDOContruct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 104 · function

```
void UDMMaterialValue::PostCDOContruct()
```

AST · строки 104–112

```
106 Вызывает Super::PostCDOContruct()
108 Если (Type != EDMValueType::VT_None)
110   Вызывает TypeClasses.Emplace(Type, TStrongObjectPtr<UClass>(GetClass()))
```

<a id="sym-875739"></a>

## UDMMaterialValue::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 114 · function

```
void UDMMaterialValue::PostLoad()
```

AST · строки 114–135

```
116 Вызывает Super::PostLoad()
118 Если (Parameter)
120   Если (GUndo)
122     Вызывает Parameter->Modify()
125   Вызывает Parameter->SetParentComponent(this)
128 Если (bLocal)
130   Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
132     Вызывает MaterialModel->AddRuntimeComponentReference(this)
```

<a id="sym-875740"></a>

## UDMMaterialValue::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 137 · function

```
void UDMMaterialValue::PostEditImport()
```

AST · строки 137–150

```
139 Вызывает Super::PostEditImport()
141 Если (Parameter)
143   Если (GUndo)
145     Вызывает Parameter->Modify()
148   Вызывает Parameter->SetParentComponent(this)
```

<a id="sym-875741"></a>

## UDMMaterialValue::GetMaterialParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 153 · function

```
FName UDMMaterialValue::GetMaterialParameterName() const
```

AST · строки 153–166

```
155 Если (Parameter)
157   Возвращает Parameter->GetParameterName()
160 Если (!CachedParameterName.IsNone())
162   Возвращает CachedParameterName
165 Возвращает GetFName()
```

<a id="sym-875742"></a>

## UDMMaterialValue::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 168 · function

```
UDMMaterialComponent * UDMMaterialValue::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 168–176

```
170 Если (InPathSegment.GetToken() == ParameterPathToken)
172   Возвращает Parameter
175 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-875743"></a>

## UDMMaterialValue::SetParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 179 · function

```
bool UDMMaterialValue::SetParameterName(FName InBaseName)
```

AST · строки 179–222

```
181 Если (Parameter && Parameter->GetParameterName() == InBaseName)
183   Возвращает false
186 Если (!IsComponentValid())
188   Возвращает false
191 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
192 Вызывает check(MaterialModel)
194 Если (GUndo && IsValid(Parameter))
196   Вызывает Parameter->Modify()
197   Вызывает MaterialModel->Modify()
200 Если (InBaseName.IsNone())
202   Если (Parameter)
204     Вызывает Parameter->SetParentComponent(nullptr)
205     Вызывает MaterialModel->FreeParameter(Parameter)
206     Записывает в Parameter значение nullptr
209 Иначе
209   Если (Parameter)
211     Вызывает Parameter->RenameParameter(InBaseName)
213   Иначе
215     Записывает в Parameter значение MaterialModel->CreateUniqueParameter(InBaseName)
216     Вызывает Parameter->SetParentComponent(this)
219 Вызывает UpdateCachedParameterName(/* Reset Name */ false)
221 Возвращает true
```

<a id="sym-875744"></a>

## UDMMaterialValue::GetParameterGroup

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 224 · function

```
EDMMaterialParameterGroup UDMMaterialValue::GetParameterGroup() const
```

AST · строки 224–237

```
226 Если (GetMaterialParameterName().ToString().StartsWith("Global"))
228   Возвращает EDMMaterialParameterGroup::Global
231 Если (bExposeParameter)
233   Возвращает EDMMaterialParameterGroup::Property
236 Возвращает EDMMaterialParameterGroup::NotExposed
```

<a id="sym-875745"></a>

## UDMMaterialValue::SetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 239 · function

```
void UDMMaterialValue::SetShouldExposeParameter(bool bInExpose)
```

AST · строки 239–249

```
241 Если (bExposeParameter == bInExpose)
243   Завершает вызов без значения
246 Записывает в bExposeParameter значение bInExpose
248 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-875746"></a>

## UDMMaterialValue::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 251 · function

```
void UDMMaterialValue::OnComponentAdded()
```

AST · строки 251–265

```
253 Вызывает Super::OnComponentAdded()
255 Если (bLocal)
257   Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
259     Вызывает MaterialModel->AddRuntimeComponentReference(this)
262   Записывает в CachedParameterName значение NAME_None
263   Вызывает UpdateCachedParameterName(/* Reset Name */ true)
```

<a id="sym-875747"></a>

## UDMMaterialValue::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 267 · function

```
void UDMMaterialValue::OnComponentRemoved()
```

AST · строки 267–290

```
269 Если (Parameter)
271   Если (GUndo)
273     Вызывает Parameter->Modify()
276   Вызывает Parameter->SetComponentState(EDMComponentLifetimeState::Removed)
279 Если (bLocal)
281   Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
283     Вызывает MaterialModel->RemoveRuntimeComponentReference(this)
286   Записывает в CachedParameterName значение NAME_None
289 Вызывает Super::OnComponentRemoved()
```

<a id="sym-875748"></a>

## UDMMaterialValue::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 293 · function

```
TSharedPtr<FJsonValue> UDMMaterialValue::JsonSerialize() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 293–296

```
295 Возвращает nullptr
```

<a id="sym-875749"></a>

## UDMMaterialValue::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 298 · function

```
bool UDMMaterialValue::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–301

```
300 Возвращает false
```

<a id="sym-875750"></a>

## UDMMaterialValue::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 304 · function

```
void UDMMaterialValue::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 304–337

```
306 Если (GetOuter() == InMaterialModel)
308   Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
309   Вызывает UpdateCachedParameterName(/* Reset Name */ false)
310   Завершает вызов без значения
313 Объявляет — FName OldParameterName = NAME_None;
315 Если (UDMMaterialParameter* Param = GetParameter())
320   Если (InMaterialModel->ConditionalFreeParameter(Param))
322     Записывает в OldParameterName значение Param->GetParameterName()
323     Записывает в Parameter значение nullptr
327 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
329 Вызывает Rename(nullptr, InMaterialModel, UE::DynamicMaterial::RenameFlags)
331 Если (!OldParameterName.IsNone())
333   Вызывает SetParameterName(OldParameterName)
336 Вызывает UpdateCachedParameterName(/* Reset Name */ false)
```

<a id="sym-875751"></a>

## UDMMaterialValue::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 339 · function

```
bool UDMMaterialValue::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 339–349

```
341 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
343 Если (Parameter)
345   Вызывает Parameter->Modify(bInAlwaysMarkDirty)
348 Возвращает bSaved
```

<a id="sym-875752"></a>

## UDMMaterialValue::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 351 · function

```
void UDMMaterialValue::PostEditUndo()
```

AST · строки 351–363

```
353 Вызывает Super::PostEditUndo()
355 Если (!IsComponentValid())
357   Завершает вызов без значения
360 Вызывает MarkComponentDirty()
362 Вызывает OnValueChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875753"></a>

## UDMMaterialValue::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 365 · function

```
void UDMMaterialValue::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 365–392

```
367 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
369 Если (!IsComponentValid())
371   Завершает вызов без значения
374 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
376 Если (MemberPropertyName.IsNone())
378   Завершает вызов без значения
381 Перебор — for (const FName& EditableProperty : EditableProperties)
383   Если (EditableProperty == MemberPropertyName)
385     Объявляет — const EDMUpdateType UpdateType = (EditableProperty == ValueName ? EDMUpdateType::Value : EDMUpdateType::Structure) | EDMUpdateType::AllowParentUpdate;
388     Вызывает OnValueChanged(UpdateType)
389     Завершает вызов без значения
```

<a id="sym-875754"></a>

## UDMMaterialValue::OnValueChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 395 · function

```
void UDMMaterialValue::OnValueChanged(EDMUpdateType InUpdateType)
```

AST · строки 395–410

```
397 Если (!IsComponentValid())
399   Завершает вызов без значения
402 Вызывает Update(this, InUpdateType)
404 Ветка препроцессора — #if WITH_EDITOR
405   Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::AllowParentUpdate) && ParentComponent)
407     Вызывает ParentComponent->Update(this, InUpdateType)
```

<a id="sym-875755"></a>

## UDMMaterialValue::GenerateAutomaticParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 413 · function

```
FName UDMMaterialValue::GenerateAutomaticParameterName() const
```

AST · строки 413–416

```
415 Возвращает *GetComponentPath()
```

<a id="sym-875756"></a>

## UDMMaterialValue::UpdateCachedParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 418 · function

```
void UDMMaterialValue::UpdateCachedParameterName(bool bInResetName)
```

AST · строки 418–428

```
420 Если (Parameter)
422   Записывает в CachedParameterName значение Parameter->GetParameterName()
424 Иначе
424   Если (bInResetName || CachedParameterName.IsNone())
426     Записывает в CachedParameterName значение GenerateAutomaticParameterName()
```

<a id="sym-875757"></a>

## UDMMaterialValue::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 431 · function

```
void UDMMaterialValue::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 431–463

```
433 Если (!FDMUpdateGuard::CanUpdate())
435   Завершает вызов без значения
438 Если (!IsComponentValid())
440   Завершает вызов без значения
443 Ветка препроцессора — #if WITH_EDITOR
444   Если (HasComponentBeenRemoved())
446     Завершает вызов без значения
449   Вызывает MarkComponentDirty()
451   Если (InUpdateType == EDMUpdateType::Structure)
453     Вызывает UpdateCachedParameterName(/* Reset Name */ false)
457 Вызывает Super::Update(InSource, InUpdateType)
459 Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
461   Вызывает MaterialModel->OnValueUpdated(this, InUpdateType)
```

<a id="sym-875758"></a>

## UDMMaterialValue::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValue.cpp, строка 466 · function

```
int32 UDMMaterialValue::GetInnateMaskOutput(int32 OutputChannels) const
```

AST · строки 466–469

```
468 Возвращает INDEX_NONE
```

<a id="sym-875759"></a>

## UDMMaterialValueDynamic::CreateValueDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 18 · function

```
UDMMaterialValueDynamic * UDMMaterialValueDynamic::CreateValueDynamic(TSubclassOf<UDMMaterialValueDynamic> InInstanceValueClass,UDynamicMaterialModelDynamic * InMaterialModelDynamic,UDMMaterialValue * InParentValue)
```

AST · строки 18–46

```
21 Если (!IsValid(InMaterialModelDynamic))
23   Возвращает nullptr
26 Если (!IsValid(InParentValue))
28   Возвращает nullptr
31 Объявляет — UClass* InstanceValueClass = InInstanceValueClass.Get();
33 Если (!InInstanceValueClass)
35   Возвращает nullptr
38 Объявляет — UDMMaterialValueDynamic* NewValueDynamic = NewObject<UDMMaterialValueDynamic>(InMaterialModelDynamic, InstanceValueClass, NAME_None, RF_Transactional);
39 Записывает в NewValueDynamic->ParentComponent значение InParentValue
40 Записывает в NewValueDynamic->ParentComponentName значение InParentValue->GetFName()
41 Вызывает NewValueDynamic->ApplyDefaultValue()
43 Вызывает InMaterialModelDynamic->AddComponentDynamic(NewValueDynamic)
45 Возвращает NewValueDynamic
```

<a id="sym-875760"></a>

## UDMMaterialValueDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 48 · function

```
void UDMMaterialValueDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 48–54

```
50 Если (InPropertyHandle->GetPropertyPath().Find(TEXT("->")) == INDEX_NONE)
52   Вызывает ApplyDefaultValue()
```

<a id="sym-875761"></a>

## UDMMaterialValueDynamic::GetParentValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 57 · function

```
UDMMaterialValue * UDMMaterialValueDynamic::GetParentValue() const
```

AST · строки 57–60

```
59 Возвращает Cast<UDMMaterialValue>(GeResolvedParentComponent())
```

<a id="sym-875762"></a>

## UDMMaterialValueDynamic::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 62 · function

```
void UDMMaterialValueDynamic::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 62–89

```
64 Если (!FDMUpdateGuard::CanUpdate())
66   Завершает вызов без значения
69 Если (!IsComponentValid())
71   Завершает вызов без значения
74 Ветка препроцессора — #if WITH_EDITOR
75   Если (HasComponentBeenRemoved())
77     Завершает вызов без значения
80   Вызывает MarkComponentDirty()
83 Вызывает Super::Update(InSource, InUpdateType)
85 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = GetMaterialModelDynamic())
87   Вызывает MaterialModelDynamic->OnValueUpdated(this)
```

<a id="sym-875763"></a>

## UDMMaterialValueDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 91 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueDynamic::JsonSerialize() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 91–94

```
93 Возвращает nullptr
```

<a id="sym-875764"></a>

## UDMMaterialValueDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 96 · function

```
bool UDMMaterialValueDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-875765"></a>

## UDMMaterialValueDynamic::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 102 · function

```
void UDMMaterialValueDynamic::PostEditUndo()
```

AST · строки 102–114

```
104 Вызывает Super::PostEditUndo()
106 Если (!IsComponentValid())
108   Завершает вызов без значения
111 Вызывает MarkComponentDirty()
113 Вызывает OnValueChanged()
```

<a id="sym-875766"></a>

## UDMMaterialValueDynamic::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 116 · function

```
void UDMMaterialValueDynamic::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 116–131

```
118 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
120 Если (!IsComponentValid())
122   Завершает вызов без значения
125 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
127 Если (MemberPropertyName == UDMMaterialValue::ValueName)
129   Вызывает OnValueChanged()
```

<a id="sym-875767"></a>

## UDMMaterialValueDynamic::OnValueChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 134 · function

```
void UDMMaterialValueDynamic::OnValueChanged()
```

AST · строки 134–142

```
136 Если (!IsComponentValid())
138   Завершает вызов без значения
141 Вызывает Update(this, EDMUpdateType::Value)
```

<a id="sym-875768"></a>

## UDMMaterialValueDynamic::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMMaterialValueDynamic.cpp, строка 145 · function

```
void UDMMaterialValueDynamic::OnComponentAdded()
```

AST · строки 145–150

```
147 Вызывает Super::OnComponentAdded()
149 Вызывает OnValueChanged()
```

<a id="sym-875769"></a>

## UDMRenderTargetRenderer::CreateRenderTargetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 13 · function

```
UDMRenderTargetRenderer * UDMRenderTargetRenderer::CreateRenderTargetRenderer(TSubclassOf<UDMRenderTargetRenderer> InRendererClass,UDMMaterialValueRenderTarget * InRenderTargetValue)
```

AST · строки 13–27

```
16 Объявляет — UClass* Class = InRendererClass.Get();
18 Вызывает check(Class)
19 Вызывает check(!Class->HasAnyClassFlags(UE::DynamicMaterial::InvalidClassFlags))
21 Вызывает check(InRenderTargetValue)
23 Объявляет — UDMRenderTargetRenderer* Renderer = NewObject<UDMRenderTargetRenderer>(InRenderTargetValue, Class, NAME_None, RF_Transactional);
24 Вызывает InRenderTargetValue->SetRenderer(Renderer)
26 Возвращает Renderer
```

<a id="sym-875770"></a>

## UDMRenderTargetRenderer::GetRenderTargetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 29 · function

```
UDMMaterialValueRenderTarget * UDMRenderTargetRenderer::GetRenderTargetValue() const
```

AST · строки 29–32

```
31 Возвращает Cast<UDMMaterialValueRenderTarget>(GetOuterSafe())
```

<a id="sym-875771"></a>

## UDMRenderTargetRenderer::UpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 34 · function

```
void UDMRenderTargetRenderer::UpdateRenderTarget()
```

AST · строки 34–50

```
36 Если (EndOfFrameDelegateHandle.IsValid())
38   Вызывает FCoreDelegates::OnEndFrame.Remove(EndOfFrameDelegateHandle)
39   Вызывает EndOfFrameDelegateHandle.Reset()
42 Если (bUpdating)
44   Завершает вызов без значения
47 Объявляет — TGuardValue<bool> Guard(bUpdating, true);
49 Вызывает UpdateRenderTarget_Internal()
```

<a id="sym-875772"></a>

## UDMRenderTargetRenderer::AsyncUpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 52 · function

```
void UDMRenderTargetRenderer::AsyncUpdateRenderTarget()
```

AST · строки 52–63

```
54 Если (bUpdating)
56   Завершает вызов без значения
59 Если (!EndOfFrameDelegateHandle.IsValid())
61   Записывает в EndOfFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &UDMRenderTargetRenderer::UpdateRenderTarget)
```

<a id="sym-875773"></a>

## UDMRenderTargetRenderer::FlushUpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 65 · function

```
void UDMRenderTargetRenderer::FlushUpdateRenderTarget()
```

AST · строки 65–71

```
67 Если (EndOfFrameDelegateHandle.IsValid())
69   Вызывает UpdateRenderTarget()
```

<a id="sym-875774"></a>

## UDMRenderTargetRenderer::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 73 · function

```
TSharedPtr<FJsonValue> UDMRenderTargetRenderer::JsonSerialize() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–76

```
75 Возвращает nullptr
```

<a id="sym-875775"></a>

## UDMRenderTargetRenderer::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 78 · function

```
bool UDMRenderTargetRenderer::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-875776"></a>

## UDMRenderTargetRenderer::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 84 · function

```
FText UDMRenderTargetRenderer::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Renderer", "Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает LOCTEXT("Renderer", "Renderer")
```

<a id="sym-875777"></a>

## UDMRenderTargetRenderer::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 90 · function

```
void UDMRenderTargetRenderer::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 90–117

```
92 Если (!FDMUpdateGuard::CanUpdate())
94   Завершает вызов без значения
97 Если (!IsComponentValid())
99   Завершает вызов без значения
102 Ветка препроцессора — #if WITH_EDITOR
103   Если (HasComponentBeenRemoved())
105     Завершает вызов без значения
108   Вызывает MarkComponentDirty()
111 Если (UDMMaterialValueRenderTarget* RenderTarget = GetRenderTargetValue())
113   Вызывает RenderTarget->Update(InSource, InUpdateType)
116 Вызывает Super::Update(InSource, InUpdateType)
```

<a id="sym-875778"></a>

## UDMRenderTargetRenderer::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMRenderTargetRenderer.cpp, строка 119 · function

```
void UDMRenderTargetRenderer::PostLoad()
```

AST · строки 119–127

```
121 Вызывает Super::PostLoad()
123 Если (UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue())
125   Вызывает RenderTargetValue->EnsureRenderTarget()
```

<a id="sym-875779"></a>

## UDMTextureUV::UDMTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 70 · function

```
UDMTextureUV::UDMTextureUV()
```

AST · строки 70–80

```
72 Ветка препроцессора — #if WITH_EDITOR
73   Вызывает EditableProperties.Add(NAME_Offset)
74   Вызывает EditableProperties.Add(NAME_Pivot)
75   Вызывает EditableProperties.Add(NAME_Rotation)
76   Вызывает EditableProperties.Add(NAME_Tiling)
77   Вызывает EditableProperties.Add(NAME_bMirrorOnX)
78   Вызывает EditableProperties.Add(NAME_bMirrorOnY)
```

<a id="sym-875780"></a>

## UDMTextureUV::SetUVSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 83 · function

```
void UDMTextureUV::SetUVSource(EDMUVSource InUVSource)
```

AST · строки 83–98

```
85 Если (!IsComponentValid())
87   Завершает вызов без значения
90 Если (UVSource == InUVSource)
92   Завершает вызов без значения
95 Записывает в UVSource значение InUVSource
97 Вызывает OnTextureUVChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875781"></a>

## UDMTextureUV::SetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 101 · function

```
void UDMTextureUV::SetOffset(const FVector2D & InOffset)
```

AST · строки 101–116

```
103 Если (!IsComponentValid())
105   Завершает вызов без значения
108 Если (Offset.Equals(InOffset))
110   Завершает вызов без значения
113 Записывает в Offset значение InOffset
115 Вызывает OnTextureUVChanged(EDMUpdateType::Value)
```

<a id="sym-875782"></a>

## UDMTextureUV::SetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 118 · function

```
void UDMTextureUV::SetPivot(const FVector2D & InPivot)
```

AST · строки 118–133

```
120 Если (!IsComponentValid())
122   Завершает вызов без значения
125 Если (Pivot.Equals(InPivot))
127   Завершает вызов без значения
130 Записывает в Pivot значение InPivot
132 Вызывает OnTextureUVChanged(EDMUpdateType::Value)
```

<a id="sym-875783"></a>

## UDMTextureUV::SetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 135 · function

```
void UDMTextureUV::SetRotation(float InRotation)
```

AST · строки 135–150

```
137 Если (!IsComponentValid())
139   Завершает вызов без значения
142 Если (FMath::IsNearlyEqual(Rotation, InRotation))
144   Завершает вызов без значения
147 Записывает в Rotation значение InRotation
149 Вызывает OnTextureUVChanged(EDMUpdateType::Value)
```

<a id="sym-875784"></a>

## UDMTextureUV::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 152 · function

```
void UDMTextureUV::SetTiling(const FVector2D & InTiling)
```

AST · строки 152–167

```
154 Если (!IsComponentValid())
156   Завершает вызов без значения
159 Если (Tiling.Equals(InTiling))
161   Завершает вызов без значения
164 Записывает в Tiling значение InTiling
166 Вызывает OnTextureUVChanged(EDMUpdateType::Value)
```

<a id="sym-875785"></a>

## UDMTextureUV::SetMirrorOnX

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 170 · function

```
void UDMTextureUV::SetMirrorOnX(bool bInMirrorOnX)
```

AST · строки 170–185

```
172 Если (!IsComponentValid())
174   Завершает вызов без значения
177 Если (bMirrorOnX == bInMirrorOnX)
179   Завершает вызов без значения
182 Записывает в bMirrorOnX значение bInMirrorOnX
184 Вызывает OnTextureUVChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875786"></a>

## UDMTextureUV::SetMirrorOnY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 187 · function

```
void UDMTextureUV::SetMirrorOnY(bool bInMirrorOnY)
```

AST · строки 187–202

```
189 Если (!IsComponentValid())
191   Завершает вызов без значения
194 Если (bMirrorOnY == bInMirrorOnY)
196   Завершает вызов без значения
199 Записывает в bMirrorOnY значение bInMirrorOnY
201 Вызывает OnTextureUVChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875787"></a>

## UDMTextureUV::GetParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 205 · function

```
TArray<UDMMaterialParameter * > UDMTextureUV::GetParameters() const
```

AST · строки 205–216

```
207 Объявляет — TArray<UDMMaterialParameter*> Parameters;
208 Вызывает Parameters.Reserve(MaterialParameters.Num())
210 Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& Pair : MaterialParameters)
212   Вызывает Parameters.Add(Pair.Value.Get())
215 Возвращает Parameters
```

<a id="sym-875788"></a>

## UDMTextureUV::GetMaterialParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 218 · function

```
UDMMaterialParameter * UDMTextureUV::GetMaterialParameter(FName InPropertyName,int32 InComponent) const
```

AST · строки 218–226

```
220 Если (const TObjectPtr<UDMMaterialParameter>* ParameterPtr = MaterialParameters.Find(PropertyComponentToParamId(InPropertyName, InComponent)))
222   Возвращает ParameterPtr->Get()
225 Возвращает nullptr
```

<a id="sym-875789"></a>

## UDMTextureUV::GetMaterialParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 228 · function

```
FName UDMTextureUV::GetMaterialParameterName(FName InPropertyName,int32 InComponent) const
```

AST · строки 228–250

```
230 Если (UDMMaterialParameter* Parameter = GetMaterialParameter(InPropertyName, InComponent))
232   Возвращает Parameter->GetParameterName()
235 Если (const FName* CachedNamePtr = CachedParameterNames.Find(PropertyComponentToParamId(InPropertyName, InComponent)))
237   Возвращает *CachedNamePtr
240 Объявляет — using namespace UE::DynamicMaterial::Private;
242 Объявляет — const int32 ParamId = PropertyComponentToParamId(InPropertyName, InComponent);
244 Если (const FName* NamePtr = BaseParameterNames.Find(ParamId))
246   Возвращает *NamePtr
249 Возвращает TEXT("Error")
```

<a id="sym-875790"></a>

## UDMTextureUV::SetMaterialParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 253 · function

```
bool UDMTextureUV::SetMaterialParameterName(FName InPropertyName,int32 InComponent,FName InNewName)
```

AST · строки 253–307

```
255 Если (!IsComponentValid())
257   Возвращает false
260 Объявляет — const int32 ParamId = PropertyComponentToParamId(InPropertyName, InComponent);
262 Если (ParamId == UE::DynamicMaterial::ParamID::Invalid)
264   Возвращает false
267 Объявляет — UDMMaterialParameter* Parameter = GetMaterialParameter(InPropertyName, InComponent);
269 Если (Parameter && Parameter->GetParameterName() == InNewName)
271   Возвращает false
274 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
275 Вызывает check(MaterialModel)
277 Если (GUndo && IsValid(Parameter))
279   Вызывает Parameter->Modify()
280   Вызывает MaterialModel->Modify()
283 Если (InNewName.IsNone())
285   Если (Parameter)
287     Вызывает Parameter->SetParentComponent(nullptr)
288     Вызывает MaterialModel->FreeParameter(Parameter)
289     Записывает в Parameter значение nullptr
290     Вызывает MaterialParameters.Remove(ParamId)
293 Иначе
293   Если (Parameter)
295     Вызывает Parameter->RenameParameter(InNewName)
297   Иначе
299     Записывает в Parameter значение MaterialModel->CreateUniqueParameter(InNewName)
300     Вызывает Parameter->SetParentComponent(this)
301     Вызывает MaterialParameters.Add(ParamId, Parameter)
304 Вызывает UpdateCachedParameterName(InPropertyName, InComponent)
306 Возвращает true
```

<a id="sym-875791"></a>

## UDMTextureUV::GetParameterGroup

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 309 · function

```
EDMMaterialParameterGroup UDMTextureUV::GetParameterGroup(FName InPropertyName,int32 InComponent) const
```

AST · строки 309–314

```
311 Возвращает GetShouldExposeParameter(InPropertyName, InComponent) ? EDMMaterialParameterGroup::Property : EDMMaterialParameterGroup::NotExposed
```

<a id="sym-875792"></a>

## UDMTextureUV::GetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 316 · function

```
bool UDMTextureUV::GetShouldExposeParameter(FName InPropertyName,int32 InComponent) const
```

AST · строки 316–319

```
318 Возвращает ExposedParameters.Contains(PropertyComponentToParamId(InPropertyName, InComponent))
```

<a id="sym-875793"></a>

## UDMTextureUV::SetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 321 · function

```
void UDMTextureUV::SetShouldExposeParameter(FName InPropertyName,int32 InComponent,bool bInExpose)
```

AST · строки 321–335

```
323 Объявляет — const int32 ParamId = PropertyComponentToParamId(InPropertyName, InComponent);
325 Если (bInExpose)
327   Вызывает ExposedParameters.Add(ParamId)
329 Иначе
331   Вызывает ExposedParameters.Remove(ParamId)
334 Вызывает Update(this, EDMUpdateType::Structure)
```

<a id="sym-875794"></a>

## UDMTextureUV::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 337 · function

```
void UDMTextureUV::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 337–403

```
339 Если (GetOuter() == InMaterialModel)
341   Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
342   Вызывает UpdateCachedParameterNames(/* Reset names */ false)
343   Завершает вызов без значения
346 Объявляет — TMap<int32, FName> OldParameterNames;
347 Вызывает OldParameterNames.Reserve(MaterialParameters.Num())
352 Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& ParameterPair : MaterialParameters)
354   Вызывает OldParameterNames.Add(ParameterPair.Key, ParameterPair.Value->GetParameterName())
357 Вызывает MaterialParameters.Empty()
359 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
361 Вызывает Rename(nullptr, InMaterialModel, UE::DynamicMaterial::RenameFlags)
363 Вызывает UpdateCachedParameterNames(/* Reset names */ false)
365 Объявляет — using namespace UE::DynamicMaterial;
367 Перебор — for (const TPair<int32, FName>& OldParameterPair : OldParameterNames)
369   Если (!OldParameterPair.Value.IsNone())
371     Выбор ветви — switch (OldParameterPair.Key)
373       Ветка ParamID::OffsetX
374         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Offset, 0, OldParameterPair.Value)
375         Выходит из ближайшего цикла или switch — break;
377       Ветка ParamID::OffsetY
378         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Offset, 1, OldParameterPair.Value)
379         Выходит из ближайшего цикла или switch — break;
381       Ветка ParamID::Rotation
382         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Rotation, 0, OldParameterPair.Value)
383         Выходит из ближайшего цикла или switch — break;
385       Ветка ParamID::PivotX
386         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Pivot, 0, OldParameterPair.Value)
387         Выходит из ближайшего цикла или switch — break;
389       Ветка ParamID::PivotY
390         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Pivot, 1, OldParameterPair.Value)
391         Выходит из ближайшего цикла или switch — break;
393       Ветка ParamID::TilingX
394         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Tiling, 0, OldParameterPair.Value)
395         Выходит из ближайшего цикла или switch — break;
397       Ветка ParamID::TilingY
398         Вызывает SetMaterialParameterName(UDMTextureUV::NAME_Tiling, 1, OldParameterPair.Value)
399         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-875795"></a>

## UDMTextureUV::SetMIDParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 406 · function

```
void UDMTextureUV::SetMIDParameters(UMaterialInstanceDynamic * InMID)
```

AST · строки 406–430

```
408 Если (!IsComponentValid())
410   Завершает вызов без значения
413 Вызывает check(InMID)
415 Объявляет — auto UpdateMID = [InMID](FName InParamName, float InValue) { if (FMath::IsNearlyEqual(InValue, InMID->K2_GetScalarParameterValue(InParamName)) == false) { InMID->SetScalarParameterValue(InParamName, InValue); } };
423 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Offset, 0), GetOffset().X)
424 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Offset, 1), GetOffset().Y)
425 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Rotation, 0), GetRotation())
426 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Pivot, 0), GetPivot().X)
427 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Pivot, 1), GetPivot().Y)
428 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Tiling, 0), GetTiling().X)
429 Вызывает UpdateMID(GetMaterialParameterName(UDMTextureUV::NAME_Tiling, 1), GetTiling().Y)
```

<a id="sym-875796"></a>

## UDMTextureUV::SetMIDParameters::__anon55b268560102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 416 · function

```
UDMTextureUV::SetMIDParameters::__anon55b268560102(FName InParamName, float InValue)
```

Лямбда AST · строки 416–421

```
415 Захват лямбды — [InMID]
417 Если (FMath::IsNearlyEqual(InValue, InMID->K2_GetScalarParameterValue(InParamName)) == false)
419   Вызывает InMID->SetScalarParameterValue(InParamName, InValue)
```

<a id="sym-875797"></a>

## UDMTextureUV::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 433 · function

```
UDMTextureUVDynamic * UDMTextureUV::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

Возвращает результат UDMTextureUVDynamic::CreateTextureUVDynamic с аргументами InMaterialModelDynamic, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает UDMTextureUVDynamic::CreateTextureUVDynamic(InMaterialModelDynamic, this)
```

<a id="sym-875798"></a>

## UDMTextureUV::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 438 · function

```
bool UDMTextureUV::Modify(bool bInAlwaysMarkDirty)
```

AST · строки 438–448

```
440 Объявляет — const bool bSaved = Super::Modify(bInAlwaysMarkDirty);
442 Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& Pair : MaterialParameters)
444   Вызывает Pair.Value->Modify(bInAlwaysMarkDirty)
447 Возвращает bSaved
```

<a id="sym-875799"></a>

## UDMTextureUV::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 451 · function

```
void UDMTextureUV::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 451–483

```
453 Если (!FDMUpdateGuard::CanUpdate())
455   Завершает вызов без значения
458 Если (!IsComponentValid())
460   Завершает вызов без значения
463 Ветка препроцессора — #if WITH_EDITOR
464   Если (HasComponentBeenRemoved())
466     Завершает вызов без значения
469   Вызывает MarkComponentDirty()
471   Если (InUpdateType == EDMUpdateType::Structure)
473     Вызывает UpdateCachedParameterNames(/* Reset Names */ false)
477 Вызывает Super::Update(InSource, InUpdateType)
479 Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
481   Вызывает MaterialModel->OnTextureUVUpdated(this)
```

<a id="sym-875800"></a>

## UDMTextureUV::PropertyComponentToParamId

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 485 · function

```
int32 UDMTextureUV::PropertyComponentToParamId(FName InPropertyName,int32 InComponent)
```

AST · строки 485–532

```
487 Объявляет — using namespace UE::DynamicMaterial;
489 Если (InPropertyName == NAME_Offset)
491   Выбор ветви — switch (InComponent)
493     Ветка 0
494       Возвращает ParamID::OffsetX
496     Ветка 1
497       Возвращает ParamID::OffsetY
500 Иначе
500   Если (InPropertyName == NAME_Pivot)
502     Выбор ветви — switch (InComponent)
504       Ветка 0
505         Возвращает ParamID::PivotX
507       Ветка 1
508         Возвращает ParamID::PivotY
511   Иначе
511     Если (InPropertyName == NAME_Rotation)
513       Выбор ветви — switch (InComponent)
515         Ветка 0
516           Возвращает ParamID::Rotation
519     Иначе
519       Если (InPropertyName == NAME_Tiling)
521         Выбор ветви — switch (InComponent)
523           Ветка 0
524             Возвращает ParamID::TilingX
526           Ветка 1
527             Возвращает ParamID::TilingY
531 Возвращает ParamID::Invalid
```

<a id="sym-875801"></a>

## UDMTextureUV::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 534 · function

```
UDynamicMaterialModel * UDMTextureUV::GetMaterialModel() const
```

AST · строки 534–537

```
536 Возвращает Cast<UDynamicMaterialModel>(GetOuterSafe())
```

<a id="sym-875802"></a>

## UDMTextureUV::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 539 · function

```
UDMMaterialComponent * UDMTextureUV::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 539–589

```
541 Объявляет — auto GetParameter = [this, &InPath, &InPathSegment](int32 InParamId) -> UDMMaterialComponent* { if (const TObjectPtr<UDMMaterialParameter>* ParameterPtr = MaterialParameters.Find(InParamId)) { return *ParameterPtr; } return UDMMaterialLinkedComponent::GetSubComponentByPath(InPath, InPathSegment); };
551 Объявляет — using namespace UE::DynamicMaterial;
553 Если (InPathSegment.GetToken() == OffsetXPathToken)
555   Возвращает GetParameter(ParamID::OffsetX)
558 Если (InPathSegment.GetToken() == OffsetYPathToken)
560   Возвращает GetParameter(ParamID::OffsetY)
563 Если (InPathSegment.GetToken() == PivotXPathToken)
565   Возвращает GetParameter(ParamID::PivotX)
568 Если (InPathSegment.GetToken() == PivotYPathToken)
570   Возвращает GetParameter(ParamID::PivotY)
573 Если (InPathSegment.GetToken() == RotationPathToken)
575   Возвращает GetParameter(ParamID::Rotation)
578 Если (InPathSegment.GetToken() == TilingXPathToken)
580   Возвращает GetParameter(ParamID::TilingX)
583 Если (InPathSegment.GetToken() == TilingYPathToken)
585   Возвращает GetParameter(ParamID::TilingY)
588 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-875803"></a>

## UDMTextureUV::GetSubComponentByPath::__anon55b268560202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 542 · function

```
UDMMaterialComponent * UDMTextureUV::GetSubComponentByPath::__anon55b268560202(int32 InParamId)
```

Лямбда AST · строки 542–549

```
541 Захват лямбды — [this, &InPath, &InPathSegment]
543 Если (const TObjectPtr<UDMMaterialParameter>* ParameterPtr = MaterialParameters.Find(InParamId))
545   Возвращает *ParameterPtr
548 Возвращает UDMMaterialLinkedComponent::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-875804"></a>

## UDMTextureUV::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 592 · function

```
void UDMTextureUV::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

AST · строки 592–612

```
594 Объявляет — using namespace UE::DynamicMaterial::Private;
597 Если (OutChildComponentPathComponents.IsEmpty() == false)
599   Объявляет — FString& LastPathComponent = OutChildComponentPathComponents.Last();
601   Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& MaterialParameter : MaterialParameters)
603     Если (LastPathComponent == MaterialParameter.Value->GetComponentPathComponent())
605       Записывает в LastPathComponent значение BaseParameterNames[MaterialParameter.Key].ToString()
606       Выходит из ближайшего цикла или switch — break;
611 Вызывает Super::GetComponentPathInternal(OutChildComponentPathComponents)
```

<a id="sym-875805"></a>

## UDMTextureUV::RemoveParameterNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 614 · function

```
void UDMTextureUV::RemoveParameterNames()
```

AST · строки 614–640

```
616 Если (!IsComponentValid())
618   Завершает вызов без значения
621 Вызывает CachedParameterNames.Empty()
623 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
624 Вызывает check(MaterialModel)
626 Если (GUndo)
628   Вызывает MaterialModel->Modify()
631 Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& Pair : MaterialParameters)
633   Если (GUndo)
635     Вызывает Pair.Value->Modify()
638   Вызывает MaterialModel->FreeParameter(Pair.Value)
```

<a id="sym-875806"></a>

## UDMTextureUV::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 643 · function

```
void UDMTextureUV::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 643–650

```
645 Объявляет — UDMTextureUV* OtherTextureUV = CastChecked<UDMTextureUV>(InOther);
646 Вызывает OtherTextureUV->SetOffset(Offset)
647 Вызывает OtherTextureUV->SetTiling(Tiling)
648 Вызывает OtherTextureUV->SetPivot(Pivot)
649 Вызывает OtherTextureUV->SetRotation(Rotation)
```

<a id="sym-875807"></a>

## UDMTextureUV::OnTextureUVChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 652 · function

```
void UDMTextureUV::OnTextureUVChanged(EDMUpdateType InUpdateType)
```

AST · строки 652–667

```
654 Если (!IsComponentValid())
656   Завершает вызов без значения
659 Вызывает Update(this, InUpdateType)
661 Ветка препроцессора — #if WITH_EDITOR
662   Если (EnumHasAnyFlags(InUpdateType, EDMUpdateType::AllowParentUpdate) && ParentComponent)
664     Вызывает ParentComponent->Update(this, InUpdateType)
```

<a id="sym-875808"></a>

## UDMTextureUV::GenerateAutomaticPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 670 · function

```
FName UDMTextureUV::GenerateAutomaticPathComponent(FName InPropertyName,int32 InComponent) const
```

AST · строки 670–680

```
672 Объявляет — using namespace UE::DynamicMaterial::Private;
674 Если (const FName* NamePtr = BaseParameterNames.Find(PropertyComponentToParamId(InPropertyName, InComponent)))
676   Возвращает *NamePtr
679 Возвращает TEXT("Error")
```

<a id="sym-875809"></a>

## UDMTextureUV::GenerateAutomaticParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 682 · function

```
FName UDMTextureUV::GenerateAutomaticParameterName(FName InPropertyName,int32 InComponent) const
```

AST · строки 682–685

```
684 Возвращает *(GetComponentPath() + TEXT(".") + GenerateAutomaticPathComponent(InPropertyName, InComponent).ToString())
```

<a id="sym-875810"></a>

## UDMTextureUV::UpdateCachedParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 687 · function

```
void UDMTextureUV::UpdateCachedParameterName(FName InPropertyName,int32 InComponent)
```

AST · строки 687–704

```
689 Объявляет — const int32 ParamId = PropertyComponentToParamId(InPropertyName, InComponent);
691 Если (ParamId == UE::DynamicMaterial::ParamID::Invalid)
693   Завершает вызов без значения
696 Если (const TObjectPtr<UDMMaterialParameter>* ParameterPtr = MaterialParameters.Find(ParamId))
698   Записывает в CachedParameterNames.FindOrAdd(ParamId) значение (*ParameterPtr)->GetParameterName()
700 Иначе
700   Если (!CachedParameterNames.Contains(ParamId))
702     Вызывает CachedParameterNames.Add(ParamId, GenerateAutomaticParameterName(InPropertyName, InComponent))
```

<a id="sym-875811"></a>

## UDMTextureUV::UpdateCachedParameterNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 706 · function

```
void UDMTextureUV::UpdateCachedParameterNames(bool bInResetNames)
```

AST · строки 706–720

```
708 Если (bInResetNames)
710   Вызывает CachedParameterNames.Empty(7)
713 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Offset, 0)
714 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Offset, 1)
715 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Rotation, 0)
716 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Pivot, 0)
717 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Pivot, 1)
718 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Tiling, 0)
719 Вызывает UpdateCachedParameterName(UDMTextureUV::NAME_Tiling, 1)
```

<a id="sym-875812"></a>

## UDMTextureUV::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 722 · function

```
void UDMTextureUV::OnComponentAdded()
```

AST · строки 722–737

```
724 Если (!IsComponentValid())
726   Завершает вызов без значения
729 Вызывает UpdateCachedParameterNames(/* Reset Names */ true)
731 Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
733   Вызывает MaterialModel->AddRuntimeComponentReference(this)
736 Вызывает Super::OnComponentAdded()
```

<a id="sym-875813"></a>

## UDMTextureUV::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 739 · function

```
void UDMTextureUV::OnComponentRemoved()
```

AST · строки 739–749

```
741 Вызывает RemoveParameterNames()
743 Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
745   Вызывает MaterialModel->RemoveRuntimeComponentReference(this)
748 Вызывает Super::OnComponentRemoved()
```

<a id="sym-875814"></a>

## UDMTextureUV::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 751 · function

```
void UDMTextureUV::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 751–778

```
753 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
755 Если (!IsComponentValid())
757   Завершает вызов без значения
760 Если (!InPropertyChangedEvent.MemberProperty)
762   Завершает вызов без значения
765 Если (InPropertyChangedEvent.MemberProperty->GetFName() == NAME_Offset || InPropertyChangedEvent.MemberProperty->GetFName() == NAME_Pivot || InPropertyChangedEvent.MemberProperty->GetFName() == NAME_Rotation || InPropertyChangedEvent.MemberProperty->GetFName() == NAME_Tiling)
770   Вызывает OnTextureUVChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
772 Иначе
772   Если (InPropertyChangedEvent.MemberProperty->GetFName() == NAME_UVSource || InPropertyChangedEvent.MemberProperty->GetFName() == NAME_bMirrorOnX || InPropertyChangedEvent.MemberProperty->GetFName() == NAME_bMirrorOnY)
776     Вызывает OnTextureUVChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875815"></a>

## UDMTextureUV::PreEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 780 · function

```
void UDMTextureUV::PreEditUndo()
```

AST · строки 780–787

```
782 Вызывает Super::PreEditUndo()
784 Записывает в UVSource_PreUndo значение UVSource
785 Записывает в bMirrorOnX_PreUndo значение bMirrorOnX
786 Записывает в bMirrorOnY_PreUndo значение bMirrorOnY
```

<a id="sym-875816"></a>

## UDMTextureUV::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 789 · function

```
void UDMTextureUV::PostEditUndo()
```

AST · строки 789–803

```
791 Вызывает Super::PostEditUndo()
793 Если (UVSource != UVSource_PreUndo || bMirrorOnX != bMirrorOnX_PreUndo || bMirrorOnY != bMirrorOnY_PreUndo)
797   Вызывает OnTextureUVChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
799 Иначе
801   Вызывает OnTextureUVChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875817"></a>

## UDMTextureUV::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 805 · function

```
void UDMTextureUV::PostLoad()
```

AST · строки 805–843

```
807 Вызывает Super::PostLoad()
809 Если (!IsComponentValid())
811   Завершает вызов без значения
814 Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
816   Вызывает MaterialModel->AddRuntimeComponentReference(this)
819 Вызывает UpdateCachedParameterNames(/* Reset Names */ false)
821 Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& Pair : MaterialParameters)
823   Вызывает Pair.Value->SetParentComponent(this)
832 Если (bNeedsPostLoadStructureUpdate)
834   Вызывает OnTextureUVChanged(EDMUpdateType::Structure)
836 Иначе
836   Если (bNeedsPostLoadValueUpdate)
838     Вызывает OnTextureUVChanged(EDMUpdateType::Value)
841 Записывает в bNeedsPostLoadStructureUpdate значение false
842 Записывает в bNeedsPostLoadValueUpdate значение false
```

<a id="sym-875818"></a>

## UDMTextureUV::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 845 · function

```
void UDMTextureUV::PostEditImport()
```

AST · строки 845–860

```
847 Вызывает Super::PostEditImport()
849 Если (!IsComponentValid())
851   Завершает вызов без значения
854 Вызывает UpdateCachedParameterNames(/* Reset Names */ false)
856 Перебор — for (const TPair<int32, TObjectPtr<UDMMaterialParameter>>& Pair : MaterialParameters)
858   Вызывает Pair.Value->SetParentComponent(this)
```

<a id="sym-875819"></a>

## UDMTextureUV::CreateTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 862 · function

```
UDMTextureUV * UDMTextureUV::CreateTextureUV(UObject * InOuter)
```

AST · строки 862–868

```
864 Объявляет — UDMTextureUV* NewTextureUV = NewObject<UDMTextureUV>(InOuter, NAME_None, RF_Transactional);
865 Вызывает check(NewTextureUV)
867 Возвращает NewTextureUV
```

<a id="sym-875820"></a>

## UDMTextureUV::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 870 · function

```
FString UDMTextureUV::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "UV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает TEXT("UV")
```

<a id="sym-875821"></a>

## UDMTextureUV::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUV.cpp, строка 876 · function

```
void UDMTextureUV::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 876–918

```
878 Вызывает Ar.UsingCustomVersion(UDMTextureUV::GUID)
880 Вызывает Super::Serialize(Ar)
884 Объявляет — int32 TextureUVVersion = Ar.CustomVer(UDMTextureUV::GUID);
886 Цикл с условием — while (TextureUVVersion != static_cast<int32>(EDMTextureUVVersion::LatestVersion))
888   Выбор ветви — switch (TextureUVVersion)
890     Ветка INDEX_NONE
891     Ветка static_cast<int32>(EDMTextureUVVersion::Initial_Pre_20221102)
892       Обновляет Offset.X операцией *= с -1
893       Обновляет Rotation операцией *= с -360.f
894       Записывает в Tiling значение FVector2D(1.f, 1.f) / Tiling
895       Операция — ++TextureUVVersion
896     Ветка препроцессора — #if WITH_EDITORONLY_DATA
897       Записывает в bNeedsPostLoadValueUpdate значение true
899     Выходит из ближайшего цикла или switch — break;
901     Ветка static_cast<int32>(EDMTextureUVVersion::Version_22021102)
902       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Tiling.X = (Scale.X != 0.f) ? (1.f / Scale.X) : 1.f;
904       Записывает в Tiling.Y значение (Scale.Y != 0.f) ? (1.f / Scale.Y) : 1.f
905       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS ++
906       Операция — TextureUVVersion
907       Выходит из ближайшего цикла или switch — break;
909     Ветка static_cast<int32>(EDMTextureUVVersion::LatestVersion)
911       Выходит из ближайшего цикла или switch — break;
913     Ветка default
914       Записывает в TextureUVVersion значение static_cast<int32>(EDMTextureUVVersion::LatestVersion)
915       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-875822"></a>

## UDMTextureUVDynamic::CreateTextureUVDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 14 · function

```
UDMTextureUVDynamic * UDMTextureUVDynamic::CreateTextureUVDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic,UDMTextureUV * InParentTextureUV)
```

AST · строки 14–29

```
17 Если (!IsValid(InParentTextureUV))
19   Возвращает nullptr
22 Объявляет — UDMTextureUVDynamic* NewTextureUVDynamic = NewObject<UDMTextureUVDynamic>(InMaterialModelDynamic, UDMTextureUVDynamic::StaticClass(), NAME_None, RF_Transactional);
23 Записывает в NewTextureUVDynamic->ParentComponent значение InParentTextureUV
24 Записывает в NewTextureUVDynamic->ParentComponentName значение InParentTextureUV->GetFName()
26 Вызывает InMaterialModelDynamic->AddComponentDynamic(NewTextureUVDynamic)
28 Возвращает NewTextureUVDynamic
```

<a id="sym-875823"></a>

## UDMTextureUVDynamic::GetParentTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 32 · function

```
UDMTextureUV * UDMTextureUVDynamic::GetParentTextureUV() const
```

AST · строки 32–35

```
34 Возвращает Cast<UDMTextureUV>(GeResolvedParentComponent())
```

<a id="sym-875824"></a>

## UDMTextureUVDynamic::SetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 37 · function

```
void UDMTextureUVDynamic::SetOffset(const FVector2D & InOffset)
```

AST · строки 37–52

```
39 Если (!IsComponentValid())
41   Завершает вызов без значения
44 Если (Offset.Equals(InOffset))
46   Завершает вызов без значения
49 Записывает в Offset значение InOffset
51 Вызывает OnTextureUVChanged()
```

<a id="sym-875825"></a>

## UDMTextureUVDynamic::SetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 54 · function

```
void UDMTextureUVDynamic::SetPivot(const FVector2D & InPivot)
```

AST · строки 54–69

```
56 Если (!IsComponentValid())
58   Завершает вызов без значения
61 Если (Pivot.Equals(InPivot))
63   Завершает вызов без значения
66 Записывает в Pivot значение InPivot
68 Вызывает OnTextureUVChanged()
```

<a id="sym-875826"></a>

## UDMTextureUVDynamic::SetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 71 · function

```
void UDMTextureUVDynamic::SetRotation(float InRotation)
```

AST · строки 71–86

```
73 Если (!IsComponentValid())
75   Завершает вызов без значения
78 Если (FMath::IsNearlyEqual(Rotation, InRotation))
80   Завершает вызов без значения
83 Записывает в Rotation значение InRotation
85 Вызывает OnTextureUVChanged()
```

<a id="sym-875827"></a>

## UDMTextureUVDynamic::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 88 · function

```
void UDMTextureUVDynamic::SetTiling(const FVector2D & InTiling)
```

AST · строки 88–103

```
90 Если (!IsComponentValid())
92   Завершает вызов без значения
95 Если (Tiling.Equals(InTiling))
97   Завершает вызов без значения
100 Записывает в Tiling значение InTiling
102 Вызывает OnTextureUVChanged()
```

<a id="sym-875828"></a>

## UDMTextureUVDynamic::SetMIDParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 105 · function

```
void UDMTextureUVDynamic::SetMIDParameters(UMaterialInstanceDynamic * InMID) const
```

AST · строки 105–138

```
107 Если (!IsComponentValid())
109   Завершает вызов без значения
112 Объявляет — UDMTextureUV* ParentTextureUV = GetParentTextureUV();
114 Если (!ParentTextureUV)
116   Завершает вызов без значения
119 Объявляет — TArray<UDMMaterialParameter*> MaterialParameters = ParentTextureUV->GetParameters();
121 Вызывает check(InMID)
123 Объявляет — auto UpdateMID = [InMID](FName InParamName, float InValue) { if (FMath::IsNearlyEqual(InValue, InMID->K2_GetScalarParameterValue(InParamName)) == false) { InMID->SetScalarParameterValue(InParamName, InValue); } };
131 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Offset, 0), GetOffset().X)
132 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Offset, 1), GetOffset().Y)
133 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Rotation, 0), GetRotation())
134 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Pivot, 0), GetPivot().X)
135 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Pivot, 1), GetPivot().Y)
136 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Tiling, 0), GetTiling().X)
137 Вызывает UpdateMID(ParentTextureUV->GetMaterialParameterName(UDMTextureUV::NAME_Tiling, 1), GetTiling().Y)
```

<a id="sym-875829"></a>

## UDMTextureUVDynamic::SetMIDParameters::__anona6aa8c5b0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 124 · function

```
UDMTextureUVDynamic::SetMIDParameters::__anona6aa8c5b0102(FName InParamName, float InValue)
```

Лямбда AST · строки 124–129

```
123 Захват лямбды — [InMID]
125 Если (FMath::IsNearlyEqual(InValue, InMID->K2_GetScalarParameterValue(InParamName)) == false)
127   Вызывает InMID->SetScalarParameterValue(InParamName, InValue)
```

<a id="sym-875830"></a>

## UDMTextureUVDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 141 · function

```
void UDMTextureUVDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 141–160

```
143 Объявляет — UDMTextureUV* DestinationTextureUV = Cast<UDMTextureUV>(InDestinationComponent);
145 Если (!DestinationTextureUV)
147   Завершает вызов без значения
151 Объявляет — const FDMUpdateGuard Guard;
153 Вызывает DestinationTextureUV->SetOffset(GetOffset())
154 Вызывает DestinationTextureUV->SetTiling(GetTiling())
155 Вызывает DestinationTextureUV->SetRotation(GetRotation())
156 Вызывает DestinationTextureUV->SetPivot(GetPivot())
159 Вызывает DestinationTextureUV->Update(DestinationTextureUV, EDMUpdateType::Value)
```

<a id="sym-875831"></a>

## UDMTextureUVDynamic::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 163 · function

```
void UDMTextureUVDynamic::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 163–185

```
165 Если (!IsComponentValid())
167   Завершает вызов без значения
170 Ветка препроцессора — #if WITH_EDITOR
171   Если (HasComponentBeenRemoved())
173     Завершает вызов без значения
176   Вызывает MarkComponentDirty()
179 Вызывает Super::Update(InSource, InUpdateType)
181 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = GetMaterialModelDynamic())
183   Вызывает MaterialModelDynamic->OnTextureUVUpdated(this)
```

<a id="sym-875832"></a>

## UDMTextureUVDynamic::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 188 · function

```
void UDMTextureUVDynamic::PostEditUndo()
```

AST · строки 188–200

```
190 Вызывает Super::PostEditUndo()
192 Если (!IsComponentValid())
194   Завершает вызов без значения
197 Вызывает MarkComponentDirty()
199 Вызывает OnTextureUVChanged()
```

<a id="sym-875833"></a>

## UDMTextureUVDynamic::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 202 · function

```
void UDMTextureUVDynamic::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 202–225

```
204 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
206 Если (!IsComponentValid())
208   Завершает вызов без значения
211 Если (!InPropertyChangedEvent.MemberProperty)
213   Завершает вызов без значения
216 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
218 Если (MemberName == UDMTextureUV::NAME_Offset || MemberName == UDMTextureUV::NAME_Pivot || MemberName == UDMTextureUV::NAME_Rotation || MemberName == UDMTextureUV::NAME_Tiling)
223   Вызывает OnTextureUVChanged()
```

<a id="sym-875834"></a>

## UDMTextureUVDynamic::OnTextureUVChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 228 · function

```
void UDMTextureUVDynamic::OnTextureUVChanged()
```

AST · строки 228–239

```
230 Если (!IsComponentValid())
232   Завершает вызов без значения
235 Если (FDMUpdateGuard::CanUpdate())
237   Вызывает Update(this, EDMUpdateType::Value)
```

<a id="sym-875835"></a>

## UDMTextureUVDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 241 · function

```
void UDMTextureUVDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 241–248

```
243 Объявляет — UDMTextureUVDynamic* OtherTextureUVDynamic = CastChecked<UDMTextureUVDynamic>(InOther);
244 Вызывает OtherTextureUVDynamic->SetOffset(Offset)
245 Вызывает OtherTextureUVDynamic->SetTiling(Tiling)
246 Вызывает OtherTextureUVDynamic->SetPivot(Pivot)
247 Вызывает OtherTextureUVDynamic->SetRotation(Rotation)
```

<a id="sym-875836"></a>

## UDMTextureUVDynamic::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/DMTextureUVDynamic.cpp, строка 251 · function

```
void UDMTextureUVDynamic::OnComponentAdded()
```

AST · строки 251–256

```
253 Вызывает Super::OnComponentAdded()
255 Вызывает OnTextureUVChanged()
```

<a id="sym-875837"></a>

## UDMMaterialValueBool::UDMMaterialValueBool

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 20 · function

```
UDMMaterialValueBool::UDMMaterialValueBool()
```

AST · строки 20–27

```
21 Инициализирует — : UDMMaterialValue(EDMValueType::VT_Bool) , Value(false) #if WITH_EDITORONLY_DATA , bDefaultValue(false)
26 Пустое тело функции.
```

<a id="sym-875838"></a>

## UDMMaterialValueBool::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 30 · function

```
void UDMMaterialValueBool::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 30–53

```
32 Если (!IsComponentValid())
34   Завершает вызов без значения
37 Если (InBuildState->HasValue(this))
39   Завершает вызов без значения
42 Объявляет — UMaterialExpressionStaticBoolParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionStaticBoolParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
48 Вызывает check(NewExpression)
50 Записывает в NewExpression->DefaultValue значение Value
52 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875839"></a>

## UDMMaterialValueBool::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 56 · function

```
void UDMMaterialValueBool::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 56–68

```
58 Если (!IsComponentValid())
60   Завершает вызов без значения
63 Вызывает check(InMID)
67 Вызывает checkNoEntry()
```

<a id="sym-875840"></a>

## UDMMaterialValueBool::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 71 · function

```
bool UDMMaterialValueBool::IsDefaultValue() const
```

Результат определяет оператор == для левого операнда Value и правого операнда bDefaultValue.

AST · строки 71–74

```
73 Возвращает Value == bDefaultValue
```

<a id="sym-875841"></a>

## UDMMaterialValueBool::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 76 · function

```
void UDMMaterialValueBool::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами bDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает SetValue(bDefaultValue)
```

<a id="sym-875842"></a>

## UDMMaterialValueBool::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 81 · function

```
void UDMMaterialValueBool::ResetDefaultValue()
```

Выполняет присваивание bDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bDefaultValue значение false
```

<a id="sym-875843"></a>

## UDMMaterialValueBool::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 86 · function

```
UDMMaterialValueDynamic * UDMMaterialValueBool::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 86–92

```
88 Объявляет — UDMMaterialValueBoolDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueBoolDynamic>(InMaterialModelDynamic, this);
89 Вызывает ValueDynamic->SetValue(Value)
91 Возвращает ValueDynamic
```

<a id="sym-875844"></a>

## UDMMaterialValueBool::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 94 · function

```
FString UDMMaterialValueBool::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "Bool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает TEXT("Bool")
```

<a id="sym-875845"></a>

## UDMMaterialValueBool::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 99 · function

```
FText UDMMaterialValueBool::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Bool", "Bool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LOCTEXT("Bool", "Bool")
```

<a id="sym-875846"></a>

## UDMMaterialValueBool::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 104 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueBool::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875847"></a>

## UDMMaterialValueBool::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 109 · function

```
bool UDMMaterialValueBool::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 109–120

```
111 Объявляет — bool bValueJson;
113 Если (FDMJsonUtils::Deserialize(InJsonValue, bValueJson))
115   Вызывает SetValue(bValueJson)
116   Возвращает true
119 Возвращает false
```

<a id="sym-875848"></a>

## UDMMaterialValueBool::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 122 · function

```
void UDMMaterialValueBool::SetDefaultValue(bool bInDefaultValue)
```

Выполняет присваивание bDefaultValue из bInDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в bDefaultValue значение bInDefaultValue
```

<a id="sym-875849"></a>

## UDMMaterialValueBool::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 128 · function

```
void UDMMaterialValueBool::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 128–132

```
130 Объявляет — UDMMaterialValueBool* OtherValue = CastChecked<UDMMaterialValueBool>(InOther);
131 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875850"></a>

## UDMMaterialValueBool::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueBool.cpp, строка 134 · function

```
void UDMMaterialValueBool::SetValue(bool InValue)
```

AST · строки 134–149

```
136 Если (!IsComponentValid())
138   Завершает вызов без значения
141 Если (Value == InValue)
143   Завершает вызов без значения
146 Записывает в Value значение InValue
148 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875851"></a>

## UDMMaterialValueColorAtlas::UDMMaterialValueColorAtlas

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 25 · function

```
UDMMaterialValueColorAtlas::UDMMaterialValueColorAtlas()
```

AST · строки 25–38

```
26 Инициализирует — : UDMMaterialValue(EDMValueType::VT_ColorAtlas) , Value(0) #if WITH_EDITORONLY_DATA , DefaultValue(0) , Atlas(nullptr) , Curve(nullptr)
34 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueColorAtlas, Atlas))
36   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueColorAtlas, Curve))
```

<a id="sym-875852"></a>

## UDMMaterialValueColorAtlas::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 40 · function

```
void UDMMaterialValueColorAtlas::SetValue(float InValue)
```

AST · строки 40–57

```
42 Если (!IsComponentValid())
44   Завершает вызов без значения
47 Записывает в InValue значение FMath::Clamp(InValue, 0.f, 1.f)
49 Если (FMath::IsNearlyEqual(Value, InValue))
51   Завершает вызов без значения
54 Записывает в Value значение InValue
56 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875853"></a>

## UDMMaterialValueColorAtlas::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 59 · function

```
void UDMMaterialValueColorAtlas::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 59–69

```
61 Если (!IsComponentValid())
63   Завершает вызов без значения
66 Вызывает check(InMID)
68 Вызывает InMID->SetScalarParameterValue(GetMaterialParameterName(), Value)
```

<a id="sym-875854"></a>

## UDMMaterialValueColorAtlas::SetAtlas

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 72 · function

```
void UDMMaterialValueColorAtlas::SetAtlas(UCurveLinearColorAtlas * InAtlas)
```

AST · строки 72–87

```
74 Если (!IsComponentValid())
76   Завершает вызов без значения
79 Если (Atlas == InAtlas)
81   Завершает вызов без значения
84 Записывает в Atlas значение InAtlas
86 Вызывает OnValueChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875855"></a>

## UDMMaterialValueColorAtlas::SetCurve

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 89 · function

```
void UDMMaterialValueColorAtlas::SetCurve(UCurveLinearColor * InCurve)
```

AST · строки 89–104

```
91 Если (!IsComponentValid())
93   Завершает вызов без значения
96 Если (Curve == InCurve)
98   Завершает вызов без значения
101 Записывает в Curve значение InCurve
103 Вызывает OnValueChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875856"></a>

## UDMMaterialValueColorAtlas::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 106 · function

```
void UDMMaterialValueColorAtlas::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 106–150

```
108 Если (!IsComponentValid())
110   Завершает вызов без значения
113 Если (InBuildState->HasValue(this))
115   Завершает вызов без значения
122 Если (!Atlas || !Curve)
124   Объявляет — UMaterialExpressionConstant4Vector* const VectorParameter = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionConstant4Vector>(UE_DM_NodeComment_Default, InBuildState->GetDynamicMaterial());
125   Вызывает InBuildState->AddValueExpressions(this, {VectorParameter})
126   Завершает вызов без значения
129 Объявляет — UMaterialExpressionScalarParameter* AlphaParameter = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionScalarParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
135 Вызывает check(AlphaParameter)
138 Объявляет — UMaterialExpressionCurveAtlasRowParameter* AtlasExpression = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionCurveAtlasRowParameter>(UE_DM_NodeComment_Default);
139 Вызывает check(AtlasExpression)
141 Записывает в AtlasExpression->Atlas значение Atlas
142 Записывает в AtlasExpression->Curve значение Curve
143 Записывает в AtlasExpression->DefaultValue значение Value
144 Вызывает AtlasExpression->InputTime.Connect(0, AlphaParameter)
147 Объявляет — UMaterialExpressionAppendVector* AppendExpression = InBuildState->GetBuildUtils().CreateExpressionAppend(AtlasExpression, 0, AtlasExpression, 4);
149 Вызывает InBuildState->AddValueExpressions(this, {AlphaParameter, AtlasExpression, AppendExpression})
```

<a id="sym-875857"></a>

## UDMMaterialValueColorAtlas::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 152 · function

```
void UDMMaterialValueColorAtlas::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает SetValue(DefaultValue)
```

<a id="sym-875858"></a>

## UDMMaterialValueColorAtlas::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 157 · function

```
void UDMMaterialValueColorAtlas::ResetDefaultValue()
```

AST · строки 157–160

```
159 Записывает в DefaultValue значение 0.f
```

<a id="sym-875859"></a>

## UDMMaterialValueColorAtlas::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 162 · function

```
UDMMaterialValueDynamic * UDMMaterialValueColorAtlas::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 162–168

```
164 Объявляет — UDMMaterialValueColorAtlasDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueColorAtlasDynamic>(InMaterialModelDynamic, this);
165 Вызывает ValueDynamic->SetValue(Value)
167 Возвращает ValueDynamic
```

<a id="sym-875860"></a>

## UDMMaterialValueColorAtlas::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 170 · function

```
FString UDMMaterialValueColorAtlas::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "ColorAtlasAlpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает TEXT("ColorAtlasAlpha")
```

<a id="sym-875861"></a>

## UDMMaterialValueColorAtlas::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 175 · function

```
FText UDMMaterialValueColorAtlas::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "ColorAtlas", "Color Atlas". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LOCTEXT("ColorAtlas", "Color Atlas")
```

<a id="sym-875862"></a>

## UDMMaterialValueColorAtlas::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 180 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueColorAtlas::JsonSerialize() const
```

AST · строки 180–187

```
182 Возвращает FDMJsonUtils::Serialize({ {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Value)), FDMJsonUtils::Serialize(Value)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Atlas)), FDMJsonUtils::Serialize(Atlas)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Curve)), FDMJsonUtils::Serialize(Curve)} })
```

<a id="sym-875863"></a>

## UDMMaterialValueColorAtlas::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 189 · function

```
bool UDMMaterialValueColorAtlas::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 189–245

```
191 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
193 Если (!FDMJsonUtils::Deserialize(InJsonValue, Data))
195   Возвращает false
198 Объявляет — bool bSuccess = false;
199 Объявляет — EDMUpdateType UpdateType = EDMUpdateType::Value;
201 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Atlas))))
203   Объявляет — UCurveLinearColorAtlas* AtlasJson = nullptr;
205   Если (FDMJsonUtils::Deserialize(*JsonValue, AtlasJson))
207     Объявляет — const FDMUpdateGuard Guard;
208     Вызывает SetAtlas(AtlasJson)
209     Записывает в UpdateType значение EDMUpdateType::Structure
210     Записывает в bSuccess значение true
214 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Curve))))
216   Объявляет — UCurveLinearColor* CurveJson = nullptr;
218   Если (FDMJsonUtils::Deserialize(*JsonValue, CurveJson))
220     Объявляет — const FDMUpdateGuard Guard;
221     Вызывает SetCurve(CurveJson)
222     Записывает в UpdateType значение EDMUpdateType::Structure
223     Записывает в bSuccess значение true
227 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Value))))
229   Объявляет — float ValueJson;
231   Если (FDMJsonUtils::Deserialize(*JsonValue, ValueJson))
233     Объявляет — const FDMUpdateGuard Guard;
234     Вызывает SetValue(ValueJson)
235     Записывает в bSuccess значение true
239 Если (bSuccess)
241   Вызывает OnValueChanged(UpdateType | EDMUpdateType::AllowParentUpdate)
244 Возвращает bSuccess
```

<a id="sym-875864"></a>

## UDMMaterialValueColorAtlas::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 247 · function

```
void UDMMaterialValueColorAtlas::SetDefaultValue(float InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875865"></a>

## UDMMaterialValueColorAtlas::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 252 · function

```
bool UDMMaterialValueColorAtlas::IsDefaultValue() const
```

Возвращает результат FMath::IsNearlyEqual с аргументами Value, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает FMath::IsNearlyEqual(Value, DefaultValue)
```

<a id="sym-875866"></a>

## UDMMaterialValueColorAtlas::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueColorAtlas.cpp, строка 258 · function

```
void UDMMaterialValueColorAtlas::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 258–262

```
260 Объявляет — UDMMaterialValueColorAtlas* OtherValue = CastChecked<UDMMaterialValueColorAtlas>(InOther);
261 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875867"></a>

## UDMMaterialValueFloat::UDMMaterialValueFloat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat.cpp, строка 7 · function

```
UDMMaterialValueFloat::UDMMaterialValueFloat()
```

AST · строки 7–10

```
8 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_None)
9 Пустое тело функции.
```

<a id="sym-875868"></a>

## UDMMaterialValueFloat::UDMMaterialValueFloat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat.cpp, строка 12 · function

```
UDMMaterialValueFloat::UDMMaterialValueFloat(EDMValueType InValueType)
```

AST · строки 12–16

```
13 Инициализирует — : UDMMaterialValue(InValueType) , ValueRange(FFloatInterval(0, 0))
15 Пустое тело функции.
```

<a id="sym-875869"></a>

## UDMMaterialValueFloat1::UDMMaterialValueFloat1

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 22 · function

```
UDMMaterialValueFloat1::UDMMaterialValueFloat1()
```

AST · строки 22–29

```
23 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_Float1) , Value(0) #if WITH_EDITORONLY_DATA , DefaultValue(0)
28 Пустое тело функции.
```

<a id="sym-875870"></a>

## UDMMaterialValueFloat1::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 32 · function

```
void UDMMaterialValueFloat1::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 32–55

```
34 Если (!IsComponentValid())
36   Завершает вызов без значения
39 Если (InBuildState->HasValue(this))
41   Завершает вызов без значения
44 Объявляет — UMaterialExpressionScalarParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionScalarParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
50 Вызывает check(NewExpression)
52 Записывает в NewExpression->DefaultValue значение Value
54 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875871"></a>

## UDMMaterialValueFloat1::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 57 · function

```
void UDMMaterialValueFloat1::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SetValue(DefaultValue)
```

<a id="sym-875872"></a>

## UDMMaterialValueFloat1::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 62 · function

```
void UDMMaterialValueFloat1::ResetDefaultValue()
```

AST · строки 62–65

```
64 Записывает в DefaultValue значение 0.f
```

<a id="sym-875873"></a>

## UDMMaterialValueFloat1::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 67 · function

```
UDMMaterialValueDynamic * UDMMaterialValueFloat1::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 67–73

```
69 Объявляет — UDMMaterialValueFloat1Dynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueFloat1Dynamic>(InMaterialModelDynamic, this);
70 Вызывает ValueDynamic->SetValue(Value)
72 Возвращает ValueDynamic
```

<a id="sym-875874"></a>

## UDMMaterialValueFloat1::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 75 · function

```
FString UDMMaterialValueFloat1::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "Scalar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TEXT("Scalar")
```

<a id="sym-875875"></a>

## UDMMaterialValueFloat1::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 80 · function

```
FText UDMMaterialValueFloat1::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Scalar", "Scalar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LOCTEXT("Scalar", "Scalar")
```

<a id="sym-875876"></a>

## UDMMaterialValueFloat1::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 85 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat1::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875877"></a>

## UDMMaterialValueFloat1::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 90 · function

```
bool UDMMaterialValueFloat1::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 90–101

```
92 Объявляет — float ValueJson;
94 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
96   Вызывает SetValue(ValueJson)
97   Возвращает true
100 Возвращает false
```

<a id="sym-875878"></a>

## UDMMaterialValueFloat1::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 103 · function

```
void UDMMaterialValueFloat1::SetDefaultValue(float InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875879"></a>

## UDMMaterialValueFloat1::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 109 · function

```
void UDMMaterialValueFloat1::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 109–113

```
111 Объявляет — UDMMaterialValueFloat1* OtherValue = CastChecked<UDMMaterialValueFloat1>(InOther);
112 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875880"></a>

## UDMMaterialValueFloat1::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 115 · function

```
void UDMMaterialValueFloat1::SetValue(float InValue)
```

AST · строки 115–135

```
117 Если (!IsComponentValid())
119   Завершает вызов без значения
122 Если (HasValueRange())
124   Записывает в InValue значение FMath::Clamp(InValue, ValueRange.Min, ValueRange.Max)
127 Если (FMath::IsNearlyEqual(Value, InValue))
129   Завершает вызов без значения
132 Записывает в Value значение InValue
134 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875881"></a>

## UDMMaterialValueFloat1::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 137 · function

```
void UDMMaterialValueFloat1::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 137–147

```
139 Если (!IsComponentValid())
141   Завершает вызов без значения
144 Вызывает check(InMID)
146 Вызывает InMID->SetScalarParameterValue(GetMaterialParameterName(), Value)
```

<a id="sym-875882"></a>

## UDMMaterialValueFloat1::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat1.cpp, строка 150 · function

```
bool UDMMaterialValueFloat1::IsDefaultValue() const
```

Возвращает результат FMath::IsNearlyEqual с аргументами Value, DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FMath::IsNearlyEqual(Value, DefaultValue)
```

<a id="sym-875883"></a>

## UDMMaterialValueFloat2::UDMMaterialValueFloat2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 23 · function

```
UDMMaterialValueFloat2::UDMMaterialValueFloat2()
```

AST · строки 23–30

```
24 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_Float2) , Value(FVector2D::ZeroVector) #if WITH_EDITORONLY_DATA , DefaultValue(FVector2D::ZeroVector)
29 Пустое тело функции.
```

<a id="sym-875884"></a>

## UDMMaterialValueFloat2::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 33 · function

```
void UDMMaterialValueFloat2::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 33–59

```
35 Если (!IsComponentValid())
37   Завершает вызов без значения
40 Если (InBuildState->HasValue(this))
42   Завершает вызов без значения
45 Объявляет — UMaterialExpressionVectorParameter* ValueExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionVectorParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
51 Вызывает check(ValueExpression)
53 Записывает в ValueExpression->DefaultValue значение FLinearColor(Value.X, Value.Y, 0, 0)
55 Объявляет — UMaterialExpressionComponentMask* MaskExpression = InBuildState->GetBuildUtils().CreateExpressionBitMask(ValueExpression, 0, FDMMaterialStageConnectorChannel::TWO_CHANNELS);
56 Вызывает check(MaskExpression)
58 Вызывает InBuildState->AddValueExpressions(this, {ValueExpression, MaskExpression})
```

<a id="sym-875885"></a>

## UDMMaterialValueFloat2::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 61 · function

```
bool UDMMaterialValueFloat2::IsDefaultValue() const
```

AST · строки 61–65

```
63 Возвращает (FMath::IsNearlyEqual(Value.X, DefaultValue.X) && FMath::IsNearlyEqual(Value.Y, DefaultValue.Y))
```

<a id="sym-875886"></a>

## UDMMaterialValueFloat2::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 67 · function

```
void UDMMaterialValueFloat2::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает SetValue(DefaultValue)
```

<a id="sym-875887"></a>

## UDMMaterialValueFloat2::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 72 · function

```
void UDMMaterialValueFloat2::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 72–97

```
74 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
75 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
77 Если (IndexOfStructSeparator == INDEX_NONE)
79   Вызывает Super::ResetToDefault(InPropertyHandle)
80   Завершает вызов без значения
83 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
85 Если (LeafName.Equals(TEXT("X")))
87   Объявляет — FVector2D CurrentValue = GetValue();
88   Записывает в CurrentValue.X значение GetDefaultValue().X
89   Вызывает SetValue(CurrentValue)
91 Иначе
91   Если (LeafName.Equals(TEXT("Y")))
93     Объявляет — FVector2D CurrentValue = GetValue();
94     Записывает в CurrentValue.Y значение GetDefaultValue().Y
95     Вызывает SetValue(CurrentValue)
```

<a id="sym-875888"></a>

## UDMMaterialValueFloat2::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 99 · function

```
void UDMMaterialValueFloat2::ResetDefaultValue()
```

Выполняет присваивание DefaultValue из FVector2D::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в DefaultValue значение FVector2D::ZeroVector
```

<a id="sym-875889"></a>

## UDMMaterialValueFloat2::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 104 · function

```
UDMMaterialValueDynamic * UDMMaterialValueFloat2::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 104–110

```
106 Объявляет — UDMMaterialValueFloat2Dynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueFloat2Dynamic>(InMaterialModelDynamic, this);
107 Вызывает ValueDynamic->SetValue(Value)
109 Возвращает ValueDynamic
```

<a id="sym-875890"></a>

## UDMMaterialValueFloat2::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 112 · function

```
FString UDMMaterialValueFloat2::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "Vector2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает TEXT("Vector2D")
```

<a id="sym-875891"></a>

## UDMMaterialValueFloat2::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 117 · function

```
FText UDMMaterialValueFloat2::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Vector2", "Vector 2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает LOCTEXT("Vector2", "Vector 2")
```

<a id="sym-875892"></a>

## UDMMaterialValueFloat2::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 122 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat2::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875893"></a>

## UDMMaterialValueFloat2::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 127 · function

```
bool UDMMaterialValueFloat2::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 127–138

```
129 Объявляет — FVector2D ValueJson;
131 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
133   Вызывает SetValue(ValueJson)
134   Возвращает true
137 Возвращает false
```

<a id="sym-875894"></a>

## UDMMaterialValueFloat2::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 140 · function

```
void UDMMaterialValueFloat2::SetDefaultValue(const FVector2D & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875895"></a>

## UDMMaterialValueFloat2::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 146 · function

```
void UDMMaterialValueFloat2::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 146–150

```
148 Объявляет — UDMMaterialValueFloat2* OtherValue = Cast<UDMMaterialValueFloat2>(InOther);
149 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875896"></a>

## UDMMaterialValueFloat2::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 152 · function

```
void UDMMaterialValueFloat2::SetValue(const FVector2D & InValue)
```

AST · строки 152–176

```
154 Если (!IsComponentValid())
156   Завершает вызов без значения
159 Объявляет — FVector2D ValueClamped = InValue;
161 Если (HasValueRange())
163   Записывает в ValueClamped.X значение FMath::Clamp(ValueClamped.X, ValueRange.Min, ValueRange.Max)
164   Записывает в ValueClamped.Y значение FMath::Clamp(ValueClamped.Y, ValueRange.Min, ValueRange.Max)
167 Если (FMath::IsNearlyEqual(Value.X, ValueClamped.X) && FMath::IsNearlyEqual(Value.Y, ValueClamped.Y))
170   Завершает вызов без значения
173 Записывает в Value значение ValueClamped
175 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875897"></a>

## UDMMaterialValueFloat2::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 179 · function

```
int32 UDMMaterialValueFloat2::GetInnateMaskOutput(int32 OutputChannels) const
```

AST · строки 179–192

```
181 Выбор ветви — switch (OutputChannels)
183   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
184     Возвращает 1
186   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
187     Возвращает 2
189   Ветка default
190     Возвращает UDMMaterialValue::GetInnateMaskOutput(OutputChannels)
```

<a id="sym-875898"></a>

## UDMMaterialValueFloat2::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat2.cpp, строка 195 · function

```
void UDMMaterialValueFloat2::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 195–205

```
197 Если (!IsComponentValid())
199   Завершает вызов без значения
202 Вызывает check(InMID)
204 Вызывает InMID->SetVectorParameterValue(GetMaterialParameterName(), FLinearColor(Value.X, Value.Y, 0, 0))
```

<a id="sym-875899"></a>

## UDMMaterialValueFloat3RGB::UDMMaterialValueFloat3RGB

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 22 · function

```
UDMMaterialValueFloat3RGB::UDMMaterialValueFloat3RGB()
```

AST · строки 22–29

```
23 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_Float3_RGB) , Value(FLinearColor(0.25, 0.25, 0.25, 1)) #if WITH_EDITORONLY_DATA , DefaultValue(FLinearColor(0.25, 0.25, 0.25, 1))
28 Пустое тело функции.
```

<a id="sym-875900"></a>

## UDMMaterialValueFloat3RGB::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 32 · function

```
void UDMMaterialValueFloat3RGB::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 32–55

```
34 Если (!IsComponentValid())
36   Завершает вызов без значения
39 Если (InBuildState->HasValue(this))
41   Завершает вызов без значения
44 Объявляет — UMaterialExpressionVectorParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionVectorParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
50 Вызывает check(NewExpression)
52 Записывает в NewExpression->DefaultValue значение FLinearColor(Value.R, Value.G, Value.B, 0)
54 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875901"></a>

## UDMMaterialValueFloat3RGB::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 57 · function

```
bool UDMMaterialValueFloat3RGB::IsDefaultValue() const
```

AST · строки 57–62

```
59 Возвращает (FMath::IsNearlyEqual(Value.R, DefaultValue.R) && FMath::IsNearlyEqual(Value.G, DefaultValue.G) && FMath::IsNearlyEqual(Value.B, DefaultValue.B))
```

<a id="sym-875902"></a>

## UDMMaterialValueFloat3RGB::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 64 · function

```
void UDMMaterialValueFloat3RGB::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetValue(DefaultValue)
```

<a id="sym-875903"></a>

## UDMMaterialValueFloat3RGB::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 69 · function

```
void UDMMaterialValueFloat3RGB::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 69–100

```
71 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
72 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
74 Если (IndexOfStructSeparator == INDEX_NONE)
76   Вызывает Super::ResetToDefault(InPropertyHandle)
77   Завершает вызов без значения
80 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
82 Если (LeafName.Equals(TEXT("R")))
84   Объявляет — FLinearColor CurrentValue = GetValue();
85   Записывает в CurrentValue.R значение GetDefaultValue().R
86   Вызывает SetValue(CurrentValue)
88 Иначе
88   Если (LeafName.Equals(TEXT("G")))
90     Объявляет — FLinearColor CurrentValue = GetValue();
91     Записывает в CurrentValue.G значение GetDefaultValue().G
92     Вызывает SetValue(CurrentValue)
94   Иначе
94     Если (LeafName.Equals(TEXT("B")))
96       Объявляет — FLinearColor CurrentValue = GetValue();
97       Записывает в CurrentValue.B значение GetDefaultValue().B
98       Вызывает SetValue(CurrentValue)
```

<a id="sym-875904"></a>

## UDMMaterialValueFloat3RGB::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 102 · function

```
void UDMMaterialValueFloat3RGB::ResetDefaultValue()
```

AST · строки 102–105

```
104 Записывает в DefaultValue значение FLinearColor(0, 0, 0, 1)
```

<a id="sym-875905"></a>

## UDMMaterialValueFloat3RGB::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 107 · function

```
UDMMaterialValueDynamic * UDMMaterialValueFloat3RGB::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 107–113

```
109 Объявляет — UDMMaterialValueFloat3RGBDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueFloat3RGBDynamic>(InMaterialModelDynamic, this);
110 Вызывает ValueDynamic->SetValue(Value)
112 Возвращает ValueDynamic
```

<a id="sym-875906"></a>

## UDMMaterialValueFloat3RGB::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 115 · function

```
FString UDMMaterialValueFloat3RGB::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "RGB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает TEXT("RGB")
```

<a id="sym-875907"></a>

## UDMMaterialValueFloat3RGB::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 120 · function

```
FText UDMMaterialValueFloat3RGB::GetComponentDescription() const
```

AST · строки 120–123

```
122 Возвращает LOCTEXT("ColorRGB", "Color (RGB)")
```

<a id="sym-875908"></a>

## UDMMaterialValueFloat3RGB::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 125 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RGB::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875909"></a>

## UDMMaterialValueFloat3RGB::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 130 · function

```
bool UDMMaterialValueFloat3RGB::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 130–141

```
132 Объявляет — FLinearColor ValueJson;
134 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
136   Вызывает SetValue(ValueJson)
137   Возвращает true
140 Возвращает false
```

<a id="sym-875910"></a>

## UDMMaterialValueFloat3RGB::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 143 · function

```
void UDMMaterialValueFloat3RGB::SetDefaultValue(const FLinearColor & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875911"></a>

## UDMMaterialValueFloat3RGB::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 149 · function

```
void UDMMaterialValueFloat3RGB::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 149–153

```
151 Объявляет — UDMMaterialValueFloat3RGB* OtherValue = CastChecked<UDMMaterialValueFloat3RGB>(InOther);
152 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875912"></a>

## UDMMaterialValueFloat3RGB::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 155 · function

```
void UDMMaterialValueFloat3RGB::SetValue(const FLinearColor & InValue)
```

AST · строки 155–182

```
157 Если (!IsComponentValid())
159   Завершает вызов без значения
162 Объявляет — FLinearColor ValueClamped = InValue;
163 Записывает в ValueClamped.A значение 1.f
165 Если (HasValueRange())
167   Записывает в ValueClamped.R значение FMath::Clamp(ValueClamped.R, ValueRange.Min, ValueRange.Max)
168   Записывает в ValueClamped.G значение FMath::Clamp(ValueClamped.G, ValueRange.Min, ValueRange.Max)
169   Записывает в ValueClamped.B значение FMath::Clamp(ValueClamped.B, ValueRange.Min, ValueRange.Max)
172 Если (FMath::IsNearlyEqual(Value.R, ValueClamped.R) && FMath::IsNearlyEqual(Value.G, ValueClamped.G) && FMath::IsNearlyEqual(Value.B, ValueClamped.B))
176   Завершает вызов без значения
179 Записывает в Value значение ValueClamped
181 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875913"></a>

## UDMMaterialValueFloat3RGB::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 185 · function

```
int32 UDMMaterialValueFloat3RGB::GetInnateMaskOutput(int32 OutputChannels) const
```

AST · строки 185–201

```
187 Выбор ветви — switch (OutputChannels)
189   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
190     Возвращает 1
192   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
193     Возвращает 2
195   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
196     Возвращает 3
198   Ветка default
199     Возвращает UDMMaterialValue::GetInnateMaskOutput(OutputChannels)
```

<a id="sym-875914"></a>

## UDMMaterialValueFloat3RGB::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RGB.cpp, строка 204 · function

```
void UDMMaterialValueFloat3RGB::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 204–214

```
206 Если (!IsComponentValid())
208   Завершает вызов без значения
211 Вызывает check(InMID)
213 Вызывает InMID->SetVectorParameterValue(GetMaterialParameterName(), FLinearColor(Value.R, Value.G, Value.B, 0))
```

<a id="sym-875915"></a>

## UDMMaterialValueFloat3RPY::UDMMaterialValueFloat3RPY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 22 · function

```
UDMMaterialValueFloat3RPY::UDMMaterialValueFloat3RPY()
```

AST · строки 22–29

```
23 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_Float3_RPY) , Value(FRotator::ZeroRotator) #if WITH_EDITORONLY_DATA , DefaultValue(FRotator::ZeroRotator)
28 Пустое тело функции.
```

<a id="sym-875916"></a>

## UDMMaterialValueFloat3RPY::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 32 · function

```
void UDMMaterialValueFloat3RPY::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 32–55

```
34 Если (!IsComponentValid())
36   Завершает вызов без значения
39 Если (InBuildState->HasValue(this))
41   Завершает вызов без значения
44 Объявляет — UMaterialExpressionVectorParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionVectorParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
50 Вызывает check(NewExpression)
52 Записывает в NewExpression->DefaultValue значение FLinearColor(Value.Roll, Value.Yaw, Value.Pitch, 0)
54 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875917"></a>

## UDMMaterialValueFloat3RPY::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 57 · function

```
bool UDMMaterialValueFloat3RPY::IsDefaultValue() const
```

AST · строки 57–62

```
59 Возвращает (FMath::IsNearlyEqual(Value.Roll, DefaultValue.Roll) && FMath::IsNearlyEqual(Value.Pitch, DefaultValue.Pitch) && FMath::IsNearlyEqual(Value.Yaw, DefaultValue.Yaw))
```

<a id="sym-875918"></a>

## UDMMaterialValueFloat3RPY::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 64 · function

```
void UDMMaterialValueFloat3RPY::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetValue(DefaultValue)
```

<a id="sym-875919"></a>

## UDMMaterialValueFloat3RPY::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 69 · function

```
void UDMMaterialValueFloat3RPY::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 69–100

```
71 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
72 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
74 Если (IndexOfStructSeparator == INDEX_NONE)
76   Вызывает Super::ResetToDefault(InPropertyHandle)
77   Завершает вызов без значения
80 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
82 Если (LeafName.Equals(TEXT("Roll")))
84   Объявляет — FRotator CurrentValue = GetValue();
85   Записывает в CurrentValue.Roll значение GetDefaultValue().Roll
86   Вызывает SetValue(CurrentValue)
88 Иначе
88   Если (LeafName.Equals(TEXT("Pitch")))
90     Объявляет — FRotator CurrentValue = GetValue();
91     Записывает в CurrentValue.Pitch значение GetDefaultValue().Pitch
92     Вызывает SetValue(CurrentValue)
94   Иначе
94     Если (LeafName.Equals(TEXT("Yaw")))
96       Объявляет — FRotator CurrentValue = GetValue();
97       Записывает в CurrentValue.Yaw значение GetDefaultValue().Yaw
98       Вызывает SetValue(CurrentValue)
```

<a id="sym-875920"></a>

## UDMMaterialValueFloat3RPY::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 102 · function

```
void UDMMaterialValueFloat3RPY::ResetDefaultValue()
```

Выполняет присваивание DefaultValue из FRotator::ZeroRotator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в DefaultValue значение FRotator::ZeroRotator
```

<a id="sym-875921"></a>

## UDMMaterialValueFloat3RPY::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 107 · function

```
UDMMaterialValueDynamic * UDMMaterialValueFloat3RPY::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 107–113

```
109 Объявляет — UDMMaterialValueFloat3RPYDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueFloat3RPYDynamic>(InMaterialModelDynamic, this);
110 Вызывает ValueDynamic->SetValue(Value)
112 Возвращает ValueDynamic
```

<a id="sym-875922"></a>

## UDMMaterialValueFloat3RPY::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 115 · function

```
FString UDMMaterialValueFloat3RPY::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "Rotator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает TEXT("Rotator")
```

<a id="sym-875923"></a>

## UDMMaterialValueFloat3RPY::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 120 · function

```
FText UDMMaterialValueFloat3RPY::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Rotator", "Rotator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает LOCTEXT("Rotator", "Rotator")
```

<a id="sym-875924"></a>

## UDMMaterialValueFloat3RPY::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 125 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RPY::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875925"></a>

## UDMMaterialValueFloat3RPY::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 130 · function

```
bool UDMMaterialValueFloat3RPY::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 130–141

```
132 Объявляет — FRotator ValueJson;
134 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
136   Вызывает SetValue(ValueJson)
137   Возвращает true
140 Возвращает false
```

<a id="sym-875926"></a>

## UDMMaterialValueFloat3RPY::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 143 · function

```
void UDMMaterialValueFloat3RPY::SetDefaultValue(const FRotator & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875927"></a>

## UDMMaterialValueFloat3RPY::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 149 · function

```
void UDMMaterialValueFloat3RPY::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 149–153

```
151 Объявляет — UDMMaterialValueFloat3RPY* OtherValue = CastChecked<UDMMaterialValueFloat3RPY>(InOther);
152 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875928"></a>

## UDMMaterialValueFloat3RPY::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 155 · function

```
void UDMMaterialValueFloat3RPY::SetValue(const FRotator & InValue)
```

AST · строки 155–184

```
157 Если (!IsComponentValid())
159   Завершает вызов без значения
162 Объявляет — FRotator ValueClamped;
163 Записывает в ValueClamped.Roll значение FRotator::NormalizeAxis(InValue.Roll)
164 Записывает в ValueClamped.Pitch значение FRotator::NormalizeAxis(InValue.Pitch)
165 Записывает в ValueClamped.Yaw значение FRotator::NormalizeAxis(InValue.Yaw)
167 Если (HasValueRange() && ValueRange.Min >= -180 && ValueRange.Max <= 180)
169   Записывает в ValueClamped.Roll значение FMath::Clamp(ValueClamped.Roll, ValueRange.Min, ValueRange.Max)
170   Записывает в ValueClamped.Pitch значение FMath::Clamp(ValueClamped.Pitch, ValueRange.Min, ValueRange.Max)
171   Записывает в ValueClamped.Yaw значение FMath::Clamp(ValueClamped.Yaw, ValueRange.Min, ValueRange.Max)
174 Если (FMath::IsNearlyEqual(Value.Roll, ValueClamped.Roll) && FMath::IsNearlyEqual(Value.Pitch, ValueClamped.Pitch) && FMath::IsNearlyEqual(Value.Yaw, ValueClamped.Yaw))
178   Завершает вызов без значения
181 Записывает в Value значение ValueClamped
183 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875929"></a>

## UDMMaterialValueFloat3RPY::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 187 · function

```
int32 UDMMaterialValueFloat3RPY::GetInnateMaskOutput(int32 OutputChannels) const
```

AST · строки 187–203

```
189 Выбор ветви — switch (OutputChannels)
191   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
192     Возвращает 1
194   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
195     Возвращает 2
197   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
198     Возвращает 3
200   Ветка default
201     Возвращает UDMMaterialValue::GetInnateMaskOutput(OutputChannels)
```

<a id="sym-875930"></a>

## UDMMaterialValueFloat3RPY::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3RPY.cpp, строка 206 · function

```
void UDMMaterialValueFloat3RPY::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 206–216

```
208 Если (!IsComponentValid())
210   Завершает вызов без значения
213 Вызывает check(InMID)
215 Вызывает InMID->SetVectorParameterValue(GetMaterialParameterName(), FLinearColor(Value.Roll, Value.Yaw, Value.Pitch, 0))
```

<a id="sym-875931"></a>

## UDMMaterialValueFloat3XYZ::UDMMaterialValueFloat3XYZ

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 22 · function

```
UDMMaterialValueFloat3XYZ::UDMMaterialValueFloat3XYZ()
```

AST · строки 22–29

```
23 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_Float3_XYZ) , Value(FVector::ZeroVector) #if WITH_EDITORONLY_DATA , DefaultValue(FVector::ZeroVector)
28 Пустое тело функции.
```

<a id="sym-875932"></a>

## UDMMaterialValueFloat3XYZ::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 32 · function

```
void UDMMaterialValueFloat3XYZ::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 32–55

```
34 Если (!IsComponentValid())
36   Завершает вызов без значения
39 Если (InBuildState->HasValue(this))
41   Завершает вызов без значения
44 Объявляет — UMaterialExpressionVectorParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionVectorParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
50 Вызывает check(NewExpression)
52 Записывает в NewExpression->DefaultValue значение FLinearColor(Value.X, Value.Y, Value.Z, 0)
54 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875933"></a>

## UDMMaterialValueFloat3XYZ::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 57 · function

```
bool UDMMaterialValueFloat3XYZ::IsDefaultValue() const
```

AST · строки 57–62

```
59 Возвращает (FMath::IsNearlyEqual(Value.X, DefaultValue.X) && FMath::IsNearlyEqual(Value.Y, DefaultValue.Y) && FMath::IsNearlyEqual(Value.Z, DefaultValue.Z))
```

<a id="sym-875934"></a>

## UDMMaterialValueFloat3XYZ::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 64 · function

```
void UDMMaterialValueFloat3XYZ::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetValue(DefaultValue)
```

<a id="sym-875935"></a>

## UDMMaterialValueFloat3XYZ::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 69 · function

```
void UDMMaterialValueFloat3XYZ::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 69–100

```
71 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
72 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
74 Если (IndexOfStructSeparator == INDEX_NONE)
76   Вызывает Super::ResetToDefault(InPropertyHandle)
77   Завершает вызов без значения
80 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
82 Если (LeafName.Equals(TEXT("X")))
84   Объявляет — FVector CurrentValue = GetValue();
85   Записывает в CurrentValue.X значение GetDefaultValue().X
86   Вызывает SetValue(CurrentValue)
88 Иначе
88   Если (LeafName.Equals(TEXT("Y")))
90     Объявляет — FVector CurrentValue = GetValue();
91     Записывает в CurrentValue.Y значение GetDefaultValue().Y
92     Вызывает SetValue(CurrentValue)
94   Иначе
94     Если (LeafName.Equals(TEXT("Z")))
96       Объявляет — FVector CurrentValue = GetValue();
97       Записывает в CurrentValue.Z значение GetDefaultValue().Z
98       Вызывает SetValue(CurrentValue)
```

<a id="sym-875936"></a>

## UDMMaterialValueFloat3XYZ::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 102 · function

```
void UDMMaterialValueFloat3XYZ::ResetDefaultValue()
```

Выполняет присваивание DefaultValue из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в DefaultValue значение FVector::ZeroVector
```

<a id="sym-875937"></a>

## UDMMaterialValueFloat3XYZ::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 107 · function

```
UDMMaterialValueDynamic * UDMMaterialValueFloat3XYZ::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 107–113

```
109 Объявляет — UDMMaterialValueFloat3XYZDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueFloat3XYZDynamic>(InMaterialModelDynamic, this);
110 Вызывает ValueDynamic->SetValue(Value)
112 Возвращает ValueDynamic
```

<a id="sym-875938"></a>

## UDMMaterialValueFloat3XYZ::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 115 · function

```
FString UDMMaterialValueFloat3XYZ::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "Vector3D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает TEXT("Vector3D")
```

<a id="sym-875939"></a>

## UDMMaterialValueFloat3XYZ::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 120 · function

```
FText UDMMaterialValueFloat3XYZ::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Vector3", "Vector 3". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает LOCTEXT("Vector3", "Vector 3")
```

<a id="sym-875940"></a>

## UDMMaterialValueFloat3XYZ::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 125 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3XYZ::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875941"></a>

## UDMMaterialValueFloat3XYZ::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 130 · function

```
bool UDMMaterialValueFloat3XYZ::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 130–141

```
132 Объявляет — FVector ValueJson;
134 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
136   Вызывает SetValue(ValueJson)
137   Возвращает true
140 Возвращает false
```

<a id="sym-875942"></a>

## UDMMaterialValueFloat3XYZ::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 143 · function

```
void UDMMaterialValueFloat3XYZ::SetDefaultValue(const FVector & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875943"></a>

## UDMMaterialValueFloat3XYZ::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 149 · function

```
void UDMMaterialValueFloat3XYZ::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 149–153

```
151 Объявляет — UDMMaterialValueFloat3XYZ* OtherValue = CastChecked<UDMMaterialValueFloat3XYZ>(InOther);
152 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875944"></a>

## UDMMaterialValueFloat3XYZ::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 155 · function

```
void UDMMaterialValueFloat3XYZ::SetValue(const FVector & InValue)
```

AST · строки 155–181

```
157 Если (!IsComponentValid())
159   Завершает вызов без значения
162 Объявляет — FVector ValueClamped = InValue;
164 Если (HasValueRange())
166   Записывает в ValueClamped.X значение FMath::Clamp(ValueClamped.X, ValueRange.Min, ValueRange.Max)
167   Записывает в ValueClamped.Y значение FMath::Clamp(ValueClamped.Y, ValueRange.Min, ValueRange.Max)
168   Записывает в ValueClamped.Z значение FMath::Clamp(ValueClamped.Z, ValueRange.Min, ValueRange.Max)
171 Если (FMath::IsNearlyEqual(Value.X, ValueClamped.X) && FMath::IsNearlyEqual(Value.Y, ValueClamped.Y) && FMath::IsNearlyEqual(Value.Z, ValueClamped.Z))
175   Завершает вызов без значения
178 Записывает в Value значение ValueClamped
180 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875945"></a>

## UDMMaterialValueFloat3XYZ::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 184 · function

```
int32 UDMMaterialValueFloat3XYZ::GetInnateMaskOutput(int32 OutputChannels) const
```

AST · строки 184–200

```
186 Выбор ветви — switch (OutputChannels)
188   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
189     Возвращает 1
191   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
192     Возвращает 2
194   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
195     Возвращает 3
197   Ветка default
198     Возвращает UDMMaterialValue::GetInnateMaskOutput(OutputChannels)
```

<a id="sym-875946"></a>

## UDMMaterialValueFloat3XYZ::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat3XYZ.cpp, строка 203 · function

```
void UDMMaterialValueFloat3XYZ::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 203–213

```
205 Если (!IsComponentValid())
207   Завершает вызов без значения
210 Вызывает check(InMID)
212 Вызывает InMID->SetVectorParameterValue(GetMaterialParameterName(), FLinearColor(Value.X, Value.Y, Value.Z, 0))
```

<a id="sym-875947"></a>

## UDMMaterialValueFloat4::UDMMaterialValueFloat4

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 22 · function

```
UDMMaterialValueFloat4::UDMMaterialValueFloat4()
```

AST · строки 22–29

```
23 Инициализирует — : UDMMaterialValueFloat(EDMValueType::VT_Float4_RGBA) , Value(FLinearColor(0, 0, 0, 1)) #if WITH_EDITORONLY_DATA , DefaultValue(FLinearColor(0, 0, 0, 1))
28 Пустое тело функции.
```

<a id="sym-875948"></a>

## UDMMaterialValueFloat4::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 32 · function

```
void UDMMaterialValueFloat4::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 32–55

```
34 Если (!IsComponentValid())
36   Завершает вызов без значения
39 Если (InBuildState->HasValue(this))
41   Завершает вызов без значения
44 Объявляет — UMaterialExpressionVectorParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionVectorParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default );
50 Вызывает check(NewExpression)
52 Записывает в NewExpression->DefaultValue значение Value
54 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875949"></a>

## UDMMaterialValueFloat4::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 57 · function

```
bool UDMMaterialValueFloat4::IsDefaultValue() const
```

AST · строки 57–63

```
59 Возвращает (FMath::IsNearlyEqual(Value.R, DefaultValue.R) && FMath::IsNearlyEqual(Value.G, DefaultValue.G) && FMath::IsNearlyEqual(Value.B, DefaultValue.B) && FMath::IsNearlyEqual(Value.A, DefaultValue.A))
```

<a id="sym-875950"></a>

## UDMMaterialValueFloat4::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 65 · function

```
void UDMMaterialValueFloat4::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает SetValue(DefaultValue)
```

<a id="sym-875951"></a>

## UDMMaterialValueFloat4::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 70 · function

```
void UDMMaterialValueFloat4::ResetDefaultValue()
```

AST · строки 70–73

```
72 Записывает в DefaultValue значение FLinearColor(0, 0, 0, 1)
```

<a id="sym-875952"></a>

## UDMMaterialValueFloat4::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 75 · function

```
void UDMMaterialValueFloat4::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 75–112

```
77 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
78 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
80 Если (IndexOfStructSeparator == INDEX_NONE)
82   Вызывает Super::ResetToDefault(InPropertyHandle)
83   Завершает вызов без значения
86 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
88 Если (LeafName.Equals(TEXT("R")))
90   Объявляет — FLinearColor CurrentValue = GetValue();
91   Записывает в CurrentValue.R значение GetDefaultValue().R
92   Вызывает SetValue(CurrentValue)
94 Иначе
94   Если (LeafName.Equals(TEXT("G")))
96     Объявляет — FLinearColor CurrentValue = GetValue();
97     Записывает в CurrentValue.G значение GetDefaultValue().G
98     Вызывает SetValue(CurrentValue)
100   Иначе
100     Если (LeafName.Equals(TEXT("B")))
102       Объявляет — FLinearColor CurrentValue = GetValue();
103       Записывает в CurrentValue.B значение GetDefaultValue().B
104       Вызывает SetValue(CurrentValue)
106     Иначе
106       Если (LeafName.Equals(TEXT("A")))
108         Объявляет — FLinearColor CurrentValue = GetValue();
109         Записывает в CurrentValue.A значение GetDefaultValue().A
110         Вызывает SetValue(CurrentValue)
```

<a id="sym-875953"></a>

## UDMMaterialValueFloat4::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 114 · function

```
UDMMaterialValueDynamic * UDMMaterialValueFloat4::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 114–120

```
116 Объявляет — UDMMaterialValueFloat4Dynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueFloat4Dynamic>(InMaterialModelDynamic, this);
117 Вызывает ValueDynamic->SetValue(Value)
119 Возвращает ValueDynamic
```

<a id="sym-875954"></a>

## UDMMaterialValueFloat4::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 122 · function

```
FString UDMMaterialValueFloat4::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "RGBA". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает TEXT("RGBA")
```

<a id="sym-875955"></a>

## UDMMaterialValueFloat4::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 127 · function

```
FText UDMMaterialValueFloat4::GetComponentDescription() const
```

AST · строки 127–130

```
129 Возвращает LOCTEXT("ColorRGBA", "Color (RGBA)")
```

<a id="sym-875956"></a>

## UDMMaterialValueFloat4::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 132 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat4::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-875957"></a>

## UDMMaterialValueFloat4::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 137 · function

```
bool UDMMaterialValueFloat4::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 137–148

```
139 Объявляет — FLinearColor ValueJson;
141 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
143   Вызывает SetValue(ValueJson)
144   Возвращает true
147 Возвращает false
```

<a id="sym-875958"></a>

## UDMMaterialValueFloat4::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 150 · function

```
void UDMMaterialValueFloat4::SetDefaultValue(const FLinearColor & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-875959"></a>

## UDMMaterialValueFloat4::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 156 · function

```
void UDMMaterialValueFloat4::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 156–160

```
158 Объявляет — UDMMaterialValueFloat4* OtherValue = CastChecked<UDMMaterialValueFloat4>(InOther);
159 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-875960"></a>

## UDMMaterialValueFloat4::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 162 · function

```
void UDMMaterialValueFloat4::SetValue(const FLinearColor & InValue)
```

AST · строки 162–190

```
164 Если (!IsComponentValid())
166   Завершает вызов без значения
169 Объявляет — FLinearColor ValueClamped = InValue;
171 Если (HasValueRange())
173   Записывает в ValueClamped.R значение FMath::Clamp(ValueClamped.R, ValueRange.Min, ValueRange.Max)
174   Записывает в ValueClamped.G значение FMath::Clamp(ValueClamped.G, ValueRange.Min, ValueRange.Max)
175   Записывает в ValueClamped.B значение FMath::Clamp(ValueClamped.B, ValueRange.Min, ValueRange.Max)
176   Записывает в ValueClamped.A значение FMath::Clamp(ValueClamped.A, ValueRange.Min, ValueRange.Max)
179 Если (FMath::IsNearlyEqual(Value.R, ValueClamped.R) && FMath::IsNearlyEqual(Value.G, ValueClamped.G) && FMath::IsNearlyEqual(Value.B, ValueClamped.B) && FMath::IsNearlyEqual(Value.A, ValueClamped.A))
184   Завершает вызов без значения
187 Записывает в Value значение ValueClamped
189 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875961"></a>

## UDMMaterialValueFloat4::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 193 · function

```
int32 UDMMaterialValueFloat4::GetInnateMaskOutput(int32 OutputChannels) const
```

AST · строки 193–212

```
195 Выбор ветви — switch (OutputChannels)
197   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
198     Возвращает 1
200   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
201     Возвращает 2
203   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
204     Возвращает 3
206   Ветка FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
207     Возвращает 4
209   Ветка default
210     Возвращает UDMMaterialValue::GetInnateMaskOutput(OutputChannels)
```

<a id="sym-875962"></a>

## UDMMaterialValueFloat4::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueFloat4.cpp, строка 215 · function

```
void UDMMaterialValueFloat4::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 215–225

```
217 Если (!IsComponentValid())
219   Завершает вызов без значения
222 Вызывает check(InMID)
224 Вызывает InMID->SetVectorParameterValue(GetMaterialParameterName(), Value)
```

<a id="sym-875963"></a>

## UDMMaterialValueRenderTarget::UDMMaterialValueRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 19 · function

```
UDMMaterialValueRenderTarget::UDMMaterialValueRenderTarget()
```

AST · строки 19–31

```
20 Инициализирует — : TextureSize(FIntPoint(512, 512)) , TextureFormat(ETextureRenderTargetFormat::RTF_RGBA16f) , ClearColor(FLinearColor::Black) , Renderer(nullptr)
25 Ветка препроцессора — #if WITH_EDITOR
26   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueRenderTarget, TextureSize))
27   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueRenderTarget, TextureFormat))
28   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueRenderTarget, ClearColor))
29   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueRenderTarget, Renderer))
```

<a id="sym-875964"></a>

## UDMMaterialValueRenderTarget::~UDMMaterialValueRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 33 · function

```
UDMMaterialValueRenderTarget::~UDMMaterialValueRenderTarget()
```

AST · строки 33–37

```
35 Вызывает FCoreDelegates::OnEndFrame.Remove(EndOfFrameDelegateHandle)
36 Вызывает EndOfFrameDelegateHandle.Reset()
```

<a id="sym-875965"></a>

## UDMMaterialValueRenderTarget::GetRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 39 · function

```
UTextureRenderTarget2D * UDMMaterialValueRenderTarget::GetRenderTarget() const
```

AST · строки 39–42

```
41 Возвращает Cast<UTextureRenderTarget2D>(GetValue())
```

<a id="sym-875966"></a>

## UDMMaterialValueRenderTarget::GetTextureSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 44 · function

```
const FIntPoint & UDMMaterialValueRenderTarget::GetTextureSize() const
```

Границы Ctags · строки 44–47

```
46 Возвращает TextureSize
```

<a id="sym-875967"></a>

## UDMMaterialValueRenderTarget::SetTextureSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 49 · function

```
void UDMMaterialValueRenderTarget::SetTextureSize(const FIntPoint & InTextureSize)
```

AST · строки 49–59

```
51 Если (InTextureSize.X <= 0 || InTextureSize.Y <= 0 || InTextureSize == TextureSize)
53   Завершает вызов без значения
56 Записывает в TextureSize значение InTextureSize
58 Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875968"></a>

## UDMMaterialValueRenderTarget::GetTextureFormat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 61 · function

```
ETextureRenderTargetFormat UDMMaterialValueRenderTarget::GetTextureFormat() const
```

AST · строки 61–64

```
63 Возвращает TextureFormat
```

<a id="sym-875969"></a>

## UDMMaterialValueRenderTarget::SetTextureFormat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 66 · function

```
void UDMMaterialValueRenderTarget::SetTextureFormat(ETextureRenderTargetFormat InTextureFormat)
```

AST · строки 66–76

```
68 Если (InTextureFormat == TextureFormat)
70   Завершает вызов без значения
73 Записывает в TextureFormat значение InTextureFormat
75 Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875970"></a>

## UDMMaterialValueRenderTarget::GetClearColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 78 · function

```
const FLinearColor & UDMMaterialValueRenderTarget::GetClearColor() const
```

Границы Ctags · строки 78–81

```
80 Возвращает ClearColor
```

<a id="sym-875971"></a>

## UDMMaterialValueRenderTarget::SetClearColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 83 · function

```
void UDMMaterialValueRenderTarget::SetClearColor(const FLinearColor & InClearColor)
```

AST · строки 83–93

```
85 Если (InClearColor == ClearColor)
87   Завершает вызов без значения
90 Записывает в ClearColor значение InClearColor
92 Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875972"></a>

## UDMMaterialValueRenderTarget::GetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 95 · function

```
UDMRenderTargetRenderer * UDMMaterialValueRenderTarget::GetRenderer() const
```

AST · строки 95–98

```
97 Возвращает Renderer
```

<a id="sym-875973"></a>

## UDMMaterialValueRenderTarget::SetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 100 · function

```
void UDMMaterialValueRenderTarget::SetRenderer(UDMRenderTargetRenderer * InRenderer)
```

AST · строки 100–122

```
102 Если (Renderer == InRenderer)
104   Завершает вызов без значения
107 Ветка препроцессора — #if WITH_EDITOR
108   Если (Renderer)
110     Вызывает Renderer->SetComponentState(EDMComponentLifetimeState::Removed)
114 Записывает в Renderer значение InRenderer
116 Ветка препроцессора — #if WITH_EDITOR
117   Если (IsComponentAdded())
119     Вызывает Renderer->SetComponentState(EDMComponentLifetimeState::Added)
```

<a id="sym-875974"></a>

## UDMMaterialValueRenderTarget::EnsureRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 124 · function

```
void UDMMaterialValueRenderTarget::EnsureRenderTarget(bool bInAsync)
```

AST · строки 124–139

```
126 Если (IsValid(GetRenderTarget()))
128   Завершает вызов без значения
131 Если (bInAsync)
133   Вызывает AsyncCreateRenderTarget()
135 Иначе
137   Вызывает CreateRenderTarget()
```

<a id="sym-875975"></a>

## UDMMaterialValueRenderTarget::FlushCreateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 141 · function

```
void UDMMaterialValueRenderTarget::FlushCreateRenderTarget()
```

AST · строки 141–147

```
143 Если (EndOfFrameDelegateHandle.IsValid() || !IsValid(GetRenderTarget()))
145   Вызывает CreateRenderTarget()
```

<a id="sym-875976"></a>

## UDMMaterialValueRenderTarget::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 149 · function

```
void UDMMaterialValueRenderTarget::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 149–166

```
151 Если (!FDMUpdateGuard::CanUpdate())
153   Завершает вызов без значения
156 Вызывает Super::Update(InSource, InUpdateType)
158 Если (!IsValid(GetRenderTarget()))
160   Вызывает AsyncCreateRenderTarget()
162 Иначе
164   Вызывает UpdateRenderTarget()
```

<a id="sym-875977"></a>

## UDMMaterialValueRenderTarget::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 169 · function

```
void UDMMaterialValueRenderTarget::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 169–178

```
174 Объявляет — UDMMaterialValueRenderTarget* OtherRenderTarget = CastChecked<UDMMaterialValueRenderTarget>(InOther);
175 Вызывает OtherRenderTarget->SetTextureSize(TextureSize)
176 Вызывает OtherRenderTarget->SetTextureFormat(TextureFormat)
177 Вызывает OtherRenderTarget->SetClearColor(ClearColor)
```

<a id="sym-875978"></a>

## UDMMaterialValueRenderTarget::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 180 · function

```
UDMMaterialValueDynamic * UDMMaterialValueRenderTarget::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 180–183

```
182 Возвращает UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueRenderTargetDynamic>(InMaterialModelDynamic, this)
```

<a id="sym-875979"></a>

## UDMMaterialValueRenderTarget::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 185 · function

```
FString UDMMaterialValueRenderTarget::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "RenderTarget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает TEXT("RenderTarget")
```

<a id="sym-875980"></a>

## UDMMaterialValueRenderTarget::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 190 · function

```
FText UDMMaterialValueRenderTarget::GetComponentDescription() const
```

AST · строки 190–198

```
192 Если (IsValid(Renderer))
194   Возвращает Renderer->GetComponentDescription()
197 Возвращает LOCTEXT("RenderTarget", "Render Target")
```

<a id="sym-875981"></a>

## UDMMaterialValueRenderTarget::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 200 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueRenderTarget::JsonSerialize() const
```

AST · строки 200–208

```
202 Возвращает FDMJsonUtils::Serialize({ {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, TextureSize)), FDMJsonUtils::Serialize(TextureSize)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, TextureFormat)), FDMJsonUtils::Serialize<ETextureRenderTargetFormat>(TextureFormat)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, ClearColor)), FDMJsonUtils::Serialize(ClearColor)}, {FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Renderer)), FDMJsonUtils::Serialize(Renderer.Get())} })
```

<a id="sym-875982"></a>

## UDMMaterialValueRenderTarget::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 210 · function

```
bool UDMMaterialValueRenderTarget::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 210–275

```
212 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
214 Если (!FDMJsonUtils::Deserialize(InJsonValue, Data))
216   Возвращает false
219 Объявляет — bool bSuccess = false;
221 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, TextureSize))))
223   Объявляет — FIntPoint TextureSizeJson = FIntPoint::ZeroValue;
225   Если (FDMJsonUtils::Deserialize(*JsonValue, TextureSizeJson))
227     Объявляет — const FDMUpdateGuard Guard;
228     Вызывает SetTextureSize(TextureSizeJson)
229     Записывает в bSuccess значение true
233 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, TextureFormat))))
235   Объявляет — ETextureRenderTargetFormat TextureFormatJson = RTF_RGBA16f;
237   Если (FDMJsonUtils::Deserialize(*JsonValue, TextureFormatJson))
239     Объявляет — const FDMUpdateGuard Guard;
240     Вызывает SetTextureFormat(TextureFormatJson)
241     Записывает в bSuccess значение true
245 Если (const TSharedPtr<FJsonValue>* JsonClearColor = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, ClearColor))))
247   Объявляет — FLinearColor ClearColorJson = FLinearColor::Black;
249   Если (FDMJsonUtils::Deserialize(*JsonClearColor, ClearColorJson))
251     Объявляет — const FDMUpdateGuard Guard;
252     Вызывает SetClearColor(ClearColorJson)
253     Записывает в bSuccess значение true
257 Если (const TSharedPtr<FJsonValue>* JsonRenderer = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(ThisClass, Renderer))))
259   Объявляет — UDMRenderTargetRenderer* RendererJson;
261   Если (FDMJsonUtils::Deserialize(*JsonRenderer, RendererJson, this))
263     Объявляет — const FDMUpdateGuard Guard;
264     Вызывает SetRenderer(RendererJson)
265     Записывает в bSuccess значение true
269 Если (bSuccess)
271   Вызывает OnValueChanged(EDMUpdateType::Structure | EDMUpdateType::AllowParentUpdate)
274 Возвращает bSuccess
```

<a id="sym-875983"></a>

## UDMMaterialValueRenderTarget::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 277 · function

```
void UDMMaterialValueRenderTarget::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 277–288

```
279 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
281 Если (IsValid(Renderer))
283   Вызывает Renderer->PostEditorDuplicate(InMaterialModel, this)
287 Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875984"></a>

## UDMMaterialValueRenderTarget::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 290 · function

```
void UDMMaterialValueRenderTarget::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 290–303

```
292 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
294 Объявляет — static const FName TextureSizeName = GET_MEMBER_NAME_CHECKED(UDMMaterialValueRenderTarget, TextureSize);
295 Объявляет — static const FName ClearColorName = GET_MEMBER_NAME_CHECKED(UDMMaterialValueRenderTarget, ClearColor);
297 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
299 Если (MemberName == TextureSizeName || MemberName == ClearColorName)
301   Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875985"></a>

## UDMMaterialValueRenderTarget::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 306 · function

```
void UDMMaterialValueRenderTarget::PostLoad()
```

AST · строки 306–314

```
308 Вызывает Super::PostLoad()
310 Если (!IsValid(GetRenderTarget()))
312   Вызывает CreateRenderTarget()
```

<a id="sym-875986"></a>

## UDMMaterialValueRenderTarget::AsyncCreateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 316 · function

```
void UDMMaterialValueRenderTarget::AsyncCreateRenderTarget()
```

AST · строки 316–322

```
318 Если (!EndOfFrameDelegateHandle.IsValid())
320   Записывает в EndOfFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddUObject(this, &UDMMaterialValueRenderTarget::CreateRenderTarget)
```

<a id="sym-875987"></a>

## UDMMaterialValueRenderTarget::CreateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 324 · function

```
void UDMMaterialValueRenderTarget::CreateRenderTarget()
```

AST · строки 324–345

```
326 Если (EndOfFrameDelegateHandle.IsValid())
328   Вызывает FCoreDelegates::OnEndFrame.Remove(EndOfFrameDelegateHandle)
329   Вызывает EndOfFrameDelegateHandle.Reset()
332 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>(this, NAME_None, EObjectFlags::RF_Transactional | EObjectFlags::RF_DuplicateTransient | EObjectFlags::RF_TextExportTransient );
336 Вызывает check(RenderTarget)
337 Записывает в RenderTarget->RenderTargetFormat значение TextureFormat
338 Записывает в RenderTarget->ClearColor значение ClearColor
339 Записывает в RenderTarget->bAutoGenerateMips значение false
340 Записывает в RenderTarget->bCanCreateUAV значение false
341 Вызывает RenderTarget->InitAutoFormat(TextureSize.X, TextureSize.Y)
342 Вызывает RenderTarget->UpdateResourceImmediate(true)
344 Вызывает SetValue(RenderTarget)
```

<a id="sym-875988"></a>

## UDMMaterialValueRenderTarget::UpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 347 · function

```
void UDMMaterialValueRenderTarget::UpdateRenderTarget()
```

AST · строки 347–360

```
349 Если (Renderer)
351   Если (UTextureRenderTarget2D* RenderTarget = GetRenderTarget())
353     Вызывает Renderer->UpdateRenderTarget()
355   Иначе
357     Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875989"></a>

## UDMMaterialValueRenderTarget::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 362 · function

```
UDMMaterialComponent * UDMMaterialValueRenderTarget::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

AST · строки 362–370

```
364 Если (InPathSegment.GetToken() == RendererPathToken)
366   Возвращает Renderer
369 Возвращает Super::GetSubComponentByPath(InPath, InPathSegment)
```

<a id="sym-875990"></a>

## UDMMaterialValueRenderTarget::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 373 · function

```
void UDMMaterialValueRenderTarget::OnComponentAdded()
```

AST · строки 373–383

```
375 Вызывает Super::OnComponentAdded()
377 Если (Renderer)
379   Вызывает Renderer->SetComponentState(EDMComponentLifetimeState::Added)
382 Вызывает AsyncCreateRenderTarget()
```

<a id="sym-875991"></a>

## UDMMaterialValueRenderTarget::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueRenderTarget.cpp, строка 385 · function

```
void UDMMaterialValueRenderTarget::OnComponentRemoved()
```

AST · строки 385–393

```
387 Вызывает Super::OnComponentRemoved()
389 Если (Renderer)
391   Вызывает Renderer->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-875992"></a>

## UE::DynamicMaterial::Private::HasAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 28 · function

```
bool UE::DynamicMaterial::Private::HasAlpha(UTexture * InTexture)
```

AST · строки 28–60

```
30 Если (!IsValid(InTexture))
32   Возвращает false
35 Если (InTexture->CompressionNoAlpha)
37   Возвращает false
40 Объявляет — EPixelFormatChannelFlags ValidTextureChannels = EPixelFormatChannelFlags::None;
42 Если (UTexture2D* Texture2D = Cast<UTexture2D>(InTexture))
44   Записывает в ValidTextureChannels значение GetPixelFormatValidChannels(Texture2D->GetPixelFormat())
46 Иначе
46   Если (UTextureCube* TextureCube = Cast<UTextureCube>(InTexture))
48     Записывает в ValidTextureChannels значение GetPixelFormatValidChannels(TextureCube->GetPixelFormat())
50   Иначе
50     Если (UVolumeTexture* VolumeTexture = Cast<UVolumeTexture>(InTexture))
52       Записывает в ValidTextureChannels значение GetPixelFormatValidChannels(VolumeTexture->GetPixelFormat())
54     Иначе
56       Возвращает false
59 Возвращает EnumHasAnyFlags(ValidTextureChannels, EPixelFormatChannelFlags::A)
```

<a id="sym-875993"></a>

## UDMMaterialValueTexture::UDMMaterialValueTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 66 · function

```
UDMMaterialValueTexture::UDMMaterialValueTexture()
```

AST · строки 66–74

```
67 Инициализирует — : UDMMaterialValue(EDMValueType::VT_Texture) , Value(nullptr) #if WITH_EDITORONLY_DATA , DefaultValue(nullptr) , OldValue(nullptr)
73 Пустое тело функции.
```

<a id="sym-875994"></a>

## UDMMaterialValueTexture::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 77 · function

```
void UDMMaterialValueTexture::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

AST · строки 77–99

```
79 Если (!IsComponentValid())
81   Завершает вызов без значения
84 Если (InBuildState->HasValue(this))
86   Завершает вызов без значения
89 Объявляет — UMaterialExpressionTextureObjectParameter* NewExpression = InBuildState->GetBuildUtils().CreateExpressionParameter<UMaterialExpressionTextureObjectParameter>( GetMaterialParameterName(), GetParameterGroup(), UE_DM_NodeComment_Default, Value );
96 Вызывает check(NewExpression)
98 Вызывает InBuildState->AddValueExpressions(this, {NewExpression})
```

<a id="sym-875995"></a>

## UDMMaterialValueTexture::CreateMaterialValueTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 101 · function

```
UDMMaterialValueTexture * UDMMaterialValueTexture::CreateMaterialValueTexture(UObject * InOuter,UTexture * InTexture)
```

AST · строки 101–108

```
103 Вызывает check(InTexture)
105 Объявляет — UDMMaterialValueTexture* TextureValue = NewObject<UDMMaterialValueTexture>(InOuter, NAME_None, RF_Transactional);
106 Вызывает TextureValue->SetValue(InTexture)
107 Возвращает TextureValue
```

<a id="sym-875996"></a>

## UDMMaterialValueTexture::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 110 · function

```
void UDMMaterialValueTexture::PreEditChange(FProperty * InPropertyAboutToChange)
```

AST · строки 110–123

```
112 Вызывает Super::PreEditChange(InPropertyAboutToChange)
114 Если (!IsComponentValid())
116   Завершает вызов без значения
119 Если (InPropertyAboutToChange->GetFName() == ValueName)
121   Записывает в OldValue значение GetValue()
```

<a id="sym-875997"></a>

## UDMMaterialValueTexture::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 125 · function

```
bool UDMMaterialValueTexture::IsDefaultValue() const
```

Результат определяет оператор == для левого операнда Value и правого операнда DefaultValue.

AST · строки 125–128

```
127 Возвращает Value == DefaultValue
```

<a id="sym-875998"></a>

## UDMMaterialValueTexture::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 130 · function

```
void UDMMaterialValueTexture::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 130–151

```
133 Вызывает Super::Super::PostEditChangeProperty(InPropertyChangedEvent)
135 Если (!IsComponentValid())
137   Завершает вызов без значения
140 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
142 Если (MemberPropertyName.IsNone())
144   Завершает вызов без значения
147 Если (MemberPropertyName == ValueName)
149   Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-875999"></a>

## UDMMaterialValueTexture::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 154 · function

```
void UDMMaterialValueTexture::PostLoad()
```

AST · строки 154–159

```
156 Вызывает Super::PostLoad()
158 Записывает в Type значение EDMValueType::VT_Texture
```

<a id="sym-876000"></a>

## UDMMaterialValueTexture::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 161 · function

```
void UDMMaterialValueTexture::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 161–165

```
163 Объявляет — UDMMaterialValueTexture* OtherValue = CastChecked<UDMMaterialValueTexture>(InOther);
164 Вызывает OtherValue->SetValue(GetValue())
```

