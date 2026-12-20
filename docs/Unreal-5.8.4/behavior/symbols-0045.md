# Записи 44001–45000

[По модулям](README.md) · [Предыдущий том](symbols-0044.md) · [Следующий том](symbols-0046.md)

<a id="sym-44001"></a>

## FControlRigIOMapping::SetIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 91 · prototype

```
UE_API void FControlRigIOMapping::SetIOMapping(bool bInput,const FName & SourceProperty,const FName & TargetCurve)
```

[Разбор связанной реализации](symbols-0044.md#sym-43600)

<a id="sym-44002"></a>

## FControlRigIOMapping::GetIOMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 92 · prototype

```
UE_API FName FControlRigIOMapping::GetIOMapping(bool bInput,const FName & SourceProperty) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43602)

<a id="sym-44003"></a>

## FControlRigIOMapping::SetIgnoreVariablesWithNoMemory

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 94 · function

```
void FControlRigIOMapping::SetIgnoreVariablesWithNoMemory(bool bIgnore)
```

Выполняет присваивание bIgnoreVariablesWithNoMemory из bIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в bIgnoreVariablesWithNoMemory значение bIgnore
```

<a id="sym-44004"></a>

## FControlRigIOMapping::GetVariables

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 112 · prototype

```
UE_API void FControlRigIOMapping::GetVariables(const FControlRigAssetStrongReference & TargetSource,bool bInput,bool bIgnoreVariablesWithNoMemory,TMap<FName,FRigVMExternalVariable> & OutParameters)
```

[Разбор связанной реализации](symbols-0044.md#sym-43615)

Комментарий исходника

```
property related things
```

<a id="sym-44005"></a>

## FControlRigIOMapping::IsPropertyExposeEnabled

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 118 · prototype

```
UE_API bool FControlRigIOMapping::IsPropertyExposeEnabled(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43606)

Комментарий исходника

```
pin option related
```

<a id="sym-44006"></a>

## FControlRigIOMapping::IsPropertyExposed

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 119 · prototype

```
UE_API ECheckBoxState FControlRigIOMapping::IsPropertyExposed(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43608)

<a id="sym-44007"></a>

## FControlRigIOMapping::OnPropertyExposeCheckboxChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 120 · prototype

```
UE_API void FControlRigIOMapping::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

[Разбор связанной реализации](symbols-0044.md#sym-43610)

<a id="sym-44008"></a>

## FControlRigIOMapping::OnVariableMappingChanged

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 124 · prototype

```
UE_API void FControlRigIOMapping::OnVariableMappingChanged(const FName & PathName,const FName & Curve,bool bInput)
```

[Разбор связанной реализации](symbols-0044.md#sym-43616)

Комментарий исходника

```
SRigVMVariableMappingWidget related
```

<a id="sym-44009"></a>

## FControlRigIOMapping::GetVariableMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 125 · prototype

```
UE_API FName FControlRigIOMapping::GetVariableMapping(const FName & PathName,bool bInput)
```

[Разбор связанной реализации](symbols-0044.md#sym-43617)

<a id="sym-44010"></a>

## FControlRigIOMapping::GetAvailableMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 126 · prototype

```
UE_API void FControlRigIOMapping::GetAvailableMapping(const FName & PathName,TArray<FName> & OutArray,bool bInput)
```

[Разбор связанной реализации](symbols-0044.md#sym-43618)

<a id="sym-44011"></a>

## FControlRigIOMapping::CreateVariableMapping

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 127 · prototype

```
UE_API void FControlRigIOMapping::CreateVariableMapping(const FString & FilteredText,TArray<TSharedPtr<FRigVMVariableMappingInfo>> & OutArray,bool bInput)
```

[Разбор связанной реализации](symbols-0044.md#sym-43619)

<a id="sym-44012"></a>

## FControlRigIOMapping::IsAvailableToMapToCurve

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 130 · prototype

```
UE_API bool FControlRigIOMapping::IsAvailableToMapToCurve(const FName & PropertyName,bool bInput) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43605)

<a id="sym-44013"></a>

## FControlRigIOMapping::FindControlElement

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 131 · prototype

```
UE_API const FControlsInfo * FControlRigIOMapping::FindControlElement(const FName & InControlName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-44014"></a>

## FControlRigIOMapping::GetTargetClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 134 · prototype

```
UE_API const UClass * FControlRigIOMapping::GetTargetClass() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43620)

<a id="sym-44015"></a>

## FControlRigIOMapping::GetTargetAssetReference

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 135 · prototype

```
UE_API FControlRigAssetStrongReference FControlRigIOMapping::GetTargetAssetReference() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43621)

<a id="sym-44016"></a>

## FControlRigIOMapping::GetTargetSkeleton

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigIOMapping.h, строка 136 · prototype

```
UE_API USkeleton * FControlRigIOMapping::GetTargetSkeleton() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43622)

<a id="sym-44017"></a>

## UControlRigSchema::GetEdGraphSchemaClass

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigSchema.h, строка 18 · function

```
UClass * UControlRigSchema::GetEdGraphSchemaClass() const
```

Возвращает результат UControlRigGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UControlRigGraphSchema::StaticClass()
```

<a id="sym-44018"></a>

## UControlRigSchema::ShouldUnfoldStruct

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigSchema.h, строка 23 · prototype

```
UE_API bool UControlRigSchema::ShouldUnfoldStruct(URigVMController * InController,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43624)

<a id="sym-44019"></a>

## UControlRigSchema::SupportsUnitFunction_NoLock

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigSchema.h, строка 25 · prototype

```
UE_API bool UControlRigSchema::SupportsUnitFunction_NoLock(URigVMController * InController,const FRigVMFunction * InUnitFunction,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43625)

<a id="sym-44020"></a>

## FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/ControlRigVisualGraphUtils.h, строка 13 · prototype

```
UE_API FString FControlRigVisualGraphUtils::DumpRigHierarchyToDotGraph(URigHierarchy * InHierarchy,const FName & InEventName=NAME_None)
```

[Разбор связанной реализации](symbols-0044.md#sym-43627)

<a id="sym-44021"></a>

## UControlRigGraph::UControlRigGraph

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 29 · prototype

```
UE_API UControlRigGraph::UControlRigGraph()
```

[Разбор связанной реализации](symbols-0044.md#sym-43633)

<a id="sym-44022"></a>

## UControlRigGraph::InitializeFromAsset

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 32 · prototype

```
UE_API void UControlRigGraph::InitializeFromAsset(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0044.md#sym-43634)

Комментарий исходника

```
Set up this graph
```

<a id="sym-44023"></a>

## UControlRigGraph::HandleModifiedEvent_Internal

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 34 · prototype

```
UE_API bool UControlRigGraph::HandleModifiedEvent_Internal(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0044.md#sym-43645)

<a id="sym-44024"></a>

## UControlRigGraph::GetBoneNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 38 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetBoneNameList(URigVMPin * InPin=nullptr) const
```

Возвращает результат GetElementNameList с аргументами ERigElementType::Bone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetElementNameList(ERigElementType::Bone)
```

<a id="sym-44025"></a>

## UControlRigGraph::GetControlNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 42 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetControlNameList(URigVMPin * InPin=nullptr) const
```

Возвращает результат GetElementNameList с аргументами ERigElementType::Control. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetElementNameList(ERigElementType::Control)
```

<a id="sym-44026"></a>

## UControlRigGraph::GetControlNameListWithoutAnimationChannels

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 46 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetControlNameListWithoutAnimationChannels(URigVMPin * InPin=nullptr) const
```

Применяет унарный оператор & к ControlNameListWithoutAnimationChannels и возвращает результат.

AST · строки 46–49

```
48 Возвращает &ControlNameListWithoutAnimationChannels
```

<a id="sym-44027"></a>

## UControlRigGraph::GetNullNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 50 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetNullNameList(URigVMPin * InPin=nullptr) const
```

Возвращает результат GetElementNameList с аргументами ERigElementType::Null. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetElementNameList(ERigElementType::Null)
```

<a id="sym-44028"></a>

## UControlRigGraph::GetCurveNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 54 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetCurveNameList(URigVMPin * InPin=nullptr) const
```

Возвращает результат GetElementNameList с аргументами ERigElementType::Curve. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает GetElementNameList(ERigElementType::Curve)
```

<a id="sym-44029"></a>

## UControlRigGraph::GetConnectorNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 58 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetConnectorNameList(URigVMPin * InPin=nullptr) const
```

Возвращает результат GetElementNameList с аргументами ERigElementType::Connector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetElementNameList(ERigElementType::Connector)
```

<a id="sym-44030"></a>

## UControlRigGraph::GetSocketNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 62 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetSocketNameList(URigVMPin * InPin=nullptr) const
```

Возвращает результат GetElementNameList с аргументами ERigElementType::Socket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetElementNameList(ERigElementType::Socket)
```

<a id="sym-44031"></a>

## UControlRigGraph::GetNameListForWidget

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 67 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetNameListForWidget(const FString & InWidgetName) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43635)

<a id="sym-44032"></a>

## UControlRigGraph::CacheNameLists

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 69 · prototype

```
UE_API void UControlRigGraph::CacheNameLists(URigHierarchy * InHierarchy,const FRigVMDrawContainer * DrawContainer,TArray<TSoftObjectPtr<UControlRigShapeLibrary>> ShapeLibraries)
```

[Разбор связанной реализации](symbols-0044.md#sym-43636)

<a id="sym-44033"></a>

## UControlRigGraph::GetElementNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 70 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetElementNameList(ERigElementType InElementType=ERigElementType::Bone) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43638)

<a id="sym-44034"></a>

## UControlRigGraph::GetElementNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 71 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetElementNameList(URigVMPin * InPin=nullptr) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43639)

<a id="sym-44035"></a>

## UControlRigGraph::GetSelectedElementsNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 72 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> UControlRigGraph::GetSelectedElementsNameList() const
```

[Разбор связанной реализации](symbols-0044.md#sym-43640)

<a id="sym-44036"></a>

## UControlRigGraph::GetDrawingNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 73 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetDrawingNameList(URigVMPin * InPin=nullptr) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43641)

<a id="sym-44037"></a>

## UControlRigGraph::GetShapeNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 74 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * UControlRigGraph::GetShapeNameList(URigVMPin * InPin=nullptr) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43642)

<a id="sym-44038"></a>

## UControlRigGraph::HandleGetSelectedClicked

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 76 · prototype

```
UE_API FReply UControlRigGraph::HandleGetSelectedClicked(URigVMEdGraph * InEdGraph,URigVMPin * InPin,FString InDefaultValue)
```

[Разбор связанной реализации](symbols-0044.md#sym-43643)

<a id="sym-44039"></a>

## UControlRigGraph::HandleBrowseClicked

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 77 · prototype

```
UE_API FReply UControlRigGraph::HandleBrowseClicked(URigVMEdGraph * InEdGraph,URigVMPin * InPin,FString InDefaultValue)
```

[Разбор связанной реализации](symbols-0044.md#sym-43644)

<a id="sym-44040"></a>

## UControlRigGraph::IncludeElementInNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 82 · function

```
bool UControlRigGraph::IncludeElementInNameList(const T * InElement)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-44041"></a>

## UControlRigGraph::CacheNameListForHierarchy

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 88 · function

```
void UControlRigGraph::CacheNameListForHierarchy(UControlRig * InControlRig,URigHierarchy * InHierarchy,TArray<TSharedPtr<FRigVMStringWithTag>> & OutNameList,bool bFilter=true)
```

AST · строки 88–135

```
90 Объявляет — TArray<FRigVMStringWithTag> Names;
91 Объявляет — UE::TScopeLock Lock(InHierarchy->ElementsLock);
92 Перебор — for (auto Element : *InHierarchy)
94   Если (Element->IsA<T>())
96     Если (!bFilter || IncludeElementInNameList<T>(Cast<T>(Element)))
98       Объявляет — static const FLinearColor Color(FLinearColor(0.0, 112.f/255.f, 224.f/255.f));
99       Объявляет — FRigVMStringTag Tag;
101       Если (InControlRig)
103         Если (const FRigElementKey* SourceKey = InControlRig->GetElementKeyRedirector().FindReverse(Element->GetKey()))
105           Записывает в Tag значение FRigVMStringTag(Element->GetKey().Name, Color)
106           Вызывает Names.Emplace(SourceKey->Name.ToString(), Tag)
107           Переходит к следующей итерации — continue;
111         Если (Element->GetType() == ERigElementType::Connector)
113           Если (const FRigElementKeyRedirector::FCachedKeyArray* Cache = InControlRig->GetElementKeyRedirector().Find(Element->GetKey()))
115             Если (!Cache->IsEmpty())
117               Записывает в Tag значение FRigVMStringTag((*Cache)[0].GetKey().Name, Color)
123       Вызывает Names.Emplace(Element->GetName(), Tag)
127 Вызывает Names.Sort()
129 Вызывает OutNameList.Reset()
130 Вызывает OutNameList.Add(MakeShared<FRigVMStringWithTag>(FName(NAME_None).ToString()))
131 Перебор — for (const FRigVMStringWithTag& Name : Names)
133   Вызывает OutNameList.Add(MakeShared<FRigVMStringWithTag>(Name))
```

<a id="sym-44042"></a>

## UControlRigGraph::CacheNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 138 · function

```
void UControlRigGraph::CacheNameList(const T & ElementList,TArray<TSharedPtr<FRigVMStringWithTag>> & OutNameList)
```

AST · строки 138–153

```
140 Объявляет — TArray<FString> Names;
141 Перебор — for (auto Element : ElementList)
143   Вызывает Names.Add(Element.Name.ToString())
145 Вызывает Names.Sort()
147 Вызывает OutNameList.Reset()
148 Вызывает OutNameList.Add(MakeShared<FRigVMStringWithTag>(FName(NAME_None).ToString()))
149 Перебор — for (const FString& Name : Names)
151   Вызывает OutNameList.Add(MakeShared<FRigVMStringWithTag>(Name))
```

<a id="sym-44043"></a>

## UControlRigGraph::IncludeElementInNameList

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraph.h, строка 171 · function

```
bool UControlRigGraph::IncludeElementInNameList(const FRigControlElement * InElement)
```

Границы Ctags · строки 171–174

```
173 Возвращает !InElement->IsAnimationChannel()
```

<a id="sym-44044"></a>

## UControlRigGraphNode::UControlRigGraphNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphNode.h, строка 44 · prototype

```
UE_API UControlRigGraphNode::UControlRigGraphNode()
```

[Разбор связанной реализации](symbols-0044.md#sym-43647)

<a id="sym-44045"></a>

## UControlRigGraphNode::AddPinSearchMetaDataInfo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphNode.h, строка 48 · prototype

```
UE_API void UControlRigGraphNode::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43648)

<a id="sym-44046"></a>

## UControlRigGraphNode::AddRigVMPinSearchMetaDataInfo

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphNode.h, строка 50 · prototype

```
UE_API void UControlRigGraphNode::AddRigVMPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<UBlueprintExtension::FSearchTagDataPair> & OutTaggedMetaData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-44047"></a>

## UControlRigGraphSchema::UControlRigGraphSchema

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphSchema.h, строка 31 · prototype

```
UE_API UControlRigGraphSchema::UControlRigGraphSchema()
```

[Разбор связанной реализации](symbols-0044.md#sym-43649)

<a id="sym-44048"></a>

## UControlRigGraphSchema::GetPinTypeColor

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphSchema.h, строка 34 · prototype

```
UE_API FLinearColor UControlRigGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43650)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-44049"></a>

## UControlRigGraphSchema::GetRootGraphName

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphSchema.h, строка 37 · function

```
const FLazyName & UControlRigGraphSchema::GetRootGraphName() const
```

Границы Ctags · строки 37–37

```
37 Возвращает GraphName_ControlRig
```

<a id="sym-44050"></a>

## UControlRigGraphSchema::IsRigVMDefaultEvent

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphSchema.h, строка 38 · prototype

```
UE_API bool UControlRigGraphSchema::IsRigVMDefaultEvent(const FName & InEventName) const
```

[Разбор связанной реализации](symbols-0044.md#sym-43651)

<a id="sym-44051"></a>

## UControlRigGraphSchema::SupportsPreviewFromHereOnNode

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/Public/Graph/ControlRigGraphSchema.h, строка 39 · function

```
bool UControlRigGraphSchema::SupportsPreviewFromHereOnNode(const UEdGraphNode * InNode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-44052"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 17 · function

```
void UE::ControlRigEditor::FAnimDetailsFilter::Update(const FText & FilterText,const TArray<TObjectPtr<UAnimDetailsProxyBase>> & Proxies)
```

AST · строки 17–53

```
19 Объявляет — TArray<FString> NewSearchFragments;
21 Объявляет — constexpr bool bCullEmpty = true;
22 Вызывает FilterText.ToString().ParseIntoArrayWS(NewSearchFragments, TEXT(","), bCullEmpty)
24 Объявляет — TArray<FAnimDetailsFilteredProperty> NewFilteredProperties;
25 Перебор — for (UAnimDetailsProxyBase* Proxy : Proxies)
27   Если (!Proxy)
29     Переходит к следующей итерации — continue;
32   Объявляет — const TArray<FName> PropertyNames = Proxy->GetPropertyNames();
33   Перебор — for (const FName& PropertyName : PropertyNames)
35     Объявляет — const TOptional<FAnimDetailsFilteredProperty> FilteredProperty = FAnimDetailsFilteredProperty::TryCreate(NewSearchFragments, Proxy, PropertyName);
37     Если (FilteredProperty.IsSet())
39       Вызывает NewFilteredProperties.Add(FilteredProperty.GetValue())
45 Если (SearchFragments != NewSearchFragments || FilteredProperties != NewFilteredProperties)
48   Записывает в SearchFragments значение NewSearchFragments
49   Записывает в FilteredProperties значение NewFilteredProperties
51   Вызывает OnFilterChangedDelegate.Broadcast()
```

<a id="sym-44053"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::GetFilteredProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 55 · function

```
TArray<UAnimDetailsProxyBase * > UE::ControlRigEditor::FAnimDetailsFilter::GetFilteredProxies() const
```

AST · строки 55–69

```
57 Объявляет — TArray<UAnimDetailsProxyBase*> Result;
59 Перебор — for (const FAnimDetailsFilteredProperty& FilteredProperty : FilteredProperties)
61   Объявляет — UAnimDetailsProxyBase* Proxy = FilteredProperty.WeakProxy.Get();
62   Если (Proxy)
64     Вызывает Result.AddUnique(Proxy)
68 Возвращает Result
```

<a id="sym-44054"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 71 · function

```
bool UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty(const UAnimDetailsProxyBase & Proxy,const FName & PropertyName) const
```

AST · строки 71–81

```
73 Возвращает Algo::AnyOf(FilteredProperties, [&Proxy, &PropertyName](const FAnimDetailsFilteredProperty& FilteredProperty) { return FilteredProperty.WeakProxy.IsValid() && FilteredProperty.WeakProxy == &Proxy && FilteredProperty.PropertyName == PropertyName; })
```

<a id="sym-44055"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty::__anond8c966560102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 75 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty::__anond8c966560102(const FAnimDetailsFilteredProperty& FilteredProperty)
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — [&Proxy, &PropertyName]
76 Возвращает FilteredProperty.WeakProxy.IsValid() && FilteredProperty.WeakProxy == &Proxy && FilteredProperty.PropertyName == PropertyName
```

<a id="sym-44056"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 83 · function

```
bool UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty(const TSharedRef<IPropertyHandle> & PropertyHandle) const
```

AST · строки 83–105

```
85 Объявляет — TArray<UObject*> OuterObjects;
86 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
88 Возвращает OuterObjects.ContainsByPredicate( [&PropertyHandle, this](const UObject* ProxyObject) { if (!ProxyObject) { return false; } return Algo::AnyOf(FilteredProperties, [&PropertyHandle, &ProxyObject](const FAnimDetailsFilteredProperty& FilteredProperty) { return FilteredProperty.WeakProxy.IsValid() && FilteredProperty.WeakProxy == ProxyObject && FilteredProperty.PropertyName == PropertyHandle->GetProperty()->GetFName(); }); })
```

<a id="sym-44057"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty::__anond8c966560202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 90 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty::__anond8c966560202(const UObject* ProxyObject)
```

Лямбда AST · строки 90–104

```
89 Захват лямбды — [&PropertyHandle, this]
91 Если (!ProxyObject)
93   Возвращает false
96 Возвращает Algo::AnyOf(FilteredProperties, [&PropertyHandle, &ProxyObject](const FAnimDetailsFilteredProperty& FilteredProperty) { return FilteredProperty.WeakProxy.IsValid() && FilteredProperty.WeakProxy == ProxyObject && FilteredProperty.PropertyName == PropertyHandle->GetProperty()->GetFName(); })
```

<a id="sym-44058"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty::__anond8c966560202::__anond8c966560302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 98 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty::__anond8c966560202::__anond8c966560302(const FAnimDetailsFilteredProperty& FilteredProperty)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [&PropertyHandle, &ProxyObject]
99 Возвращает FilteredProperty.WeakProxy.IsValid() && FilteredProperty.WeakProxy == ProxyObject && FilteredProperty.PropertyName == PropertyHandle->GetProperty()->GetFName()
```

<a id="sym-44059"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsStructProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 107 · function

```
bool UE::ControlRigEditor::FAnimDetailsFilter::ContainsStructProperty(const TSharedRef<IPropertyHandle> & StructPropertyHandle) const
```

AST · строки 107–129

```
109 Объявляет — uint32 NumChildren;
110 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
114 Если (NumChildren == 1)
116   Возвращает true
120 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
122   Если (ContainsProperty(StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef()))
124     Возвращает true
128 Возвращает false
```

<a id="sym-44060"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 131 · function

```
bool UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::operator ==(const FAnimDetailsFilteredProperty & Other) const
```

Границы Ctags · строки 131–136

```
133 Возвращает PropertyName == Other.PropertyName && WeakProxy == Other.WeakProxy
```

<a id="sym-44061"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 138 · function

```
TOptional<FAnimDetailsFilter::FAnimDetailsFilteredProperty> UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate(const TArray<FString> & SearchFragments,UAnimDetailsProxyBase * InProxy,const FName & InPropertyName)
```

Границы Ctags · строки 138–203

```
143 Если (!InProxy)
145   Возвращает TOptional<FAnimDetailsFilteredProperty>()
148 Объявляет — bool bInFilter = SearchFragments.IsEmpty();
149 Если (bInFilter)
151   Возвращает FAnimDetailsFilteredProperty(InProxy, InPropertyName)
155 Объявляет — const FString ProxyDisplayName = InProxy->GetDisplayNameText().ToString();
156 Записывает в bInFilter значение Algo::AllOf(SearchFragments, [&ProxyDisplayName](const FString& SearchFragment) { return ProxyDisplayName.Contains(SearchFragment); })
162 Если (bInFilter)
164   Возвращает FAnimDetailsFilteredProperty(InProxy, InPropertyName)
167 Объявляет — TOptional<FText> OptionalStructDisplayNameText;
168 Объявляет — FText PropertyDisplayNameText;
169 Вызывает InProxy->GetLocalizedPropertyName(InPropertyName, PropertyDisplayNameText, OptionalStructDisplayNameText)
172 Если (OptionalStructDisplayNameText.IsSet())
174   Объявляет — const FString StructDisplayName = OptionalStructDisplayNameText.GetValue().ToString();
176   Записывает в bInFilter значение Algo::AllOf(SearchFragments, [&StructDisplayName](const FString& SearchFragment) { return StructDisplayName.Contains(SearchFragment); })
182   Если (bInFilter)
184     Возвращает FAnimDetailsFilteredProperty(InProxy, InPropertyName)
189 Объявляет — const FString PropertyDisplayName = PropertyDisplayNameText.ToString();
191 Записывает в bInFilter значение Algo::AllOf(SearchFragments, [&PropertyDisplayName](const FString& SearchFragment) { return PropertyDisplayName.Contains(SearchFragment); })
197 Если (bInFilter)
199   Возвращает FAnimDetailsFilteredProperty(InProxy, InPropertyName)
202 Возвращает TOptional<FAnimDetailsFilteredProperty>()
```

<a id="sym-44062"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate::__anond8c966560402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 158 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate::__anond8c966560402(const FString& SearchFragment)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [&ProxyDisplayName]
159 Возвращает ProxyDisplayName.Contains(SearchFragment)
```

<a id="sym-44063"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate::__anond8c966560502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 178 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate::__anond8c966560502(const FString& SearchFragment)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [&StructDisplayName]
179 Возвращает StructDisplayName.Contains(SearchFragment)
```

<a id="sym-44064"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate::__anond8c966560602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 193 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate::__anond8c966560602(const FString& SearchFragment)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&PropertyDisplayName]
194 Возвращает PropertyDisplayName.Contains(SearchFragment)
```

<a id="sym-44065"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::FAnimDetailsFilteredProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.cpp, строка 205 · function

```
UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::FAnimDetailsFilteredProperty(UAnimDetailsProxyBase * InProxy,const FName & InPropertyName)
```

Границы Ctags · строки 205–208

```
208 Пустое тело функции.
```

<a id="sym-44066"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::Update

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 19 · prototype

```
void UE::ControlRigEditor::FAnimDetailsFilter::Update(const FText & FilterText,const TArray<TObjectPtr<UAnimDetailsProxyBase>> & Proxies)
```

[Разбор связанной реализации](symbols-0045.md#sym-44052)

Комментарий исходника

```
Filters proxies given the filter text.
```

<a id="sym-44067"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::GetFilteredProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 22 · prototype

```
TArray<UAnimDetailsProxyBase * > UE::ControlRigEditor::FAnimDetailsFilter::GetFilteredProxies() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44053)

Комментарий исходника

```
Returns proxies that match the current filter
```

<a id="sym-44068"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 25 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty(const UAnimDetailsProxyBase & Proxy,const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44054)

Комментарий исходника

```
Returns true if the property is contained in the filter
```

<a id="sym-44069"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 28 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsFilter::ContainsProperty(const TSharedRef<IPropertyHandle> & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44056)

Комментарий исходника

```
Returns true if the property is contained in the filter
```

<a id="sym-44070"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::ContainsStructProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 31 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsFilter::ContainsStructProperty(const TSharedRef<IPropertyHandle> & StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44059)

Комментарий исходника

```
Returns true if the struct is contained in the filter
```

<a id="sym-44071"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::GetOnFilterChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 34 · function

```
FSimpleMulticastDelegate & UE::ControlRigEditor::FAnimDetailsFilter::GetOnFilterChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnFilterChangedDelegate
```

<a id="sym-44072"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 44 · prototype

```
TOptional<FAnimDetailsFilteredProperty> UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::TryCreate(const TArray<FString> & SearchFragments,UAnimDetailsProxyBase * InProxy,const FName & InPropertyName)
```

Комментарий исходника

```
Tries to create an instance. The returned optional is set if creation succeeded
```

<a id="sym-44073"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 49 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::operator ==(const FAnimDetailsFilteredProperty & Other) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44060)

<a id="sym-44074"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::FAnimDetailsFilteredProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 58 · prototype

```
UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::FAnimDetailsFilteredProperty()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44075"></a>

## UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::FAnimDetailsFilteredProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsFilter.h, строка 59 · prototype

```
UE::ControlRigEditor::FAnimDetailsFilter::FAnimDetailsFilteredProperty::FAnimDetailsFilteredProperty(UAnimDetailsProxyBase * InProxy,const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44065)

<a id="sym-44076"></a>

## UE::ControlRigEditor::PropertyUtils::Adjust

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 25 · function

```
void UE::ControlRigEditor::PropertyUtils::Adjust(const TSharedRef<IPropertyHandle> & PropertyHandle,const ValueType Delta,const bool bInteractive)
```

AST · строки 25–54

```
27 Объявляет — TArray<FString> PerObjectValues;
28 Если (PropertyHandle->GetPerObjectValues(PerObjectValues) == FPropertyAccess::Success)
30   Цикл — for (int32 ValueIndex = 0; ValueIndex < PerObjectValues.Num(); ++ValueIndex)
32     Объявляет — ValueType OldValue;
33     Вызывает TTypeFromString<ValueType>::FromString(OldValue, *PerObjectValues[ValueIndex])
35     Объявляет — const ValueType NewValue = OldValue + Delta;
36     Записывает в PerObjectValues[ValueIndex] значение TTypeToString<ValueType>::ToSanitizedString(NewValue)
39   Вызывает PropertyHandle->NotifyPreChange()
42   Объявляет — const EPropertyValueSetFlags::Type ValueSetFlags = bInteractive ? EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable : EPropertyValueSetFlags::DefaultFlags;
46   Вызывает PropertyHandle->SetPerObjectValues(PerObjectValues, ValueSetFlags)
48   Объявляет — const EPropertyChangeType::Type ChangeType = bInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet;
52   Вызывает PropertyHandle->NotifyPostChange(ChangeType)
```

<a id="sym-44077"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 59 · function

```
FAnimDetailsMultiEditUtil & UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get()
```

Границы Ctags · строки 59–67

```
61 Если (!Instance.IsValid())
63   Записывает в Instance значение MakeUnique<FAnimDetailsMultiEditUtil>()
66 Возвращает *Instance
```

<a id="sym-44078"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Join

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 69 · function

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Join(UAnimDetailsProxyManager * ProxyManager,const TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 69–88

```
71 Если (!ProxyManager)
73   Завершает вызов без значения
76 Объявляет — TArray<TWeakPtr<IPropertyHandle>>& Properties = ProxyManagerToPropertiesMap.FindOrAdd(ProxyManager);
78 Объявляет — const bool bAlreadyJoined = Algo::AnyOf(Properties, [&PropertyHandle](const TWeakPtr<IPropertyHandle>& WeakPropertyHandle) { return PropertyHandle == WeakPropertyHandle; });
84 Если (!bAlreadyJoined)
86   Вызывает Properties.Add(PropertyHandle)
```

<a id="sym-44079"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Join::__anoncd9c423f0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 80 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Join::__anoncd9c423f0102(const TWeakPtr<IPropertyHandle>& WeakPropertyHandle)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [&PropertyHandle]
81 Возвращает PropertyHandle == WeakPropertyHandle
```

<a id="sym-44080"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Leave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 90 · function

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Leave(const TWeakPtr<IPropertyHandle> & WeakPropertyHandle)
```

AST · строки 90–128

```
92 Цикл — for (auto It = ProxyManagerToPropertiesMap.CreateIterator(); It; ++It)
95   Если (!(*It).Key.IsValid())
97     Вызывает It.RemoveCurrent()
98     Переходит к следующей итерации — continue;
101   Объявляет — TArray<TWeakPtr<IPropertyHandle>>& Properties = (*It).Value;
104   Вызывает Properties.SetNum( Algo::RemoveIf(Properties, [&WeakPropertyHandle](const TWeakPtr<IPropertyHandle>& OtherWeakProperty) { return !OtherWeakProperty.IsValid() || !OtherWeakProperty.Pin()->IsValidHandle() || OtherWeakProperty == WeakPropertyHandle; }) )
116   Если ((*It).Value.IsEmpty())
118     Вызывает It.RemoveCurrent()
119     Переходит к следующей итерации — continue;
124 Если (ProxyManagerToPropertiesMap.IsEmpty())
126   Вызывает Instance.Reset()
```

<a id="sym-44081"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Leave::__anoncd9c423f0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 107 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Leave::__anoncd9c423f0202(const TWeakPtr<IPropertyHandle>& OtherWeakProperty)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [&WeakPropertyHandle]
108 Возвращает !OtherWeakProperty.IsValid() || !OtherWeakProperty.Pin()->IsValidHandle() || OtherWeakProperty == WeakPropertyHandle
```

<a id="sym-44082"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 131 · function

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet(const UAnimDetailsProxyManager & ProxyManager,const ValueType Value,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

AST · строки 131–155

```
138 Объявляет — ValueType CurrentValue;
139 Если (InstigatorProperty->GetValue(CurrentValue) == FPropertyAccess::Success && Value == CurrentValue)
142   Завершает вызов без значения
145 Объявляет — const FScopedTransaction ScopedTransaction(LOCTEXT("MultiEditSetTransaction", "Set Property Value"));
147 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : GetPropertiesBeingEdited<ValueType>(ProxyManager, InstigatorProperty))
149   Вызывает PropertyHandle->NotifyPreChange()
151   Вызывает PropertyHandle->SetValue(Value)
153   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-44083"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 157 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet(const UAnimDetailsProxyManager & ProxyManager,const double Value,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-44084"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 158 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet(const UAnimDetailsProxyManager & ProxyManager,const int64 Value,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-44085"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 159 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet(const UAnimDetailsProxyManager & ProxyManager,const bool Value,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-44086"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 162 · function

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath(const UAnimDetailsProxyManager & ProxyManager,FString Expression,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

AST · строки 162–221

```
169 Если (Expression.IsNumeric())
171   Возвращает false
174 Объявляет — TMap<TSharedRef<IPropertyHandle>, TArray<double>> PropertyToPerObjectValuesMap;
176 Объявляет — const FBasicMathExpressionEvaluator Parser;
178 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : GetPropertiesBeingEdited<ValueType>(ProxyManager, InstigatorProperty))
180   Объявляет — TArray<double>& PerObjectValues = PropertyToPerObjectValuesMap.Add(PropertyHandle);
181   Объявляет — TArray<FString> PerObjectValueStrings;
182   Если (PropertyHandle->GetPerObjectValues(PerObjectValueStrings) == FPropertyAccess::Success)
184     Цикл — for (int32 ValueIndex = 0; ValueIndex < PerObjectValueStrings.Num(); ++ValueIndex)
186       Объявляет — ValueType OldValue;
187       Вызывает TTypeFromString<ValueType>::FromString(OldValue, *PerObjectValueStrings[ValueIndex])
189       Объявляет — const TValueOrError<double, FExpressionError> ValueOrError = Parser.Evaluate(*Expression, OldValue);
190       Если (const double* ValuePtr = ValueOrError.TryGetValue())
192         Вызывает PerObjectValues.Add(*ValuePtr)
194       Иначе
197         Возвращает false
204 Перебор — for (const TTuple<TSharedRef<IPropertyHandle>, TArray<double>>& PropertyToPerObjectValuesPair : PropertyToPerObjectValuesMap)
206   Объявляет — TArray<FString> PerObjectValueStrings;
207   Вызывает Algo::Transform(PropertyToPerObjectValuesPair.Value, PerObjectValueStrings, [](const double& Value) { return TTypeToString<ValueType>::ToSanitizedString(Value); })
213   Вызывает PropertyToPerObjectValuesPair.Key->NotifyPreChange()
215   Вызывает PropertyToPerObjectValuesPair.Key->SetPerObjectValues(PerObjectValueStrings)
217   Вызывает PropertyToPerObjectValuesPair.Key->NotifyPostChange(EPropertyChangeType::ValueSet)
220 Возвращает true
```

<a id="sym-44087"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath::__anoncd9c423f0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 209 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath::__anoncd9c423f0302(const double& Value)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — []
210 Возвращает TTypeToString<ValueType>::ToSanitizedString(Value)
```

<a id="sym-44088"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 223 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath(const UAnimDetailsProxyManager & ProxyManager,FString StringValue,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44086)

<a id="sym-44089"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 224 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath(const UAnimDetailsProxyManager & ProxyManager,FString StringValue,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44086)

<a id="sym-44090"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 227 · function

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange(const UAnimDetailsProxyManager & ProxyManager,const ValueType DesiredDelta,const TSharedRef<IPropertyHandle> & InstigatorProperty,const bool bInteractive)
```

AST · строки 227–281

```
233 Если (bInteractive && !IsInteractive())
235   Вызывает GEditor->BeginTransaction(LOCTEXT("MultiEditSetPropertyValues", "Set Property Value"))
237 Записывает в bIsInteractiveChangeOngoing значение bInteractive
239 Записывает в PropertiesBeingEditedInteractively значение GetPropertiesBeingEdited<ValueType>(ProxyManager, InstigatorProperty)
241 Объявляет — const ValueType Delta = DesiredDelta;
242 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : PropertiesBeingEditedInteractively)
244   Объявляет — const FFieldClass* PropertyClass = PropertyHandle->GetPropertyClass();
246   Если (std::is_floating_point_v<ValueType>)
248     Если (PropertyClass == FDoubleProperty::StaticClass())
250       Вызывает PropertyUtils::Adjust<double>(PropertyHandle, Delta, bInteractive)
253   Иначе
253     Если (std::is_integral_v<ValueType>)
255       Если (PropertyClass == FInt64Property::StaticClass())
257         Вызывает PropertyUtils::Adjust<int64>(PropertyHandle, Delta, bInteractive)
260     Иначе
262       Вызывает [] <bool SupportedType = false>() { static_assert(SupportedType, "Unsupported type in FAnimDetailsMultiEditUtil."); }()
269 Если (IsInteractive())
271   Записывает в AccumulatedDelta значение AccumulatedDelta.Get<ValueType>() + Delta
273 Иначе
275   Вызывает GEditor->EndTransaction()
278   Вызывает PropertiesBeingEditedInteractively.Reset()
279   Вызывает AccumulatedDelta.Set<ValueType>(0)
```

<a id="sym-44091"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 283 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange(const UAnimDetailsProxyManager & ProxyManager,double DesiredDelta,const TSharedRef<IPropertyHandle> & InstigatorProperty,bool bInteractive)
```

Реализация для этой записи пока не установлена.

<a id="sym-44092"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 284 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange(const UAnimDetailsProxyManager & ProxyManager,int64 DesiredDelta,const TSharedRef<IPropertyHandle> & InstigatorProperty,bool bInteractive)
```

Реализация для этой записи пока не установлена.

<a id="sym-44093"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 287 · function

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta(const TSharedRef<IPropertyHandle> & Property,ValueType & OutValue) const
```

AST · строки 287–296

```
289 Если (PropertiesBeingEditedInteractively.Contains(Property))
291   Записывает в OutValue значение AccumulatedDelta.Get<ValueType>()
292   Возвращает true
295 Возвращает false
```

<a id="sym-44094"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 298 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta(const TSharedRef<IPropertyHandle> & Property,double & OutValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-44095"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 299 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta(const TSharedRef<IPropertyHandle> & Property,int64 & OutValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-44096"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 302 · function

```
TArray<TSharedRef<IPropertyHandle>> UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited(const UAnimDetailsProxyManager & ProxyManager,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

AST · строки 302–359

```
304 Объявляет — const TArray<TWeakPtr<IPropertyHandle>>* PropertyHandlesPtr = ProxyManagerToPropertiesMap.Find(&ProxyManager);
305 Если (!PropertyHandlesPtr)
307   Возвращает {}
310 Объявляет — TArray<TSharedRef<IPropertyHandle>> PropertiesBeingEdited;
312 Вызывает Algo::TransformIf(*PropertyHandlesPtr, PropertiesBeingEdited, [&ProxyManager](const TWeakPtr<IPropertyHandle>& WeakPropertyHandle) { const UAnimDetailsSelection* Selection = ProxyManager.GetAnimDetailsSelection(); const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!Selection || !PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle()) { return false; } const bool bIsSameType = [&PropertyHandle]() { if constexpr (std::is_same_v<ValueType, bool>) { return PropertyHandle->GetPropertyClass() == FBoolProperty::StaticClass(); } else if constexpr (std::is_floating_point_v<ValueType>) { return PropertyHandle->GetPropertyClass() == FDoubleProperty::StaticClass(); } else if constexpr (std::is_integral_v<ValueType>) { return PropertyHandle->GetPropertyClass() == FInt64Property::StaticClass(); } else { return false; } }(); return bIsSameType && Selection->IsPropertySelected(PropertyHandle.ToSharedRef()); }, [](const TWeakPtr<IPropertyHandle>& WeakPropertyHandle) { return WeakPropertyHandle.Pin().ToSharedRef(); })
352 Объявляет — const bool bInstigatorIsSelected = Algo::Find(PropertiesBeingEdited, InstigatorProperty) != nullptr;
353 Если (!bInstigatorIsSelected)
355   Записывает в PropertiesBeingEdited значение { InstigatorProperty }
358 Возвращает PropertiesBeingEdited
```

<a id="sym-44097"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited::__anoncd9c423f0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 314 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited::__anoncd9c423f0402(const TWeakPtr<IPropertyHandle>& WeakPropertyHandle)
```

Лямбда AST · строки 314–345

```
313 Захват лямбды — [&ProxyManager]
315 Объявляет — const UAnimDetailsSelection* Selection = ProxyManager.GetAnimDetailsSelection();
316 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
317 Если (!Selection || !PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
321   Возвращает false
324 Объявляет — const bool bIsSameType = [&PropertyHandle]() { if constexpr (std::is_same_v<ValueType, bool>) { return PropertyHandle->GetPropertyClass() == FBoolProperty::StaticClass(); } else if constexpr (std::is_floating_point_v<ValueType>) { return PropertyHandle->GetPropertyClass() == FDoubleProperty::StaticClass(); } else if constexpr (std::is_integral_v<ValueType>) { return PropertyHandle->GetPropertyClass() == FInt64Property::StaticClass(); } else { return false; } }();
344 Возвращает bIsSameType && Selection->IsPropertySelected(PropertyHandle.ToSharedRef())
```

<a id="sym-44098"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited::__anoncd9c423f0402::__anoncd9c423f0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 325 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited::__anoncd9c423f0402::__anoncd9c423f0502()
```

Лямбда AST · строки 325–342

```
324 Захват лямбды — [&PropertyHandle]
326 Если (std::is_same_v<ValueType, bool>)
328   Возвращает PropertyHandle->GetPropertyClass() == FBoolProperty::StaticClass()
330 Иначе
330   Если (std::is_floating_point_v<ValueType>)
332     Возвращает PropertyHandle->GetPropertyClass() == FDoubleProperty::StaticClass()
334   Иначе
334     Если (std::is_integral_v<ValueType>)
336       Возвращает PropertyHandle->GetPropertyClass() == FInt64Property::StaticClass()
338     Иначе
340       Возвращает false
```

<a id="sym-44099"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited::__anoncd9c423f0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 347 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited::__anoncd9c423f0602(const TWeakPtr<IPropertyHandle>& WeakPropertyHandle)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — []
348 Возвращает WeakPropertyHandle.Pin().ToSharedRef()
```

<a id="sym-44100"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::FAnimDetailsVariantValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 362 · function

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::FAnimDetailsVariantValue(const ValueType Value)
```

Передаёт управление Set с аргументами Value. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 362–365

```
364 Вызывает Set(Value)
```

<a id="sym-44101"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Set

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 368 · function

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Set(ValueType Value)
```

Границы Ctags · строки 368–371

```
370 Вызывает VariantValue.Set<ValueType>(Value)
```

<a id="sym-44102"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.cpp, строка 374 · function

```
ValueType UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Get() const
```

Границы Ctags · строки 374–378

```
376 Объявляет — const ValueType* ValuePtr = VariantValue.TryGet<ValueType>();
377 Возвращает ValuePtr ? *ValuePtr : 0
```

<a id="sym-44103"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 20 · prototype

```
FAnimDetailsMultiEditUtil & UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get()
```

[Разбор связанной реализации](symbols-0045.md#sym-44077)

Комментарий исходника

```
Returns the default multi edit util instance
```

<a id="sym-44104"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Join

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 28 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Join(UAnimDetailsProxyManager * ProxyManager,const TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44078)

Комментарий исходника

```
Lets a single proxy join the util so it can be multi edited along with other proxies 

@param ProxyManager			The proxy manager that owns the proxies being edited
@param PropertyHandle		Property handle for the properties being edited
```

<a id="sym-44105"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Leave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 31 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Leave(const TWeakPtr<IPropertyHandle> & WeakPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44080)

Комментарий исходника

```
Lets a proxy leave the util, e.g. on destruction
```

<a id="sym-44106"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 41 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditSet(const UAnimDetailsProxyManager & ProxyManager,const ValueType Value,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44082)

Комментарий исходника

```
Sets a value to all selected properties that joined this multi edit util. Supports math operations.

@param ProxyManager			The proxy manager that owns the proxies and their properties
@param StringValue			The value to set for the properties
@param InstigatorProperty	The property that instigated this change
¨
```

<a id="sym-44107"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 53 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditMath(const UAnimDetailsProxyManager & ProxyManager,FString Expression,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44086)

Комментарий исходника

```
Sets a value to all selected properties that joined this multi edit util. Supports math operations.

@param ProxyManager			The proxy manager that owns the proxies and their properties
@param Expression			The mathematical expression to apply for the properties
@param InstigatorProperty	The property that instigated this change

@return						True if a math operation was successfully applied.
¨
```

<a id="sym-44108"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 64 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::MultiEditChange(const UAnimDetailsProxyManager & ProxyManager,const ValueType Delta,const TSharedRef<IPropertyHandle> & InstigatorProperty,const bool bInteractive)
```

[Разбор связанной реализации](symbols-0045.md#sym-44090)

Комментарий исходника

```
Applies a delta to all selected properties that joined this multi edit util. 

@param ProxyManager			The proxy manager that owns the proxies and their properties
@param Delta					The value to set for the properties
@param InstigatorProperty	The property that instigated this change
@param bInteractive			If true, the change is carried with interactive flags
```

<a id="sym-44109"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::IsInteractive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 67 · function

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::IsInteractive() const
```

AST · строки 67–67

```
67 Возвращает bIsInteractiveChangeOngoing
```

<a id="sym-44110"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 74 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetInteractiveDelta(const TSharedRef<IPropertyHandle> & Property,ValueType & OutValue) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44093)

Комментарий исходника

```
Gets the interactive delta. Returns false if there is no interactive change on-going or the property is not being edited. 
This is only available to MultiEditChange during interactive changes, always fails otherwise.
```

<a id="sym-44111"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 79 · prototype

```
TArray<TSharedRef<IPropertyHandle>> UE::ControlRigEditor::FAnimDetailsMultiEditUtil::GetPropertiesBeingEdited(const UAnimDetailsProxyManager & ProxyManager,const TSharedRef<IPropertyHandle> & InstigatorProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44096)

Комментарий исходника

```
Updates the properties that are currently being edited
```

<a id="sym-44112"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::FAnimDetailsVariantValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 90 · prototype

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::FAnimDetailsVariantValue()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44113"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::FAnimDetailsVariantValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 93 · prototype

```
UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::FAnimDetailsVariantValue(const ValueType Value)
```

[Разбор связанной реализации](symbols-0045.md#sym-44100)

<a id="sym-44114"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Set

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 97 · prototype

```
void UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Set(ValueType Value)
```

[Разбор связанной реализации](symbols-0045.md#sym-44101)

Комментарий исходника

```
Sets the value
```

<a id="sym-44115"></a>

## UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsMultiEditUtil.h, строка 101 · prototype

```
ValueType UE::ControlRigEditor::FAnimDetailsMultiEditUtil::FAnimDetailsVariantValue::Get() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44102)

Комментарий исходника

```
Gets the value. Returns 0 if it was not previously set
```

<a id="sym-44116"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistrar.cpp, строка 9 · function

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigable(UAnimDetailsProxyManager & ProxyManager,const TSharedRef<SWidget> & OwnerWidget,const TSharedRef<SWidget> & NavigableWidget)
```

AST · строки 9–18

```
14 Вызывает ProxyManager.GetNavigableWidgetRegistry().RegisterNavigableWidget(OwnerWidget, NavigableWidget)
16 Записывает в WeakProxyManager значение &ProxyManager
17 Записывает в WeakOwnerWidget значение NavigableWidget
```

<a id="sym-44117"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistrar.cpp, строка 20 · function

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigator(UAnimDetailsProxyManager & ProxyManager,const TSharedRef<SWidget> & NavigatorWidget,const TSharedRef<SWidget> & NavigateToOwner)
```

AST · строки 20–29

```
25 Вызывает ProxyManager.GetNavigableWidgetRegistry().RegisterNavigatorWidget(NavigatorWidget, NavigateToOwner)
27 Записывает в WeakProxyManager значение &ProxyManager
28 Записывает в WeakOwnerWidget значение NavigatorWidget
```

<a id="sym-44118"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistrar.h, строка 23 · prototype

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigable(UAnimDetailsProxyManager & ProxyManager,const TSharedRef<SWidget> & OwnerWidget,const TSharedRef<SWidget> & NavigableWidget)
```

[Разбор связанной реализации](symbols-0045.md#sym-44116)

Комментарий исходника

```
Registers a widget that can be navigated to with the navigable widget registry 

@param ProxyManager		The proxy manager that owns the registry
@param OwnerWidget		The widget that owns the navigable widget
@param NavigableWidget	The widget to navigate to
```

<a id="sym-44119"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistrar.h, строка 33 · prototype

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistrar::RegisterAsNavigator(UAnimDetailsProxyManager & ProxyManager,const TSharedRef<SWidget> & NavigatorWidget,const TSharedRef<SWidget> & NavigateToOwner)
```

[Разбор связанной реализации](symbols-0045.md#sym-44117)

Комментарий исходника

```
Registers a widget that can navigate to an owner with the navigable widget registry. 
@param ProxyManager		The proxy manager that owns the registry
@param NavigatorWidget	The widget that invokes the navigation
@param NavigateToOwner	The owner widget to navigate to.
```

<a id="sym-44120"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 10 · function

```
const TSharedPtr<SWidget> UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext(const TSharedRef<SWidget> & OwnerWidget) const
```

AST · строки 10–72

```
12 Цикл — for (auto It = WeakNavigatorToNavigableWidgetMap.CreateIterator(); It; ++It)
14   Если (!(*It).Key.IsValid() || !(*It).Value.IsValid())
16     Вызывает It.RemoveCurrent()
21 Объявляет — const TWeakPtr<SWidget>* OwnerWidgetPtr = WeakNavigatorToNavigableWidgetMap.Find(OwnerWidget);
22 Если (OwnerWidgetPtr)
24   Объявляет — const FNavigableWidget* NavigableWidgetPtr = NavigableWidgets.FindByPredicate( [OwnerWidgetPtr](const FNavigableWidget& NavigableWidget) { return NavigableWidget.WeakOwner == *OwnerWidgetPtr; });
30   Объявляет — const TSharedPtr<SWidget> NavigateToWidget = NavigableWidgetPtr && NavigableWidgetPtr->WeakNavigableWidget.IsValid() ? NavigableWidgetPtr->WeakNavigableWidget.Pin() : nullptr;
34   Если (NavigateToWidget.IsValid() && NavigateToWidget->IsEnabled() && IsWidgetVisible(NavigateToWidget.ToSharedRef()))
38     Возвращает NavigateToWidget
43 Объявляет — const int32 CurrentIndex = NavigableWidgets.IndexOfByPredicate( [&OwnerWidget](const FNavigableWidget& NavigableWidget) { return NavigableWidget.WeakOwner == OwnerWidget; });
49 Если (CurrentIndex == INDEX_NONE)
51   Возвращает nullptr
54 Цикл — for (int32 NextIndex = CurrentIndex + 1; NextIndex < NavigableWidgets.Num(); NextIndex++)
56   Если (!NavigableWidgets[NextIndex].WeakNavigableWidget.IsValid())
58     Переходит к следующей итерации — continue;
61   Объявляет — const TSharedRef<SWidget> NextWidget = NavigableWidgets[NextIndex].WeakNavigableWidget.Pin().ToSharedRef();
62   Если (NextWidget->IsEnabled())
64     Если (IsWidgetVisible(NextWidget))
66       Возвращает NextWidget
71 Возвращает nullptr
```

<a id="sym-44121"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext::__anonf7a390d60102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 26 · function

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext::__anonf7a390d60102(const FNavigableWidget& NavigableWidget)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [OwnerWidgetPtr]
27 Возвращает NavigableWidget.WeakOwner == *OwnerWidgetPtr
```

<a id="sym-44122"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext::__anonf7a390d60202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 45 · function

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext::__anonf7a390d60202(const FNavigableWidget& NavigableWidget)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&OwnerWidget]
46 Возвращает NavigableWidget.WeakOwner == OwnerWidget
```

<a id="sym-44123"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::IsWidgetVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 74 · function

```
bool UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::IsWidgetVisible(const TSharedRef<SWidget> & Widget) const
```

AST · строки 74–89

```
76 Объявляет — TSharedPtr<SWidget> VisibilityTestWidget = Widget;
77 Цикл с условием — while (VisibilityTestWidget.IsValid())
79   Если (VisibilityTestWidget->GetVisibility() == EVisibility::Collapsed || VisibilityTestWidget->GetVisibility() == EVisibility::Hidden)
82     Возвращает false
85   Записывает в VisibilityTestWidget значение VisibilityTestWidget->GetParentWidget()
88 Возвращает true
```

<a id="sym-44124"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigableWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 91 · function

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigableWidget(const TSharedRef<SWidget> & InOwnerWidget,const TSharedRef<SWidget> & InNavigableWidget)
```

AST · строки 91–105

```
96 Вызывает NavigableWidgets.RemoveAll( [](const FNavigableWidget& NavigableWidget) { return !NavigableWidget.WeakOwner.IsValid() || !NavigableWidget.WeakNavigableWidget.IsValid(); })
104 Вызывает NavigableWidgets.Emplace(InOwnerWidget, InNavigableWidget)
```

<a id="sym-44125"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigableWidget::__anonf7a390d60302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 98 · function

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigableWidget::__anonf7a390d60302(const FNavigableWidget& NavigableWidget)
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — []
99 Возвращает !NavigableWidget.WeakOwner.IsValid() || !NavigableWidget.WeakNavigableWidget.IsValid()
```

<a id="sym-44126"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigatorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 107 · function

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigatorWidget(const TSharedRef<SWidget> & InNavigatorWidget,const TSharedRef<SWidget> & InNavigateToWidget)
```

AST · строки 107–121

```
112 Вызывает NavigableWidgets.RemoveAll( [](const FNavigableWidget& NavigableWidget) { return !NavigableWidget.WeakOwner.IsValid() || !NavigableWidget.WeakNavigableWidget.IsValid(); })
120 Вызывает WeakNavigatorToNavigableWidgetMap.Add(InNavigatorWidget, InNavigateToWidget)
```

<a id="sym-44127"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigatorWidget::__anonf7a390d60402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 114 · function

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigatorWidget::__anonf7a390d60402(const FNavigableWidget& NavigableWidget)
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — []
115 Возвращает !NavigableWidget.WeakOwner.IsValid() || !NavigableWidget.WeakNavigableWidget.IsValid()
```

<a id="sym-44128"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::FNavigableWidget::FNavigableWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.cpp, строка 123 · function

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::FNavigableWidget::FNavigableWidget(const TSharedRef<SWidget> & InWeakOwner,const TSharedRef<SWidget> & InWeakNavigableWidget)
```

Границы Ctags · строки 123–128

```
128 Пустое тело функции.
```

<a id="sym-44129"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.h, строка 28 · prototype

```
const TSharedPtr<SWidget> UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::GetNext(const TSharedRef<SWidget> & OwnerWidget) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44120)

Комментарий исходника

```
Returns the next widget given the owner widget, whereas the owner widget 
can be either registered as navigator or as navigable owner.

Returns nullptr if the widget is not registered with this registry.
```

<a id="sym-44130"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::IsWidgetVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.h, строка 32 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::IsWidgetVisible(const TSharedRef<SWidget> & Widget) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44123)

Комментарий исходника

```
Does a deep test if a widget is truly visible.
```

<a id="sym-44131"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigableWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.h, строка 35 · prototype

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigableWidget(const TSharedRef<SWidget> & InOwnerWidget,const TSharedRef<SWidget> & InNavigableWidget)
```

[Разбор связанной реализации](symbols-0045.md#sym-44124)

Комментарий исходника

```
Registers a widget that can be navigated to
```

<a id="sym-44132"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigatorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.h, строка 40 · prototype

```
void UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::RegisterNavigatorWidget(const TSharedRef<SWidget> & InNavigatorWidget,const TSharedRef<SWidget> & InNavigateToWidget)
```

[Разбор связанной реализации](symbols-0045.md#sym-44126)

Комментарий исходника

```
Registers a widget that can be navigated to a navigable widget. Requires the navigable widget to be registered.
```

<a id="sym-44133"></a>

## UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::FNavigableWidget::FNavigableWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsNavigableWidgetRegistry.h, строка 47 · prototype

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry::FNavigableWidget::FNavigableWidget(const TSharedRef<SWidget> & InWeakOwner,const TSharedRef<SWidget> & InWeakNavigableWidget)
```

[Разбор связанной реализации](symbols-0045.md#sym-44128)

<a id="sym-44134"></a>

## UAnimDetailsProxyManager::UAnimDetailsProxyManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 46 · function

```
UAnimDetailsProxyManager::UAnimDetailsProxyManager()
```

AST · строки 46–54

```
48 Если (!IsTemplate())
50   Записывает в AnimDetailsSelection значение NewObject<UAnimDetailsSelection>(this, "AnimDetailsSelection", RF_Transactional)
52   Вызывает UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::Get().RegisterRowExtensions()
```

<a id="sym-44135"></a>

## UAnimDetailsProxyManager::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 56 · function

```
void UAnimDetailsProxyManager::BeginDestroy()
```

AST · строки 56–64

```
58 Вызывает Super::BeginDestroy()
60 Если (!IsTemplate())
62   Вызывает UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::Get().UnregisterRowExtensions()
```

<a id="sym-44136"></a>

## UAnimDetailsProxyManager::SetSuspended

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 66 · function

```
void UAnimDetailsProxyManager::SetSuspended(const bool bInSuspended)
```

AST · строки 66–91

```
68 Если (bSuspended == bInSuspended)
70   Завершает вызов без значения
73 Записывает в bSuspended значение bInSuspended
75 Если (bSuspended)
77   Вызывает ClearSequencer()
80   Записывает в AnimDetailsSelection значение nullptr
83 Иначе
85   Объявляет — const bool bSuccess = UpdateSequencer();
88   Записывает в AnimDetailsSelection значение NewObject<UAnimDetailsSelection>(this, "AnimDetailsSelection", RF_Transactional)
```

<a id="sym-44137"></a>

## UAnimDetailsProxyManager::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 93 · function

```
TSharedPtr<ISequencer> UAnimDetailsProxyManager::GetSequencer() const
```

AST · строки 93–96

```
95 Возвращает WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr
```

<a id="sym-44138"></a>

## UAnimDetailsProxyManager::RequestUpdateProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 98 · function

```
void UAnimDetailsProxyManager::RequestUpdateProxies()
```

AST · строки 98–128

```
100 Если (bSuspended)
102   Завершает вызов без значения
105 Если (ensureMsgf(IsInGameThread(), TEXT("Anim Details proxies can only be updated in game thread. Ignoring call")) && !RequestUpdateProxiesTickerHandle.IsValid())
108   Объявляет — const TWeakObjectPtr<UAnimDetailsProxyManager> WeakThis = this;
109   Записывает в RequestUpdateProxiesTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThis](float DeltaTime) { if (!WeakThis.IsValid()) { return false; } // Never update proxies while anim details self is editing interactively, but handle the request after if (UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get().IsInteractive()) { return true; } WeakThis->ForceUpdateProxies(); return false; }) )
```

<a id="sym-44139"></a>

## UAnimDetailsProxyManager::RequestUpdateProxies::__anon05cd988d0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 110 · function

```
UAnimDetailsProxyManager::RequestUpdateProxies::__anon05cd988d0102(float DeltaTime)
```

Лямбда AST · строки 110–125

```
109 Захват лямбды — [WeakThis]
111 Если (!WeakThis.IsValid())
113   Возвращает false
117 Если (UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get().IsInteractive())
119   Возвращает true
122 Вызывает WeakThis->ForceUpdateProxies()
124 Возвращает false
```

<a id="sym-44140"></a>

## UAnimDetailsProxyManager::RequestUpdateProxyValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 130 · function

```
void UAnimDetailsProxyManager::RequestUpdateProxyValues()
```

AST · строки 130–143

```
132 Если (bSuspended)
134   Завершает вызов без значения
137 Если (ensureMsgf(IsInGameThread(), TEXT("Anim Details proxy values can only be updated in game thread. Ignoring call")) && !RequestUpdateProxyValuesTimerHandle.IsValid())
140   Записывает в RequestUpdateProxyValuesTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick( FTimerDelegate::CreateUObject(this, &UAnimDetailsProxyManager::ForceUpdateProxyValues))
```

<a id="sym-44141"></a>

## UAnimDetailsProxyManager::GetAnimDetailsSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 145 · function

```
UAnimDetailsSelection * UAnimDetailsProxyManager::GetAnimDetailsSelection()
```

AST · строки 145–148

```
147 Возвращает AnimDetailsSelection
```

<a id="sym-44142"></a>

## UAnimDetailsProxyManager::GetAnimDetailsSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 150 · function

```
const UAnimDetailsSelection * UAnimDetailsProxyManager::GetAnimDetailsSelection() const
```

AST · строки 150–153

```
152 Возвращает AnimDetailsSelection
```

<a id="sym-44143"></a>

## UAnimDetailsProxyManager::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 155 · function

```
void UAnimDetailsProxyManager::PostUndo(bool bSuccess)
```

Передаёт управление RequestUpdateProxies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–159

```
158 Вызывает RequestUpdateProxies()
```

<a id="sym-44144"></a>

## UAnimDetailsProxyManager::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 161 · function

```
void UAnimDetailsProxyManager::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 161–165

```
164 Вызывает PostUndo(bSuccess)
```

<a id="sym-44145"></a>

## UAnimDetailsProxyManager::ClearSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 167 · function

```
void UAnimDetailsProxyManager::ClearSequencer()
```

AST · строки 167–172

```
169 Вызывает WeakSequencer.Reset()
171 Вызывает ReleaseBindings()
```

<a id="sym-44146"></a>

## UAnimDetailsProxyManager::UpdateSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 174 · function

```
bool UAnimDetailsProxyManager::UpdateSequencer()
```

AST · строки 174–210

```
176 Если (bSuspended)
178   Вызывает WeakSequencer.Reset()
180   Возвращает false
183 Объявляет — const TWeakPtr<ISequencer> NewWeakSequencer = UE::AnimationEditMode::GetSequencer();
185 Если (WeakSequencer.IsValid() && WeakSequencer == NewWeakSequencer)
188   Возвращает true
191 Если (!NewWeakSequencer.IsValid())
194   Вызывает ReleaseBindings()
196   Возвращает false
200 Вызывает Proxies.Reset()
201 Вызывает ExternalSelection.Reset()
204 Записывает в WeakSequencer значение NewWeakSequencer
206 Вызывает SetupBingings()
207 Вызывает RequestUpdateProxies()
209 Возвращает true
```

<a id="sym-44147"></a>

## UAnimDetailsProxyManager::SetupBingings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 212 · function

```
void UAnimDetailsProxyManager::SetupBingings()
```

AST · строки 212–245

```
214 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr;
215 Если (Sequencer.IsValid())
217   Если (!Sequencer->OnMovieSceneBindingsChanged().IsBoundToObject(this))
219     Вызывает Sequencer->OnMovieSceneBindingsChanged().AddUObject(this, &UAnimDetailsProxyManager::RequestUpdateProxies)
222   Если (!Sequencer->GetSelectionChangedObjectGuids().IsBoundToObject(this))
224     Вызывает Sequencer->GetSelectionChangedObjectGuids().AddUObject(this, &UAnimDetailsProxyManager::OnSequencerSelectionChanged)
229 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
230 Если (EditMode && !EditMode->OnControlRigAddedOrRemoved().IsBoundToObject(this) && !EditMode->OnControlRigShapeActorsRecreated().IsBoundToObject(this) && !EditMode->OnControlRigSelected().IsBoundToObject(this))
235   Вызывает EditMode->OnControlRigAddedOrRemoved().AddUObject(this, &UAnimDetailsProxyManager::OnControlRigControlAdded)
236   Вызывает EditMode->OnControlRigShapeActorsRecreated().AddUObject(this, &UAnimDetailsProxyManager::OnControlRigShapeActorsRecreated)
237   Вызывает EditMode->OnControlRigSelected().AddUObject(this, &UAnimDetailsProxyManager::OnControlRigSelectionChanged)
241 Если (!FCoreUObjectDelegates::OnObjectsReplaced.IsBoundToObject(this))
243   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UAnimDetailsProxyManager::OnObjectsReplaced)
```

<a id="sym-44148"></a>

## UAnimDetailsProxyManager::ReleaseBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 247 · function

```
void UAnimDetailsProxyManager::ReleaseBindings()
```

AST · строки 247–265

```
249 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.IsValid() ? WeakSequencer.Pin() : nullptr;
250 Если (Sequencer.IsValid())
252   Вызывает Sequencer->OnMovieSceneBindingsChanged().RemoveAll(this)
253   Вызывает Sequencer->GetSelectionChangedObjectGuids().RemoveAll(this)
256 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
257 Если (EditMode)
259   Вызывает EditMode->OnControlRigAddedOrRemoved().RemoveAll(this)
260   Вызывает EditMode->OnControlRigShapeActorsRecreated().RemoveAll(this)
261   Вызывает EditMode->OnControlRigSelected().RemoveAll(this)
264 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-44149"></a>

## UAnimDetailsProxyManager::OnControlRigShapeActorsRecreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 267 · function

```
void UAnimDetailsProxyManager::OnControlRigShapeActorsRecreated()
```

AST · строки 267–274

```
269 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
270 Если (EditMode && !EditMode->AreEditingControlRigDirectly())
272   Вызывает RequestUpdateProxies()
```

<a id="sym-44150"></a>

## UAnimDetailsProxyManager::OnControlRigControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 276 · function

```
void UAnimDetailsProxyManager::OnControlRigControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

AST · строки 276–283

```
278 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
279 Если (EditMode && !EditMode->AreEditingControlRigDirectly())
281   Вызывает RequestUpdateProxies()
```

<a id="sym-44151"></a>

## UAnimDetailsProxyManager::OnControlRigSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 285 · function

```
void UAnimDetailsProxyManager::OnControlRigSelectionChanged(UControlRig * ControlRig,const FRigElementKey & RigElementKey,const bool bIsSelected)
```

AST · строки 285–293

```
287 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
288 Объявляет — const bool bInNotChangingSelection = AnimDetailsSelection && !AnimDetailsSelection->IsAnimLayersChangingSelection();
289 Если (EditMode && !EditMode->AreEditingControlRigDirectly() && bInNotChangingSelection)
291   Вызывает RequestUpdateProxies()
```

<a id="sym-44152"></a>

## UAnimDetailsProxyManager::OnSequencerSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 295 · function

```
void UAnimDetailsProxyManager::OnSequencerSelectionChanged(TArray<FGuid> ObjectGuids)
```

AST · строки 295–303

```
298 Объявляет — const bool bInNotChangingSelection = AnimDetailsSelection && !AnimDetailsSelection->IsAnimLayersChangingSelection();
299 Если (bInNotChangingSelection)
301   Вызывает RequestUpdateProxies()
```

<a id="sym-44153"></a>

## UAnimDetailsProxyManager::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 305 · function

```
void UAnimDetailsProxyManager::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

Передаёт управление RequestUpdateProxies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает RequestUpdateProxies()
```

<a id="sym-44154"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 310 · function

```
void UAnimDetailsProxyManager::ForceUpdateProxies()
```

AST · строки 310–535

```
312 Если (!ensureMsgf(IsInGameThread(), TEXT("Anim Details proxies can only be updated in game thread. Ignoring call")))
314   Завершает вызов без значения
317 Вызывает FTSTicker::RemoveTicker(RequestUpdateProxiesTickerHandle)
318 Вызывает RequestUpdateProxiesTickerHandle.Reset()
320 Объявляет — const FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
321 Если (!EditMode || !UpdateSequencer())
323   Вызывает Proxies.Reset()
324   Завершает вызов без значения
327 Вызывает RemoveInvalidProxies()
328 Вызывает ExternalSelection.Reset()
330 Если (!WeakSequencer.IsValid())
332   Завершает вызов без значения
334 Объявляет — const TSharedRef<ISequencer> Sequencer = WeakSequencer.Pin().ToSharedRef();
338 Если (!EditMode->AreEditingControlRigDirectly())
340   Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> ControlRigToSelectedKeysMap;
341   Вызывает EditMode->GetAllSelectedControls(ControlRigToSelectedKeysMap)
344   Перебор — for (TPair <UControlRig*, TArray<FRigElementKey>>& SelectedKeys : ControlRigToSelectedKeysMap)
346     Если (SelectedKeys.Key != nullptr)
348       Если (URigHierarchy* Hierarchy = SelectedKeys.Key->GetHierarchy())
350         Цикл — for (int32 Index = 0; Index < SelectedKeys.Value.Num(); ++Index)
352           Если (FRigControlElement* ParentControl = Hierarchy->Find<FRigControlElement>(SelectedKeys.Value[Index]))
354             Объявляет — TArrayView<FRigBaseElement*> Children = Hierarchy->GetChildren(ParentControl);
355             Перебор — for (FRigBaseElement* BaseElement : Children)
357               Если (FRigControlElement* Control = Cast<FRigControlElement>(BaseElement))
360                 Объявляет — FRigElementKey ChildKey = Control->GetKey();
361                 Если (SelectedKeys.Value.Contains(ChildKey) == false && Hierarchy->ShouldBeGrouped(Control))
363                   Записывает в Index значение SelectedKeys.Value.Insert(ChildKey, Index)
370             Вызывает Hierarchy->ForEach<FRigControlElement>([Hierarchy, ParentControl, &SelectedKeys,&Index](FRigControlElement* OtherControlElement) -> bool { FRigElementKey ChildKey = OtherControlElement->GetKey(); if (SelectedKeys.Value.Contains(ChildKey) == false && FControlRigParameterTrackEditor::ShouldBeSelected(Hierarchy, ParentControl, OtherControlElement)) { Index = SelectedKeys.Value.Insert(ChildKey, Index); } return true; })
385   Перебор — for (const TTuple<UControlRig*, TArray<FRigElementKey>>& ControlRigToSelectedKeysPair : ControlRigToSelectedKeysMap)
387     Объявляет — UControlRig* ControlRig = ControlRigToSelectedKeysPair.Key;
388     Объявляет — URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
389     Если (!ControlRig || !Hierarchy)
391       Переходит к следующей итерации — continue;
395     Объявляет — TArray<FRigControlElement*> OrderedControlElements;
396     Вызывает ControlRig->GetControlsInOrder(OrderedControlElements)
398     Вызывает Algo::SortBy(ControlRigToSelectedKeysPair.Value, [&OrderedControlElements](const FRigElementKey& ElementKey) { return OrderedControlElements.IndexOfByPredicate( [&ElementKey](const FRigControlElement* ControlElement) { return ControlElement && ControlElement->GetKey() == ElementKey; }); })
410     Перебор — for (const FRigElementKey& ElementKey : ControlRigToSelectedKeysPair.Value)
412       Объявляет — FRigControlElement* ControlElement = ControlRig->FindControl(ElementKey.Name);
413       Если (!ControlElement)
415         Переходит к следующей итерации — continue;
418       Объявляет — UAnimDetailsProxyBase* Proxy = GetOrCreateControlRigProxy(ControlRigToSelectedKeysPair.Key, ControlElement);
419       Вызывает AddProxyToExternalSelectionIfValid(Proxy)
422       Если (ElementKey.Type != ERigElementType::Control || !ControlElement->CanDriveControls())
425         Переходит к следующей итерации — continue;
428       Объявляет — const TArray<FRigElementKey>& DrivenKeys = ControlElement->Settings.DrivenControls;
429       Перебор — for (const FRigElementKey& DrivenKey : DrivenKeys)
431         Если (FRigControlElement* DrivenControlElement = Hierarchy->Find<FRigControlElement>(DrivenKey))
433           Объявляет — UAnimDetailsProxyBase* DrivenProxy = GetOrCreateControlRigProxy(ControlRig, DrivenControlElement);
434           Вызывает AddProxyToExternalSelectionIfValid(DrivenProxy)
445 Объявляет — TArray<FGuid> ObjectGuids;
446 Объявляет — TSet<FGuid> ObjectGuidsSet;
447 Объявляет — using namespace UE::Sequencer;
448 Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
449 Если (TSharedPtr<FSequencerSelection> SequencerSelection = SequencerViewModel ? SequencerViewModel->GetSelection() : nullptr)
451   Если (SequencerSelection->Outliner.Num() > 0)
453     Перебор — for (FViewModelPtr Model : SequencerSelection->Outliner)
455       Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBinding = Model->FindAncestorOfType<IObjectBindingExtension>(true);
456       Если (ObjectBinding)
458         Вызывает ObjectGuidsSet.Add(ObjectBinding->GetObjectGuid())
463 Записывает в ObjectGuids значение ObjectGuidsSet.Array()
465 Объявляет — const TMap<FGuid, TArray<UMovieScenePropertyTrack*>> ObjectGuidToPropertyTracksMap = GetPropertyTracks(Sequencer, ObjectGuids);
467 Перебор — for (const TTuple<FGuid, TArray<UMovieScenePropertyTrack*>>& ObjectGuidToPropertyTracksPair : ObjectGuidToPropertyTracksMap)
469   Объявляет — const FGuid& ID = ObjectGuidToPropertyTracksPair.Key;
470   Объявляет — const TArray<UMovieScenePropertyTrack*> PropertyTracks = ObjectGuidToPropertyTracksPair.Value;
471   Если (PropertyTracks.IsEmpty())
473     Переходит к следующей итерации — continue;
476   Объявляет — const TArray<UObject*> BoundObjects = GetBoundObjectsFromTrack(Sequencer, ID);
478   Перебор — for (UObject* BoundObject : BoundObjects)
480     Если (!BoundObject)
482       Переходит к следующей итерации — continue;
485     Перебор — for (UMovieScenePropertyTrack* PropertyTrack : PropertyTracks)
487       Если (!PropertyTrack)
489         Переходит к следующей итерации — continue;
493       Объявляет — const bool bAlreadyAddedAsControlRig = Algo::AnyOf(ExternalSelection, [BoundObject](const UAnimDetailsProxyBase* Proxy) { const UControlRig* ControlRig = Proxy ? Proxy->GetControlRig() : nullptr; const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig ? ControlRig->GetObjectBinding() : nullptr; const USceneComponent* SceneComponent = ObjectBinding ? Cast<USceneComponent>(ObjectBinding->GetBoundObject()) : nullptr; // In control rig the object binding is always a scene component const AActor* ParentActor = SceneComponent ? SceneComponent->GetOwner() : nullptr; return ParentActor && ParentActor == BoundObject; });
506       Если (!bAlreadyAddedAsControlRig)
508         Объявляет — const TSharedRef<FTrackInstancePropertyBindings> Bindings = MakeShared<FTrackInstancePropertyBindings>(PropertyTrack->GetPropertyName(), PropertyTrack->GetPropertyPath().ToString());
509         Объявляет — UAnimDetailsProxyBase* Proxy = GetOrCreateSequencerProxy(BoundObject, PropertyTrack, Bindings);
511         Вызывает AddProxyToExternalSelectionIfValid(Proxy)
518 Вызывает ForceUpdateProxyValues()
521 Вызывает ExternalSelection.StableSort( [](const UAnimDetailsProxyBase& ProxyA, UAnimDetailsProxyBase& ProxyB) { const bool bIsIndividualA = ProxyA.bIsIndividual; const bool bIsIndividualB = ProxyB.bIsIndividual; if (bIsIndividualA != bIsIndividualB) { return !bIsIndividualA; } return false; })
534 Вызывает OnProxiesChangedDelegate.Broadcast()
```

<a id="sym-44155"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 371 · function

```
bool UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0202(FRigControlElement* OtherControlElement)
```

Лямбда AST · строки 371–378

```
370 Захват лямбды — [Hierarchy, ParentControl, &SelectedKeys,&Index]
372 Объявляет — FRigElementKey ChildKey = OtherControlElement->GetKey();
373 Если (SelectedKeys.Value.Contains(ChildKey) == false && FControlRigParameterTrackEditor::ShouldBeSelected(Hierarchy, ParentControl, OtherControlElement))
375   Записывает в Index значение SelectedKeys.Value.Insert(ChildKey, Index)
377 Возвращает true
```

<a id="sym-44156"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 400 · function

```
UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0302(const FRigElementKey& ElementKey)
```

Лямбда AST · строки 400–408

```
399 Захват лямбды — [&OrderedControlElements]
401 Возвращает OrderedControlElements.IndexOfByPredicate( [&ElementKey](const FRigControlElement* ControlElement) { return ControlElement && ControlElement->GetKey() == ElementKey; })
```

<a id="sym-44157"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0302::__anon05cd988d0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 403 · function

```
UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0302::__anon05cd988d0402(const FRigControlElement* ControlElement)
```

Лямбда AST · строки 403–407

```
402 Захват лямбды — [&ElementKey]
404 Возвращает ControlElement && ControlElement->GetKey() == ElementKey
```

<a id="sym-44158"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 495 · function

```
UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0502(const UAnimDetailsProxyBase* Proxy)
```

Лямбда AST · строки 495–504

```
494 Захват лямбды — [BoundObject]
496 Объявляет — const UControlRig* ControlRig = Proxy ? Proxy->GetControlRig() : nullptr;
497 Объявляет — const TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig ? ControlRig->GetObjectBinding() : nullptr;
498 Объявляет — const USceneComponent* SceneComponent = ObjectBinding ? Cast<USceneComponent>(ObjectBinding->GetBoundObject()) : nullptr;
501 Объявляет — const AActor* ParentActor = SceneComponent ? SceneComponent->GetOwner() : nullptr;
503 Возвращает ParentActor && ParentActor == BoundObject
```

<a id="sym-44159"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 523 · function

```
UAnimDetailsProxyManager::ForceUpdateProxies::__anon05cd988d0602(const UAnimDetailsProxyBase& ProxyA, UAnimDetailsProxyBase& ProxyB)
```

Лямбда AST · строки 523–532

```
522 Захват лямбды — []
524 Объявляет — const bool bIsIndividualA = ProxyA.bIsIndividual;
525 Объявляет — const bool bIsIndividualB = ProxyB.bIsIndividual;
526 Если (bIsIndividualA != bIsIndividualB)
528   Возвращает !bIsIndividualA
531 Возвращает false
```

<a id="sym-44160"></a>

## UAnimDetailsProxyManager::ForceUpdateProxyValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 537 · function

```
void UAnimDetailsProxyManager::ForceUpdateProxyValues()
```

AST · строки 537–570

```
539 Если (!ensureMsgf(IsInGameThread(), TEXT("Anim Details proxies can only be updated in game thread. Ignoring call")))
541   Завершает вызов без значения
545 Если (GEditor)
547   Вызывает GEditor->GetTimerManager()->ClearTimer(RequestUpdateProxyValuesTimerHandle)
550 Если (bSuspended)
552   Завершает вызов без значения
555 Если (ExternalSelection.IsEmpty())
557   Завершает вызов без значения
560 Если (UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr)
562   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
563   Вызывает Controller.EvaluateAllConstraints()
566 Перебор — for (UAnimDetailsProxyBase* Proxy : ExternalSelection)
568   Вызывает Proxy->AdoptValues()
```

<a id="sym-44161"></a>

## UAnimDetailsProxyManager::RemoveInvalidProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 572 · function

```
void UAnimDetailsProxyManager::RemoveInvalidProxies()
```

AST · строки 572–583

```
574 Вызывает Proxies.SetNum(Algo::RemoveIf(Proxies, [](UAnimDetailsProxyBase* Proxy) { const bool bValidControlRig = Proxy->GetControlRig() && Proxy->GetControlElement(); const bool bValidSequenderTrack = Proxy->GetSequencerItem().IsValid(); return !bValidControlRig || !bValidSequenderTrack; }) )
```

<a id="sym-44162"></a>

## UAnimDetailsProxyManager::RemoveInvalidProxies::__anon05cd988d0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 576 · function

```
UAnimDetailsProxyManager::RemoveInvalidProxies::__anon05cd988d0702(UAnimDetailsProxyBase* Proxy)
```

Лямбда AST · строки 576–581

```
575 Захват лямбды — []
577 Объявляет — const bool bValidControlRig = Proxy->GetControlRig() && Proxy->GetControlElement();
578 Объявляет — const bool bValidSequenderTrack = Proxy->GetSequencerItem().IsValid();
580 Возвращает !bValidControlRig || !bValidSequenderTrack
```

<a id="sym-44163"></a>

## UAnimDetailsProxyManager::GetOrCreateControlRigProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 585 · function

```
UAnimDetailsProxyBase * UAnimDetailsProxyManager::GetOrCreateControlRigProxy(UControlRig * ControlRig,FRigControlElement * ControlElement)
```

AST · строки 585–627

```
587 Если (!ControlRig || !ControlElement)
589   Возвращает nullptr
592 Объявляет — const TObjectPtr<UAnimDetailsProxyBase>* ProxyPtr = Algo::FindByPredicate(Proxies, [&ControlRig, &ControlElement](const TObjectPtr<UAnimDetailsProxyBase> Proxy) { return Proxy && Proxy->GetControlRig() == ControlRig && Proxy->GetControlElement() == ControlElement; });
601 Объявляет — UAnimDetailsProxyBase* Proxy = nullptr;
602 Если (ProxyPtr)
604   Записывает в Proxy значение *ProxyPtr
605   Вызывает Proxy->SetControlFromControlRig(ControlRig, ControlElement->GetKey().Name)
607 Иначе
609   Объявляет — const FName ProxyName = ControlElement->GetKey().Name;
611   Объявляет — const FRigControlSettings& Settings = ControlElement->Settings;
612   Записывает в Proxy значение NewProxyFromType(this, Settings.ControlType, Settings.ControlEnum, ProxyName)
613   Если (!Proxy)
615     Возвращает nullptr
618   Записывает в Proxy->Type значение Settings.ControlType
619   Вызывает Proxy->SetControlFromControlRig(ControlRig, ProxyName)
620   Записывает в Proxy->bIsIndividual значение (ControlElement->IsAnimationChannel()) || (Settings.AnimationType == ERigControlAnimationType::ProxyControl)
621   Вызывает Proxy->Modify()
623   Вызывает Proxies.Add(Proxy)
626 Возвращает Proxy
```

<a id="sym-44164"></a>

## UAnimDetailsProxyManager::GetOrCreateControlRigProxy::__anon05cd988d0802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 594 · function

```
UAnimDetailsProxyManager::GetOrCreateControlRigProxy::__anon05cd988d0802(const TObjectPtr<UAnimDetailsProxyBase> Proxy)
```

Лямбда AST · строки 594–599

```
593 Захват лямбды — [&ControlRig, &ControlElement]
595 Возвращает Proxy && Proxy->GetControlRig() == ControlRig && Proxy->GetControlElement() == ControlElement
```

<a id="sym-44165"></a>

## UAnimDetailsProxyManager::GetOrCreateSequencerProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 629 · function

```
UAnimDetailsProxyBase * UAnimDetailsProxyManager::GetOrCreateSequencerProxy(UObject * BoundObject,UMovieScenePropertyTrack * PropertyTrack,const TSharedPtr<FTrackInstancePropertyBindings> & Binding)
```

AST · строки 629–681

```
631 Если (!BoundObject || !PropertyTrack || !Binding.IsValid())
633   Возвращает nullptr
636 Объявляет — const TObjectPtr<UAnimDetailsProxyBase>* ProxyPtr = Algo::FindByPredicate(Proxies, [&BoundObject, &PropertyTrack, &Binding](const TObjectPtr<UAnimDetailsProxyBase> Proxy) { return Proxy && Proxy->GetSequencerItem().GetBoundObject() == BoundObject && Proxy->GetSequencerItem().GetMovieSceneTrack() == PropertyTrack && Proxy->GetSequencerItem().GetBinding() == Binding; });
646 Объявляет — UAnimDetailsProxyBase* Proxy = nullptr;
647 Если (ProxyPtr)
650   Записывает в Proxy значение *ProxyPtr
652 Иначе
655   Объявляет — ERigControlType ControlType;
656   Если (!TryGetControlTypeFromTrackType(*PropertyTrack, ControlType))
659     Возвращает nullptr
662   Объявляет — UEnum* Enum = nullptr;
663   Объявляет — const FName ProxyName = *(PropertyTrack->GetFName().ToString() + TEXT(".") + Binding->GetPropertyName().ToString());
664   Записывает в Proxy значение NewProxyFromType(this, ControlType, Enum, ProxyName)
665   Если (!Proxy)
667     Возвращает nullptr
670   Вызывает Proxy->SetControlFromSequencerBinding(BoundObject, PropertyTrack, Binding)
671   Записывает в Proxy->bIsIndividual значение !( ControlType == ERigControlType::Transform || ControlType == ERigControlType::TransformNoScale || ControlType == ERigControlType::EulerTransform)
675   Вызывает Proxy->Modify()
677   Вызывает Proxies.Add(Proxy)
680 Возвращает Proxy
```

<a id="sym-44166"></a>

## UAnimDetailsProxyManager::GetOrCreateSequencerProxy::__anon05cd988d0902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 638 · function

```
UAnimDetailsProxyManager::GetOrCreateSequencerProxy::__anon05cd988d0902(const TObjectPtr<UAnimDetailsProxyBase> Proxy)
```

Лямбда AST · строки 638–644

```
637 Захват лямбды — [&BoundObject, &PropertyTrack, &Binding]
639 Возвращает Proxy && Proxy->GetSequencerItem().GetBoundObject() == BoundObject && Proxy->GetSequencerItem().GetMovieSceneTrack() == PropertyTrack && Proxy->GetSequencerItem().GetBinding() == Binding
```

<a id="sym-44167"></a>

## UAnimDetailsProxyManager::NewProxyFromType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 683 · function

```
UAnimDetailsProxyBase * UAnimDetailsProxyManager::NewProxyFromType(UAnimDetailsProxyManager * Owner,ERigControlType ControlType,const TObjectPtr<UEnum> & InEnumPtr,const FName & ProxyName) const
```

AST · строки 683–753

```
685 Объявляет — const FName UniqueName = MakeUniqueObjectName(Owner, UAnimDetailsProxyBase::StaticClass(), ProxyName);
687 Объявляет — UAnimDetailsProxyBase* Proxy = nullptr;
688 Выбор ветви — switch (ControlType)
690   Ветка ERigControlType::Transform
691   Ветка ERigControlType::TransformNoScale
692   Ветка ERigControlType::EulerTransform
694     Записывает в Proxy значение NewObject<UAnimDetailsProxyTransform>(Owner, UniqueName, RF_Transactional)
695     Выходит из ближайшего цикла или switch — break;
697   Ветка ERigControlType::Float
698   Ветка ERigControlType::ScaleFloat
700     Записывает в Proxy значение NewObject<UAnimDetailsProxyFloat>(Owner, UniqueName, RF_Transactional)
701     Выходит из ближайшего цикла или switch — break;
703   Ветка ERigControlType::Integer
705     Если (InEnumPtr == nullptr)
707       Записывает в Proxy значение NewObject<UAnimDetailsProxyInteger>(Owner, UniqueName, RF_Transactional)
709     Иначе
711       Объявляет — UAnimDetailsProxyEnum* EnumProxy = NewObject<UAnimDetailsProxyEnum>(Owner, UniqueName, RF_Transactional);
712       Записывает в EnumProxy->Enum.EnumType значение InEnumPtr
713       Записывает в Proxy значение EnumProxy
715     Выходит из ближайшего цикла или switch — break;
718   Ветка ERigControlType::Position
720     Записывает в Proxy значение NewObject<UAnimDetailsProxyLocation>(Owner, UniqueName, RF_Transactional)
721     Выходит из ближайшего цикла или switch — break;
723   Ветка ERigControlType::Rotator
725     Записывает в Proxy значение NewObject<UAnimDetailsProxyRotation>(Owner, UniqueName, RF_Transactional)
726     Выходит из ближайшего цикла или switch — break;
728   Ветка ERigControlType::Scale
730     Записывает в Proxy значение NewObject<UAnimDetailsProxyScale>(Owner, UniqueName, RF_Transactional)
731     Выходит из ближайшего цикла или switch — break;
733   Ветка ERigControlType::Vector2D
735     Записывает в Proxy значение NewObject<UAnimDetailsProxyVector2D>(Owner, UniqueName, RF_Transactional)
736     Выходит из ближайшего цикла или switch — break;
738   Ветка ERigControlType::Bool
740     Записывает в Proxy значение NewObject<UAnimDetailsProxyBool>(Owner, UniqueName, RF_Transactional)
741     Выходит из ближайшего цикла или switch — break;
743   Ветка default
744     Выходит из ближайшего цикла или switch — break;
747 Если (Proxy)
749   Записывает в Proxy->Type значение ControlType
752 Возвращает Proxy
```

<a id="sym-44168"></a>

## UAnimDetailsProxyManager::ReevaluateConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 755 · function

```
void UAnimDetailsProxyManager::ReevaluateConstraints()
```

AST · строки 755–772

```
757 Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
758 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
760 Перебор — for (const TObjectPtr<UAnimDetailsProxyBase>& Proxy : Proxies)
762   Если (!Proxy)
764     Переходит к следующей итерации — continue;
767   Вызывает Proxy->Modify()
769   Вызывает Controller.EvaluateAllConstraints()
770   Вызывает Proxy->AdoptValues()
```

<a id="sym-44169"></a>

## UAnimDetailsProxyManager::TryGetControlTypeFromTrackType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 774 · function

```
bool UAnimDetailsProxyManager::TryGetControlTypeFromTrackType(const UMovieScenePropertyTrack & InPropertyTrack,ERigControlType & OutControlRigType) const
```

AST · строки 774–799

```
776 Если (InPropertyTrack.IsA<UMovieScene3DTransformTrack>())
778   Записывает в OutControlRigType значение ERigControlType::Transform
779   Возвращает true
781 Иначе
781   Если (InPropertyTrack.IsA<UMovieSceneBoolTrack>())
783     Записывает в OutControlRigType значение ERigControlType::Bool
784     Возвращает true
786   Иначе
786     Если (InPropertyTrack.IsA<UMovieSceneIntegerTrack>())
788       Записывает в OutControlRigType значение ERigControlType::Integer
789       Возвращает true
791     Иначе
791       Если (InPropertyTrack.IsA<UMovieSceneDoubleTrack>() || InPropertyTrack.IsA<UMovieSceneFloatTrack>())
794         Записывает в OutControlRigType значение ERigControlType::Float
795         Возвращает true
798 Возвращает false
```

<a id="sym-44170"></a>

## UAnimDetailsProxyManager::GetPropertyTracks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 801 · function

```
TMap<FGuid,TArray<UMovieScenePropertyTrack * >> UAnimDetailsProxyManager::GetPropertyTracks(const TSharedRef<ISequencer> & Sequencer,const TArray<FGuid> & ObjectGuids) const
```

AST · строки 801–886

```
803 Объявляет — using namespace UE::Sequencer;
805 Объявляет — TMap<FGuid, TArray<UMovieScenePropertyTrack*>> ObjectGuidToPropertyTracksMap;
807 Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
808 Объявляет — const FViewModelPtr RootModel = SequencerViewModel.IsValid() ? SequencerViewModel->GetRootModel() : nullptr;
809 Объявляет — const FTrackModelStorageExtension* TrackStorage = RootModel.IsValid() ? RootModel->CastDynamic<FTrackModelStorageExtension>() : nullptr;
810 Если (!SequencerViewModel.IsValid() || !RootModel.IsValid() || !TrackStorage)
814   Возвращает ObjectGuidToPropertyTracksMap
817 Объявляет — const auto FindPropertyTracks = [&](const UMovieScene* MovieScene) { if (!MovieScene) { return; } for (const FGuid& ObjectGuid : ObjectGuids) { const TArray<UMovieSceneTrack*> Tracks = MovieScene->FindTracks(UMovieScenePropertyTrack::StaticClass(), ObjectGuid); for (UMovieSceneTrack* Track : Tracks) { if (UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track)) { ObjectGuidToPropertyTracksMap.FindOrAdd(ObjectGuid).Add(PropertyTrack); } } // Sort in sequencer order for (TTuple<FGuid, TArray<UMovieScenePropertyTrack*>>& ObjectGuidToPropertyTracksPair : ObjectGuidToPropertyTracksMap) { ObjectGuidToPropertyTracksPair.Value.Sort( [&](UMovieScenePropertyTrack& TrackA, UMovieScenePropertyTrack& TrackB) { const TSharedPtr<FTrackModel> TrackModelA = TrackStorage->FindModelForTrack(&TrackA); const TSharedPtr<FTrackModel> TrackModelB = TrackStorage->FindModelForTrack(&TrackB); if (TrackModelA && TrackModelB) { return FSortingKey::CompareCustomOrderFirst(TrackModelA->GetSortingKey(), TrackModelB->GetSortingKey()); } return false; }); } } };
857 Объявляет — const UMovieSceneSequence* RootSequence = Sequencer->GetRootMovieSceneSequence();
858 Объявляет — const UMovieScene* RootMovieScene = RootSequence ? RootSequence->GetMovieScene() : nullptr;
859 Если (RootMovieScene)
861   Вызывает FindPropertyTracks(RootMovieScene)
865 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer->GetEvaluationTemplate();
866 Объявляет — const UMovieSceneCompiledDataManager* CompiledDataManager = EvaluationTemplate.GetCompiledDataManager();
867 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager ? CompiledDataManager->FindHierarchy(EvaluationTemplate.GetCompiledDataID()) : nullptr;
868 Если (!Hierarchy)
870   Возвращает ObjectGuidToPropertyTracksMap
873 Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& SequenceIDToSubsequenceDataPair : Hierarchy->AllSubSequenceData())
875   Объявляет — const UMovieSceneSequence* SubSequence = SequenceIDToSubsequenceDataPair.Value.GetSequence();
876   Объявляет — const UMovieScene* InnerMovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
877   Если (!SubSequence || !InnerMovieScene)
879     Переходит к следующей итерации — continue;
882   Вызывает FindPropertyTracks(InnerMovieScene)
885 Возвращает ObjectGuidToPropertyTracksMap
```

<a id="sym-44171"></a>

## UAnimDetailsProxyManager::GetPropertyTracks::__anon05cd988d0a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 818 · function

```
UAnimDetailsProxyManager::GetPropertyTracks::__anon05cd988d0a02(const UMovieScene* MovieScene)
```

Лямбда AST · строки 818–854

```
817 Захват лямбды — [&]
819 Если (!MovieScene)
821   Завершает вызов без значения
824 Перебор — for (const FGuid& ObjectGuid : ObjectGuids)
826   Объявляет — const TArray<UMovieSceneTrack*> Tracks = MovieScene->FindTracks(UMovieScenePropertyTrack::StaticClass(), ObjectGuid);
828   Перебор — for (UMovieSceneTrack* Track : Tracks)
830     Если (UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track))
832       Вызывает ObjectGuidToPropertyTracksMap.FindOrAdd(ObjectGuid).Add(PropertyTrack)
837   Перебор — for (TTuple<FGuid, TArray<UMovieScenePropertyTrack*>>& ObjectGuidToPropertyTracksPair : ObjectGuidToPropertyTracksMap)
839     Вызывает ObjectGuidToPropertyTracksPair.Value.Sort( [&](UMovieScenePropertyTrack& TrackA, UMovieScenePropertyTrack& TrackB) { const TSharedPtr<FTrackModel> TrackModelA = TrackStorage->FindModelForTrack(&TrackA); const TSharedPtr<FTrackModel> TrackModelB = TrackStorage->FindModelForTrack(&TrackB); if (TrackModelA && TrackModelB) { return FSortingKey::CompareCustomOrderFirst(TrackModelA->GetSortingKey(), TrackModelB->GetSortingKey()); } return false; })
```

<a id="sym-44172"></a>

## UAnimDetailsProxyManager::GetPropertyTracks::__anon05cd988d0a02::__anon05cd988d0b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 841 · function

```
UAnimDetailsProxyManager::GetPropertyTracks::__anon05cd988d0a02::__anon05cd988d0b02(UMovieScenePropertyTrack& TrackA, UMovieScenePropertyTrack& TrackB)
```

Лямбда AST · строки 841–851

```
840 Захват лямбды — [&]
842 Объявляет — const TSharedPtr<FTrackModel> TrackModelA = TrackStorage->FindModelForTrack(&TrackA);
843 Объявляет — const TSharedPtr<FTrackModel> TrackModelB = TrackStorage->FindModelForTrack(&TrackB);
845 Если (TrackModelA && TrackModelB)
847   Возвращает FSortingKey::CompareCustomOrderFirst(TrackModelA->GetSortingKey(), TrackModelB->GetSortingKey())
850 Возвращает false
```

<a id="sym-44173"></a>

## UAnimDetailsProxyManager::GetBoundObjectsFromTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 888 · function

```
TArray<UObject * > UAnimDetailsProxyManager::GetBoundObjectsFromTrack(const TSharedRef<ISequencer> & Sequencer,const FGuid & ObjectGuid) const
```

AST · строки 888–903

```
890 Объявляет — TArray<UObject*> BoundObjects;
891 Перебор — for (const TWeakObjectPtr<UObject>& BoundObject : Sequencer->FindBoundObjects(ObjectGuid, Sequencer->GetFocusedTemplateID()))
893   Объявляет — const bool bValidObject = BoundObject.IsValid() ? BoundObject->IsA<AActor>() || BoundObject->IsA<UActorComponent>() : false;
894   Если (!bValidObject)
896     Переходит к следующей итерации — continue;
899   Вызывает BoundObjects.Add(BoundObject.Get())
902 Возвращает BoundObjects
```

<a id="sym-44174"></a>

## UAnimDetailsProxyManager::AddProxyToExternalSelectionIfValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.cpp, строка 905 · function

```
void UAnimDetailsProxyManager::AddProxyToExternalSelectionIfValid(UAnimDetailsProxyBase * Proxy)
```

AST · строки 905–912

```
907 Если (Proxy)
909   Вызывает check(Proxy->GetSequencerItem().IsValid() || Proxy->GetControlRig())
910   Вызывает ExternalSelection.Add(Proxy)
```

<a id="sym-44175"></a>

## UAnimDetailsProxyManager::UAnimDetailsProxyManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 39 · prototype

```
UAnimDetailsProxyManager::UAnimDetailsProxyManager()
```

[Разбор связанной реализации](symbols-0045.md#sym-44134)

<a id="sym-44176"></a>

## UAnimDetailsProxyManager::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 42 · prototype

```
void UAnimDetailsProxyManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0045.md#sym-44135)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-44177"></a>

## UAnimDetailsProxyManager::SetSuspended

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 46 · prototype

```
void UAnimDetailsProxyManager::SetSuspended(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0045.md#sym-44136)

Комментарий исходника

```
Suspends or resumes this manager. While the manager is suspended, its proxies are no longer updated.
```

<a id="sym-44178"></a>

## UAnimDetailsProxyManager::GetSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 49 · prototype

```
TSharedPtr<ISequencer> UAnimDetailsProxyManager::GetSequencer() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44137)

Комментарий исходника

```
Returns the sequencer this proxy manager handles or nullptr if not currently assigned to a sequencer
```

<a id="sym-44179"></a>

## UAnimDetailsProxyManager::RequestUpdateProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 52 · prototype

```
void UAnimDetailsProxyManager::RequestUpdateProxies()
```

[Разбор связанной реализации](symbols-0045.md#sym-44138)

Комментарий исходника

```
Updates proxies on the next tick. Ignored if the manager is suspended.
```

<a id="sym-44180"></a>

## UAnimDetailsProxyManager::RequestUpdateProxyValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 58 · prototype

```
void UAnimDetailsProxyManager::RequestUpdateProxyValues()
```

[Разбор связанной реализации](symbols-0045.md#sym-44140)

Комментарий исходника

```
Updates the proxy values on the next tick. Useful to let proxies know that values changed externally.
Ignored if the manager is suspended.
```

<a id="sym-44181"></a>

## UAnimDetailsProxyManager::GetOnProxiesChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 61 · function

```
FSimpleMulticastDelegate & UAnimDetailsProxyManager::GetOnProxiesChanged()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnProxiesChangedDelegate
```

<a id="sym-44182"></a>

## UAnimDetailsProxyManager::GetExternalSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 64 · function

```
const TArray<TObjectPtr<UAnimDetailsProxyBase>> & UAnimDetailsProxyManager::GetExternalSelection() const
```

Границы Ctags · строки 64–64

```
64 Возвращает ExternalSelection
```

<a id="sym-44183"></a>

## UAnimDetailsProxyManager::GetAnimDetailsSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 67 · prototype

```
UAnimDetailsSelection * UAnimDetailsProxyManager::GetAnimDetailsSelection()
```

[Разбор связанной реализации](symbols-0045.md#sym-44141)

Комментарий исходника

```
Returns the anim details selection object
```

<a id="sym-44184"></a>

## UAnimDetailsProxyManager::GetAnimDetailsSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 70 · prototype

```
const UAnimDetailsSelection * UAnimDetailsProxyManager::GetAnimDetailsSelection() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44142)

Комментарий исходника

```
Returns the anim details selection object, const
```

<a id="sym-44185"></a>

## UAnimDetailsProxyManager::GetAnimDetailsFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 73 · function

```
UE::ControlRigEditor::FAnimDetailsFilter & UAnimDetailsProxyManager::GetAnimDetailsFilter()
```

Границы Ctags · строки 73–73

```
73 Возвращает AnimDetailsFilter
```

<a id="sym-44186"></a>

## UAnimDetailsProxyManager::GetAnimDetailsFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 76 · function

```
const UE::ControlRigEditor::FAnimDetailsFilter & UAnimDetailsProxyManager::GetAnimDetailsFilter() const
```

Границы Ctags · строки 76–76

```
76 Возвращает AnimDetailsFilter
```

<a id="sym-44187"></a>

## UAnimDetailsProxyManager::GetProxiesMemberNameChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 79 · function

```
const FName UAnimDetailsProxyManager::GetProxiesMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UAnimDetailsProxyManager, Proxies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyManager, Proxies)
```

<a id="sym-44188"></a>

## UAnimDetailsProxyManager::GetNavigableWidgetRegistry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 82 · function

```
UE::ControlRigEditor::FAnimDetailsNavigableWidgetRegistry & UAnimDetailsProxyManager::GetNavigableWidgetRegistry()
```

Границы Ctags · строки 82–82

```
82 Возвращает NavigableWidgetRegistry
```

<a id="sym-44189"></a>

## UAnimDetailsProxyManager::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 86 · prototype

```
void UAnimDetailsProxyManager::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0045.md#sym-44143)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-44190"></a>

## UAnimDetailsProxyManager::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 87 · prototype

```
void UAnimDetailsProxyManager::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0045.md#sym-44144)

<a id="sym-44191"></a>

## UAnimDetailsProxyManager::ClearSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 91 · prototype

```
void UAnimDetailsProxyManager::ClearSequencer()
```

[Разбор связанной реализации](symbols-0045.md#sym-44145)

Комментарий исходника

```
Clears the sequencer. This is useful to suspend this proxy manager.
```

<a id="sym-44192"></a>

## UAnimDetailsProxyManager::UpdateSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 94 · prototype

```
bool UAnimDetailsProxyManager::UpdateSequencer()
```

[Разбор связанной реализации](symbols-0045.md#sym-44146)

Комментарий исходника

```
Updates the sequencer this manager uses. Returns true if a sequencer was set successfully
```

<a id="sym-44193"></a>

## UAnimDetailsProxyManager::SetupBingings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 97 · prototype

```
void UAnimDetailsProxyManager::SetupBingings()
```

[Разбор связанной реализации](symbols-0045.md#sym-44147)

Комментарий исходника

```
Binds to other objects' events to update on their changes
```

<a id="sym-44194"></a>

## UAnimDetailsProxyManager::ReleaseBindings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 100 · prototype

```
void UAnimDetailsProxyManager::ReleaseBindings()
```

[Разбор связанной реализации](symbols-0045.md#sym-44148)

Комментарий исходника

```
Releases bindings to other objects' events
```

<a id="sym-44195"></a>

## UAnimDetailsProxyManager::OnControlRigShapeActorsRecreated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 103 · prototype

```
void UAnimDetailsProxyManager::OnControlRigShapeActorsRecreated()
```

[Разбор связанной реализации](symbols-0045.md#sym-44149)

Комментарий исходника

```
Called when control rig shape actors were recreated
```

<a id="sym-44196"></a>

## UAnimDetailsProxyManager::OnControlRigSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 106 · prototype

```
void UAnimDetailsProxyManager::OnControlRigSelectionChanged(UControlRig * ControlRig,const FRigElementKey & RigElementKey,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-0045.md#sym-44151)

Комментарий исходника

```
Called when a control rig element was selected
```

<a id="sym-44197"></a>

## UAnimDetailsProxyManager::OnSequencerSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 109 · prototype

```
void UAnimDetailsProxyManager::OnSequencerSelectionChanged(TArray<FGuid> ObjectGuids)
```

[Разбор связанной реализации](symbols-0045.md#sym-44152)

Комментарий исходника

```
Called when the sequencer selection changed
```

<a id="sym-44198"></a>

## UAnimDetailsProxyManager::OnControlRigControlAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 112 · prototype

```
void UAnimDetailsProxyManager::OnControlRigControlAdded(UControlRig * ControlRig,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0045.md#sym-44150)

Комментарий исходника

```
Called when a control rig was added
```

<a id="sym-44199"></a>

## UAnimDetailsProxyManager::OnObjectsReplaced

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 115 · prototype

```
void UAnimDetailsProxyManager::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0045.md#sym-44153)

Комментарий исходника

```
Called from the editor when a blueprint object replacement has occurred. Useful to restore the control rig for proxies when it was replaced.
```

<a id="sym-44200"></a>

## UAnimDetailsProxyManager::ForceUpdateProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 118 · prototype

```
void UAnimDetailsProxyManager::ForceUpdateProxies()
```

[Разбор связанной реализации](symbols-0045.md#sym-44154)

Комментарий исходника

```
Updates all proxies.
```

<a id="sym-44201"></a>

## UAnimDetailsProxyManager::ForceUpdateProxyValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 121 · prototype

```
void UAnimDetailsProxyManager::ForceUpdateProxyValues()
```

[Разбор связанной реализации](symbols-0045.md#sym-44160)

Комментарий исходника

```
Updates the proxy values.
```

<a id="sym-44202"></a>

## UAnimDetailsProxyManager::RemoveInvalidProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 124 · prototype

```
void UAnimDetailsProxyManager::RemoveInvalidProxies()
```

[Разбор связанной реализации](symbols-0045.md#sym-44161)

Комментарий исходника

```
Removes any invalid proxy
```

<a id="sym-44203"></a>

## UAnimDetailsProxyManager::GetOrCreateControlRigProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 127 · prototype

```
UAnimDetailsProxyBase * UAnimDetailsProxyManager::GetOrCreateControlRigProxy(UControlRig * ControlRig,FRigControlElement * ControlElement)
```

[Разбор связанной реализации](symbols-0045.md#sym-44163)

Комментарий исходника

```
Creates or updates a control rig proxy. Will reuse and update sequencer proxies with their related control rig element.
```

<a id="sym-44204"></a>

## UAnimDetailsProxyManager::GetOrCreateSequencerProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 130 · prototype

```
UAnimDetailsProxyBase * UAnimDetailsProxyManager::GetOrCreateSequencerProxy(UObject * BoundObject,UMovieScenePropertyTrack * PropertyTrack,const TSharedPtr<FTrackInstancePropertyBindings> & Binding)
```

[Разбор связанной реализации](symbols-0045.md#sym-44165)

Комментарий исходника

```
Creates or updates a sequencer proxy.
```

<a id="sym-44205"></a>

## UAnimDetailsProxyManager::NewProxyFromType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 133 · prototype

```
UAnimDetailsProxyBase * UAnimDetailsProxyManager::NewProxyFromType(UAnimDetailsProxyManager * Owner,ERigControlType ControlType,const TObjectPtr<UEnum> & InEnumPtr,const FName & ProxyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44167)

Комментарий исходника

```
Creates a new anim details proxy
```

<a id="sym-44206"></a>

## UAnimDetailsProxyManager::ReevaluateConstraints

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 136 · prototype

```
void UAnimDetailsProxyManager::ReevaluateConstraints()
```

[Разбор связанной реализации](symbols-0045.md#sym-44168)

Комментарий исходника

```
Reevaluates constraints
```

<a id="sym-44207"></a>

## UAnimDetailsProxyManager::TryGetControlTypeFromTrackType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 139 · prototype

```
bool UAnimDetailsProxyManager::TryGetControlTypeFromTrackType(const UMovieScenePropertyTrack & InPropertyTrack,ERigControlType & OutControlRigType) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44169)

Комментарий исходника

```
Tries to get a supported control type that is used for the specified property track.
```

<a id="sym-44208"></a>

## UAnimDetailsProxyManager::GetPropertyTracks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 142 · prototype

```
TMap<FGuid,TArray<UMovieScenePropertyTrack * >> UAnimDetailsProxyManager::GetPropertyTracks(const TSharedRef<ISequencer> & Sequencer,const TArray<FGuid> & ObjectGuids) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44170)

Комментарий исходника

```
Returns a map of object guids with their sequencer property tracks
```

<a id="sym-44209"></a>

## UAnimDetailsProxyManager::GetBoundObjectsFromTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 145 · prototype

```
TArray<UObject * > UAnimDetailsProxyManager::GetBoundObjectsFromTrack(const TSharedRef<ISequencer> & Sequencer,const FGuid & ObjectGuid) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44173)

Комментарий исходника

```
Returns a an array of objects bound in sequencer which match provided object id
```

<a id="sym-44210"></a>

## UAnimDetailsProxyManager::AddProxyToExternalSelectionIfValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsProxyManager.h, строка 148 · prototype

```
void UAnimDetailsProxyManager::AddProxyToExternalSelectionIfValid(UAnimDetailsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0045.md#sym-44174)

Комментарий исходника

```
Convenience to add a proxy to ExternalSelection, only if the proxy is valid
```

<a id="sym-44211"></a>

## UE::ControlRigEditor::SelectionUtils::GetControlElementChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 30 · function

```
TOptional<FString> UE::ControlRigEditor::SelectionUtils::GetControlElementChannelName(const TArray<FString> & CurveNameFragments,const FRigControlElement * ControlElement)
```

AST · строки 30–70

```
33 Если (ControlElement->Settings.ControlType == ERigControlType::ScaleFloat || ControlElement->Settings.ControlType == ERigControlType::Float || ControlElement->Settings.ControlType == ERigControlType::Bool || ControlElement->Settings.ControlType == ERigControlType::Integer)
38   Если (CurveNameFragments[0] == ControlElement->GetKey().Name)
40     Если (ControlElement->Settings.ControlType == ERigControlType::ScaleFloat || ControlElement->Settings.ControlType == ERigControlType::Float)
43       Возвращает FString(TEXT("Float"))
45     Если (ControlElement->Settings.ControlType == ERigControlType::Bool)
47       Возвращает FString(TEXT("Bool"))
49     Если (ControlElement->Settings.ControlType == ERigControlType::Integer)
51       Возвращает FString(TEXT("Integer"))
55 Иначе
55   Если (CurveNameFragments.Num() > 1)
57     Если (CurveNameFragments[0] == ControlElement->GetKey().Name)
59       Если (CurveNameFragments.Num() == 3)
61         Возвращает CurveNameFragments[1] + "." + CurveNameFragments[2]
63       Иначе
63         Если (CurveNameFragments.Num() == 2)
65           Возвращает CurveNameFragments[1]
69 Возвращает TOptional<FString>()
```

<a id="sym-44212"></a>

## UE::ControlRigEditor::SelectionUtils::GetSelectedControlRigSections

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 73 · function

```
void UE::ControlRigEditor::SelectionUtils::GetSelectedControlRigSections(UMovieSceneSection * InSection,const FName & ControlName,TArray<UMovieSceneSection * > & OutSections)
```

AST · строки 73–91

```
75 Объявляет — UMovieSceneTrack* OwnerTrack = InSection ? InSection->GetTypedOuter<UMovieSceneTrack>() : nullptr;
76 Если (OwnerTrack)
78   Объявляет — TArray<UMovieSceneSection*> TrackSections = OwnerTrack->GetAllSections();
79   Перебор — for (UMovieSceneSection* Section : TrackSections)
81     Если (UMovieSceneControlRigParameterSection* CRSection = Cast<UMovieSceneControlRigParameterSection>(Section))
83       Если ((Section->IsActive() || Section == InSection) && CRSection->GetControlNameMask(ControlName))
86         Вызывает OutSections.Add(Section)
```

<a id="sym-44213"></a>

## FAnimDetailsSelectionPropertyData::FAnimDetailsSelectionPropertyData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 94 · function

```
FAnimDetailsSelectionPropertyData::FAnimDetailsSelectionPropertyData(const FName & InPropertyName)
```

AST · строки 94–96

```
95 Инициализирует — : PropertyName(InPropertyName)
96 Пустое тело функции.
```

<a id="sym-44214"></a>

## FAnimDetailsSelectionPropertyData::AddProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 98 · function

```
void FAnimDetailsSelectionPropertyData::AddProxy(UAnimDetailsProxyBase * Proxy)
```

AST · строки 98–104

```
100 Если (Proxy)
102   Вызывает WeakProxies.Add(Proxy)
```

<a id="sym-44215"></a>

## UAnimDetailsSelection::UAnimDetailsSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 106 · function

```
UAnimDetailsSelection::UAnimDetailsSelection()
```

AST · строки 106–113

```
108 Если (UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>())
110   Вызывает ProxyManager->GetOnProxiesChanged().AddUObject(this, &UAnimDetailsSelection::OnProxiesChanged)
111   Вызывает ProxyManager->GetAnimDetailsFilter().GetOnFilterChanged().AddUObject(this, &UAnimDetailsSelection::OnFilterChanged)
```

<a id="sym-44216"></a>

## UAnimDetailsSelection::SelectPropertyInProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 115 · function

```
void UAnimDetailsSelection::SelectPropertyInProxies(const TArray<UAnimDetailsProxyBase * > & Proxies,const FName & PropertyName,const EAnimDetailsSelectionType SelectionType)
```

AST · строки 115–198

```
117 Если (bIsChangingSelection)
119   Завершает вызов без значения
121 Объявляет — const TGuardValue<bool> SelectionGuard(bIsChangingSelection, true);
124 Объявляет — const FName PropertyID = MakeCommonPropertyID(Proxies, PropertyName);
125 Объявляет — FAnimDetailsSelectionPropertyData* PropertyDataPtr = PropertyIDToPropertyDataMap.Find(PropertyID);
126 Если (Proxies.IsEmpty() || !PropertyDataPtr)
128   Завершает вызов без значения
132 Если (SelectionType == EAnimDetailsSelectionType::Select || SelectionType == EAnimDetailsSelectionType::Toggle)
135   Объявляет — const bool bSelect = !PropertyDataPtr->IsSelected();
136   Вызывает PropertyDataPtr->SetSelected(bSelect)
138   Записывает в AnchorPropertyID значение PropertyID
140 Иначе
140   Если (SelectionType == EAnimDetailsSelectionType::SelectRange)
142     Объявляет — const FAnimDetailsSelectionPropertyData* AnchorPropertyDataPtr = PropertyIDToPropertyDataMap.Find(AnchorPropertyID);
143     Объявляет — const bool bAnchorSelected = AnchorPropertyDataPtr && AnchorPropertyDataPtr->IsSelected();
145     Если (bAnchorSelected)
148       Объявляет — bool bSelect = false;
149       Перебор — for (TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
151         Если (PropertyIDToPropertyDataPair.Key == PropertyID || PropertyIDToPropertyDataPair.Key == AnchorPropertyID)
154           Вызывает PropertyIDToPropertyDataPair.Value.SetSelected(true)
155           Записывает в bSelect значение PropertyID == AnchorPropertyID ? !PropertyIDToPropertyDataPair.Value.IsSelected() : !bSelect
157         Иначе
159           Вызывает PropertyIDToPropertyDataPair.Value.SetSelected(bSelect)
163     Иначе
166       Объявляет — bool bUnselect = false;
167       Перебор — for (TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
169         Если (PropertyIDToPropertyDataPair.Key == PropertyID || PropertyIDToPropertyDataPair.Key == AnchorPropertyID)
172           Вызывает PropertyIDToPropertyDataPair.Value.SetSelected(false)
174           Записывает в bUnselect значение PropertyID == AnchorPropertyID ? false : !bUnselect
176         Иначе
176           Если (bUnselect)
178             Вызывает PropertyIDToPropertyDataPair.Value.SetSelected(false)
183   Иначе
185     Вызывает ensureMsgf(0, TEXT("Unhandled enum value"))
189 Перебор — for (TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
191   Если (!PropertyIDToPropertyDataPair.Value.IsVisible())
193     Вызывает PropertyIDToPropertyDataPair.Value.SetSelected(false)
197 Вызывает RequestPropagateSelectionToCurveEditor()
```

<a id="sym-44217"></a>

## UAnimDetailsSelection::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 200 · function

```
void UAnimDetailsSelection::ClearSelection()
```

AST · строки 200–208

```
202 Перебор — for (TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
204   Вызывает PropertyIDToPropertyDataPair.Value.SetSelected(false)
207 Вызывает RequestPropagateSelectionToCurveEditor()
```

<a id="sym-44218"></a>

## UAnimDetailsSelection::IsPropertySelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 210 · function

```
bool UAnimDetailsSelection::IsPropertySelected(const UAnimDetailsProxyBase * Proxy,const FName & PropertyName) const
```

AST · строки 210–221

```
212 Если (Proxy)
214   Объявляет — const FName PropertyID = Proxy->GetPropertyID(PropertyName);
215   Объявляет — const FAnimDetailsSelectionPropertyData* PropertyDataPtr = PropertyIDToPropertyDataMap.Find(PropertyID);
217   Возвращает PropertyDataPtr ? PropertyDataPtr->IsVisible() && PropertyDataPtr->IsSelected() : false
220 Возвращает false
```

<a id="sym-44219"></a>

## UAnimDetailsSelection::IsPropertySelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 223 · function

```
bool UAnimDetailsSelection::IsPropertySelected(const TSharedRef<IPropertyHandle> & PropertyHandle) const
```

AST · строки 223–247

```
225 Объявляет — const FProperty* Property = PropertyHandle->IsValidHandle() ? PropertyHandle->GetProperty() : nullptr;
226 Если (Property)
228   Объявляет — TArray<UObject*> OuterObjects;
229   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
232   Возвращает Algo::AnyOf(OuterObjects, [Property, this](const UObject* Object) { if (const UAnimDetailsProxyBase* Proxy = Cast<const UAnimDetailsProxyBase>(Object)) { const FName PropertyID = Proxy->GetPropertyID(Property->GetFName()); const FAnimDetailsSelectionPropertyData* PropertyDataPtr = PropertyIDToPropertyDataMap.Find(PropertyID); return PropertyDataPtr ? PropertyDataPtr->IsVisible() && PropertyDataPtr->IsSelected() : false; } return false; })
246 Возвращает false
```

<a id="sym-44220"></a>

## UAnimDetailsSelection::IsPropertySelected::__anon189c55760102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 233 · function

```
UAnimDetailsSelection::IsPropertySelected::__anon189c55760102(const UObject* Object)
```

Лямбда AST · строки 233–243

```
232 Захват лямбды — [Property, this]
234 Если (const UAnimDetailsProxyBase* Proxy = Cast<const UAnimDetailsProxyBase>(Object))
236   Объявляет — const FName PropertyID = Proxy->GetPropertyID(Property->GetFName());
237   Объявляет — const FAnimDetailsSelectionPropertyData* PropertyDataPtr = PropertyIDToPropertyDataMap.Find(PropertyID);
239   Возвращает PropertyDataPtr ? PropertyDataPtr->IsVisible() && PropertyDataPtr->IsSelected() : false
242 Возвращает false
```

<a id="sym-44221"></a>

## UAnimDetailsSelection::GetNumSelectedProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 249 · function

```
int32 UAnimDetailsSelection::GetNumSelectedProperties() const
```

AST · строки 249–258

```
251 Возвращает Algo::CountIf(PropertyIDToPropertyDataMap, [](const TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair) { return PropertyIDToPropertyDataPair.Value.IsVisible() && PropertyIDToPropertyDataPair.Value.IsSelected(); })
```

<a id="sym-44222"></a>

## UAnimDetailsSelection::GetNumSelectedProperties::__anon189c55760202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 253 · function

```
UAnimDetailsSelection::GetNumSelectedProperties::__anon189c55760202(const TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair)
```

Лямбда AST · строки 253–257

```
252 Захват лямбды — []
254 Возвращает PropertyIDToPropertyDataPair.Value.IsVisible() && PropertyIDToPropertyDataPair.Value.IsSelected()
```

<a id="sym-44223"></a>

## UAnimDetailsSelection::IsControlElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 260 · function

```
bool UAnimDetailsSelection::IsControlElementSelected(const UControlRig * ControlRig,const FRigControlElement * ControlElement) const
```

AST · строки 260–280

```
262 Возвращает Algo::AnyOf(PropertyIDToPropertyDataMap, [&ControlRig, &ControlElement](const TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair) { if (!PropertyIDToPropertyDataPair.Value.IsVisible() || !PropertyIDToPropertyDataPair.Value.IsSelected()) { return false; } return Algo::AnyOf(PropertyIDToPropertyDataPair.Value.GetProxiesBeingEdited(), [&ControlRig, &ControlElement](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid() && WeakProxy->GetControlRig() == ControlRig && WeakProxy->GetControlElement() == ControlElement; }); })
```

<a id="sym-44224"></a>

## UAnimDetailsSelection::IsControlElementSelected::__anon189c55760302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 264 · function

```
UAnimDetailsSelection::IsControlElementSelected::__anon189c55760302(const TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair)
```

Лямбда AST · строки 264–279

```
263 Захват лямбды — [&ControlRig, &ControlElement]
265 Если (!PropertyIDToPropertyDataPair.Value.IsVisible() || !PropertyIDToPropertyDataPair.Value.IsSelected())
268   Возвращает false
271 Возвращает Algo::AnyOf(PropertyIDToPropertyDataPair.Value.GetProxiesBeingEdited(), [&ControlRig, &ControlElement](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid() && WeakProxy->GetControlRig() == ControlRig && WeakProxy->GetControlElement() == ControlElement; })
```

<a id="sym-44225"></a>

## UAnimDetailsSelection::IsControlElementSelected::__anon189c55760302::__anon189c55760402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 273 · function

```
UAnimDetailsSelection::IsControlElementSelected::__anon189c55760302::__anon189c55760402(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 273–278

```
272 Захват лямбды — [&ControlRig, &ControlElement]
274 Возвращает WeakProxy.IsValid() && WeakProxy->GetControlRig() == ControlRig && WeakProxy->GetControlElement() == ControlElement
```

<a id="sym-44226"></a>

## UAnimDetailsSelection::GetSelectedProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 282 · function

```
TArray<UAnimDetailsProxyBase * > UAnimDetailsSelection::GetSelectedProxies() const
```

AST · строки 282–303

```
284 Объявляет — TArray<UAnimDetailsProxyBase*> SelectedProxies;
285 Перебор — for (const TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
287   Если (!PropertyIDToPropertyDataPair.Value.IsVisible() || !PropertyIDToPropertyDataPair.Value.IsSelected())
290     Переходит к следующей итерации — continue;
293   Перебор — for (const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy : PropertyIDToPropertyDataPair.Value.GetProxiesBeingEdited())
295     Если (WeakProxy.IsValid())
297       Вызывает SelectedProxies.Add(WeakProxy.Get())
302 Возвращает SelectedProxies
```

<a id="sym-44227"></a>

## UAnimDetailsSelection::OnProxiesChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 305 · function

```
void UAnimDetailsSelection::OnProxiesChanged()
```

AST · строки 305–356

```
307 Объявляет — UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>();
308 Если (!ProxyManager)
310   Завершает вызов без значения
314 Объявляет — const TSharedPtr<ISequencer> Sequencer = ProxyManager->GetSequencer();
315 Если (Sequencer.IsValid())
317   Объявляет — UAnimLayers* AnimLayers = UAnimLayers::HasAnimLayers(Sequencer.Get()) ? UAnimLayers::GetAnimLayers(Sequencer.Get()) : nullptr;
318   Если (AnimLayers != WeakAnimLayers)
320     Если (WeakAnimLayers.IsValid())
322       Вызывает WeakAnimLayers->GetOnSelectionChanged().RemoveAll(this)
325     Если (AnimLayers)
327       Вызывает AnimLayers->GetOnSelectionChanged().AddUObject(this, &UAnimDetailsSelection::OnAnimLayersSelected)
331 Иначе
331   Если (WeakAnimLayers.IsValid())
333     Вызывает WeakAnimLayers->GetOnSelectionChanged().RemoveAll(this)
336 Вызывает PropertyIDToPropertyDataMap.Reset()
338 Перебор — for (const TObjectPtr<UAnimDetailsProxyBase>& Proxy : ProxyManager->GetExternalSelection())
340   Если (!Proxy)
342     Переходит к следующей итерации — continue;
345   Перебор — for (const FName& PropertyName : Proxy->GetPropertyNames())
347     Объявляет — const FName PropertyID = Proxy->GetPropertyID(PropertyName);
349     Объявляет — FAnimDetailsSelectionPropertyData& PropertyData = PropertyIDToPropertyDataMap.FindOrAdd(PropertyID, FAnimDetailsSelectionPropertyData(PropertyName));
350     Вызывает PropertyData.AddProxy(Proxy)
352     Записывает в AnchorPropertyID значение NAME_None
```

<a id="sym-44228"></a>

## UAnimDetailsSelection::OnAnimLayersSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 358 · function

```
void UAnimDetailsSelection::OnAnimLayersSelected()
```

AST · строки 358–390

```
360 Если (OnAnimLayersSelectedTimerHandle.IsValid())
362   Завершает вызов без значения
365 Записывает в RestorePropertyIDToPropertyDataMap значение PropertyIDToPropertyDataMap
367 Записывает в bIsAnimLayersChangingSelection значение true
369 Объявляет — const TWeakObjectPtr<UAnimDetailsSelection> WeakThis = this;
370 Записывает в OnAnimLayersSelectedTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([WeakThis, this]() { if (WeakThis.IsValid()) { bIsAnimLayersChangingSelection = false; // Restore selection from RestorePropertyIDToPropertyDataMap for (const TTuple<FName, FAnimDetailsSelectionPropertyData>& RestoreProperyNameToIndexPair : RestorePropertyIDToPropertyDataMap) { if (FAnimDetailsSelectionPropertyData* NewPropertyDataPtr = PropertyIDToPropertyDataMap.Find(RestoreProperyNameToIndexPair.Key)) { NewPropertyDataPtr->SetSelected(RestoreProperyNameToIndexPair.Value.IsSelected()); } } PropagateSelectionToCurveEditor(); OnAnimLayersSelectedTimerHandle.Invalidate(); } }))
```

<a id="sym-44229"></a>

## UAnimDetailsSelection::OnAnimLayersSelected::__anon189c55760502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 371 · function

```
UAnimDetailsSelection::OnAnimLayersSelected::__anon189c55760502()
```

Лямбда AST · строки 371–389

```
370 Захват лямбды — [WeakThis, this]
372 Если (WeakThis.IsValid())
374   Записывает в bIsAnimLayersChangingSelection значение false
377   Перебор — for (const TTuple<FName, FAnimDetailsSelectionPropertyData>& RestoreProperyNameToIndexPair : RestorePropertyIDToPropertyDataMap)
379     Если (FAnimDetailsSelectionPropertyData* NewPropertyDataPtr = PropertyIDToPropertyDataMap.Find(RestoreProperyNameToIndexPair.Key))
381       Вызывает NewPropertyDataPtr->SetSelected(RestoreProperyNameToIndexPair.Value.IsSelected())
385   Вызывает PropagateSelectionToCurveEditor()
387   Вызывает OnAnimLayersSelectedTimerHandle.Invalidate()
```

<a id="sym-44230"></a>

## UAnimDetailsSelection::OnFilterChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 392 · function

```
void UAnimDetailsSelection::OnFilterChanged()
```

AST · строки 392–416

```
394 Объявляет — UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>();
395 Если (!ProxyManager)
397   Завершает вызов без значения
399 Объявляет — const UE::ControlRigEditor::FAnimDetailsFilter& Filter = ProxyManager->GetAnimDetailsFilter();
401 Перебор — for (TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
403   Объявляет — const FName& PropertyName = PropertyIDToPropertyDataPair.Value.GetProperyName();
404   Объявляет — const TArray<TWeakObjectPtr<UAnimDetailsProxyBase>>& WeakProxies = PropertyIDToPropertyDataPair.Value.GetProxiesBeingEdited();
406   Объявляет — const bool bVisible = Algo::AnyOf(WeakProxies, [&Filter, &PropertyName](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid() && Filter.ContainsProperty(*WeakProxy.Get(), PropertyName); });
414   Вызывает PropertyIDToPropertyDataPair.Value.SetVisible(bVisible)
```

<a id="sym-44231"></a>

## UAnimDetailsSelection::OnFilterChanged::__anon189c55760602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 408 · function

```
UAnimDetailsSelection::OnFilterChanged::__anon189c55760602(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 408–412

```
407 Захват лямбды — [&Filter, &PropertyName]
409 Возвращает WeakProxy.IsValid() && Filter.ContainsProperty(*WeakProxy.Get(), PropertyName)
```

<a id="sym-44232"></a>

## UAnimDetailsSelection::RequestPropagateSelectionToCurveEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 418 · function

```
void UAnimDetailsSelection::RequestPropagateSelectionToCurveEditor()
```

AST · строки 418–426

```
420 Если (ensureMsgf(IsInGameThread(), TEXT("Anim Details selection can only be updated in game thread. Ignoring call")) && !PropagateSelectionToCurveEditorTimerHandle.IsValid())
423   Записывает в PropagateSelectionToCurveEditorTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick( FTimerDelegate::CreateUObject(this, &UAnimDetailsSelection::PropagateSelectionToCurveEditor))
```

<a id="sym-44233"></a>

## UAnimDetailsSelection::PropagateSelectionToCurveEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 428 · function

```
void UAnimDetailsSelection::PropagateSelectionToCurveEditor()
```

AST · строки 428–672

```
430 Если (!ensureMsgf(IsInGameThread(), TEXT("Anim Details selection can only be updated in game thread. Ignoring call")))
432   Завершает вызов без значения
435 Объявляет — using namespace UE::Sequencer;
436 Объявляет — using namespace UE::ControlRigEditor;
438 Вызывает PropagateSelectionToCurveEditorTimerHandle.Invalidate()
440 Объявляет — UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>();
441 Объявляет — const TSharedPtr<ISequencer> Sequencer = ProxyManager ? ProxyManager->GetSequencer() : nullptr;
442 Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer.IsValid() ? Sequencer->GetViewModel() : nullptr;
443 Объявляет — const FCurveEditorExtension* CurveEditorExtension = SequencerViewModel.IsValid() ? SequencerViewModel->CastDynamic<FCurveEditorExtension>() : nullptr;
444 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorExtension ? CurveEditorExtension->GetCurveEditor() : nullptr;
445 Объявляет — const TSharedPtr<SCurveEditorTree> CurveEditorTreeView = CurveEditorExtension ? CurveEditorExtension->GetCurveEditorTreeView() : nullptr;
446 Объявляет — const TSharedPtr<FOutlinerViewModel> OutlinerViewModel = SequencerViewModel ? SequencerViewModel->GetOutliner() : nullptr;
447 Объявляет — const FViewModelPtr OutlinerRootItem = OutlinerViewModel.IsValid() ? OutlinerViewModel->GetRootItem() : nullptr;
448 Если (!ProxyManager || !Sequencer.IsValid() || !SequencerViewModel.IsValid() || !CurveEditorExtension || !CurveEditor.IsValid() || !CurveEditorTreeView.IsValid() || !OutlinerViewModel.IsValid() || !OutlinerRootItem.IsValid())
457   Завершает вызов без значения
462 Объявляет — const TGuardValue<bool> Guard(bIsAnimLayersChangingSelection, true);
465 Вызывает CurveEditor->SetTreeSelection({})
468 Операция — struct FOutlinerExtensionData { UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = nullptr; TViewModelPtr<ITrackExtension> TrackModel; TViewModelPtr<FChannelGroupOutlinerModel> ChannelModel; TViewModelPtr<ICurveEditorTreeItemExtension> CurveEditorItem; TArray<FString> IdentifierFragments; }
478 Объявляет — TArray<FOutlinerExtensionData> OutlinerExtensionDatas;
479 Объявляет — TParentFirstChildIterator<IOutlinerExtension> CachedOutlinerExtenstionIt = OutlinerRootItem->GetDescendantsOfType<IOutlinerExtension>();
480 Цикл — for (TParentFirstChildIterator<IOutlinerExtension> OutlinerExtenstionIt = CachedOutlinerExtenstionIt; OutlinerExtenstionIt; ++OutlinerExtenstionIt)
482   Если (const TViewModelPtr<ITrackExtension> TrackModel = OutlinerExtenstionIt.GetCurrentItem()->FindAncestorOfType<ITrackExtension>())
484     Объявляет — FOutlinerExtensionData ExtensionData;
485     Записывает в ExtensionData.TrackModel значение TrackModel
486     Записывает в ExtensionData.ChannelModel значение CastViewModel<FChannelGroupOutlinerModel>(OutlinerExtenstionIt.GetCurrentItem())
487     Записывает в ExtensionData.CurveEditorItem значение CastViewModel<FChannelGroupOutlinerModel>(OutlinerExtenstionIt.GetCurrentItem())
489     Если (!ExtensionData.TrackModel.IsValid() || !ExtensionData.ChannelModel.IsValid() || !ExtensionData.CurveEditorItem.IsValid())
493       Переходит к следующей итерации — continue;
496     Объявляет — const FName ID = OutlinerExtenstionIt->GetIdentifier();
497     Объявляет — const FString Name = ID.ToString();
498     Вызывает Name.ParseIntoArray(ExtensionData.IdentifierFragments, TEXT("."))
500     Вызывает OutlinerExtensionDatas.Add(ExtensionData)
505 Объявляет — const FAnimDetailsFilter& Filter = ProxyManager->GetAnimDetailsFilter();
506 Объявляет — const bool bAnimDetailsHasSelection = GetNumSelectedProperties() > 0;
507 Перебор — for (const TTuple<FName, FAnimDetailsSelectionPropertyData>& PropertyIDToPropertyDataPair : PropertyIDToPropertyDataMap)
509   Объявляет — const FAnimDetailsSelectionPropertyData& PropertyData = PropertyIDToPropertyDataPair.Value;
510   Перебор — for (const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy : PropertyIDToPropertyDataPair.Value.GetProxiesBeingEdited())
512     Объявляет — const UAnimDetailsProxyBase* Proxy = WeakProxy.Get();
513     Если (!Proxy)
515       Переходит к следующей итерации — continue;
518     Объявляет — const EControlRigContextChannelToKey ChannelToKeyContext = Proxy->GetChannelToKeyFromPropertyName(PropertyData.GetProperyName());
519     Перебор — for (const FOutlinerExtensionData& OutlinerExtensionData : OutlinerExtensionDatas)
521       Если (UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = Cast<UMovieSceneControlRigParameterTrack>(OutlinerExtensionData.TrackModel->GetTrack()))
523         Если (ControlRigParameterTrack->GetControlRig() != Proxy->GetControlRig() || ControlRigParameterTrack->GetAllSections().IsEmpty())
526           Переходит к следующей итерации — continue;
529         Объявляет — const FRigControlElement* ControlElement = Proxy->GetControlElement();
530         Если (!ControlElement)
532           Переходит к следующей итерации — continue;
535         Объявляет — const TArray<FString>& IdentifierFragments = OutlinerExtensionData.IdentifierFragments;
537         Объявляет — const TOptional<FString> ChannelName = SelectionUtils::GetControlElementChannelName(IdentifierFragments, ControlElement);
538         Если (!ChannelName.IsSet())
540           Переходит к следующей итерации — continue;
543         Объявляет — const EControlRigContextChannelToKey ChannelToKeyFromCurve = Proxy->GetChannelToKeyFromChannelName(ChannelName.GetValue());
544         Объявляет — const TViewModelPtr<ICurveEditorTreeItemExtension>& CurveEditorItem = OutlinerExtensionData.CurveEditorItem;
545         Если (ChannelToKeyContext != ChannelToKeyFromCurve || !CurveEditorItem.IsValid())
547           Переходит к следующей итерации — continue;
550         Объявляет — const FCurveEditorTreeItemID CurveEditorTreeItem = CurveEditorItem->GetCurveEditorItemID();
551         Если (!CurveEditorTreeItem.IsValid())
553           Переходит к следующей итерации — continue;
556         Объявляет — UMovieSceneSection* BaseSection = [ControlRigParameterTrack, ControlElement]() { UMovieSceneSection* Section = ControlRigParameterTrack->GetSectionToKey(ControlElement->GetFName()); if (Section) { return Section; } const TArray<UMovieSceneSection*> AllSections = ControlRigParameterTrack->GetAllSections(); return AllSections.IsEmpty() ? nullptr : AllSections[0]; }();
568         Объявляет — TArray<UMovieSceneSection*> ExistingSections;
569         Вызывает SelectionUtils::GetSelectedControlRigSections(BaseSection, ControlElement->GetFName(), ExistingSections)
573         Объявляет — UMovieSceneSection* SectionToKey = nullptr;
574         Если (ExistingSections.Contains(BaseSection))
576           Записывает в SectionToKey значение BaseSection
578         Иначе
578           Если (!ExistingSections.IsEmpty())
580             Записывает в SectionToKey значение ExistingSections[0]
583         Если (!SectionToKey)
585           Переходит к следующей итерации — continue;
589         Объявляет — const TViewModelPtr<FChannelGroupOutlinerModel>& ChannelModel = OutlinerExtensionData.ChannelModel;
590         Если (!ChannelModel.IsValid() || !ChannelModel->GetChannel(SectionToKey))
593           Переходит к следующей итерации — continue;
596         Объявляет — const bool bPropertyVisible = PropertyData.IsVisible();
597         Объявляет — const bool bPropertySelected = PropertyData.IsSelected();
599         Если (bAnimDetailsHasSelection)
601           Объявляет — const bool bSelected = bAnimDetailsHasSelection ? bPropertyVisible && bPropertySelected : true;
603           Вызывает CurveEditorTreeView->SetItemSelection(CurveEditorTreeItem, bSelected)
605         Иначе
605           Если (const TSharedPtr<FCategoryGroupModel>& CategoryGroupModel = CastViewModel<FCategoryGroupModel>(ChannelModel->GetParent()))
608             Объявляет — const FCurveEditorTreeItemID ParentCurveEditorTreeItem = CategoryGroupModel->GetCurveEditorItemID();
609             Вызывает CurveEditorTreeView->SetItemSelection(ParentCurveEditorTreeItem, true)
612       Иначе
612         Если (OutlinerExtensionData.TrackModel->GetTrack() == Proxy->GetSequencerItem().GetMovieSceneTrack())
614           Если (OutlinerExtensionData.TrackModel->GetTrack()->GetAllSections().IsEmpty())
616             Переходит к следующей итерации — continue;
619           Объявляет — const UMovieSceneSection* SectionToKey = OutlinerExtensionData.TrackModel->GetTrack()->GetSectionToKey() ? OutlinerExtensionData.TrackModel->GetTrack()->GetSectionToKey() : OutlinerExtensionData.TrackModel->GetTrack()->GetAllSections()[0];
624           Объявляет — const TViewModelPtr<FChannelGroupOutlinerModel>& ChannelModel = OutlinerExtensionData.ChannelModel;
625           Если (!ChannelModel.IsValid() || !ChannelModel->GetChannel(SectionToKey))
627             Переходит к следующей итерации — continue;
630           Объявляет — const TArray<FString>& IdentifierFragments = OutlinerExtensionData.IdentifierFragments;
632           Объявляет — FString ChannelName;
633           Если (IdentifierFragments.Num() == 2)
635             Записывает в ChannelName значение IdentifierFragments[0] + "." + IdentifierFragments[1]
637           Иначе
637             Если (IdentifierFragments.Num() == 1)
639               Записывает в ChannelName значение IdentifierFragments[0]
642           Объявляет — const EControlRigContextChannelToKey ChannelToKeyFromCurve = Proxy->GetChannelToKeyFromChannelName(ChannelName);
643           Объявляет — const TViewModelPtr<ICurveEditorTreeItemExtension>& CurveEditorItem = OutlinerExtensionData.CurveEditorItem;
644           Если (ChannelToKeyContext != ChannelToKeyFromCurve || !CurveEditorItem.IsValid())
646             Переходит к следующей итерации — continue;
649           Объявляет — const FCurveEditorTreeItemID CurveEditorTreeItem = CurveEditorItem->GetCurveEditorItemID();
650           Если (CurveEditorTreeItem.IsValid())
652             Объявляет — const bool bPropertyVisible = PropertyData.IsVisible();
653             Объявляет — const bool bPropertySelected = PropertyData.IsSelected();
655             Если (bAnimDetailsHasSelection)
657               Объявляет — const bool bSelected = bAnimDetailsHasSelection ? bPropertyVisible && bPropertySelected : true;
659               Вызывает CurveEditorTreeView->SetItemSelection(CurveEditorTreeItem, bSelected)
661             Иначе
661               Если (const TSharedPtr<FCategoryGroupModel>& CategoryGroupModel = CastViewModel<FCategoryGroupModel>(ChannelModel->GetParent()))
664                 Объявляет — const FCurveEditorTreeItemID ParentCurveEditorTreeItem = CategoryGroupModel->GetCurveEditorItemID();
665                 Вызывает CurveEditorTreeView->SetItemSelection(ParentCurveEditorTreeItem, true)
```

<a id="sym-44234"></a>

## UAnimDetailsSelection::PropagateSelectionToCurveEditor::__anon189c55760702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 557 · function

```
UAnimDetailsSelection::PropagateSelectionToCurveEditor::__anon189c55760702()
```

Лямбда AST · строки 557–566

```
556 Захват лямбды — [ControlRigParameterTrack, ControlElement]
558 Объявляет — UMovieSceneSection* Section = ControlRigParameterTrack->GetSectionToKey(ControlElement->GetFName());
559 Если (Section)
561   Возвращает Section
564 Объявляет — const TArray<UMovieSceneSection*> AllSections = ControlRigParameterTrack->GetAllSections();
565 Возвращает AllSections.IsEmpty() ? nullptr : AllSections[0]
```

<a id="sym-44235"></a>

## UAnimDetailsSelection::MakeCommonPropertyID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 674 · function

```
FName UAnimDetailsSelection::MakeCommonPropertyID(const TArray<UAnimDetailsProxyBase * > & Proxies,const FName & PropertyName) const
```

AST · строки 674–697

```
676 Если (!ensureMsgf(!Proxies.IsEmpty(), TEXT("Unexpected trying to get the common property id for an array of zero anim details proxies")))
678   Возвращает NAME_None
681 Объявляет — const FName FirstPropertyID = Proxies[0] ? Proxies[0]->GetPropertyID(PropertyName) : NAME_None;
682 Объявляет — const bool bValidProxies = Algo::AllOf(Proxies, [&PropertyName, &FirstPropertyID, this](const UAnimDetailsProxyBase* Proxy) { if (ensureMsgf(Proxy, TEXT("Unexpected trying to get the common property id for proxies, but invalid proxies were provided."))) { return Proxy->GetPropertyID(PropertyName) == FirstPropertyID; } return false; });
693 Вызывает ensureMsgf(bValidProxies, TEXT("Cannot find common property ID for proxies. Using first one instead"))
696 Возвращает FirstPropertyID
```

<a id="sym-44236"></a>

## UAnimDetailsSelection::MakeCommonPropertyID::__anon189c55760802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.cpp, строка 684 · function

```
UAnimDetailsSelection::MakeCommonPropertyID::__anon189c55760802(const UAnimDetailsProxyBase* Proxy)
```

Лямбда AST · строки 684–691

```
683 Захват лямбды — [&PropertyName, &FirstPropertyID, this]
685 Если (ensureMsgf(Proxy, TEXT("Unexpected trying to get the common property id for proxies, but invalid proxies were provided.")))
687   Возвращает Proxy->GetPropertyID(PropertyName) == FirstPropertyID
690 Возвращает false
```

<a id="sym-44237"></a>

## FAnimDetailsSelectionPropertyData::FAnimDetailsSelectionPropertyData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 34 · prototype

```
FAnimDetailsSelectionPropertyData::FAnimDetailsSelectionPropertyData()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44238"></a>

## FAnimDetailsSelectionPropertyData::FAnimDetailsSelectionPropertyData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 35 · prototype

```
FAnimDetailsSelectionPropertyData::FAnimDetailsSelectionPropertyData(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44213)

<a id="sym-44239"></a>

## FAnimDetailsSelectionPropertyData::AddProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 38 · prototype

```
void FAnimDetailsSelectionPropertyData::AddProxy(UAnimDetailsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-0045.md#sym-44214)

Комментарий исходника

```
Adds a proxy to this property data
```

<a id="sym-44240"></a>

## FAnimDetailsSelectionPropertyData::IsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 41 · function

```
bool FAnimDetailsSelectionPropertyData::IsSelected() const
```

AST · строки 41–41

```
41 Возвращает bIsSelected
```

<a id="sym-44241"></a>

## FAnimDetailsSelectionPropertyData::SetSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 44 · function

```
void FAnimDetailsSelectionPropertyData::SetSelected(bool bSelected)
```

Выполняет присваивание bIsSelected из bSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bIsSelected значение bSelected
```

<a id="sym-44242"></a>

## FAnimDetailsSelectionPropertyData::IsVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 47 · function

```
bool FAnimDetailsSelectionPropertyData::IsVisible() const
```

AST · строки 47–47

```
47 Возвращает bIsVisible
```

<a id="sym-44243"></a>

## FAnimDetailsSelectionPropertyData::SetVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 50 · function

```
void FAnimDetailsSelectionPropertyData::SetVisible(bool bVisible)
```

Выполняет присваивание bIsVisible из bVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bIsVisible значение bVisible
```

<a id="sym-44244"></a>

## FAnimDetailsSelectionPropertyData::GetProxiesBeingEdited

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 53 · function

```
const TArray<TWeakObjectPtr<UAnimDetailsProxyBase>> & FAnimDetailsSelectionPropertyData::GetProxiesBeingEdited() const
```

Границы Ctags · строки 53–53

```
53 Возвращает WeakProxies
```

<a id="sym-44245"></a>

## FAnimDetailsSelectionPropertyData::GetProperyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 59 · function

```
const FName & FAnimDetailsSelectionPropertyData::GetProperyName() const
```

Границы Ctags · строки 59–59

```
59 Возвращает PropertyName
```

<a id="sym-44246"></a>

## UAnimDetailsSelection::UAnimDetailsSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 93 · prototype

```
UAnimDetailsSelection::UAnimDetailsSelection()
```

[Разбор связанной реализации](symbols-0045.md#sym-44215)

<a id="sym-44247"></a>

## UAnimDetailsSelection::SelectPropertyInProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 96 · prototype

```
void UAnimDetailsSelection::SelectPropertyInProxies(const TArray<UAnimDetailsProxyBase * > & Proxies,const FName & PropertyName,const EAnimDetailsSelectionType SelectionType)
```

[Разбор связанной реализации](symbols-0045.md#sym-44216)

Комментарий исходника

```
Selects the property. Depending on selection type other properties may be selected. Note, all proxies need to share the same detail row ID (ensured).
```

<a id="sym-44248"></a>

## UAnimDetailsSelection::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 99 · prototype

```
void UAnimDetailsSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-0045.md#sym-44217)

Комментарий исходника

```
Clears the selection
```

<a id="sym-44249"></a>

## UAnimDetailsSelection::IsPropertySelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 102 · prototype

```
bool UAnimDetailsSelection::IsPropertySelected(const UAnimDetailsProxyBase * Proxy,const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44218)

Комментарий исходника

```
Returns true if the property is selected. Note, hidden properties are never considered being selected.
```

<a id="sym-44250"></a>

## UAnimDetailsSelection::IsPropertySelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 105 · prototype

```
bool UAnimDetailsSelection::IsPropertySelected(const TSharedRef<IPropertyHandle> & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44219)

Комментарий исходника

```
Returns true if the property is selected. Note, hidden properties are never considered being selected.
```

<a id="sym-44251"></a>

## UAnimDetailsSelection::GetNumSelectedProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 108 · prototype

```
int32 UAnimDetailsSelection::GetNumSelectedProperties() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44221)

Комментарий исходника

```
Returns the number of selected properties
```

<a id="sym-44252"></a>

## UAnimDetailsSelection::IsControlElementSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 111 · prototype

```
bool UAnimDetailsSelection::IsControlElementSelected(const UControlRig * ControlRig,const FRigControlElement * ControlElement) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44223)

Комментарий исходника

```
Returns true if the control element is selected. Note, hidden properties are never considered being selected.
```

<a id="sym-44253"></a>

## UAnimDetailsSelection::GetSelectedProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 114 · prototype

```
TArray<UAnimDetailsProxyBase * > UAnimDetailsSelection::GetSelectedProxies() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44226)

Комментарий исходника

```
Returns the currently selected proxies
```

<a id="sym-44254"></a>

## UAnimDetailsSelection::IsAnimLayersChangingSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 117 · function

```
bool UAnimDetailsSelection::IsAnimLayersChangingSelection() const
```

AST · строки 117–117

```
117 Возвращает bIsAnimLayersChangingSelection
```

<a id="sym-44255"></a>

## UAnimDetailsSelection::OnProxiesChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 121 · prototype

```
void UAnimDetailsSelection::OnProxiesChanged()
```

[Разбор связанной реализации](symbols-0045.md#sym-44227)

Комментарий исходника

```
Called when proxies changed in the proxy manager
```

<a id="sym-44256"></a>

## UAnimDetailsSelection::OnAnimLayersSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 124 · prototype

```
void UAnimDetailsSelection::OnAnimLayersSelected()
```

[Разбор связанной реализации](symbols-0045.md#sym-44228)

Комментарий исходника

```
Called when anim layers were selected
```

<a id="sym-44257"></a>

## UAnimDetailsSelection::OnFilterChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 127 · prototype

```
void UAnimDetailsSelection::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0045.md#sym-44230)

Комментарий исходника

```
Called when the filter changed
```

<a id="sym-44258"></a>

## UAnimDetailsSelection::RequestPropagateSelectionToCurveEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 130 · prototype

```
void UAnimDetailsSelection::RequestPropagateSelectionToCurveEditor()
```

[Разбор связанной реализации](symbols-0045.md#sym-44232)

Комментарий исходника

```
Propagates the selection to curve editor on the next tick
```

<a id="sym-44259"></a>

## UAnimDetailsSelection::PropagateSelectionToCurveEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 133 · prototype

```
void UAnimDetailsSelection::PropagateSelectionToCurveEditor()
```

[Разбор связанной реализации](symbols-0045.md#sym-44233)

Комментарий исходника

```
Propagates the selection to curve editor
```

<a id="sym-44260"></a>

## UAnimDetailsSelection::MakeCommonPropertyID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/AnimDetailsSelection.h, строка 139 · prototype

```
FName UAnimDetailsSelection::MakeCommonPropertyID(const TArray<UAnimDetailsProxyBase * > & Proxies,const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44235)

Комментарий исходника

```
Creates a property ID common to the proxies. Note the proxies are expected to share the same detail row ID (ensured).
This property ID does not relate to any other engine implementation, it is specific to this selection class.
```

<a id="sym-44261"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::FAnimDetailsOverrideDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.cpp, строка 23 · function

```
UE::ControlRigEditor::FAnimDetailsOverrideDetails::FAnimDetailsOverrideDetails()
```

AST · строки 23–26

```
24 Инициализирует — : ControlRigShapeNameList(MakeShared<FControlRigShapeNameList>())
25 Пустое тело функции.
```

<a id="sym-44262"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.cpp, строка 28 · function

```
void UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–36

```
31 Операция — HeaderRow.NameContent() .MaxDesiredWidth(30) [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-44263"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.cpp, строка 38 · function

```
void UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–82

```
41 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized = StructCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
42 Объявляет — const UControlRig* ControlRig = nullptr;
43 Перебор — for(const TWeakObjectPtr<UObject>& ObjectBeingCustomized : ObjectsBeingCustomized)
45   Если (const UAnimDetailsProxyBase* ControlsProxy = Cast<UAnimDetailsProxyBase>(ObjectBeingCustomized.Get()))
47     Записывает в ControlRig значение ControlsProxy->GetControlRig()
48     Если (ControlRig)
50       Выходит из ближайшего цикла или switch — break;
54 Если (ControlRig == nullptr)
56   Завершает вызов без значения
59 Вызывает ControlRigShapeNameList->GenerateShapeLibraryList(ControlRig)
61 Если (ControlRigShapeNameList->ShapeNameList.IsEmpty())
63   Завершает вызов без значения
66 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRigUnit_HierarchyAddControl_ShapeSettings, Color)).ToSharedRef())
68 Объявляет — TSharedPtr<IPropertyHandle> Property = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRigUnit_HierarchyAddControl_ShapeSettings, Name));
69 Если (Property.IsValid())
71   Вызывает ControlRigShapeNameList->CreateShapeLibraryListWidget(StructBuilder, Property)
74 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRigUnit_HierarchyAddControl_ShapeSettings, bVisible)).ToSharedRef())
76 Если (TSharedPtr<IPropertyHandle> TransformHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRigUnit_HierarchyAddControl_ShapeSettings, Transform)))
78   Вызывает StructBuilder.AddProperty(TransformHandle->GetChildHandle(TEXT("Translation")).ToSharedRef())
79   Вызывает StructBuilder.AddProperty(TransformHandle->GetChildHandle(TEXT("Rotation")).ToSharedRef())
80   Вызывает StructBuilder.AddProperty(TransformHandle->GetChildHandle(TEXT("Scale3D")).ToSharedRef())
```

<a id="sym-44264"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.h, строка 20 · function

```
TSharedRef<class IPropertyTypeCustomization> UE::ControlRigEditor::FAnimDetailsOverrideDetails::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FAnimDetailsOverrideDetails())
```

<a id="sym-44265"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::FAnimDetailsOverrideDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.h, строка 25 · prototype

```
UE::ControlRigEditor::FAnimDetailsOverrideDetails::FAnimDetailsOverrideDetails()
```

[Разбор связанной реализации](symbols-0045.md#sym-44261)

<a id="sym-44266"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.h, строка 27 · prototype

```
void UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44262)

<a id="sym-44267"></a>

## UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsOverrideDetails.h, строка 28 · prototype

```
void UE::ControlRigEditor::FAnimDetailsOverrideDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44263)

<a id="sym-44268"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 27 · function

```
FAnimDetailsPropertyRowExtensions & UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FAnimDetailsPropertyRowExtensions Instance;
30 Возвращает Instance
```

<a id="sym-44269"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::~FAnimDetailsPropertyRowExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 33 · function

```
UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::~FAnimDetailsPropertyRowExtensions()
```

Передаёт управление UnregisterRowExtensions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает UnregisterRowExtensions()
```

<a id="sym-44270"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::RegisterRowExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 38 · function

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::RegisterRowExtensions()
```

AST · строки 38–50

```
40 Операция — ++RegistrationCount
41 Если (RegistrationCount > 1)
43   Завершает вызов без значения
46 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(AnimDetailsPropertyRowExtensionsDetails::PropertyEditorModuleName);
47 Объявляет — FOnGenerateGlobalRowExtension& RowExtensionDelegate = PropertyEditorModule.GetGlobalRowExtensionDelegate();
49 Записывает в RowExtensionHandle значение RowExtensionDelegate.AddStatic(&CreatePropertyRowExtension)
```

<a id="sym-44271"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::UnregisterRowExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 52 · function

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::UnregisterRowExtensions()
```

AST · строки 52–72

```
54 Если (RegistrationCount == 0)
56   Завершает вызов без значения
59 Операция — --RegistrationCount
60 Если (RegistrationCount > 0)
62   Завершает вызов без значения
65 Если (RowExtensionHandle.IsValid() && FModuleManager::Get().IsModuleLoaded(AnimDetailsPropertyRowExtensionsDetails::PropertyEditorModuleName))
68   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(AnimDetailsPropertyRowExtensionsDetails::PropertyEditorModuleName);
69   Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Remove(RowExtensionHandle)
70   Вызывает RowExtensionHandle.Reset()
```

<a id="sym-44272"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::CreatePropertyRowExtension

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 74 · function

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::CreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

AST · строки 74–99

```
76 Если (!InArgs.Property && !InArgs.PropertyHandle.IsValid())
79   Завершает вызов без значения
82 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
83 Объявляет — UToolMenu* ContextMenu = ToolMenus ? ToolMenus->FindMenu(UE::PropertyEditor::RowContextMenuName) : nullptr;
85 Если (ToolMenus && ContextMenu)
88   Объявляет — static const TCHAR* DetailViewRowExtensionName = TEXT("AnimDetailsRowExtensionContextSection");
89   Если (ContextMenu->ContainsSection(DetailViewRowExtensionName))
91     Завершает вызов без значения
94   Вызывает ContextMenu->AddDynamicSection( DetailViewRowExtensionName, FNewToolMenuDelegate::CreateStatic(&ExtendContextMenu) )
```

<a id="sym-44273"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 101 · function

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu(UToolMenu * InToolMenu)
```

AST · строки 101–182

```
103 Объявляет — UDetailRowMenuContext* RowMenuContext = InToolMenu->FindContext<UDetailRowMenuContext>();
105 Если (!RowMenuContext)
107   Завершает вызов без значения
110 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
112 Перебор — for (const TSharedPtr<IPropertyHandle>& ContextPropertyHandle : RowMenuContext->PropertyHandles)
114   Если (ContextPropertyHandle.IsValid())
116     Записывает в PropertyHandle значение ContextPropertyHandle
117     Выходит из ближайшего цикла или switch — break;
121 Если (!PropertyHandle.IsValid())
123   Завершает вызов без значения
126 Если (TSharedPtr<IDetailsView> DetailsView = RowMenuContext->DetailsView.Pin())
128   Если (!DetailsView->IsPropertyEditingEnabled())
130     Завершает вызов без значения
134 Если (PropertyHandle->IsEditConst() || !PropertyHandle->IsEditable())
136   Завершает вызов без значения
139 Объявляет — TArray<UObject*> OuterObjects;
140 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
142 Если (OuterObjects.IsEmpty())
144   Завершает вызов без значения
147 Объявляет — UAnimDetailsProxyManager* ProxyManager = OuterObjects[0] ? OuterObjects[0]->GetTypedOuter<UAnimDetailsProxyManager>() : nullptr;
148 Объявляет — UAnimDetailsSelection* AnimDetailsSelection = ProxyManager ? ProxyManager->GetAnimDetailsSelection() : nullptr;
149 Если (!ProxyManager || !AnimDetailsSelection || !AnimDetailsSelection->IsPropertySelected(PropertyHandle.ToSharedRef()))
153   Завершает вызов без значения
156 Объявляет — const FName AnimDetailsMenuName = TEXT("AnimDetails");
157 Объявляет — const FText AnimDetailsSectionName = LOCTEXT("AnimDetailsSection", "Anim Details");
159 Объявляет — FToolMenuSection& Section = InToolMenu->AddSection(AnimDetailsMenuName, AnimDetailsSectionName);
161 Объявляет — TArray<UAnimDetailsProxyBase*> Proxies;
162 Перебор — for (UObject* OuterObject : OuterObjects)
164   Если (UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(OuterObject))
166     Вызывает Proxies.Add(Proxy)
170 Объявляет — const bool bAnyKeyed = Proxies.ContainsByPredicate( [&PropertyHandle](const UAnimDetailsProxyBase* Proxy) { return Proxy->GetPropertyKeyedStatus(*PropertyHandle) != EPropertyKeyedStatus::NotKeyed; });
176 Если (!Proxies.IsEmpty() && bAnyKeyed)
180   Вызывает ExtendContextMenu(Section, PropertyHandle.ToSharedRef(), Proxies)
```

<a id="sym-44274"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 172 · function

```
UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180102(const UAnimDetailsProxyBase* Proxy)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&PropertyHandle]
173 Возвращает Proxy->GetPropertyKeyedStatus(*PropertyHandle) != EPropertyKeyedStatus::NotKeyed
```

<a id="sym-44275"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 184 · function

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu(FToolMenuSection & InSection,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TArray<UAnimDetailsProxyBase * > & InProxies)
```

AST · строки 184–241

```
189 Объявляет — TWeakPtr<IPropertyHandle> WeakPropertyHandle = InPropertyHandle;
191 Объявляет — TArray<TWeakObjectPtr<UAnimDetailsProxyBase>> WeakProxies;
192 Вызывает WeakProxies.Reserve(InProxies.Num())
193 Перебор — for (UAnimDetailsProxyBase* Proxy : InProxies)
195   Вызывает WeakProxies.Add(Proxy)
198 Объявляет — FUIAction RemoveAllKeysAction;
199 Записывает в RemoveAllKeysAction.ExecuteAction значение FExecuteAction::CreateLambda( [WeakProxies, WeakPropertyHandle]() { if (!WeakPropertyHandle.IsValid()) { return; } const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); FScopedTransaction Transaction(LOCTEXT("RemoveAllKeys", "Remove All Keys")); for (const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy : WeakProxies) { if (WeakProxy.IsValid()) { WeakProxy->RemoveAllKeys(*PropertyHandle); } } })
217 Записывает в RemoveAllKeysAction.CanExecuteAction значение FCanExecuteAction::CreateLambda( [WeakProxies, WeakPropertyHandle]() { if (!WeakPropertyHandle.IsValid()) { return false; } const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); return WeakProxies.ContainsByPredicate( [&PropertyHandle](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid() && WeakProxy->GetPropertyKeyedStatus(*PropertyHandle) != EPropertyKeyedStatus::NotKeyed; }); })
233 Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( "RemoveAllKeys", LOCTEXT("RemoveAllKeysLabel", "Remove All Keys"), LOCTEXT("RemoveAllKeysTooltip", "Removes all keys of this channel from the current sequence"), TAttribute<FSlateIcon>(), FToolUIActionChoice(RemoveAllKeysAction), EUserInterfaceActionType::Button ))
```

<a id="sym-44276"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 201 · function

```
UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180202()
```

Лямбда AST · строки 201–215

```
200 Захват лямбды — [WeakProxies, WeakPropertyHandle]
202 Если (!WeakPropertyHandle.IsValid())
204   Завершает вызов без значения
206 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
207 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAllKeys", "Remove All Keys"));
208 Перебор — for (const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy : WeakProxies)
210   Если (WeakProxy.IsValid())
212     Вызывает WeakProxy->RemoveAllKeys(*PropertyHandle)
```

<a id="sym-44277"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 219 · function

```
UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180302()
```

Лямбда AST · строки 219–231

```
218 Захват лямбды — [WeakProxies, WeakPropertyHandle]
220 Если (!WeakPropertyHandle.IsValid())
222   Возвращает false
224 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
225 Возвращает WeakProxies.ContainsByPredicate( [&PropertyHandle](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid() && WeakProxy->GetPropertyKeyedStatus(*PropertyHandle) != EPropertyKeyedStatus::NotKeyed; })
```

<a id="sym-44278"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180302::__anon71754b180402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.cpp, строка 227 · function

```
UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu::__anon71754b180302::__anon71754b180402(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [&PropertyHandle]
228 Возвращает WeakProxy.IsValid() && WeakProxy->GetPropertyKeyedStatus(*PropertyHandle) != EPropertyKeyedStatus::NotKeyed
```

<a id="sym-44279"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::Get

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 21 · prototype

```
FAnimDetailsPropertyRowExtensions & UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::Get()
```

[Разбор связанной реализации](symbols-0045.md#sym-44268)

<a id="sym-44280"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::~FAnimDetailsPropertyRowExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 23 · prototype

```
UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::~FAnimDetailsPropertyRowExtensions()
```

[Разбор связанной реализации](symbols-0045.md#sym-44269)

<a id="sym-44281"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::RegisterRowExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 26 · prototype

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::RegisterRowExtensions()
```

[Разбор связанной реализации](symbols-0045.md#sym-44270)

Комментарий исходника

```
Registers the extensions with the property editor module
```

<a id="sym-44282"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::UnregisterRowExtensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 29 · prototype

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::UnregisterRowExtensions()
```

[Разбор связанной реализации](symbols-0045.md#sym-44271)

Комментарий исходника

```
Unregisters the extensions from the property editor module
```

<a id="sym-44283"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::CreatePropertyRowExtension

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 33 · prototype

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::CreatePropertyRowExtension(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensions)
```

[Разбор связанной реализации](symbols-0045.md#sym-44272)

Комментарий исходника

```
Creates the anim details row extension
```

<a id="sym-44284"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 36 · prototype

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0045.md#sym-44273)

Комментарий исходника

```
Extends the context menu
```

<a id="sym-44285"></a>

## UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsPropertyRowExtensions.h, строка 39 · prototype

```
void UE::ControlRigEditor::FAnimDetailsPropertyRowExtensions::ExtendContextMenu(FToolMenuSection & InSection,const TSharedRef<IPropertyHandle> & InPropertyHandle,const TArray<UAnimDetailsProxyBase * > & InProxies)
```

[Разбор связанной реализации](symbols-0045.md#sym-44275)

Комментарий исходника

```
Extends the context menu for the specific section and property handle for proxies
```

<a id="sym-44286"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::FAnimDetailsProxyDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.cpp, строка 20 · function

```
UE::ControlRigEditor::FAnimDetailsProxyDetails::FAnimDetailsProxyDetails()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-44287"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.cpp, строка 23 · function

```
TSharedRef<IDetailCustomization> UE::ControlRigEditor::FAnimDetailsProxyDetails::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FAnimDetailsProxyDetails>()
```

<a id="sym-44288"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.cpp, строка 28 · function

```
void UE::ControlRigEditor::FAnimDetailsProxyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–157

```
30 Объявляет — TArray<TWeakObjectPtr<UObject>> EditedObjects;
31 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditedObjects)
33 Объявляет — bool bIsIndividual = false;
34 Объявляет — TArray<UAnimDetailsProxyBase*> GroupedProxies;
35 Перебор — for (const TWeakObjectPtr<UObject> WeakProxyObject : EditedObjects)
37   Объявляет — UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(WeakProxyObject.Get());
38   Если (Proxy)
40     Вызывает GroupedProxies.Add(Proxy)
42     Обновляет bIsIndividual операцией |= с Proxy->bIsIndividual
46 Если (GroupedProxies.IsEmpty())
48   Завершает вызов без значения
50 Объявляет — const UAnimDetailsProxyBase* FirstProxy = GroupedProxies[0];
53 Объявляет — FText DisplayNameText;
54 Объявляет — FText TooltipText;
55 Если (GroupedProxies.Num() == 1 && GroupedProxies[0])
58   Записывает в DisplayNameText значение GroupedProxies[0]->GetDisplayNameText(EElementNameDisplayMode::ForceLong)
60 Иначе
62   Объявляет — constexpr int32 MaxNumProxiesInTooltip = 5;
63   Объявляет — TArray<FString> TooltipStrings;
64   Объявляет — TArray<FString> CommonNames;
65   Цикл — for (int32 ProxyIndex = 0; ProxyIndex < GroupedProxies.Num(); ProxyIndex++)
67     Объявляет — const FText LongProxyNameText = GroupedProxies[ProxyIndex]->GetDisplayNameText(EElementNameDisplayMode::ForceLong);
68     Если (TooltipStrings.Num() < MaxNumProxiesInTooltip)
70       Вызывает TooltipStrings.Add(LongProxyNameText.ToString())
73     Объявляет — const FText ShortProxyNameText = GroupedProxies[ProxyIndex]->GetDisplayNameText(EElementNameDisplayMode::ForceShort);
74     Вызывает CommonNames.AddUnique(ShortProxyNameText.ToString())
77   Если (GroupedProxies.Num() > MaxNumProxiesInTooltip)
79     Объявляет — const int32 ExcessAmount = GroupedProxies.Num() - MaxNumProxiesInTooltip;
80     Объявляет — const FText ExcessAmountText = FText::FromString(FString::FromInt(ExcessAmount));
81     Объявляет — const FText ExcessText = FText::Format(LOCTEXT("ExcessProxiesInTooltip", "and {0} more"), ExcessAmountText);
82     Вызывает TooltipStrings.Add(ExcessText.ToString())
85   Записывает в TooltipText значение FText::FromString(FString::Join(TooltipStrings, TEXT("\n")))
87   Если (CommonNames.Num() == 1)
89     Записывает в DisplayNameText значение FText::Format(LOCTEXT("MultipleProxiesWithCommonNameLabel", "{0} (Multiple)"), FText::FromString(CommonNames[0]))
91   Иначе
93     Записывает в DisplayNameText значение LOCTEXT("MultipleProxiesLabel", "Multiple")
98 Объявляет — IDetailCategoryBuilder& NoCategory = DetailBuilder.EditCategory("NoCategory");
99 Вызывает NoCategory.InitiallyCollapsed(false)
101 Если (!bIsIndividual)
103   Объявляет — const FText& NoFilterText = FText::GetEmpty();
104   Операция — NoCategory.AddCustomRow(NoFilterText) .WholeRowContent() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .ToolTipText(TooltipText) .OnMouseButtonDown(this, &FAnimDetailsProxyDetails::OnHeaderCategoryRowClicked) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) [ SNew(STextBlock) .Text(DisplayNameText) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ]
123 Объявляет — const FName CategoryName = FirstProxy->GetCategoryName();
125 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailBuilder.EditCategory(CategoryName);
126 Объявляет — TArray<TSharedRef<IPropertyHandle>> PropertyHandles;
127 Вызывает DefaultCategory.GetDefaultProperties(PropertyHandles)
128 Вызывает DefaultCategory.SetCategoryVisibility(false)
130 Объявляет — IDetailGroup* PropertyGroupPtr = nullptr;
131 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : PropertyHandles)
133   Объявляет — uint32 NumChildren;
134   Вызывает PropertyHandle->GetNumChildren(NumChildren)
136   Если (bIsIndividual && NumChildren < 2)
138     Вызывает NoCategory.AddProperty(PropertyHandle)
140   Иначе
140     Если (bIsIndividual)
142       Если (!PropertyGroupPtr)
144         Объявляет — constexpr bool bForAdvanced = false;
145         Объявляет — constexpr bool bStartExpanded = true;
146         Записывает в PropertyGroupPtr значение &NoCategory.AddGroup(CategoryName, DisplayNameText, bForAdvanced, bStartExpanded)
147         Вызывает PropertyGroupPtr->SetToolTip(TooltipText)
150       Вызывает PropertyGroupPtr->AddPropertyRow(PropertyHandle)
152     Иначе
154       Вызывает NoCategory.AddProperty(PropertyHandle)
```

<a id="sym-44289"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::OnHeaderCategoryRowClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.cpp, строка 159 · function

```
FReply UE::ControlRigEditor::FAnimDetailsProxyDetails::OnHeaderCategoryRowClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 159–171

```
162 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
163 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
164 Объявляет — UAnimDetailsSelection* Selection = ProxyManager ? ProxyManager->GetAnimDetailsSelection() : nullptr;
165 Если (Selection)
167   Вызывает Selection->ClearSelection()
170 Возвращает FReply::Handled()
```

<a id="sym-44290"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::FAnimDetailsProxyDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.h, строка 16 · prototype

```
UE::ControlRigEditor::FAnimDetailsProxyDetails::FAnimDetailsProxyDetails()
```

[Разбор связанной реализации](symbols-0045.md#sym-44286)

<a id="sym-44291"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> UE::ControlRigEditor::FAnimDetailsProxyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0045.md#sym-44287)

Комментарий исходника

```
Creates an instance of this details customization
```

<a id="sym-44292"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.h, строка 23 · prototype

```
void UE::ControlRigEditor::FAnimDetailsProxyDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0045.md#sym-44288)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-44293"></a>

## UE::ControlRigEditor::FAnimDetailsProxyDetails::OnHeaderCategoryRowClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyDetails.h, строка 28 · prototype

```
FReply UE::ControlRigEditor::FAnimDetailsProxyDetails::OnHeaderCategoryRowClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44289)

Комментарий исходника

```
Called when the header category row (the category row we use to mock up a header row) was clicked
```

<a id="sym-44294"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::FAnimDetailsProxyGroupBuilder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 24 · function

```
UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::FAnimDetailsProxyGroupBuilder(const TArray<UAnimDetailsProxyBase * > & Proxies)
```

AST · строки 24–31

```
25 Инициализирует — : TopLevelProxyGroup(FAnimDetailsGroupedProxies(NAME_None))
27 Перебор — for (UAnimDetailsProxyBase* Proxy : Proxies)
29   Вызывает AddProxy(Proxy)
```

<a id="sym-44295"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddTopLevelProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 34 · function

```
void UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddTopLevelProxies(IDetailLayoutBuilder & DetailLayout) const
```

AST · строки 34–47

```
36 Объявляет — const TMap<FName, TArray<UObject*>>& DetailRowIDToProxiesMap = TopLevelProxyGroup.DetailRowIDToProxiesMap;
38 Объявляет — IDetailCategoryBuilder& CategoryBuilder_None = DetailLayout.EditCategory("nocategory");
39 Перебор — for (const TTuple<FName, TArray<UObject*>>& TopLevelDetailRowIDToProxiesPair : DetailRowIDToProxiesMap)
41   Вызывает CategoryBuilder_None.AddExternalObjects( TopLevelDetailRowIDToProxiesPair.Value, EPropertyLocation::Default, FAddPropertyParams() .HideRootObjectNode(true))
```

<a id="sym-44296"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddAttributeProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 50 · function

```
void UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddAttributeProxies(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 50–103

```
54 Объявляет — const bool bOmitAttributeGroupName = !TopLevelProxyGroup.DetailRowIDToProxiesMap.IsEmpty() && AttributeProxyGroups.Num() == 1;
58 Если (bOmitAttributeGroupName)
60   Объявляет — const FText CategoryName = LOCTEXT("AttributeCategoryName", "Attributes");
61   Объявляет — IDetailCategoryBuilder& CategoryBuilder_Attributes = DetailLayout.EditCategory("Attributes", CategoryName);
62   Объявляет — const FAnimDetailsGroupedProxies& AttributeGroup = AttributeProxyGroups[0];
64   Перебор — for (const TTuple<FName, TArray<UObject*>>& DetailRowIDToProxiesPair : AttributeGroup.DetailRowIDToProxiesMap)
66     Вызывает CategoryBuilder_Attributes.AddExternalObjects( DetailRowIDToProxiesPair.Value, EPropertyLocation::Default, FAddPropertyParams() .HideRootObjectNode(true) )
74 Иначе
76   Перебор — for (const FAnimDetailsGroupedProxies& AttributeGroup : AttributeProxyGroups)
78     Объявляет — constexpr bool bForAdvanced = false;
79     Объявляет — constexpr bool bStartExpanded = true;
81     Объявляет — const FText ParentNameText = AttributeGroup.ParentName.IsNone() ? FText::GetEmpty() : FText::FromString(AttributeGroup.ParentName.ToString());
85     Объявляет — const FText CategoryName = ParentNameText.IsEmpty() ? LOCTEXT("CommonAttributeCategoryName", "Attributes") : FText::Format(LOCTEXT("ParentedAttributeCategoryName", "{0} Attributes"), ParentNameText);
89     Объявляет — const FName CategoryID = *(CategoryName.ToString() + FGuid::NewGuid().ToString());
90     Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory(CategoryID, CategoryName);
92     Перебор — for (const TTuple<FName, TArray<UObject*>>& DetailRowIDToProxiesPair : AttributeGroup.DetailRowIDToProxiesMap)
94       Вызывает CategoryBuilder.AddExternalObjects( DetailRowIDToProxiesPair.Value, EPropertyLocation::Default, FAddPropertyParams() .HideRootObjectNode(true) )
```

<a id="sym-44297"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::FAnimDetailsGroupedProxies::FAnimDetailsGroupedProxies

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 109 · function

```
UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::FAnimDetailsGroupedProxies::FAnimDetailsGroupedProxies(const FName & InParentName)
```

AST · строки 109–112

```
110 Инициализирует — : ParentName(InParentName)
111 Пустое тело функции.
```

<a id="sym-44298"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 122 · function

```
void UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddProxy(UAnimDetailsProxyBase * Proxy)
```

AST · строки 122–159

```
124 Если (!Proxy)
126   Завершает вызов без значения
129 Объявляет — const FName DetailsRowID = Proxy->GetDetailRowID();
130 Объявляет — const FName ParentName = GetParentName(Proxy);
132 Объявляет — FAnimDetailsGroupedProxies& ProxyGroup = [Proxy, &ParentName, this]() -> FAnimDetailsGroupedProxies& { if (Proxy->bIsIndividual) { FAnimDetailsGroupedProxies* ProxyGroupPtr = AttributeProxyGroups.FindByPredicate( [&ParentName, Proxy](const FAnimDetailsGroupedProxies& AttributeProxies) { return AttributeProxies.ParentName == ParentName; }); if (ProxyGroupPtr) { return *ProxyGroupPtr; } else { AttributeProxyGroups.Add(FAnimDetailsGroupedProxies(ParentName)); return AttributeProxyGroups.Last(); } } else { return TopLevelProxyGroup; } }();
158 Вызывает ProxyGroup.DetailRowIDToProxiesMap.FindOrAdd(Proxy->GetDetailRowID()).Add(Proxy)
```

<a id="sym-44299"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddProxy::__anonebceef2e0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 133 · function

```
FAnimDetailsGroupedProxies & UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddProxy::__anonebceef2e0102()
```

Лямбда AST · строки 133–156

```
132 Захват лямбды — [Proxy, &ParentName, this]
134 Если (Proxy->bIsIndividual)
136   Объявляет — FAnimDetailsGroupedProxies* ProxyGroupPtr = AttributeProxyGroups.FindByPredicate( [&ParentName, Proxy](const FAnimDetailsGroupedProxies& AttributeProxies) { return AttributeProxies.ParentName == ParentName; });
142   Если (ProxyGroupPtr)
144     Возвращает *ProxyGroupPtr
146   Иначе
148     Вызывает AttributeProxyGroups.Add(FAnimDetailsGroupedProxies(ParentName))
149     Возвращает AttributeProxyGroups.Last()
152 Иначе
154   Возвращает TopLevelProxyGroup
```

<a id="sym-44300"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddProxy::__anonebceef2e0102::__anonebceef2e0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 138 · function

```
UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::AddProxy::__anonebceef2e0102::__anonebceef2e0202(const FAnimDetailsGroupedProxies& AttributeProxies)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [&ParentName, Proxy]
139 Возвращает AttributeProxies.ParentName == ParentName
```

<a id="sym-44301"></a>

## UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::GetParentName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 161 · function

```
FName UE::ControlRigEditor::Private::FAnimDetailsProxyGroupBuilder::GetParentName(UAnimDetailsProxyBase * Proxy) const
```

AST · строки 161–178

```
165 Если (const UObject* BoundObject = Proxy->GetSequencerItem().GetBoundObject())
167   Если (const AActor* Actor = Cast<AActor>(BoundObject))
169     Возвращает Actor->GetFName()
171   Иначе
171     Если (const UActorComponent* Component = Cast<UActorComponent>(BoundObject))
173       Возвращает Component->GetFName()
177 Возвращает NAME_None
```

<a id="sym-44302"></a>

## UE::ControlRigEditor::FAnimDetailProxyManagerDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 186 · function

```
TSharedRef<IDetailCustomization> UE::ControlRigEditor::FAnimDetailProxyManagerDetails::MakeInstance()
```

AST · строки 186–189

```
188 Возвращает MakeShared<FAnimDetailProxyManagerDetails>()
```

<a id="sym-44303"></a>

## UE::ControlRigEditor::FAnimDetailProxyManagerDetails::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.cpp, строка 191 · function

```
void UE::ControlRigEditor::FAnimDetailProxyManagerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 191–209

```
193 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
194 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectsBeingCustomized)
196 Перебор — for (const TWeakObjectPtr<UObject>& ObjectBeingCustomized : ObjectsBeingCustomized)
198   Если (UAnimDetailsProxyManager* ProxyManager = Cast<UAnimDetailsProxyManager>(ObjectBeingCustomized.Get()))
200     Объявляет — FAnimDetailsFilter& Filter = ProxyManager->GetAnimDetailsFilter();
201     Объявляет — const TArray<UAnimDetailsProxyBase*> FilteredProxies = Filter.GetFilteredProxies();
203     Объявляет — Private::FAnimDetailsProxyGroupBuilder ProxyGroupBuilder(FilteredProxies);
205     Вызывает ProxyGroupBuilder.AddTopLevelProxies(DetailLayout)
206     Вызывает ProxyGroupBuilder.AddAttributeProxies(DetailLayout)
```

<a id="sym-44304"></a>

## UE::ControlRigEditor::FAnimDetailProxyManagerDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> UE::ControlRigEditor::FAnimDetailProxyManagerDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0045.md#sym-44302)

Комментарий исходника

```
Creates an instance of this details customization
```

<a id="sym-44305"></a>

## UE::ControlRigEditor::FAnimDetailProxyManagerDetails::CustomizeDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsProxyManagerDetails.h, строка 19 · prototype

```
void UE::ControlRigEditor::FAnimDetailProxyManagerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0045.md#sym-44303)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-44306"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetValueFromComponentIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 23 · function

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetValueFromComponentIndex(const int32 InComponentIndex,const TValueType & InValue,TOptional<float> & OutOptionalValue)
```

AST · строки 23–103

```
25 Если (std::is_same_v<TValueType, float> || std::is_same_v<TValueType, int32>)
27   Записывает в OutOptionalValue значение InValue
29 Иначе
29   Если (std::is_same_v<TValueType, FVector3f>)
31     Записывает в OutOptionalValue значение InValue.Component(InComponentIndex)
33   Иначе
33     Если ( std::is_same_v<TValueType, FRigControlValue::FTransform_Float> || std::is_same_v<TValueType, FRigControlValue::FTransformNoScale_Float> || std::is_same_v<TValueType, FRigControlValue::FEulerTransform_Float>)
38       Объявляет — const FTransform Transform = [&InValue]() { if constexpr ( std::is_same_v<TValueType, FRigControlValue::FTransformNoScale_Float> || std::is_same_v<TValueType, FRigControlValue::FEulerTransform_Float>) { return InValue.ToTransform().ToFTransform(); } else { return InValue.ToTransform(); } }();
52       Если (InComponentIndex == 0)
54         Записывает в OutOptionalValue значение Transform.GetTranslation().X
56       Иначе
56         Если (InComponentIndex == 1)
58           Записывает в OutOptionalValue значение Transform.GetTranslation().Y
60         Иначе
60           Если (InComponentIndex == 2)
62             Записывает в OutOptionalValue значение Transform.GetTranslation().Z
64           Иначе
64             Если (InComponentIndex == 3)
66               Записывает в OutOptionalValue значение Transform.GetRotation().Rotator().Roll
68             Иначе
68               Если (InComponentIndex == 4)
70                 Записывает в OutOptionalValue значение Transform.GetRotation().Rotator().Pitch
72               Иначе
72                 Если (InComponentIndex == 5)
74                   Записывает в OutOptionalValue значение Transform.GetRotation().Rotator().Yaw
78       Если ( std::is_same_v<TValueType, FRigControlValue::FTransform_Float> || std::is_same_v<TValueType, FRigControlValue::FEulerTransform_Float>)
82         Если (InComponentIndex == 6)
84           Записывает в OutOptionalValue значение Transform.GetScale3D().X
86         Иначе
86           Если (InComponentIndex == 7)
88             Записывает в OutOptionalValue значение Transform.GetScale3D().Y
90           Иначе
90             Если (InComponentIndex == 8)
92               Записывает в OutOptionalValue значение Transform.GetScale3D().Z
96     Иначе
98       Вызывает [] <bool SupportedType = false>() { static_assert(SupportedType, "Unsupported type in GetValueFromComponentIndex"); }()
```

<a id="sym-44307"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetValueFromComponentIndex::__anon8f8ca6360102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 39 · function

```
UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetValueFromComponentIndex::__anon8f8ca6360102()
```

Лямбда AST · строки 39–50

```
38 Захват лямбды — [&InValue]
40 Если ( std::is_same_v<TValueType, FRigControlValue::FTransformNoScale_Float> || std::is_same_v<TValueType, FRigControlValue::FEulerTransform_Float>)
44   Возвращает InValue.ToTransform().ToFTransform()
46 Иначе
48   Возвращает InValue.ToTransform()
```

<a id="sym-44308"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetMinMaxValueFromComponentIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 110 · function

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetMinMaxValueFromComponentIndex(const FRigControlElement & InControlElement,const int32 InComponentIndex,const bool bInApplyLimits,TOptional<float> & OutOptionalMin,TOptional<float> & OutOptionalMax)
```

AST · строки 110–138

```
117 Объявляет — const TArray<FRigControlLimitEnabled>& LimitEnabled = InControlElement.Settings.LimitEnabled;
118 Если (!ensureMsgf(LimitEnabled.IsValidIndex(InComponentIndex), TEXT("Invalid value index when trying to get min max from element")))
120   Завершает вызов без значения
123 Объявляет — const bool bWithMinimum = !bInApplyLimits || (!LimitEnabled.IsEmpty() && LimitEnabled[InComponentIndex].bMinimum);
124 Объявляет — const TOptional<TValueType> OptionalMinValue = bWithMinimum ? InControlElement.Settings.MinimumValue.Get<TValueType>() : TOptional<TValueType>();
126 Объявляет — const bool bWithMaxium = !bInApplyLimits || (!LimitEnabled.IsEmpty() && LimitEnabled[InComponentIndex].bMaximum);
127 Объявляет — const TOptional<TValueType> OptionalMaxValue = bWithMaxium ? InControlElement.Settings.MaximumValue.Get<TValueType>() : TOptional<TValueType>();
129 Если (OptionalMinValue.IsSet())
131   Вызывает GetValueFromComponentIndex(InComponentIndex, OptionalMinValue.GetValue(), OutOptionalMin)
134 Если (OptionalMaxValue.IsSet())
136   Вызывает GetValueFromComponentIndex(InComponentIndex, OptionalMaxValue.GetValue(), OutOptionalMax)
```

<a id="sym-44309"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetMinMaxFromControlElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 144 · function

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetMinMaxFromControlElement(const FRigControlElement & InControlElement,const int32 InComponentIndex,const bool bInApplyLimits,TOptional<float> & OutOptionalMin,TOptional<float> & OutOptionalMax)
```

AST · строки 144–192

```
146 Выбор ветви — switch (InControlElement.Settings.ControlType)
148   Ветка ERigControlType::Bool
151     Выходит из ближайшего цикла или switch — break;
153   Ветка ERigControlType::Float
154   Ветка ERigControlType::ScaleFloat
156     Вызывает GetMinMaxValueFromComponentIndex<float>(InControlElement, InComponentIndex, bInApplyLimits, OutOptionalMin, OutOptionalMax)
157     Выходит из ближайшего цикла или switch — break;
159   Ветка ERigControlType::Integer
161     Вызывает GetMinMaxValueFromComponentIndex<int32>(InControlElement, InComponentIndex, bInApplyLimits, OutOptionalMin, OutOptionalMax)
162     Выходит из ближайшего цикла или switch — break;
164   Ветка ERigControlType::Vector2D
165   Ветка ERigControlType::Rotator
166   Ветка ERigControlType::Position
167   Ветка ERigControlType::Scale
169     Вызывает GetMinMaxValueFromComponentIndex<FVector3f>(InControlElement, InComponentIndex, bInApplyLimits, OutOptionalMin, OutOptionalMax)
170     Выходит из ближайшего цикла или switch — break;
172   Ветка ERigControlType::Transform
174     Вызывает GetMinMaxValueFromComponentIndex<FRigControlValue::FTransform_Float>(InControlElement, InComponentIndex, bInApplyLimits, OutOptionalMin, OutOptionalMax)
175     Выходит из ближайшего цикла или switch — break;
177   Ветка ERigControlType::TransformNoScale
179     Вызывает GetMinMaxValueFromComponentIndex<FRigControlValue::FTransformNoScale_Float>(InControlElement, InComponentIndex, bInApplyLimits, OutOptionalMin, OutOptionalMax)
180     Выходит из ближайшего цикла или switch — break;
182   Ветка ERigControlType::EulerTransform
184     Вызывает GetMinMaxValueFromComponentIndex<FRigControlValue::FEulerTransform_Float>(InControlElement, InComponentIndex, bInApplyLimits, OutOptionalMin, OutOptionalMax)
185     Выходит из ближайшего цикла или switch — break;
187   Ветка default
189     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-44310"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetClampMinMaxFromControlElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 197 · function

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetClampMinMaxFromControlElement(const FRigControlElement & InControlElement,const int32 InComponentIndex,TOptional<float> & OutOptionalMin,TOptional<float> & OutOptionalMax)
```

AST · строки 197–201

```
199 Объявляет — constexpr bool bApplyLimits = true;
200 Вызывает GetMinMaxFromControlElement(InControlElement, InComponentIndex, bApplyLimits, OutOptionalMin, OutOptionalMax)
```

<a id="sym-44311"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetUIMinMaxFromControlElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 207 · function

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::Private::GetUIMinMaxFromControlElement(const FRigControlElement & InControlElement,const int32 InComponentIndex,TOptional<float> & OutOptionalMin,TOptional<float> & OutOptionalMax)
```

AST · строки 207–211

```
209 Объявляет — constexpr bool bApplyLimits = false;
210 Вызывает GetMinMaxFromControlElement(InControlElement, InComponentIndex, bApplyLimits, OutOptionalMin, OutOptionalMax)
```

<a id="sym-44312"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::SetInstancedPropertyMetaData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.cpp, строка 214 · function

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::SetInstancedPropertyMetaData(const UAnimDetailsProxyBase & TemplateProxy,const TSharedRef<IPropertyHandle> & ValuePropertyHandle)
```

AST · строки 214–309

```
216 Если (!CVarAnimDetailsUseExternalPropertyMetadata.GetValueOnGameThread())
218   Завершает вызов без значения
221 Объявляет — const FProperty* Property = ValuePropertyHandle->GetProperty();
222 Если (!Property)
224   Завершает вызов без значения
226 Объявляет — const FName PropertyName = Property->GetFName();
228 Объявляет — const UControlRig* ControlRig = TemplateProxy.GetControlRig();
229 Объявляет — const FRigControlElement* ControlElement = TemplateProxy.GetControlElement();
230 Если (ControlRig && ControlElement)
233   Вызывает ValuePropertyHandle->SetInstanceMetaData("LinearDeltaSensitivity", FString::Printf(TEXT("%f"), 1.0f))
234   Вызывает ValuePropertyHandle->SetInstanceMetaData("SliderExponent", FString::Printf(TEXT("%f"), 1.0f))
237   Объявляет — const int32 ComponentIndex = TemplateProxy.GetPropertyNames().IndexOfByKey(PropertyName);
239   Объявляет — TOptional<float> ClampMin;
240   Объявляет — TOptional<float> ClampMax;
241   Вызывает Private::GetClampMinMaxFromControlElement(*ControlElement, ComponentIndex, ClampMin, ClampMax)
243   Объявляет — TOptional<float> UIMin;
244   Объявляет — TOptional<float> UIMax;
247   Если (ControlElement->IsAnimationChannel())
249     Вызывает Private::GetUIMinMaxFromControlElement(*ControlElement, ComponentIndex, UIMin, UIMax)
253   Объявляет — const bool bWithRange = UIMin.IsSet() && UIMax.IsSet();
254   Объявляет — const bool bWithDeltaMetadata = !ValuePropertyHandle->GetMetaData("Delta").IsEmpty();
255   Если (!bWithRange && !bWithDeltaMetadata)
257     Вызывает ValuePropertyHandle->SetInstanceMetaData("Delta", FString::Printf(TEXT("%f"), .5f))
260   Если (ClampMin.IsSet())
262     Вызывает ValuePropertyHandle->SetInstanceMetaData("ClampMin", FString::Printf(TEXT("%f"), ClampMin.GetValue()))
265   Если (UIMin.IsSet())
267     Вызывает ValuePropertyHandle->SetInstanceMetaData("UIMin", FString::Printf(TEXT("%f"), UIMin.GetValue()))
270   Если (ClampMax.IsSet())
272     Вызывает ValuePropertyHandle->SetInstanceMetaData("ClampMax", FString::Printf(TEXT("%f"), ClampMax.GetValue()))
275   Если (UIMax.IsSet())
277     Вызывает ValuePropertyHandle->SetInstanceMetaData("UIMax", FString::Printf(TEXT("%f"), UIMax.GetValue()))
280 Иначе
280   Если (const FProperty* SequencerProperty = TemplateProxy.GetSequencerItem().GetProperty())
283     Если (const TMap<FName, FString>* PropertyMetadatas = SequencerProperty->GetMetaDataMap())
285       Объявляет — static const TSet<FName> SupprtedMetadataNames = { "DisplayName", "Tooltip", "SliderExponent", "LinearDeltaSensitivity", "Delta", "ClampMin", "ClampMax", "UIMin", "UIMax", "Units" };
299       Перебор — for (const TTuple<FName, FString>& PropertyMetadata : *PropertyMetadatas)
301         Если (SupprtedMetadataNames.Contains(PropertyMetadata.Key) && !PropertyMetadata.Value.IsEmpty())
304           Вызывает ValuePropertyHandle->SetInstanceMetaData(PropertyMetadata.Key, PropertyMetadata.Value)
```

<a id="sym-44313"></a>

## UE::ControlRigEditor::AnimDetailsMetaDataUtil::SetInstancedPropertyMetaData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsSetInstancedPropertyMetadata.h, строка 13 · prototype

```
void UE::ControlRigEditor::AnimDetailsMetaDataUtil::SetInstancedPropertyMetaData(const UAnimDetailsProxyBase & TemplateProxy,const TSharedRef<IPropertyHandle> & ValuePropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44312)

Комментарий исходника

```
Sets property meta data for the property instance from the data in the template proxy, for example min and max values.
```

<a id="sym-44314"></a>

## UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 30 · function

```
UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler(const TSharedRef<IPropertyHandle> & InStructPropertyHandle,const TArray<TWeakPtr<SWidget>> & InWeakWidgets)
```

AST · строки 30–73

```
31 Инициализирует — : WeakStructPropertyHandle(InStructPropertyHandle) , WeakWidgets(InWeakWidgets)
34 Если (WeakWidgets.IsEmpty())
36   Завершает вызов без значения
39 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [this](float DeltaTime) { check(!WeakWidgets.IsEmpty()); const TSharedPtr<SWidget> FirstWidget = WeakWidgets[0].Pin(); if (!FirstWidget.IsValid()) { return false; } if (!WeakStructPropertyHandle.IsValid()) { return false; } const EVisibility Visibility = WeakStructPropertyHandle.Pin()->IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed; if (FirstWidget->GetVisibility() != Visibility) { for (const TWeakPtr<SWidget>& WeaWidget : WeakWidgets) { if (WeaWidget.IsValid()) { WeaWidget.Pin()->SetVisibility(Visibility); } } } return true; } ))
```

<a id="sym-44315"></a>

## UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler::__anon01d219810102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 41 · function

```
UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler::__anon01d219810102(float DeltaTime)
```

Лямбда AST · строки 41–71

```
40 Захват лямбды — [this]
42 Вызывает check(!WeakWidgets.IsEmpty())
44 Объявляет — const TSharedPtr<SWidget> FirstWidget = WeakWidgets[0].Pin();
45 Если (!FirstWidget.IsValid())
47   Возвращает false
50 Если (!WeakStructPropertyHandle.IsValid())
52   Возвращает false
55 Объявляет — const EVisibility Visibility = WeakStructPropertyHandle.Pin()->IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed;
59 Если (FirstWidget->GetVisibility() != Visibility)
61   Перебор — for (const TWeakPtr<SWidget>& WeaWidget : WeakWidgets)
63     Если (WeaWidget.IsValid())
65       Вызывает WeaWidget.Pin()->SetVisibility(Visibility)
70 Возвращает true
```

<a id="sym-44316"></a>

## UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::~FAnimDetailsChildWidgetVisiblityHandler

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 75 · function

```
UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::~FAnimDetailsChildWidgetVisiblityHandler()
```

AST · строки 75–81

```
77 Если (TickerHandle.IsValid())
79   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-44317"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 84 · function

```
TSharedRef<IPropertyTypeCustomization> UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeInstance()
```

AST · строки 84–87

```
86 Возвращает MakeShared<FAnimDetailsValueCustomization>()
```

<a id="sym-44318"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 89 · function

```
void UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 89–269

```
94 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
95 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
97 Если (!ProxyManager || IsStructPropertyHiddenByFilter(InStructPropertyHandle))
100   Вызывает InStructPropertyHandle->MarkHiddenByCustomization()
101   Завершает вызов без значения
104 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InStructBuilder.GetParentCategory();
105 Записывает в DetailBuilder значение &CategoryBuilder.GetParentLayout()
107 Записывает в StructPropertyHandle значение InStructPropertyHandle
109 Объявляет — const bool bHasMultipleChildHandles = SortedChildHandles.Num() > 1;
113 Если (bHasMultipleChildHandles && !GetDefault<UAnimDetailsSettings>()->bExpandTransformProperties && ShouldUseTransformPropertyExpansion(InStructPropertyHandle))
117   Объявляет — const TWeakPtr<IPropertyHandle> WeakStructPropertyHandle = InStructPropertyHandle;
118   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [WeakStructPropertyHandle](const float InDeltaTime) { const TSharedPtr<IPropertyHandle> StructPropertyHandle = WeakStructPropertyHandle.Pin(); if (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && StructPropertyHandle->IsExpanded()) { StructPropertyHandle->SetExpanded(false); } return false; }))
133 Объявляет — TArray<TWeakPtr<SWidget>> ChildContentWidgets;
134 Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildHandles.Num(); ++ChildIndex)
136   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = SortedChildHandles[ChildIndex];
138   Если (IsChildPropertyHiddenByFilter(ChildHandle))
140     Переходит к следующей итерации — continue;
143   Объявляет — TArray<UObject*> OuterObjects;
144   Вызывает ChildHandle->GetOuterObjects(OuterObjects)
146   Объявляет — UAnimDetailsProxyBase* FirstProxy = OuterObjects.IsEmpty() ? nullptr : Cast<UAnimDetailsProxyBase>(OuterObjects[0]);
147   Если (!FirstProxy)
149     Переходит к следующей итерации — continue;
152   Вызывает AnimDetailsMetaDataUtil::SetInstancedPropertyMetaData(*FirstProxy, ChildHandle)
154   Объявляет — const FText PropertyDisplayText = [bHasMultipleChildHandles, FirstProxy, &ChildHandle, this]() { // Draw the proxy display name if the property has only one child. if (!bHasMultipleChildHandles) { if (FirstProxy) { const UControlRig* ControlRig = FirstProxy->GetControlRig(); const URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr; const FRigControlElement* ControlElement = FirstProxy->GetControlElement(); if (ControlRig && Hierarchy && ControlElement) { // For single control rig controls, show the show the short element name constexpr EElementNameDisplayMode NameDisplayMode = EElementNameDisplayMode::ForceShort; return Hierarchy->GetDisplayNameForUI(ControlElement, NameDisplayMode); } else if (const UMovieSceneTrack* Track = FirstProxy->GetSequencerItem().GetMovieSceneTrack()) { // For single sequencer bindings, show the track name return Track->GetDisplayName(); } } } return ChildHandle->GetPropertyDisplayName(); }();
183   Объявляет — const TSharedRef<SWidget> ValueWidget = MakeChildWidget(InStructPropertyHandle, ChildHandle);
184   Если (bHasMultipleChildHandles)
186     Вызывает ChildContentWidgets.Add(ValueWidget)
189   Вызывает InStructBuilder.AddProperty(ChildHandle) .CustomWidget() .NameContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SAnimDetailsPropertySelectionBorder, *ProxyManager, ChildHandle) .NavigateToWidget(ValueWidget) [ SNew(STextBlock) .Text(PropertyDisplayText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SAnimDetailsPropertySelectionBorder, *ProxyManager, ChildHandle) .NavigateToWidget(ValueWidget) .RequiresModifierKeys(true) [ ValueWidget ] ] .ExtensionContent() [ ChildHandle->CreateDefaultPropertyButtonWidgets() ] .OverrideResetToDefault( FResetToDefaultOverride::Create ( TAttribute<bool>::CreateSP(this, &FAnimDetailsValueCustomization::IsResetToDefaultVisible, ChildHandle.ToWeakPtr()), FSimpleDelegate::CreateSP(this, &FAnimDetailsValueCustomization::OnResetToDefaultClicked, ChildHandle.ToWeakPtr()) )) .CopyAction( FUIAction( FExecuteAction::CreateLambda([WeakChildHandle = ChildHandle->AsWeak()] { const TSharedPtr<IPropertyHandle> PropertyHandle = WeakChildHandle.IsValid() ? WeakChildHandle.Pin() : nullptr; FString Value; if (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() && PropertyHandle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success) { FPropertyEditorClipboard::ClipboardCopy(*Value); } }), FCanExecuteAction::CreateLambda([]() { return true; }) ) ) .PasteAction( FUIAction( FExecuteAction::CreateLambda([WeakChildHandle = ChildHandle->AsWeak()] { const TSharedPtr<IPropertyHandle> PropertyHandle = WeakChildHandle.IsValid() ? WeakChildHandle.Pin() : nullptr; FString Value; if (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle()) { FString ClipboardContent; FPropertyEditorClipboard::ClipboardPaste(ClipboardContent); PropertyHandle->SetValueFromFormattedString(ClipboardContent); } }), FCanExecuteAction::CreateLambda([]() { const bool bShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); return !bShiftDown; }) ) )
268 Записывает в ChildContentVisibilityHandler значение MakeUnique<Private::FAnimDetailsChildWidgetVisiblityHandler>(InStructPropertyHandle, ChildContentWidgets)
```

<a id="sym-44319"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 120 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810202(const float InDeltaTime)
```

Лямбда AST · строки 120–129

```
119 Захват лямбды — [WeakStructPropertyHandle]
121 Объявляет — const TSharedPtr<IPropertyHandle> StructPropertyHandle = WeakStructPropertyHandle.Pin();
122 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && StructPropertyHandle->IsExpanded())
126   Вызывает StructPropertyHandle->SetExpanded(false)
128 Возвращает false
```

<a id="sym-44320"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 155 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810302()
```

Лямбда AST · строки 155–179

```
154 Захват лямбды — [bHasMultipleChildHandles, FirstProxy, &ChildHandle, this]
157 Если (!bHasMultipleChildHandles)
159   Если (FirstProxy)
161     Объявляет — const UControlRig* ControlRig = FirstProxy->GetControlRig();
162     Объявляет — const URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
163     Объявляет — const FRigControlElement* ControlElement = FirstProxy->GetControlElement();
164     Если (ControlRig && Hierarchy && ControlElement)
167       Объявляет — constexpr EElementNameDisplayMode NameDisplayMode = EElementNameDisplayMode::ForceShort;
168       Возвращает Hierarchy->GetDisplayNameForUI(ControlElement, NameDisplayMode)
170     Иначе
170       Если (const UMovieSceneTrack* Track = FirstProxy->GetSequencerItem().GetMovieSceneTrack())
173         Возвращает Track->GetDisplayName()
178 Возвращает ChildHandle->GetPropertyDisplayName()
```

<a id="sym-44321"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 226 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810402
```

Лямбда AST · строки 226–236

```
225 Захват лямбды — [WeakChildHandle = ChildHandle->AsWeak()]
227 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakChildHandle.IsValid() ? WeakChildHandle.Pin() : nullptr;
229 Объявляет — FString Value;
230 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() && PropertyHandle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
234   Вызывает FPropertyEditorClipboard::ClipboardCopy(*Value)
```

<a id="sym-44322"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 238 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810502()
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — []
239 Возвращает true
```

<a id="sym-44323"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 246 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810602
```

Лямбда AST · строки 246–258

```
245 Захват лямбды — [WeakChildHandle = ChildHandle->AsWeak()]
247 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakChildHandle.IsValid() ? WeakChildHandle.Pin() : nullptr;
249 Объявляет — FString Value;
250 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
253   Объявляет — FString ClipboardContent;
254   Вызывает FPropertyEditorClipboard::ClipboardPaste(ClipboardContent)
256   Вызывает PropertyHandle->SetValueFromFormattedString(ClipboardContent)
```

<a id="sym-44324"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 260 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren::__anon01d219810702()
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — []
261 Объявляет — const bool bShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
262 Возвращает !bShiftDown
```

<a id="sym-44325"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 271 · function

```
void UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & InRow)
```

AST · строки 271–369

```
273 Объявляет — constexpr TCHAR ShowOnlyInnerPropertiesMetaDataName[] = TEXT("ShowOnlyInnerProperties");
274 Объявляет — bool bShowHeader = !InStructPropertyHandle->HasMetaData(ShowOnlyInnerPropertiesMetaDataName);
275 Если (!bShowHeader || IsStructPropertyHiddenByFilter(InStructPropertyHandle))
278   Завершает вызов без значения
281 Записывает в StructPropertyHandle значение InStructPropertyHandle
283 Объявляет — const bool bHasMultipleChildHandles = SortedChildHandles.Num() > 1;
285 Если (bHasMultipleChildHandles && GetDefault<UAnimDetailsSettings>()->bExpandTransformProperties && ShouldUseTransformPropertyExpansion(InStructPropertyHandle))
289   Вызывает InRow.ShouldAutoExpand(true)
293 Объявляет — const float DesiredWidth = 125.f * SortedChildHandles.Num();
295 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
297 Вызывает InRow.NameContent() [ MakePropertyNameWidget(InStructPropertyHandle) ] .PasteAction(FUIAction( FExecuteAction::CreateLambda([]() { checkNoEntry(); }), FCanExecuteAction::CreateLambda([]() { return false; })) ) .ValueContent() .MinDesiredWidth(DesiredWidth) .MaxDesiredWidth(DesiredWidth) [ SAssignNew(HorizontalBox, SHorizontalBox) .Visibility(this, &FAnimDetailsValueCustomization::GetVisibilityFromExpansionState) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, StructPropertyHandle.ToWeakPtr()) ] .OverrideResetToDefault( FResetToDefaultOverride::Create ( TAttribute<bool>::CreateSP(this, &FAnimDetailsValueCustomization::IsResetToDefaultVisible, StructPropertyHandle.ToWeakPtr()), FSimpleDelegate::CreateSP(this, &FAnimDetailsValueCustomization::OnResetToDefaultClicked, StructPropertyHandle.ToWeakPtr()) ))
327 Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildHandles.Num(); ++ChildIndex)
329   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = SortedChildHandles[ChildIndex];
330   Объявляет — FProperty* Property = ChildHandle->GetProperty();
331   Если (!Property)
333     Переходит к следующей итерации — continue;
336   Объявляет — const TSharedRef<SWidget> ChildWidget = MakeChildWidget(InStructPropertyHandle, ChildHandle);
339   Если (IsChildPropertyHiddenByFilter(ChildHandle))
341     Вызывает ChildWidget->SetEnabled(false)
342     Вызывает ChildWidget->SetToolTipText(LOCTEXT("PropertyNotInFilterTooltip", "Excluded by search"))
345   Объявляет — const bool bLastChild = SortedChildHandles.Num() - 1 == ChildIndex;
346   Если (ChildHandle->GetPropertyClass() == FBoolProperty::StaticClass())
348     Операция — HorizontalBox->AddSlot() .Padding(FMargin(0.f, 2.f, bLastChild ? 0.f : 3.f, 2.f)) .AutoWidth() // keep the check box slots small [ ChildWidget ]
355   Иначе
357     Если (ChildHandle->GetPropertyClass() == FDoubleProperty::StaticClass())
359       Вызывает NumericEntryBoxWidgetList.Add(ChildWidget)
362     Операция — HorizontalBox->AddSlot() .Padding(FMargin(0.f, 2.f, bLastChild ? 0.f : 3.f, 2.f)) [ ChildWidget ]
```

<a id="sym-44326"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow::__anon01d219810802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 303 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow::__anon01d219810802()
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — []
304 Вызывает checkNoEntry()
```

<a id="sym-44327"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow::__anon01d219810902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 307 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow::__anon01d219810902()
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — []
308 Возвращает false
```

<a id="sym-44328"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakePropertyNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 371 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::FAnimDetailsValueCustomization::MakePropertyNameWidget(const TSharedRef<IPropertyHandle> & InStructPropertyHandle) const
```

AST · строки 371–392

```
373 Объявляет — uint32 NumChildren;
374 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
377 Если (NumChildren == 1)
379   Объявляет — TArray<UObject*> OuterObjects;
380   Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
381   Объявляет — const UAnimDetailsProxyBase* OuterProxy = OuterObjects.IsEmpty() ? nullptr : Cast<UAnimDetailsProxyBase>(OuterObjects[0]);
382   Если (OuterProxy)
384     Возвращает SNew(STextBlock) .Text(OuterProxy->GetDisplayNameText()) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont"))
391 Возвращает InStructPropertyHandle->CreatePropertyNameWidget()
```

<a id="sym-44329"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeChildWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 394 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeChildWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 394–443

```
398 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
400 Если (!Property)
402   Возвращает SNullWidget::NullWidget
405 Объявляет — const FName PropertyName = Property->GetFName();
406 Объявляет — const FFieldClass* PropertyClass = PropertyHandle->GetPropertyClass();
407 Объявляет — const FLinearColor LabelColor = GetColorFromProperty(PropertyName);
408 Объявляет — const TSharedRef<SWidget> Label = SAnimDetailsValueNumeric<double>::BuildNarrowColorLabel(LabelColor);
410 Если (PropertyClass == FDoubleProperty::StaticClass())
412   Возвращает SNew(SAnimDetailsValueNumeric<double>, PropertyHandle) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, PropertyHandle.ToWeakPtr()) .LabelPadding(FMargin(3)) .LabelLocation(SAnimDetailsValueNumeric<double>::ELabelLocation::Inside) .Label() [ Label ]
422 Иначе
422   Если (PropertyClass == FInt64Property::StaticClass())
424     Возвращает SNew(SAnimDetailsValueNumeric<int64>, PropertyHandle) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, PropertyHandle.ToWeakPtr()) .LabelPadding(FMargin(3)) .LabelLocation(SAnimDetailsValueNumeric<int64>::ELabelLocation::Inside) .Label() [ Label ]
434   Иначе
434     Если (PropertyClass == FBoolProperty::StaticClass())
436       Возвращает SNew(SAnimDetailsValueBoolean, PropertyHandle) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, PropertyHandle.ToWeakPtr())
441 Вызывает ensureMsgf(false, TEXT("Unsupported property class, cannot create an Anim Detail Values customization."))
442 Возвращает SNullWidget::NullWidget
```

<a id="sym-44330"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsStructPropertyHiddenByFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 445 · function

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::IsStructPropertyHiddenByFilter(const TSharedRef<class IPropertyHandle> & InStructPropertyHandle) const
```

AST · строки 445–453

```
447 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
448 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
450 Возвращает ProxyManager && !ProxyManager->GetAnimDetailsFilter().ContainsStructProperty(InStructPropertyHandle)
```

<a id="sym-44331"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsChildPropertyHiddenByFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 455 · function

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::IsChildPropertyHiddenByFilter(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

AST · строки 455–463

```
457 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
458 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
460 Возвращает ProxyManager && !ProxyManager->GetAnimDetailsFilter().ContainsProperty(InPropertyHandle)
```

<a id="sym-44332"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::GetVisibilityFromExpansionState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 465 · function

```
EVisibility UE::ControlRigEditor::FAnimDetailsValueCustomization::GetVisibilityFromExpansionState() const
```

AST · строки 465–469

```
467 Объявляет — const bool bExpanded = StructPropertyHandle.IsValid() && StructPropertyHandle->IsExpanded();
468 Возвращает bExpanded ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-44333"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::GetColorFromProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 471 · function

```
FLinearColor UE::ControlRigEditor::FAnimDetailsValueCustomization::GetColorFromProperty(const FName & PropertyName) const
```

AST · строки 471–495

```
473 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, X) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))
478   Возвращает SNumericEntryBox<double>::RedLabelBackgroundColor
480 Иначе
480   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, Y) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))
485     Возвращает SNumericEntryBox<double>::GreenLabelBackgroundColor
487   Иначе
487     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))
491       Возвращает SNumericEntryBox<double>::BlueLabelBackgroundColor
494 Возвращает FLinearColor::White
```

<a id="sym-44334"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsResetToDefaultVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 497 · function

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::IsResetToDefaultVisible(const TWeakPtr<IPropertyHandle> WeakPropertyHandle) const
```

AST · строки 497–522

```
499 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.IsValid() ? WeakPropertyHandle.Pin() : nullptr;
500 Объявляет — const FProperty* Property = PropertyHandle.IsValid() ? PropertyHandle->GetProperty() : nullptr;
501 Если (!PropertyHandle.IsValid() || !Property)
504   Возвращает false
507 Объявляет — const FName PropertyName = Property->GetFName();
509 Объявляет — TArray<UObject*> OuterObjects;
510 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
512 Возвращает Algo::AnyOf(OuterObjects, [&PropertyName](const UObject* OuterObject) { if (const UAnimDetailsProxyBase* Proxy = Cast<const UAnimDetailsProxyBase>(OuterObject)) { return Proxy && !Proxy->HasDefaultValue(PropertyName); } return false; })
```

<a id="sym-44335"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsResetToDefaultVisible::__anon01d219810a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 514 · function

```
UE::ControlRigEditor::FAnimDetailsValueCustomization::IsResetToDefaultVisible::__anon01d219810a02(const UObject* OuterObject)
```

Лямбда AST · строки 514–521

```
513 Захват лямбды — [&PropertyName]
515 Если (const UAnimDetailsProxyBase* Proxy = Cast<const UAnimDetailsProxyBase>(OuterObject))
517   Возвращает Proxy && !Proxy->HasDefaultValue(PropertyName)
520 Возвращает false
```

<a id="sym-44336"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::OnResetToDefaultClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 524 · function

```
void UE::ControlRigEditor::FAnimDetailsValueCustomization::OnResetToDefaultClicked(const TWeakPtr<IPropertyHandle> WeakPropertyHandle)
```

AST · строки 524–558

```
526 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.IsValid() ? WeakPropertyHandle.Pin() : nullptr;
527 Объявляет — const FProperty* Property = PropertyHandle.IsValid() ? PropertyHandle->GetProperty() : nullptr;
528 Если (!PropertyHandle.IsValid() || !Property)
531   Завершает вызов без значения
534 Объявляет — const FName PropertyName = Property->GetFName();
536 Объявляет — TArray<UObject*> OuterObjects;
537 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
539 Объявляет — const FScopedTransaction ResetValueToDefaultTransaction(LOCTEXT("ResetValueToDefaultTransaction", "Reset Value To Default"));
542 Перебор — for (UObject* OuterObject : OuterObjects)
544   Если (UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(OuterObject))
546     Вызывает Proxy->Modify()
547     Вызывает Proxy->ResetPropertyToDefault(PropertyName)
551 Перебор — for (UObject* OuterObject : OuterObjects)
553   Если (UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(OuterObject))
555     Вызывает Proxy->PropagateValues()
```

<a id="sym-44337"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::ShouldUseTransformPropertyExpansion

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.cpp, строка 560 · function

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::ShouldUseTransformPropertyExpansion(const TSharedRef<IPropertyHandle> & InStructPropertyHandle)
```

AST · строки 560–570

```
562 Объявляет — const FStructProperty* const StructProperty = CastField<FStructProperty>(InStructPropertyHandle->GetProperty());
563 Если (StructProperty && StructProperty->Struct)
565   Возвращает StructProperty->Struct == FAnimDetailsLocation::StaticStruct() || StructProperty->Struct == FAnimDetailsRotation::StaticStruct() || StructProperty->Struct == FAnimDetailsScale::StaticStruct()
569 Возвращает false
```

<a id="sym-44338"></a>

## UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 24 · prototype

```
UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44339"></a>

## UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 25 · prototype

```
UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::FAnimDetailsChildWidgetVisiblityHandler(const TSharedRef<IPropertyHandle> & InStructPropertyHandle,const TArray<TWeakPtr<SWidget>> & InWeakWidgets)
```

[Разбор связанной реализации](symbols-0045.md#sym-44314)

<a id="sym-44340"></a>

## UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::~FAnimDetailsChildWidgetVisiblityHandler

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 27 · prototype

```
UE::ControlRigEditor::Private::FAnimDetailsChildWidgetVisiblityHandler::~FAnimDetailsChildWidgetVisiblityHandler()
```

[Разбор связанной реализации](symbols-0045.md#sym-44316)

<a id="sym-44341"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 43 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0045.md#sym-44317)

Комментарий исходника

```
Creates an instance of this struct customization
```

<a id="sym-44342"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 47 · prototype

```
void UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeHeaderRow(TSharedRef<IPropertyHandle> & StructPropertyHandle,FDetailWidgetRow & Row)
```

[Разбор связанной реализации](symbols-0045.md#sym-44325)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-44343"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 48 · prototype

```
void UE::ControlRigEditor::FAnimDetailsValueCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44318)

<a id="sym-44344"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeChildWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::FAnimDetailsValueCustomization::MakeChildWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44329)

<a id="sym-44345"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::MakePropertyNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::FAnimDetailsValueCustomization::MakePropertyNameWidget(const TSharedRef<IPropertyHandle> & InStructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44328)

Комментарий исходника

```
Makes a widget to display the property name
```

<a id="sym-44346"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsStructPropertyHiddenByFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 57 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::IsStructPropertyHiddenByFilter(const TSharedRef<IPropertyHandle> & InStructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44330)

Комментарий исходника

```
Returns true if this struct is hidden by the filter
```

<a id="sym-44347"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsChildPropertyHiddenByFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 60 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::IsChildPropertyHiddenByFilter(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44331)

Комментарий исходника

```
Returns true if this struct is hidden by the filter
```

<a id="sym-44348"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::GetVisibilityFromExpansionState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 63 · prototype

```
EVisibility UE::ControlRigEditor::FAnimDetailsValueCustomization::GetVisibilityFromExpansionState() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44332)

Комментарий исходника

```
Returns visible if the value struct is expanded, collapsed otherwise
```

<a id="sym-44349"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::GetColorFromProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 66 · prototype

```
FLinearColor UE::ControlRigEditor::FAnimDetailsValueCustomization::GetColorFromProperty(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44333)

Комментарий исходника

```
Gets a color from the property
```

<a id="sym-44350"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::ShouldUseTransformPropertyExpansion

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 69 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::ShouldUseTransformPropertyExpansion(const TSharedRef<IPropertyHandle> & InStructPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44337)

Комментарий исходника

```
Determines whether the transform property should use an expanded layout for its UI in property customizations
```

<a id="sym-44351"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::IsResetToDefaultVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 72 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsValueCustomization::IsResetToDefaultVisible(const TWeakPtr<IPropertyHandle> WeakPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44334)

Комментарий исходника

```
Returns true if the property handle's reset to default button is visible
```

<a id="sym-44352"></a>

## UE::ControlRigEditor::FAnimDetailsValueCustomization::OnResetToDefaultClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueCustomization.h, строка 75 · prototype

```
void UE::ControlRigEditor::FAnimDetailsValueCustomization::OnResetToDefaultClicked(const TWeakPtr<IPropertyHandle> WeakPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44336)

Комментарий исходника

```
Called when the property handle's reset to default button was clicked
```

<a id="sym-44353"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FAnimDetailsValueEnumCustomization>()
```

<a id="sym-44354"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 19 · function

```
void UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–81

```
21 Если (IsStructPropertyHiddenByFilter(InStructPropertyHandle))
23   Вызывает InStructPropertyHandle->MarkHiddenByCustomization()
24   Завершает вызов без значения
27 Записывает в EnumIndexPropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimDetailsEnum, EnumIndex))
28 Если (!ensureMsgf(EnumIndexPropertyHandle.IsValid(), TEXT("Unexpected cannot get enum index property handle for FAnimDetailsEnum")))
30   Завершает вызов без значения
33 Объявляет — const UEnum* EnumType = GetEnumType();
34 Если (!EnumType)
36   Завершает вызов без значения
39 Операция — HeaderRow .NameContent() .VAlign(VAlign_Center) [ MakePropertyNameWidget(InStructPropertyHandle) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SEnumComboBox, EnumType) .OnEnumSelectionChanged(this, &FAnimDetailsValueEnumCustomization::OnEnumValueChanged) .CurrentValue(this, &FAnimDetailsValueEnumCustomization::GetEnumIndex) ] + SOverlay::Slot() [ SNew(SComboButton) .Visibility_Lambda([this]() { int32 EnumIndex = 0; if (EnumIndexPropertyHandle.IsValid() && EnumIndexPropertyHandle->IsValidHandle() && EnumIndexPropertyHandle->GetValue(EnumIndex) == FPropertyAccess::Success) { return EVisibility::Collapsed; } return EVisibility::HitTestInvisible; }) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) .ButtonContent() [ SNew(STextBlock) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(NSLOCTEXT("FAnimDetailsValueEnumCustomization", "MultipleValuesText", "Multiple Values")) ] ] ]
```

<a id="sym-44355"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeHeader::__anon1e2273360102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 61 · function

```
UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeHeader::__anon1e2273360102()
```

Лямбда AST · строки 61–71

```
60 Захват лямбды — [this]
62 Объявляет — int32 EnumIndex = 0;
63 Если (EnumIndexPropertyHandle.IsValid() && EnumIndexPropertyHandle->IsValidHandle() && EnumIndexPropertyHandle->GetValue(EnumIndex) == FPropertyAccess::Success)
67   Возвращает EVisibility::Collapsed
70 Возвращает EVisibility::HitTestInvisible
```

<a id="sym-44356"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 83 · function

```
void UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-44357"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakePropertyNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 86 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakePropertyNameWidget(const TSharedRef<IPropertyHandle> & InStructPropertyHandle) const
```

AST · строки 86–103

```
88 Объявляет — TArray<UObject*> OuterObjects;
89 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
91 Объявляет — const UAnimDetailsProxyBase* OuterProxy = OuterObjects.IsEmpty() ? nullptr : Cast<UAnimDetailsProxyBase>(OuterObjects[0]);
92 Если (OuterProxy)
94   Возвращает SNew(STextBlock) .Text(InStructPropertyHandle->GetPropertyDisplayName()) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont"))
99 Иначе
101   Возвращает SNullWidget::NullWidget
```

<a id="sym-44358"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::OnEnumValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 105 · function

```
void UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::OnEnumValueChanged(int32 InValue,ESelectInfo::Type InSelectInfo)
```

AST · строки 105–111

```
107 Если (EnumIndexPropertyHandle.IsValid() && EnumIndexPropertyHandle->IsValidHandle())
109   Вызывает EnumIndexPropertyHandle->SetValue(InValue)
```

<a id="sym-44359"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::IsStructPropertyHiddenByFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 113 · function

```
bool UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::IsStructPropertyHiddenByFilter(const TSharedRef<class IPropertyHandle> & InStructPropertyHandle) const
```

AST · строки 113–121

```
115 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
116 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
118 Возвращает ProxyManager && !ProxyManager->GetAnimDetailsFilter().ContainsStructProperty(InStructPropertyHandle)
```

<a id="sym-44360"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 123 · function

```
const UEnum * UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumType() const
```

AST · строки 123–135

```
125 Если (EnumIndexPropertyHandle.IsValid() && EnumIndexPropertyHandle->IsValidHandle())
127   Объявляет — TArray<UObject*> OuterObjects;
128   Вызывает EnumIndexPropertyHandle->GetOuterObjects(OuterObjects)
130   Объявляет — UAnimDetailsProxyEnum* EnumProxy = OuterObjects.IsEmpty() ? nullptr : Cast<UAnimDetailsProxyEnum>(OuterObjects[0]);
131   Возвращает EnumProxy ? EnumProxy->Enum.EnumType : nullptr
134 Возвращает nullptr
```

<a id="sym-44361"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.cpp, строка 137 · function

```
int32 UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumIndex() const
```

AST · строки 137–148

```
139 Объявляет — int32 EnumIndex = 0;
140 Если (EnumIndexPropertyHandle.IsValid() && EnumIndexPropertyHandle->IsValidHandle() && EnumIndexPropertyHandle->GetValue(EnumIndex) == FPropertyAccess::Success)
144   Возвращает EnumIndex
147 Возвращает 0
```

<a id="sym-44362"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0045.md#sym-44353)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-44363"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 25 · prototype

```
void UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44354)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-44364"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 26 · prototype

```
void UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44356)

<a id="sym-44365"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakePropertyNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::MakePropertyNameWidget(const TSharedRef<IPropertyHandle> & InStructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44357)

Комментарий исходника

```
Makes a widget to display the property name
```

<a id="sym-44366"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::IsStructPropertyHiddenByFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 34 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::IsStructPropertyHiddenByFilter(const TSharedRef<IPropertyHandle> & InStructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44359)

Комментарий исходника

```
Returns true if this struct is hidden by the filter
```

<a id="sym-44367"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::OnEnumValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 37 · prototype

```
void UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::OnEnumValueChanged(int32 InValue,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0045.md#sym-44358)

Комментарий исходника

```
Called when the enum value changed
```

<a id="sym-44368"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 40 · prototype

```
const UEnum * UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumType() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44360)

Комментарий исходника

```
Returns the enum type
```

<a id="sym-44369"></a>

## UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Customizations/AnimDetailsValueEnumCustomization.h, строка 43 · prototype

```
int32 UE::ControlRigEditor::FAnimDetailsValueEnumCustomization::GetEnumIndex() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44361)

Комментарий исходника

```
Returns the current enum index
```

<a id="sym-44370"></a>

## UE::ControlRigEditor::KeyUtils::ChannelIndicesFromMask

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 43 · function

```
TArray<int32,TFixedAllocator<9>> UE::ControlRigEditor::KeyUtils::ChannelIndicesFromMask(EControlRigContextChannelToKey Mask)
```

AST · строки 43–56

```
45 Объявляет — TArray<int32, TFixedAllocator<9>> Indices;
46 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::TranslationX))
46   Вызывает Indices.Add(0)
47 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::TranslationY))
47   Вызывает Indices.Add(1)
48 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::TranslationZ))
48   Вызывает Indices.Add(2)
49 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::RotationX))
49   Вызывает Indices.Add(3)
50 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::RotationY))
50   Вызывает Indices.Add(4)
51 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::RotationZ))
51   Вызывает Indices.Add(5)
52 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::ScaleX))
52   Вызывает Indices.Add(6)
53 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::ScaleY))
53   Вызывает Indices.Add(7)
54 Если (EnumHasAnyFlags(Mask, EControlRigContextChannelToKey::ScaleZ))
54   Вызывает Indices.Add(8)
55 Возвращает Indices
```

<a id="sym-44371"></a>

## UE::ControlRigEditor::KeyUtils::ForEachChannelToKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 59 · function

```
void UE::ControlRigEditor::KeyUtils::ForEachChannelToKey(const UControlRig * ControlRig,const FName & ControlName,const UMovieSceneControlRigParameterSection * Section,EControlRigContextChannelToKey ChannelToKey,const TFunctionRef<void (FMovieSceneFloatChannel *)> Function)
```

AST · строки 59–158

```
66 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ControlName) : nullptr;
67 Если (!ControlElement)
69   Завершает вызов без значения
72 Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatChannels = FControlRigSequencerHelpers::GetFloatChannels(ControlRig, ControlName, Section);
74 Выбор ветви — switch (ControlElement->Settings.ControlType)
76   Ветка ERigControlType::Float
77   Ветка ERigControlType::ScaleFloat
78   Ветка ERigControlType::Vector2D
80     Перебор — for (FMovieSceneFloatChannel* Channel : FloatChannels)
82       Если (Channel)
84         Вызывает Function(Channel)
87     Выходит из ближайшего цикла или switch — break;
89   Ветка ERigControlType::Position
90   Ветка ERigControlType::Transform
91   Ветка ERigControlType::TransformNoScale
92   Ветка ERigControlType::EulerTransform
94     Объявляет — const TArray<EControlRigContextChannelToKey, TFixedAllocator<9>> TransformLayout = { EControlRigContextChannelToKey::TranslationX, EControlRigContextChannelToKey::TranslationY, EControlRigContextChannelToKey::TranslationZ, EControlRigContextChannelToKey::RotationX, EControlRigContextChannelToKey::RotationY, EControlRigContextChannelToKey::RotationZ, EControlRigContextChannelToKey::ScaleX, EControlRigContextChannelToKey::ScaleY, EControlRigContextChannelToKey::ScaleZ };
107     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FloatChannels.Num() && ChannelIndex < TransformLayout.Num(); ChannelIndex++)
109       Если (EnumHasAnyFlags(ChannelToKey, TransformLayout[ChannelIndex]) && FloatChannels[ChannelIndex])
112         Вызывает Function(FloatChannels[ChannelIndex])
115     Выходит из ближайшего цикла или switch — break;
117   Ветка ERigControlType::Rotator
119     Объявляет — const TArray<EControlRigContextChannelToKey, TFixedAllocator<3>> RotatorLayout = { EControlRigContextChannelToKey::RotationX, EControlRigContextChannelToKey::RotationY, EControlRigContextChannelToKey::RotationZ, };
126     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FloatChannels.Num() && ChannelIndex < RotatorLayout.Num(); ChannelIndex++)
128       Если (EnumHasAnyFlags(ChannelToKey, RotatorLayout[ChannelIndex]) && FloatChannels[ChannelIndex])
131         Вызывает Function(FloatChannels[ChannelIndex])
134     Выходит из ближайшего цикла или switch — break;
136   Ветка ERigControlType::Scale
138     Объявляет — const TArray<EControlRigContextChannelToKey, TFixedAllocator<3>> ScaleLayout = { EControlRigContextChannelToKey::ScaleX, EControlRigContextChannelToKey::ScaleY, EControlRigContextChannelToKey::ScaleZ, };
145     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FloatChannels.Num() && ChannelIndex < 3; ++ChannelIndex)
147       Если (EnumHasAnyFlags(ChannelToKey, ScaleLayout[ChannelIndex]) && FloatChannels[ChannelIndex])
150         Вызывает Function(FloatChannels[ChannelIndex])
153     Выходит из ближайшего цикла или switch — break;
155   Ветка default
156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-44372"></a>

## UE::ControlRigEditor::KeyUtils::GetChannelKeyStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 161 · function

```
EPropertyKeyedStatus UE::ControlRigEditor::KeyUtils::GetChannelKeyStatus(FMovieSceneChannel * InChannel,EPropertyKeyedStatus InSectionKeyedStatus,const TRange<FFrameNumber> & InRange,int32 & OutEmptyChannelCount)
```

AST · строки 161–192

```
167 Если (!InChannel)
169   Возвращает InSectionKeyedStatus
172 Если (InChannel->GetNumKeys() == 0)
174   Операция — ++OutEmptyChannelCount
175   Возвращает InSectionKeyedStatus
178 Записывает в InSectionKeyedStatus значение FMath::Max(InSectionKeyedStatus, EPropertyKeyedStatus::KeyedInOtherFrame)
180 Объявляет — TArray<FFrameNumber> KeyTimes;
181 Вызывает InChannel->GetKeys(InRange, &KeyTimes, nullptr)
182 Если (KeyTimes.IsEmpty())
184   Операция — ++OutEmptyChannelCount
186 Иначе
188   Записывает в InSectionKeyedStatus значение FMath::Max(InSectionKeyedStatus, EPropertyKeyedStatus::PartiallyKeyed)
191 Возвращает InSectionKeyedStatus
```

<a id="sym-44373"></a>

## UE::ControlRigEditor::KeyUtils::UnwrapKeyElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 197 · function

```
std::enable_if_t<!std::is_class_v<TValueType>,TValueType> UE::ControlRigEditor::KeyUtils::UnwrapKeyElement(TValueType Elem)
```

AST · строки 197–200

```
199 Возвращает Elem
```

<a id="sym-44374"></a>

## UE::ControlRigEditor::KeyUtils::UnwrapKeyElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 205 · function

```
std::enable_if_t<std::is_class_v<TValueStructType>,decltype(std::declval<TValueStructType> ().Value) > UE::ControlRigEditor::KeyUtils::UnwrapKeyElement(const TValueStructType & Elem)
```

AST · строки 205–208

```
207 Возвращает Elem.Value
```

<a id="sym-44375"></a>

## UE::ControlRigEditor::KeyUtils::FirstKeyValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 216 · function

```
requires std::is_base_of_v<FMovieSceneChannel,TMovieSceneChannel> TValueOrStructType<TMovieSceneChannel> UE::ControlRigEditor::KeyUtils::FirstKeyValue(const TMovieSceneChannel & Channel)
```

AST · строки 216–221

```
218 Возвращает Channel.GetValues().IsEmpty() ? TValueOrStructType<TMovieSceneChannel>{} : UnwrapKeyElement(Channel.GetValues()[0])
```

<a id="sym-44376"></a>

## UE::ControlRigEditor::KeyUtils::RemoveKeysAndPreserveDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 225 · function

```
void UE::ControlRigEditor::KeyUtils::RemoveKeysAndPreserveDefault(TMovieSceneChannel & Channel)
```

AST · строки 225–237

```
227 Объявляет — TArray<FFrameNumber> Times;
228 Объявляет — TArray<FKeyHandle> Handles;
229 Вызывает Channel.GetKeys(TRange<FFrameNumber>::All(), &Times, &Handles)
230 Если (Handles.IsEmpty())
232   Завершает вызов без значения
235 Вызывает Channel.SetDefault(FirstKeyValue(Channel))
236 Вызывает Channel.DeleteKeys(Handles)
```

<a id="sym-44377"></a>

## UE::ControlRigEditor::KeyUtils::GetKeyedStatusInControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 240 · function

```
EPropertyKeyedStatus UE::ControlRigEditor::KeyUtils::GetKeyedStatusInControlRigSection(const UControlRig * ControlRig,const FName & ControlName,const UMovieSceneControlRigParameterSection * Section,const TRange<FFrameNumber> & Range,const EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 240–303

```
247 Объявляет — int32 EmptyChannelCount = 0;
248 Объявляет — EPropertyKeyedStatus SectionKeyedStatus = EPropertyKeyedStatus::NotKeyed;
250 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ControlName) : nullptr;
251 Если (!ControlElement)
253   Возвращает SectionKeyedStatus
256 Выбор ветви — switch (ControlElement->Settings.ControlType)
258   Ветка ERigControlType::Bool
260     Объявляет — const TArrayView<FMovieSceneBoolChannel*> BoolChannels = FControlRigSequencerHelpers::GetBoolChannels(ControlRig, ControlElement->GetKey().Name, Section);
262     Перебор — for (FMovieSceneChannel* Channel : BoolChannels)
264       Записывает в SectionKeyedStatus значение GetChannelKeyStatus(Channel, SectionKeyedStatus, Range, EmptyChannelCount)
267     Выходит из ближайшего цикла или switch — break;
269   Ветка ERigControlType::Integer
271     Объявляет — const TArrayView<FMovieSceneIntegerChannel*> IntegerChannels = FControlRigSequencerHelpers::GetIntegerChannels(ControlRig, ControlElement->GetKey().Name, Section);
273     Перебор — for (FMovieSceneChannel* Channel : IntegerChannels)
275       Записывает в SectionKeyedStatus значение GetChannelKeyStatus(Channel, SectionKeyedStatus, Range, EmptyChannelCount)
278     Объявляет — const TArrayView<FMovieSceneByteChannel*> EnumChannels = FControlRigSequencerHelpers::GetByteChannels(ControlRig, ControlElement->GetKey().Name, Section);
280     Перебор — for (FMovieSceneChannel* Channel : EnumChannels)
282       Записывает в SectionKeyedStatus значение GetChannelKeyStatus(Channel, SectionKeyedStatus, Range, EmptyChannelCount)
285     Выходит из ближайшего цикла или switch — break;
287   Ветка default
288     Вызывает ForEachChannelToKey(ControlRig, ControlName, Section, ChannelToKey, [&](FMovieSceneFloatChannel* Channel) { SectionKeyedStatus = GetChannelKeyStatus(Channel, SectionKeyedStatus, Range, EmptyChannelCount); })
293     Выходит из ближайшего цикла или switch — break;
296 Если (EmptyChannelCount == 0 && SectionKeyedStatus == EPropertyKeyedStatus::PartiallyKeyed)
299   Записывает в SectionKeyedStatus значение EPropertyKeyedStatus::KeyedInFrame
302 Возвращает SectionKeyedStatus
```

<a id="sym-44378"></a>

## UE::ControlRigEditor::KeyUtils::GetKeyedStatusInControlRigSection::__anon44134c260102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 290 · function

```
UE::ControlRigEditor::KeyUtils::GetKeyedStatusInControlRigSection::__anon44134c260102(FMovieSceneFloatChannel* Channel)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [&]
291 Записывает в SectionKeyedStatus значение GetChannelKeyStatus(Channel, SectionKeyedStatus, Range, EmptyChannelCount)
```

<a id="sym-44379"></a>

## UE::ControlRigEditor::KeyUtils::GetKeyedStatusInControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 306 · function

```
EPropertyKeyedStatus UE::ControlRigEditor::KeyUtils::GetKeyedStatusInControlRigTrack(ISequencer & Sequencer,const UControlRig * ControlRig,const FName & ControlName,const UMovieSceneControlRigParameterTrack * Track,const TRange<FFrameNumber> & Range,const EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 306–365

```
314 Объявляет — EPropertyKeyedStatus SectionKeyedStatus = EPropertyKeyedStatus::NotKeyed;
316 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ControlName) : nullptr;
317 Если (!ControlElement)
319   Возвращает SectionKeyedStatus
323 Объявляет — TArray<UMovieSceneSection*> SectionsToKey;
324 Объявляет — UAnimLayers* AnimLayers = UAnimLayers::HasAnimLayers(&Sequencer) ? UAnimLayers::GetAnimLayers(&Sequencer) : nullptr;
327 Если (AnimLayers)
329   Записывает в SectionsToKey значение AnimLayers->GetSelectedLayerSections()
333 Если (SectionsToKey.IsEmpty())
335   Объявляет — const TArray<UMovieSceneSection*>& AllSections = Track->GetAllSections();
336   Если (AllSections.IsEmpty())
338     Возвращает SectionKeyedStatus
340   Объявляет — UMovieSceneSection* const SectionToKey = Track->GetSectionToKey(ControlElement->GetFName());
341   Объявляет — UMovieSceneSection* const BaseSection = SectionToKey ? SectionToKey : AllSections[0];
343   Вызывает SectionsToKey.AddUnique(BaseSection)
346 Перебор — for (const UMovieSceneSection* Section : SectionsToKey)
348   Объявляет — const UMovieSceneControlRigParameterSection* ParameterSection = Cast<UMovieSceneControlRigParameterSection>(Section);
349   Если (!ParameterSection)
351     Переходит к следующей итерации — continue;
354   Объявляет — const EPropertyKeyedStatus NewSectionKeyedStatus = GetKeyedStatusInControlRigSection(ControlRig, ControlName, ParameterSection, Range, ChannelToKey);
355   Записывает в SectionKeyedStatus значение FMath::Max(SectionKeyedStatus, NewSectionKeyedStatus)
358   Если (SectionKeyedStatus == EPropertyKeyedStatus::KeyedInFrame)
360     Возвращает SectionKeyedStatus
364 Возвращает SectionKeyedStatus
```

<a id="sym-44380"></a>

## UE::ControlRigEditor::KeyUtils::RemoveAllKeysInControlRigSection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 368 · function

```
void UE::ControlRigEditor::KeyUtils::RemoveAllKeysInControlRigSection(const UControlRig * ControlRig,const FName & ControlName,UMovieSceneControlRigParameterSection * Section,EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 368–429

```
374 Если (!Section)
376   Завершает вызов без значения
379 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ControlName) : nullptr;
380 Если (!ControlElement)
382   Завершает вызов без значения
385 Вызывает Section->Modify()
387 Выбор ветви — switch (ControlElement->Settings.ControlType)
389   Ветка ERigControlType::Bool
391     Перебор — for (FMovieSceneBoolChannel* Channel : FControlRigSequencerHelpers::GetBoolChannels(ControlRig, ControlName, Section))
393       Если (Channel)
395         Вызывает RemoveKeysAndPreserveDefault(*Channel)
398     Выходит из ближайшего цикла или switch — break;
400   Ветка ERigControlType::Integer
402     Перебор — for (FMovieSceneIntegerChannel* Channel : FControlRigSequencerHelpers::GetIntegerChannels(ControlRig, ControlName, Section))
404       Если (Channel)
406         Вызывает RemoveKeysAndPreserveDefault(*Channel)
409     Перебор — for (FMovieSceneByteChannel* Channel : FControlRigSequencerHelpers::GetByteChannels(ControlRig, ControlName, Section))
411       Если (Channel)
413         Вызывает RemoveKeysAndPreserveDefault(*Channel)
416     Выходит из ближайшего цикла или switch — break;
418   Ветка default
419     Вызывает ForEachChannelToKey(ControlRig, ControlName, Section, ChannelToKey, [](FMovieSceneFloatChannel* Channel) { if (Channel) { RemoveKeysAndPreserveDefault(*Channel); } })
427     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-44381"></a>

## UE::ControlRigEditor::KeyUtils::RemoveAllKeysInControlRigSection::__anon44134c260202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 421 · function

```
UE::ControlRigEditor::KeyUtils::RemoveAllKeysInControlRigSection::__anon44134c260202(FMovieSceneFloatChannel* Channel)
```

Лямбда AST · строки 421–426

```
420 Захват лямбды — []
422 Если (Channel)
424   Вызывает RemoveKeysAndPreserveDefault(*Channel)
```

<a id="sym-44382"></a>

## UE::ControlRigEditor::KeyUtils::RemoveAllKeysInControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 432 · function

```
void UE::ControlRigEditor::KeyUtils::RemoveAllKeysInControlRigTrack(ISequencer & Sequencer,const UControlRig * ControlRig,const FName & ControlName,const UMovieSceneControlRigParameterTrack * Track,EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 432–472

```
439 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ControlName) : nullptr;
440 Если (!ControlElement)
442   Завершает вызов без значения
445 Объявляет — TArray<UMovieSceneSection*> SectionsToReset;
446 Объявляет — UAnimLayers* AnimLayers = UAnimLayers::HasAnimLayers(&Sequencer) ? UAnimLayers::GetAnimLayers(&Sequencer) : nullptr;
449 Если (AnimLayers)
451   Записывает в SectionsToReset значение AnimLayers->GetSelectedLayerSections()
453 Если (SectionsToReset.IsEmpty())
455   Объявляет — const TArray<UMovieSceneSection*>& AllSections = Track->GetAllSections();
456   Если (AllSections.IsEmpty())
458     Завершает вызов без значения
460   Объявляет — UMovieSceneSection* const SectionToKey = Track->GetSectionToKey(ControlElement->GetFName());
461   Объявляет — UMovieSceneSection* const BaseSection = SectionToKey ? SectionToKey : AllSections[0];
462   Вызывает SectionsToReset.AddUnique(BaseSection)
465 Перебор — for (UMovieSceneSection* Section : SectionsToReset)
467   Если (UMovieSceneControlRigParameterSection* ParameterSection = Cast<UMovieSceneControlRigParameterSection>(Section))
469     Вызывает RemoveAllKeysInControlRigSection(ControlRig, ControlName, ParameterSection, ChannelToKey)
```

<a id="sym-44383"></a>

## UE::ControlRigEditor::KeyUtils::GetKeyedStatusInPropertySection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 475 · function

```
EPropertyKeyedStatus UE::ControlRigEditor::KeyUtils::GetKeyedStatusInPropertySection(const UMovieSceneSection * Section,const TRange<FFrameNumber> & Range,const EControlRigContextChannelToKey ChannelToKey,const int32 MaxNumIndices)
```

AST · строки 475–555

```
481 Объявляет — EPropertyKeyedStatus SectionKeyedStatus = EPropertyKeyedStatus::NotKeyed;
483 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
485 Объявляет — const TArray<int32, TFixedAllocator<9>> ChannelIndices = ChannelIndicesFromMask(ChannelToKey);
487 Объявляет — TSet<EPropertyKeyedStatus> PerChannelStatuses;
488 Перебор — for (const FMovieSceneChannelEntry& ChannelEntry : ChannelProxy.GetAllEntries())
490   Если (ChannelEntry.GetChannelTypeName() != FMovieSceneDoubleChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneFloatChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneBoolChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneIntegerChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneByteChannel::StaticStruct()->GetFName())
496     Переходит к следующей итерации — continue;
499   Объявляет — const TConstArrayView<FMovieSceneChannel*> Channels = ChannelEntry.GetChannels();
501   Объявляет — int32 ChannelIndex = 0;
502   Перебор — for (FMovieSceneChannel* Channel : Channels)
504     Если (ChannelIndex >= MaxNumIndices)
506       Выходит из ближайшего цикла или switch — break;
508     Иначе
508       Если (ChannelIndices.Contains(ChannelIndex++) == false)
510         Переходит к следующей итерации — continue;
513     Объявляет — const int32 NumKeys = Channel->GetNumKeys();
514     Если (NumKeys == 0)
516       Вызывает PerChannelStatuses.Add(EPropertyKeyedStatus::NotKeyed)
517       Переходит к следующей итерации — continue;
520     Объявляет — TArray<FFrameNumber> KeyTimesInRange;
521     Вызывает Channel->GetKeys(Range, &KeyTimesInRange, nullptr)
523     Если (KeyTimesInRange.IsEmpty() && NumKeys > 0)
525       Вызывает PerChannelStatuses.Add(EPropertyKeyedStatus::KeyedInOtherFrame)
527       Записывает в SectionKeyedStatus значение FMath::Max(SectionKeyedStatus, EPropertyKeyedStatus::KeyedInOtherFrame)
529     Иначе
531       Вызывает PerChannelStatuses.Add(EPropertyKeyedStatus::KeyedInFrame)
533       Записывает в SectionKeyedStatus значение EPropertyKeyedStatus::KeyedInFrame
537   Выходит из ближайшего цикла или switch — break;
541 Объявляет — const bool bStructWithPerChannelStatuses = PerChannelStatuses.Num() > 1;
542 Если (bStructWithPerChannelStatuses)
544   Объявляет — const bool bKeyedInFrame = PerChannelStatuses.Contains(EPropertyKeyedStatus::KeyedInFrame);
545   Объявляет — const bool bKeyedInOtherFrame = PerChannelStatuses.Contains(EPropertyKeyedStatus::KeyedInOtherFrame);
546   Объявляет — const bool bNotKeyed = PerChannelStatuses.Contains(EPropertyKeyedStatus::NotKeyed);
548   Если (bKeyedInFrame && (bKeyedInOtherFrame || bNotKeyed))
550     Записывает в SectionKeyedStatus значение EPropertyKeyedStatus::PartiallyKeyed
554 Возвращает SectionKeyedStatus
```

<a id="sym-44384"></a>

## UE::ControlRigEditor::KeyUtils::GetKeyedStatusInPropertyTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 558 · function

```
EPropertyKeyedStatus UE::ControlRigEditor::KeyUtils::GetKeyedStatusInPropertyTrack(ISequencer & Sequencer,const UMovieScenePropertyTrack * Track,const TRange<FFrameNumber> & Range,const EControlRigContextChannelToKey ChannelToKey,const int32 MaxNumIndices)
```

AST · строки 558–583

```
565 Объявляет — EPropertyKeyedStatus SectionKeyedStatus = EPropertyKeyedStatus::NotKeyed;
566 Перебор — for (UMovieSceneSection* BaseSection : Track->GetAllSections())
568   Если (!BaseSection)
570     Переходит к следующей итерации — continue;
572   Объявляет — const EPropertyKeyedStatus NewSectionKeyedStatus = GetKeyedStatusInPropertySection(BaseSection, Range, ChannelToKey, MaxNumIndices);
573   Записывает в SectionKeyedStatus значение FMath::Max(SectionKeyedStatus, NewSectionKeyedStatus)
576   Если (SectionKeyedStatus == EPropertyKeyedStatus::KeyedInFrame)
578     Возвращает SectionKeyedStatus
582 Возвращает SectionKeyedStatus
```

<a id="sym-44385"></a>

## UE::ControlRigEditor::KeyUtils::RemoveAllKeysInPropertySection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 586 · function

```
void UE::ControlRigEditor::KeyUtils::RemoveAllKeysInPropertySection(UMovieSceneSection * Section,EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 586–652

```
590 Если (!Section)
592   Завершает вызов без значения
595 Объявляет — const TArray<int32, TFixedAllocator<9>> ChannelIndices = ChannelIndicesFromMask(ChannelToKey);
596 Если (ChannelIndices.IsEmpty())
598   Завершает вызов без значения
601 Вызывает Section->Modify()
603 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
604 Перебор — for (const FMovieSceneChannelEntry& ChannelEntry : ChannelProxy.GetAllEntries())
606   Если (ChannelEntry.GetChannelTypeName() != FMovieSceneDoubleChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneFloatChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneBoolChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneIntegerChannel::StaticStruct()->GetFName() && ChannelEntry.GetChannelTypeName() != FMovieSceneByteChannel::StaticStruct()->GetFName())
612     Переходит к следующей итерации — continue;
615   Объявляет — const FName TypeName = ChannelEntry.GetChannelTypeName();
616   Объявляет — const TConstArrayView<FMovieSceneChannel*> Channels = ChannelEntry.GetChannels();
617   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ChannelIndex++)
619     Если (!ChannelIndices.Contains(ChannelIndex))
621       Переходит к следующей итерации — continue;
624     Объявляет — FMovieSceneChannel* const Channel = Channels[ChannelIndex];
625     Если (!Channel)
627       Переходит к следующей итерации — continue;
630     Если (TypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName())
632       Вызывает RemoveKeysAndPreserveDefault(static_cast<FMovieSceneFloatChannel&>(*Channel))
634     Иначе
634       Если (TypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
636         Вызывает RemoveKeysAndPreserveDefault(static_cast<FMovieSceneDoubleChannel&>(*Channel))
638       Иначе
638         Если (TypeName == FMovieSceneBoolChannel::StaticStruct()->GetFName())
640           Вызывает RemoveKeysAndPreserveDefault(static_cast<FMovieSceneBoolChannel&>(*Channel))
642         Иначе
642           Если (TypeName == FMovieSceneIntegerChannel::StaticStruct()->GetFName())
644             Вызывает RemoveKeysAndPreserveDefault(static_cast<FMovieSceneIntegerChannel&>(*Channel))
646           Иначе
646             Если (TypeName == FMovieSceneByteChannel::StaticStruct()->GetFName())
648               Вызывает RemoveKeysAndPreserveDefault(static_cast<FMovieSceneByteChannel&>(*Channel))
```

<a id="sym-44386"></a>

## UE::ControlRigEditor::KeyUtils::RemoveAllKeysInPropertyTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 655 · function

```
void UE::ControlRigEditor::KeyUtils::RemoveAllKeysInPropertyTrack(UMovieScenePropertyTrack * Track,EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 655–663

```
659 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
661   Вызывает RemoveAllKeysInPropertySection(Section, ChannelToKey)
```

<a id="sym-44387"></a>

## UE::ControlRigEditor::KeyUtils::KeyTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 666 · function

```
void UE::ControlRigEditor::KeyUtils::KeyTrack(const TSharedPtr<ISequencer> & Sequencer,UAnimDetailsProxyBase * Proxy,UMovieScenePropertyTrack * Track,EControlRigContextChannelToKey ChannelToKey)
```

AST · строки 666–721

```
668 Объявляет — using namespace UE::Sequencer;
670 Если (!Sequencer.IsValid() || !Proxy || !Track)
672   Завершает вызов без значения
675 Объявляет — const FFrameNumber Time = Sequencer->GetLocalTime().Time.FloorToFrame();
676 Объявляет — float Weight = 0.0;
678 Объявляет — UMovieSceneSection* Section = Track->FindOrExtendSection(Time, Weight);
680 Объявляет — FScopedTransaction PropertyChangedTransaction(NSLOCTEXT("AnimDetailsProxyBase", "KeyProperty", "Key Property"), !GIsTransacting);
681 Если (!Section || !Section->TryModify())
683   Вызывает PropertyChangedTransaction.Cancel()
684   Завершает вызов без значения
687 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
688 Объявляет — const FViewModelPtr RootModel = EditorViewModel.IsValid() ? EditorViewModel->GetRootModel() : nullptr;
689 Объявляет — const FSectionModelStorageExtension* SectionModelStorage = RootModel.IsValid() ? RootModel->CastDynamic<FSectionModelStorageExtension>() : nullptr;
690 Объявляет — const TSharedPtr<FSectionModel> SectionHandle = SectionModelStorage ? SectionModelStorage->FindModelForSection(Section) : nullptr;
691 Объявляет — const TSharedPtr<FViewModel> ViewModel = SectionHandle.IsValid() ? SectionHandle->GetParentSectionOwnerModel().AsModel() : nullptr;
692 Если (!EditorViewModel.IsValid() || !RootModel.IsValid() || !SectionModelStorage || !SectionHandle.IsValid() || !ViewModel.IsValid())
698   Завершает вызов без значения
701 Объявляет — TArray<TSharedRef<IKeyArea>> KeyAreas;
702 Объявляет — const TParentFirstChildIterator<FChannelGroupModel> KeyAreaNodes = ViewModel->GetDescendantsOfType<FChannelGroupModel>();
704 Перебор — for (const TViewModelPtr<FChannelGroupModel>& KeyAreaNode : KeyAreaNodes)
706   Перебор — for (const TWeakViewModelPtr<FChannelModel>& Channel : KeyAreaNode->GetChannels())
708     Если (const TSharedPtr<FChannelModel> ChannelModel = Channel.Pin())
710       Объявляет — const EControlRigContextChannelToKey ThisChannelToKey = Proxy->GetChannelToKeyFromChannelName(ChannelModel->GetChannelName().ToString());
711       Если ((int32)ChannelToKey & (int32)ThisChannelToKey)
713         Вызывает KeyAreas.Add(ChannelModel->GetKeyArea().ToSharedRef())
719 Объявляет — const TViewModelPtr<ITrackExtension> TrackModel = SectionHandle->FindAncestorOfType<ITrackExtension>();
720 Вызывает FAddKeyOperation::FromKeyAreas(TrackModel->GetTrackEditor().Get(), KeyAreas).Commit(Time, *Sequencer)
```

<a id="sym-44388"></a>

## UAnimDetailsProxyBase::SetControlFromControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 725 · function

```
void UAnimDetailsProxyBase::SetControlFromControlRig(UControlRig * InControlRig,const FName & InName)
```

AST · строки 725–745

```
727 Вызывает SequencerItem.Reset()
729 Объявляет — URigHierarchy* Hierarchy = InControlRig ? InControlRig->GetHierarchy() : nullptr;
730 Если (Hierarchy)
732   Записывает в WeakControlRig значение InControlRig
733   Записывает в CachedRigElement значение FCachedRigElement(FRigElementKey(InName, ERigElementType::Control), Hierarchy)
736   Объявляет — const FRigControlElement* ControlElement = GetControlElement();
737   Объявляет — const bool bValidControlElement = ControlElement && GetSupportedControlTypes().Contains(ControlElement->Settings.ControlType);
739   Если (!ensureMsgf(bValidControlElement, TEXT("Created invalid anim details proxy, control element is invalid, or control type does not match proxy type")))
741     Вызывает WeakControlRig.Reset()
742     Вызывает CachedRigElement.Reset()
```

<a id="sym-44389"></a>

## UAnimDetailsProxyBase::SetControlFromSequencerBinding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 747 · function

```
void UAnimDetailsProxyBase::SetControlFromSequencerBinding(UObject * InObject,const TWeakObjectPtr<UMovieSceneTrack> & InTrack,const TSharedPtr<FTrackInstancePropertyBindings> & InBinding)
```

AST · строки 747–762

```
749 Вызывает WeakControlRig.Reset()
750 Вызывает CachedRigElement.Reset()
752 Если (InObject && InTrack.IsValid() && InBinding.IsValid())
756   Записывает в SequencerItem значение FAnimDetailsSequencerProxyItem(*InObject, *InTrack.Get(), InBinding.ToSharedRef())
758 Иначе
760   Вызывает SequencerItem.Reset()
```

<a id="sym-44390"></a>

## UAnimDetailsProxyBase::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 764 · function

```
UControlRig * UAnimDetailsProxyBase::GetControlRig() const
```

Возвращает результат WeakControlRig.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает WeakControlRig.Get()
```

<a id="sym-44391"></a>

## UAnimDetailsProxyBase::GetControlElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 769 · function

```
FRigControlElement * UAnimDetailsProxyBase::GetControlElement() const
```

AST · строки 769–777

```
771 Объявляет — const URigHierarchy* Hierarchy = WeakControlRig.IsValid() ? WeakControlRig->GetHierarchy() : nullptr;
772 Объявляет — const FRigControlElement* ControlElement = Hierarchy ? Cast<FRigControlElement>(CachedRigElement.GetElement(Hierarchy)) : nullptr;
776 Возвращает const_cast<FRigControlElement*>(ControlElement)
```

<a id="sym-44392"></a>

## UAnimDetailsProxyBase::GetControlElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 779 · function

```
const FRigElementKey & UAnimDetailsProxyBase::GetControlElementKey() const
```

Возвращает результат CachedRigElement.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 779–782

```
781 Возвращает CachedRigElement.GetKey()
```

<a id="sym-44393"></a>

## UAnimDetailsProxyBase::GetControlName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 784 · function

```
const FName & UAnimDetailsProxyBase::GetControlName() const
```

Границы Ctags · строки 784–787

```
786 Возвращает GetControlElementKey().Name
```

<a id="sym-44394"></a>

## UAnimDetailsProxyBase::PropagateValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 789 · function

```
void UAnimDetailsProxyBase::PropagateValues()
```

AST · строки 789–813

```
791 Объявляет — FRigControlModifiedContext Context;
792 Записывает в Context.SetKey значение EControlRigSetKey::DoNotCare
794 Объявляет — FRigControlModifiedContext NotifyDrivenContext;
796 Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
797 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
798 Вызывает Controller.EvaluateAllConstraints()
800 Объявляет — UControlRig* ControlRig = GetControlRig();
801 Объявляет — FRigControlElement* ControlElement = GetControlElement();
802 Если (ControlRig && ControlElement)
804   Вызывает SetControlRigElementValueFromCurrent(Context)
805   Вызывает FControlRigEditMode::NotifyDrivenControls(ControlRig, ControlElement->GetKey(), NotifyDrivenContext)
807   Вызывает ControlRig->Evaluate_AnyThread()
809 Иначе
811   Вызывает SetSequencerBindingValueFromCurrent(Context)
```

<a id="sym-44395"></a>

## UAnimDetailsProxyBase::GetDisplayNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 815 · function

```
FText UAnimDetailsProxyBase::GetDisplayNameText(const EElementNameDisplayMode ElementNameDisplayMode) const
```

AST · строки 815–841

```
817 Если (!DisplayName.IsEmpty())
819   Возвращает FText::FromString(DisplayName)
822 Объявляет — const URigHierarchy* Hierarchy = WeakControlRig.IsValid() ? WeakControlRig->GetHierarchy() : nullptr;
823 Объявляет — const FRigControlElement* ControlElement = WeakControlRig.IsValid() ? GetControlElement() : nullptr;
824 Если (Hierarchy && ControlElement)
826   Возвращает Hierarchy->GetDisplayNameForUI(ControlElement, ElementNameDisplayMode)
828 Иначе
828   Если (const UObject* BoundObject = SequencerItem.GetBoundObject())
830     Если (const AActor* Actor = Cast<AActor>(BoundObject))
832       Возвращает FText::FromString(Actor->GetActorLabel())
834     Иначе
834       Если (const UActorComponent* Component = Cast<UActorComponent>(BoundObject))
836         Возвращает FText::FromString(*Component->GetName())
840 Возвращает FText::GetEmpty()
```

<a id="sym-44396"></a>

## UAnimDetailsProxyBase::SetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 843 · function

```
void UAnimDetailsProxyBase::SetKey(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 843–884

```
845 Объявляет — using namespace UE::ControlRigEditor;
847 Объявляет — const UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>();
848 Объявляет — const TSharedPtr<ISequencer> Sequencer = ProxyManager ? ProxyManager->GetSequencer() : nullptr;
849 Если (!Sequencer.IsValid() || !Sequencer->GetFocusedMovieSceneSequence())
851   Завершает вызов без значения
854 Объявляет — UControlRig* ControlRig = GetControlRig();
855 Объявляет — FRigControlElement* ControlElement = GetControlElement();
857 Если (ControlRig && ControlElement)
859   Если (ControlRig->GetHierarchy()->Contains(FRigElementKey(ControlElement->GetKey().Name, ERigElementType::Control)))
861     Объявляет — const FName PropertyName = KeyedPropertyHandle.GetProperty()->GetFName();
863     Объявляет — FRigControlModifiedContext Context;
864     Записывает в Context.SetKey значение EControlRigSetKey::Always
865     Записывает в Context.KeyMask значение (uint32)GetChannelToKeyFromPropertyName(PropertyName)
867     Вызывает SetControlRigElementValueFromCurrent(Context)
869     Вызывает ControlRig->Evaluate_AnyThread()
871     Объявляет — FRigControlModifiedContext NotifyDrivenContext;
872     Записывает в NotifyDrivenContext.SetKey значение EControlRigSetKey::Always
874     Вызывает FControlRigEditMode::NotifyDrivenControls(ControlRig, ControlElement->GetKey(), NotifyDrivenContext)
877 Иначе
877   Если (UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(SequencerItem.GetMovieSceneTrack()))
879     Объявляет — const FName PropertyName = KeyedPropertyHandle.GetProperty()->GetFName();
880     Объявляет — const EControlRigContextChannelToKey ChannelToKey = GetChannelToKeyFromPropertyName(PropertyName);
882     Вызывает KeyUtils::KeyTrack(Sequencer, this, PropertyTrack, ChannelToKey)
```

<a id="sym-44397"></a>

## UAnimDetailsProxyBase::RemoveAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 886 · function

```
void UAnimDetailsProxyBase::RemoveAllKeys(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 886–924

```
888 Объявляет — using namespace UE::ControlRigEditor;
890 Объявляет — const UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>();
891 Объявляет — const TSharedPtr<ISequencer> Sequencer = ProxyManager ? ProxyManager->GetSequencer() : nullptr;
892 Если (!Sequencer.IsValid() || !Sequencer->GetFocusedMovieSceneSequence())
894   Завершает вызов без значения
897 Объявляет — UControlRig* ControlRig = GetControlRig();
898 Объявляет — FRigControlElement* ControlElement = GetControlElement();
900 Если (ControlRig && ControlElement)
902   Если (ControlRig->GetHierarchy()->Contains(FRigElementKey(ControlElement->GetKey().Name, ERigElementType::Control)))
904     Объявляет — const FName PropertyName = KeyedPropertyHandle.GetProperty()->GetFName();
905     Объявляет — const EControlRigContextChannelToKey ChannelToKey = GetChannelToKeyFromPropertyName(PropertyName);
907     Объявляет — UMovieSceneControlRigParameterTrack* CRTrack = FControlRigSequencerHelpers::FindControlRigTrack(Sequencer->GetFocusedMovieSceneSequence(), ControlRig);
909     Если (CRTrack)
911       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AnimDetailsProxyBase", "RemoveAllKeys", "Remove All Keys"), !GIsTransacting);
912       Вызывает KeyUtils::RemoveAllKeysInControlRigTrack(*Sequencer, ControlRig, ControlElement->GetFName(), CRTrack, ChannelToKey)
916 Иначе
916   Если (UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(SequencerItem.GetMovieSceneTrack()))
918     Объявляет — const FName PropertyName = KeyedPropertyHandle.GetProperty()->GetFName();
919     Объявляет — const EControlRigContextChannelToKey ChannelToKey = GetChannelToKeyFromPropertyName(PropertyName);
921     Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AnimDetailsProxyBase", "RemoveAllKeys", "Remove All Keys"), !GIsTransacting);
922     Вызывает KeyUtils::RemoveAllKeysInPropertyTrack(PropertyTrack, ChannelToKey)
```

<a id="sym-44398"></a>

## UAnimDetailsProxyBase::GetPropertyKeyedStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 926 · function

```
EPropertyKeyedStatus UAnimDetailsProxyBase::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 926–970

```
928 Объявляет — using namespace UE::ControlRigEditor;
930 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
932 Объявляет — const UAnimDetailsProxyManager* ProxyManager = GetTypedOuter<UAnimDetailsProxyManager>();
933 Объявляет — const TSharedPtr<ISequencer> Sequencer = ProxyManager ? ProxyManager->GetSequencer() : nullptr;
934 Если (!Sequencer.IsValid() || !Sequencer->GetFocusedMovieSceneSequence())
936   Возвращает KeyedStatus
939 Объявляет — const UControlRig* ControlRig = GetControlRig();
940 Объявляет — const URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
941 Объявляет — const FRigElementKey ControlElementKey = GetControlElementKey();
943 Объявляет — const TRange<FFrameNumber> FrameRange = TRange<FFrameNumber>(Sequencer->GetLocalTime().Time.FrameNumber);
944 Объявляет — const FName PropertyName = PropertyHandle.GetProperty()->GetFName();
945 Объявляет — const EControlRigContextChannelToKey ChannelToKey = GetChannelToKeyFromPropertyName(PropertyName);
947 Объявляет — UMovieSceneControlRigParameterTrack* ControlRigParameterTrack = ControlRig ? FControlRigSequencerHelpers::FindControlRigTrack(Sequencer->GetFocusedMovieSceneSequence(), ControlRig) : nullptr;
948 Если (ControlRig && ControlElementKey.IsValid() && ControlRigParameterTrack)
950   Объявляет — const EPropertyKeyedStatus NewKeyedStatus = KeyUtils::GetKeyedStatusInControlRigTrack(*Sequencer.Get(), ControlRig, ControlElementKey.Name, ControlRigParameterTrack, FrameRange, ChannelToKey);
951   Записывает в KeyedStatus значение FMath::Max(KeyedStatus, NewKeyedStatus)
953 Иначе
953   Если (UMovieScenePropertyTrack* MovieScenePropertyTrack = Cast<UMovieScenePropertyTrack>(SequencerItem.GetMovieSceneTrack()))
955     Объявляет — int32 MaxNumIndices = 1;
956     Если (IsA<UAnimDetailsProxyTransform>())
958       Записывает в MaxNumIndices значение 9
960     Иначе
960       Если (IsA<UAnimDetailsProxyVector2D>())
962         Записывает в MaxNumIndices значение 2
965     Объявляет — const EPropertyKeyedStatus NewKeyedStatus = KeyUtils::GetKeyedStatusInPropertyTrack(*Sequencer.Get(), MovieScenePropertyTrack, FrameRange, ChannelToKey, MaxNumIndices);
966     Записывает в KeyedStatus значение FMath::Max(KeyedStatus, NewKeyedStatus)
969 Возвращает KeyedStatus
```

<a id="sym-44399"></a>

## UAnimDetailsProxyBase::GetDetailRowID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 972 · function

```
FName UAnimDetailsProxyBase::GetDetailRowID() const
```

AST · строки 972–996

```
974 Если (bIsIndividual)
976   Объявляет — const UControlRig* ControlRig = GetControlRig();
977   Объявляет — const URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
978   Объявляет — const FRigControlElement* ControlElement = GetControlElement();
979   Если (ControlRig && Hierarchy && ControlElement)
981     Возвращает *Hierarchy->GetDisplayNameForUI(ControlElement->GetKey(), EElementNameDisplayMode::ForceShort).ToString()
983   Иначе
983     Если (const FProperty* Property = SequencerItem.GetProperty())
985       Возвращает *Property->GetPathName()
987     Иначе
989       Возвращает NAME_None
992 Иначе
994   Возвращает GetClass()->GetFName()
```

<a id="sym-44400"></a>

## UAnimDetailsProxyBase::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 998 · function

```
void UAnimDetailsProxyBase::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

AST · строки 998–1013

```
1001 Вызывает OutOptionalStructDisplayName.Reset()
1003 Объявляет — const URigHierarchy* Hierarchy = WeakControlRig.IsValid() ? WeakControlRig->GetHierarchy() : nullptr;
1004 Объявляет — const FRigControlElement* ControlElement = WeakControlRig.IsValid() ? GetControlElement() : nullptr;
1005 Если (Hierarchy && ControlElement)
1007   Записывает в OutPropertyDisplayName значение Hierarchy->GetDisplayNameForUI(ControlElement)
1009 Иначе
1009   Если (const TSharedPtr<FTrackInstancePropertyBindings>& Binding = SequencerItem.GetBinding())
1011     Записывает в OutPropertyDisplayName значение FText::FromName(SequencerItem.GetBinding()->GetPropertyName())
```

<a id="sym-44401"></a>

## UAnimDetailsProxyBase::UpdateOverrideableProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 1015 · function

```
void UAnimDetailsProxyBase::UpdateOverrideableProperties()
```

AST · строки 1015–1022

```
1017 Если (const FRigControlElement* ControlElement = GetControlElement())
1019   Записывает в DisplayName значение ControlElement->GetDisplayName().ToString()
1020   Вызывает Shape.ConfigureFrom(ControlElement, ControlElement->Settings)
```

<a id="sym-44402"></a>

## UAnimDetailsProxyBase::GetPropertyID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 1024 · function

```
FName UAnimDetailsProxyBase::GetPropertyID(const FName & PropertyName) const
```

AST · строки 1024–1027

```
1026 Возвращает *(GetDetailRowID().ToString() + TEXT(".") + PropertyName.ToString())
```

<a id="sym-44403"></a>

## UAnimDetailsProxyBase::PostEditChangeChainProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 1029 · function

```
void UAnimDetailsProxyBase::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1029–1070

```
1031 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
1033 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ToggleEditable)
1035   Завершает вызов без значения
1039 Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault)
1041   Завершает вызов без значения
1044 Если (const FProperty* Property = PropertyChangedEvent.Property)
1046   Объявляет — const FProperty* MemberProperty = PropertyChangedEvent.PropertyChain.GetActiveMemberNode() ? PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue() : nullptr;
1050   Если (PropertyIsOnProxy(Property, MemberProperty))
1054     Объявляет — EControlRigContextChannelToKey ChannelToKeyContext = GetChannelToKeyFromPropertyName(Property->GetFName());
1055     Вызывает AddControlRigInteractionScope(ChannelToKeyContext, PropertyChangedEvent.ChangeType)
1058     Вызывает PropagateValues()
1060     Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1062       Вызывает InteractionScopes.Reset()
1067     Вызывает AdoptValues(ERigControlValueType::Current)
```

<a id="sym-44404"></a>

## UAnimDetailsProxyBase::Modify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 1072 · function

```
bool UAnimDetailsProxyBase::Modify(bool bAlwaysMarkDirty)
```

AST · строки 1072–1082

```
1076 Если (!UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get().IsInteractive())
1078   Возвращает Super::Modify(bAlwaysMarkDirty)
1081 Возвращает true
```

<a id="sym-44405"></a>

## UAnimDetailsProxyBase::AddControlRigInteractionScope

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.cpp, строка 1084 · function

```
void UAnimDetailsProxyBase::AddControlRigInteractionScope(EControlRigContextChannelToKey ChannelsToKey,EPropertyChangeType::Type ChangeType)
```

AST · строки 1084–1117

```
1086 Если (ChangeType == EPropertyChangeType::Interactive || ChangeType == EPropertyChangeType::ValueSet)
1088   Объявляет — EControlRigInteractionType InteractionType = EControlRigInteractionType::None;
1089   Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationX) || EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationY) || EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationZ))
1093     Вызывает EnumAddFlags(InteractionType, EControlRigInteractionType::Translate)
1095   Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationX) || EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationY) || EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationZ))
1099     Вызывает EnumAddFlags(InteractionType, EControlRigInteractionType::Rotate)
1101   Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleX) || EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleY) || EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleZ))
1105     Вызывает EnumAddFlags(InteractionType, EControlRigInteractionType::Scale)
1108   Объявляет — UControlRig* ControlRig = GetControlRig();
1109   Объявляет — FRigControlElement* ControlElement = GetControlElement();
1111   Если (ControlRig && ControlElement && !InteractionScopes.Contains(ControlElement))
1113     Объявляет — const TSharedRef<FControlRigInteractionScope> InteractionScope = MakeShared<FControlRigInteractionScope>(ControlRig, ControlElement->GetKey(), InteractionType);
1114     Вызывает InteractionScopes.Add(ControlElement, InteractionScope)
```

<a id="sym-44406"></a>

## UAnimDetailsProxyBase::SetControlFromControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 36 · prototype

```
void UAnimDetailsProxyBase::SetControlFromControlRig(UControlRig * InControlRig,const FName & InName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44388)

Комментарий исходника

```
Sets the control for a control rig
```

<a id="sym-44407"></a>

## UAnimDetailsProxyBase::SetControlFromSequencerBinding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 39 · prototype

```
void UAnimDetailsProxyBase::SetControlFromSequencerBinding(UObject * InObject,const TWeakObjectPtr<UMovieSceneTrack> & InTrack,const TSharedPtr<FTrackInstancePropertyBindings> & InBinding)
```

[Разбор связанной реализации](symbols-0045.md#sym-44389)

Комментарий исходника

```
Sets the control for a sequencer binding
```

<a id="sym-44408"></a>

## UAnimDetailsProxyBase::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 42 · prototype

```
UControlRig * UAnimDetailsProxyBase::GetControlRig() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44390)

Комментарий исходника

```
Returns the control rig this proxy handles, or nullptr if the control rig is invalid
```

<a id="sym-44409"></a>

## UAnimDetailsProxyBase::GetControlElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 45 · prototype

```
FRigControlElement * UAnimDetailsProxyBase::GetControlElement() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44391)

Комментарий исходника

```
Returns the control element this proxy handles, or nullptr if the element is invalid.
```

<a id="sym-44410"></a>

## UAnimDetailsProxyBase::GetControlElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 48 · prototype

```
const FRigElementKey & UAnimDetailsProxyBase::GetControlElementKey() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44392)

Комментарий исходника

```
Returns a key to the control element this proxy handles.
```

<a id="sym-44411"></a>

## UAnimDetailsProxyBase::GetControlName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 51 · prototype

```
const FName & UAnimDetailsProxyBase::GetControlName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44393)

Комментарий исходника

```
Returns the name of the control element his proxy handles
```

<a id="sym-44412"></a>

## UAnimDetailsProxyBase::GetSequencerItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 54 · function

```
const FAnimDetailsSequencerProxyItem & UAnimDetailsProxyBase::GetSequencerItem()
```

Границы Ctags · строки 54–54

```
54 Возвращает SequencerItem
```

<a id="sym-44413"></a>

## UAnimDetailsProxyBase::GetSequencerItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 57 · function

```
const FAnimDetailsSequencerProxyItem & UAnimDetailsProxyBase::GetSequencerItem() const
```

Границы Ctags · строки 57–57

```
57 Возвращает SequencerItem
```

<a id="sym-44414"></a>

## UAnimDetailsProxyBase::PropagateValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 60 · prototype

```
void UAnimDetailsProxyBase::PropagateValues()
```

[Разбор связанной реализации](symbols-0045.md#sym-44394)

Комментарий исходника

```
Propagates the current proxy values to control rig or the bound sequencer object
```

<a id="sym-44415"></a>

## UAnimDetailsProxyBase::GetDisplayNameText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 63 · prototype

```
FText UAnimDetailsProxyBase::GetDisplayNameText(const EElementNameDisplayMode ElementNameDisplayMode=EElementNameDisplayMode::Auto) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44395)

Комментарий исходника

```
Returns the display name for this proxy as text
```

<a id="sym-44416"></a>

## UAnimDetailsProxyBase::SetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 66 · prototype

```
void UAnimDetailsProxyBase::SetKey(const IPropertyHandle & KeyedPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44396)

Комментарий исходника

```
Sets a key for this property in sequencer
```

<a id="sym-44417"></a>

## UAnimDetailsProxyBase::RemoveAllKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 69 · prototype

```
void UAnimDetailsProxyBase::RemoveAllKeys(const IPropertyHandle & KeyedPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44397)

Комментарий исходника

```
Removes all keys for this property in sequencer
```

<a id="sym-44418"></a>

## UAnimDetailsProxyBase::GetPropertyKeyedStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 72 · prototype

```
EPropertyKeyedStatus UAnimDetailsProxyBase::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44398)

Комментарий исходника

```
Gets the keyed status of a property
```

<a id="sym-44419"></a>

## UAnimDetailsProxyBase::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 75 · prototype

```
FName UAnimDetailsProxyBase::GetCategoryName() const
```

Явное объявление · строки 75–75

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-44420"></a>

## UAnimDetailsProxyBase::GetPropertyID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 91 · prototype

```
FName UAnimDetailsProxyBase::GetPropertyID(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44402)

Комментарий исходника

```
Returns an ID for property consisting of the detail row ID and the property name.
Properties that share the same property ID will be multiedited on the same property row.

The property ID does not relate to any other engine logic, it is specific to anim details proxies.
```

<a id="sym-44421"></a>

## UAnimDetailsProxyBase::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 94 · prototype

```
TArray<FName> UAnimDetailsProxyBase::GetPropertyNames() const
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-44422"></a>

## UAnimDetailsProxyBase::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 100 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyBase::GetSupportedControlTypes() const
```

Явное объявление · строки 100–100

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-44423"></a>

## UAnimDetailsProxyBase::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 103 · prototype

```
bool UAnimDetailsProxyBase::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-44424"></a>

## UAnimDetailsProxyBase::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 118 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyBase::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-44425"></a>

## UAnimDetailsProxyBase::Modify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 125 · prototype

```
bool UAnimDetailsProxyBase::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0045.md#sym-44404)

<a id="sym-44426"></a>

## UAnimDetailsProxyBase::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 144 · function

```
void UAnimDetailsProxyBase::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

Границы Ctags · строки 144–147

```
147 Пустое тело функции.
```

<a id="sym-44427"></a>

## UAnimDetailsProxyBase::AddControlRigInteractionScope

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBase.h, строка 160 · prototype

```
void UAnimDetailsProxyBase::AddControlRigInteractionScope(EControlRigContextChannelToKey ChannelsToKey,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0045.md#sym-44405)

Комментарий исходника

```
Adds a control rig interaction scope to the interaction scopes array
```

<a id="sym-44428"></a>

## UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::FBoolScopedPropertyPathChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 20 · function

```
UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::FBoolScopedPropertyPathChangedEvent(UObject & InObject,const FString & InPropertyPath,FProperty & InProperty)
```

AST · строки 20–35

```
21 Инициализирует — : Property(InProperty)
23 Вызывает InitObjectsToNotify(InObject)
24 Вызывает InitPropertyChain(InObject, InPropertyPath)
26 Если (PropertyChain.Num() == 0)
28   Вызывает PropertyChain.AddHead(&Property)
31 Перебор — for (UObject* const ObjectToNotify : ObjectsToNotify)
33   Вызывает ObjectToNotify->PreEditChange(PropertyChain)
```

<a id="sym-44429"></a>

## UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::~FBoolScopedPropertyPathChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 37 · function

```
UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::~FBoolScopedPropertyPathChangedEvent()
```

AST · строки 37–46

```
39 Объявляет — FPropertyChangedEvent PropertyChangedEvent(&Property, EPropertyChangeType::ValueSet, MakeArrayView(ObjectsToNotify));
40 Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
42 Перебор — for (UObject* const ObjectToNotify : ObjectsToNotify)
44   Вызывает ObjectToNotify->PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-44430"></a>

## UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::InitObjectsToNotify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 49 · function

```
void UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::InitObjectsToNotify(UObject & InObject)
```

AST · строки 49–68

```
51 Вызывает ObjectsToNotify.Add(&InObject)
53 Объявляет — AActor* const Actor = InObject.IsA(AActor::StaticClass()) ? Cast<AActor>(&InObject) : InObject.GetTypedOuter<AActor>();
54 Если (Actor)
56   Вызывает ObjectsToNotify.AddUnique(Actor)
58   Если (USceneComponent* const RootComponent = Actor->GetRootComponent())
60     Вызывает ObjectsToNotify.AddUnique(RootComponent)
64 Если (USceneComponent* const OuterSceneComponent = InObject.GetTypedOuter<USceneComponent>())
66   Вызывает ObjectsToNotify.AddUnique(OuterSceneComponent)
```

<a id="sym-44431"></a>

## UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::InitPropertyChain

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 70 · function

```
void UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent::InitPropertyChain(UObject & InObject,const FString & InPropertyPath)
```

AST · строки 70–118

```
72 Объявляет — TArray<FString> PropertyPathSegments;
73 Вызывает InPropertyPath.ParseIntoArray(PropertyPathSegments, TEXT("."), true)
74 Если (PropertyPathSegments.Num() <= 1)
76   Завершает вызов без значения
79 Объявляет — TArray<FProperty*> ResolvedProperties;
80 Вызывает ResolvedProperties.Reserve(PropertyPathSegments.Num())
82 Объявляет — UStruct* Struct = InObject.GetClass();
83 Перебор — for (const FString& PropertyPathSegment : PropertyPathSegments)
85   Если (!Struct)
87     Завершает вызов без значения
90   Объявляет — FString PropertyName = PropertyPathSegment;
91   Объявляет — int32 ArrayIndexStart = INDEX_NONE;
92   Если (PropertyName.FindChar(TEXT('['), ArrayIndexStart))
94     Вызывает PropertyName.LeftInline(ArrayIndexStart)
97   Объявляет — FProperty* const ResolvedProperty = FindFProperty<FProperty>(Struct, *PropertyName);
98   Если (!ResolvedProperty)
100     Завершает вызов без значения
103   Вызывает ResolvedProperties.Add(ResolvedProperty)
105   Объявляет — const FStructProperty* const StructProperty = CastField<FStructProperty>(ResolvedProperty);
106   Записывает в Struct значение StructProperty ? StructProperty->Struct.Get() : nullptr
109 Если (ResolvedProperties.Last() != &Property)
111   Завершает вызов без значения
114 Перебор — for (FProperty* const ResolvedProperty : ResolvedProperties)
116   Вызывает PropertyChain.AddHead(ResolvedProperty)
```

<a id="sym-44432"></a>

## UAnimDetailsProxyBool::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 126 · function

```
FName UAnimDetailsProxyBool::GetCategoryName() const
```

AST · строки 126–129

```
128 Возвращает "Bool"
```

<a id="sym-44433"></a>

## UAnimDetailsProxyBool::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 131 · function

```
TArray<FName> UAnimDetailsProxyBool::GetPropertyNames() const
```

AST · строки 131–137

```
133 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsBool, Bool) }
```

<a id="sym-44434"></a>

## UAnimDetailsProxyBool::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 139 · function

```
TSet<ERigControlType> UAnimDetailsProxyBool::GetSupportedControlTypes() const
```

AST · строки 139–143

```
141 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Bool };
142 Возвращает SupportedControlTypes
```

<a id="sym-44435"></a>

## UAnimDetailsProxyBool::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 145 · function

```
bool UAnimDetailsProxyBool::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 145–149

```
147 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimDetailsBool, Bool)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyBool, Bool))
```

<a id="sym-44436"></a>

## UAnimDetailsProxyBool::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 151 · function

```
void UAnimDetailsProxyBool::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 151–176

```
153 Объявляет — const bool Value = [RigControlValueType, this]() { UControlRig* ControlRig = GetControlRig(); FRigControlElement* ControlElement = GetControlElement(); if (ControlRig && ControlElement) { const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType); return ControlValue.Get<bool>(); } else if (SequencerItem.IsValid()) { const TOptional<bool> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<bool>(*SequencerItem.GetBoundObject()); return OptionalValue.IsSet() ? OptionalValue.GetValue() : false; } return false; }();
171 Объявляет — const FAnimDetailsBool AnimDetailProxyBool(Value);
173 Объявляет — constexpr const TCHAR* PropertyName = TEXT("Bool");
174 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
175 Вызывает Binding.CallFunction<FAnimDetailsBool>(*this, AnimDetailProxyBool)
```

<a id="sym-44437"></a>

## UAnimDetailsProxyBool::AdoptValues::__anon70eca7b70102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 154 · function

```
UAnimDetailsProxyBool::AdoptValues::__anon70eca7b70102()
```

Лямбда AST · строки 154–169

```
153 Захват лямбды — [RigControlValueType, this]
155 Объявляет — UControlRig* ControlRig = GetControlRig();
156 Объявляет — FRigControlElement* ControlElement = GetControlElement();
157 Если (ControlRig && ControlElement)
159   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
160   Возвращает ControlValue.Get<bool>()
162 Иначе
162   Если (SequencerItem.IsValid())
164     Объявляет — const TOptional<bool> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<bool>(*SequencerItem.GetBoundObject());
165     Возвращает OptionalValue.IsSet() ? OptionalValue.GetValue() : false
168 Возвращает false
```

<a id="sym-44438"></a>

## UAnimDetailsProxyBool::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 178 · function

```
void UAnimDetailsProxyBool::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 178–188

```
180 Если (const FRigControlElement* ControlElement = GetControlElement())
182   Вызывает AdoptValues(ERigControlValueType::Initial)
184 Иначе
186   Записывает в Bool значение FAnimDetailsBool()
```

<a id="sym-44439"></a>

## UAnimDetailsProxyBool::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 190 · function

```
bool UAnimDetailsProxyBool::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 190–201

```
192 Объявляет — UControlRig* ControlRig = GetControlRig();
193 Объявляет — FRigControlElement* ControlElement = GetControlElement();
194 Если (ControlRig && ControlElement)
196   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
197   Возвращает Bool.Bool == ControlValue.Get<bool>()
200 Возвращает Bool.Bool == false
```

<a id="sym-44440"></a>

## UAnimDetailsProxyBool::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 203 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyBool::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 203–211

```
205 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsBool, Bool))
207   Возвращает EControlRigContextChannelToKey::TranslationX
210 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44441"></a>

## UAnimDetailsProxyBool::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 213 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyBool::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 213–228

```
215 Если (InChannelName == TEXT("Bool"))
217   Возвращает EControlRigContextChannelToKey::TranslationX
220 Объявляет — const UControlRig* ControlRig = GetControlRig();
221 Объявляет — const FRigControlElement* ControlElement = GetControlElement();
222 Если (ControlElement && ControlElement->GetDisplayName() == InChannelName)
224   Возвращает EControlRigContextChannelToKey::TranslationX
227 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44442"></a>

## UAnimDetailsProxyBool::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 230 · function

```
void UAnimDetailsProxyBool::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 230–242

```
232 Объявляет — UControlRig* ControlRig = GetControlRig();
233 Объявляет — FRigControlElement* ControlElement = GetControlElement();
234 Если (ControlElement && ControlRig)
236   Объявляет — const bool Value = Bool.Bool;
238   Объявляет — constexpr bool bNotify = true;
239   Объявляет — constexpr bool bSetupUndo = false;
240   Вызывает ControlRig->SetControlValue<bool>(ControlElement->GetKey().Name, Value, bNotify, Context, bSetupUndo)
```

<a id="sym-44443"></a>

## UAnimDetailsProxyBool::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.cpp, строка 244 · function

```
void UAnimDetailsProxyBool::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 244–257

```
246 Объявляет — const TSharedPtr<FTrackInstancePropertyBindings> Binding = SequencerItem.GetBinding();
247 Объявляет — UObject* BoundObject = SequencerItem.GetBoundObject();
248 Если (Binding.IsValid() && BoundObject)
250   Если (FProperty* Property = Binding->GetProperty(*BoundObject))
252     Объявляет — const UE::ControlRigEditor::Private::FBoolScopedPropertyPathChangedEvent ScopedPropertyChangedEvent(*BoundObject, Binding->GetPropertyPath(), *Property);
254     Вызывает Binding->SetCurrentValue<bool>(*BoundObject, Bool.Bool)
```

<a id="sym-44444"></a>

## UAnimDetailsProxyBool::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 28 · prototype

```
FName UAnimDetailsProxyBool::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44432)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44445"></a>

## UAnimDetailsProxyBool::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 29 · prototype

```
TArray<FName> UAnimDetailsProxyBool::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44433)

<a id="sym-44446"></a>

## UAnimDetailsProxyBool::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 30 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyBool::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44434)

<a id="sym-44447"></a>

## UAnimDetailsProxyBool::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 31 · prototype

```
bool UAnimDetailsProxyBool::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44435)

<a id="sym-44448"></a>

## UAnimDetailsProxyBool::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 32 · prototype

```
void UAnimDetailsProxyBool::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44436)

<a id="sym-44449"></a>

## UAnimDetailsProxyBool::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 33 · prototype

```
void UAnimDetailsProxyBool::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44438)

<a id="sym-44450"></a>

## UAnimDetailsProxyBool::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 34 · prototype

```
bool UAnimDetailsProxyBool::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44439)

<a id="sym-44451"></a>

## UAnimDetailsProxyBool::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 35 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyBool::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44440)

<a id="sym-44452"></a>

## UAnimDetailsProxyBool::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 36 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyBool::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44441)

<a id="sym-44453"></a>

## UAnimDetailsProxyBool::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 37 · prototype

```
void UAnimDetailsProxyBool::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44442)

<a id="sym-44454"></a>

## UAnimDetailsProxyBool::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyBool.h, строка 38 · prototype

```
void UAnimDetailsProxyBool::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44443)

<a id="sym-44455"></a>

## UAnimDetailsProxyEnum::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 12 · function

```
FName UAnimDetailsProxyEnum::GetCategoryName() const
```

AST · строки 12–15

```
14 Возвращает "Enum"
```

<a id="sym-44456"></a>

## UAnimDetailsProxyEnum::GetDetailRowID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 17 · function

```
FName UAnimDetailsProxyEnum::GetDetailRowID() const
```

AST · строки 17–25

```
19 Если (!bIsIndividual)
21   Возвращает Enum.EnumType ? Enum.EnumType->GetFName() : NAME_None
24 Возвращает UAnimDetailsProxyBase::GetDetailRowID()
```

<a id="sym-44457"></a>

## UAnimDetailsProxyEnum::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 27 · function

```
TArray<FName> UAnimDetailsProxyEnum::GetPropertyNames() const
```

AST · строки 27–33

```
29 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsEnum, EnumIndex) }
```

<a id="sym-44458"></a>

## UAnimDetailsProxyEnum::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 35 · function

```
TSet<ERigControlType> UAnimDetailsProxyEnum::GetSupportedControlTypes() const
```

AST · строки 35–39

```
37 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Integer };
38 Возвращает SupportedControlTypes
```

<a id="sym-44459"></a>

## UAnimDetailsProxyEnum::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 41 · function

```
bool UAnimDetailsProxyEnum::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 41–45

```
43 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimDetailsEnum, EnumIndex)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyEnum, Enum))
```

<a id="sym-44460"></a>

## UAnimDetailsProxyEnum::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 47 · function

```
void UAnimDetailsProxyEnum::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 47–69

```
49 Объявляет — UControlRig* ControlRig = GetControlRig();
50 Объявляет — FRigControlElement* ControlElement = GetControlElement();
51 Если (ControlRig && ControlElement && ControlElement->Settings.ControlEnum)
55   Объявляет — UEnum& EnumType = *ControlElement->Settings.ControlEnum;
57   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
59   Объявляет — FAnimDetailsEnum EnumValue;
60   Записывает в EnumValue.EnumType значение &EnumType
61   Записывает в EnumValue.EnumIndex значение ControlValue.Get<int32>()
63   Объявляет — constexpr const TCHAR* PropertyName = TEXT("Enum");
64   Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
65   Вызывает Binding.CallFunction<FAnimDetailsEnum>(*this, EnumValue)
```

<a id="sym-44461"></a>

## UAnimDetailsProxyEnum::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 71 · function

```
void UAnimDetailsProxyEnum::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 71–81

```
73 Если (const FRigControlElement* ControlElement = GetControlElement())
75   Вызывает AdoptValues(ERigControlValueType::Initial)
77 Иначе
79   Записывает в Enum.EnumIndex значение 0
```

<a id="sym-44462"></a>

## UAnimDetailsProxyEnum::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 83 · function

```
bool UAnimDetailsProxyEnum::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 83–94

```
85 Объявляет — UControlRig* ControlRig = GetControlRig();
86 Объявляет — FRigControlElement* ControlElement = GetControlElement();
87 Если (ControlRig && ControlElement)
89   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
90   Возвращает Enum.EnumIndex == ControlValue.Get<int32>()
93 Возвращает Enum.EnumIndex == 0
```

<a id="sym-44463"></a>

## UAnimDetailsProxyEnum::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 96 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyEnum::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 96–104

```
98 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsEnum, EnumIndex))
100   Возвращает EControlRigContextChannelToKey::TranslationX
103 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44464"></a>

## UAnimDetailsProxyEnum::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 106 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyEnum::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 106–123

```
108 Если (InChannelName == TEXT("EnumIndex"))
110   Возвращает EControlRigContextChannelToKey::TranslationX
113 Объявляет — const UControlRig* ControlRig = GetControlRig();
114 Объявляет — const FRigElementKey ElementKey = GetControlElementKey();
116 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ElementKey.Name) : nullptr;
117 Если (ControlElement && ControlElement->GetDisplayName() == InChannelName)
119   Возвращает EControlRigContextChannelToKey::TranslationX
122 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44465"></a>

## UAnimDetailsProxyEnum::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.cpp, строка 125 · function

```
void UAnimDetailsProxyEnum::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 125–137

```
127 Объявляет — UControlRig* ControlRig = GetControlRig();
128 Объявляет — FRigControlElement* ControlElement = GetControlElement();
129 Если (ControlRig && ControlElement)
131   Объявляет — int32 Val = Enum.EnumIndex;
133   Объявляет — constexpr bool bNotify = true;
134   Объявляет — constexpr bool bSetupUndo = false;
135   Вызывает ControlRig->SetControlValue<int32>(ControlElement->GetKey().Name, Val, bNotify, Context, bSetupUndo)
```

<a id="sym-44466"></a>

## FAnimDetailsEnum::FAnimDetailsEnum

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 15 · function

```
GENERATED_USTRUCT_BODY () FAnimDetailsEnum::FAnimDetailsEnum()
```

AST · строки 15–19

```
17 Записывает в EnumType значение nullptr
18 Записывает в EnumIndex значение INDEX_NONE
```

<a id="sym-44467"></a>

## UAnimDetailsProxyEnum::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 37 · prototype

```
FName UAnimDetailsProxyEnum::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44455)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44468"></a>

## UAnimDetailsProxyEnum::GetDetailRowID

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 38 · prototype

```
FName UAnimDetailsProxyEnum::GetDetailRowID() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44456)

<a id="sym-44469"></a>

## UAnimDetailsProxyEnum::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 39 · prototype

```
TArray<FName> UAnimDetailsProxyEnum::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44457)

<a id="sym-44470"></a>

## UAnimDetailsProxyEnum::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 40 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyEnum::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44458)

<a id="sym-44471"></a>

## UAnimDetailsProxyEnum::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 41 · prototype

```
bool UAnimDetailsProxyEnum::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44459)

<a id="sym-44472"></a>

## UAnimDetailsProxyEnum::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 42 · prototype

```
void UAnimDetailsProxyEnum::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44460)

<a id="sym-44473"></a>

## UAnimDetailsProxyEnum::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 43 · prototype

```
void UAnimDetailsProxyEnum::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44461)

<a id="sym-44474"></a>

## UAnimDetailsProxyEnum::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 44 · prototype

```
bool UAnimDetailsProxyEnum::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44462)

<a id="sym-44475"></a>

## UAnimDetailsProxyEnum::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 45 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyEnum::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44463)

<a id="sym-44476"></a>

## UAnimDetailsProxyEnum::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 46 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyEnum::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44464)

<a id="sym-44477"></a>

## UAnimDetailsProxyEnum::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyEnum.h, строка 47 · prototype

```
void UAnimDetailsProxyEnum::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44465)

<a id="sym-44478"></a>

## UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::FFloatScopedPropertyPathChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 20 · function

```
UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::FFloatScopedPropertyPathChangedEvent(UObject & InObject,const FString & InPropertyPath,FProperty & InProperty)
```

AST · строки 20–35

```
21 Инициализирует — : Property(InProperty)
23 Вызывает InitObjectsToNotify(InObject)
24 Вызывает InitPropertyChain(InObject, InPropertyPath)
26 Если (PropertyChain.Num() == 0)
28   Вызывает PropertyChain.AddHead(&Property)
31 Перебор — for (UObject* const ObjectToNotify : ObjectsToNotify)
33   Вызывает ObjectToNotify->PreEditChange(PropertyChain)
```

<a id="sym-44479"></a>

## UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::~FFloatScopedPropertyPathChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 37 · function

```
UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::~FFloatScopedPropertyPathChangedEvent()
```

AST · строки 37–46

```
39 Объявляет — FPropertyChangedEvent PropertyChangedEvent(&Property, EPropertyChangeType::ValueSet, MakeArrayView(ObjectsToNotify));
40 Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
42 Перебор — for (UObject* const ObjectToNotify : ObjectsToNotify)
44   Вызывает ObjectToNotify->PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-44480"></a>

## UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::InitObjectsToNotify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 49 · function

```
void UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::InitObjectsToNotify(UObject & InObject)
```

AST · строки 49–68

```
51 Вызывает ObjectsToNotify.Add(&InObject)
53 Объявляет — AActor* const Actor = InObject.IsA(AActor::StaticClass()) ? Cast<AActor>(&InObject) : InObject.GetTypedOuter<AActor>();
54 Если (Actor)
56   Вызывает ObjectsToNotify.AddUnique(Actor)
58   Если (USceneComponent* const RootComponent = Actor->GetRootComponent())
60     Вызывает ObjectsToNotify.AddUnique(RootComponent)
64 Если (USceneComponent* const OuterSceneComponent = InObject.GetTypedOuter<USceneComponent>())
66   Вызывает ObjectsToNotify.AddUnique(OuterSceneComponent)
```

<a id="sym-44481"></a>

## UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::InitPropertyChain

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 70 · function

```
void UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent::InitPropertyChain(UObject & InObject,const FString & InPropertyPath)
```

AST · строки 70–118

```
72 Объявляет — TArray<FString> PropertyPathSegments;
73 Вызывает InPropertyPath.ParseIntoArray(PropertyPathSegments, TEXT("."), true)
74 Если (PropertyPathSegments.Num() <= 1)
76   Завершает вызов без значения
79 Объявляет — TArray<FProperty*> ResolvedProperties;
80 Вызывает ResolvedProperties.Reserve(PropertyPathSegments.Num())
82 Объявляет — UStruct* Struct = InObject.GetClass();
83 Перебор — for (const FString& PropertyPathSegment : PropertyPathSegments)
85   Если (!Struct)
87     Завершает вызов без значения
90   Объявляет — FString PropertyName = PropertyPathSegment;
91   Объявляет — int32 ArrayIndexStart = INDEX_NONE;
92   Если (PropertyName.FindChar(TEXT('['), ArrayIndexStart))
94     Вызывает PropertyName.LeftInline(ArrayIndexStart)
97   Объявляет — FProperty* const ResolvedProperty = FindFProperty<FProperty>(Struct, *PropertyName);
98   Если (!ResolvedProperty)
100     Завершает вызов без значения
103   Вызывает ResolvedProperties.Add(ResolvedProperty)
105   Объявляет — const FStructProperty* const StructProperty = CastField<FStructProperty>(ResolvedProperty);
106   Записывает в Struct значение StructProperty ? StructProperty->Struct.Get() : nullptr
109 Если (ResolvedProperties.Last() != &Property)
111   Завершает вызов без значения
114 Перебор — for (FProperty* const ResolvedProperty : ResolvedProperties)
116   Вызывает PropertyChain.AddHead(ResolvedProperty)
```

<a id="sym-44482"></a>

## UAnimDetailsProxyFloat::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 126 · function

```
FName UAnimDetailsProxyFloat::GetCategoryName() const
```

AST · строки 126–129

```
128 Возвращает "Float"
```

<a id="sym-44483"></a>

## UAnimDetailsProxyFloat::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 131 · function

```
TArray<FName> UAnimDetailsProxyFloat::GetPropertyNames() const
```

AST · строки 131–137

```
133 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsFloat, Float) }
```

<a id="sym-44484"></a>

## UAnimDetailsProxyFloat::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 139 · function

```
TSet<ERigControlType> UAnimDetailsProxyFloat::GetSupportedControlTypes() const
```

AST · строки 139–148

```
141 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Float, ERigControlType::ScaleFloat };
147 Возвращает SupportedControlTypes
```

<a id="sym-44485"></a>

## UAnimDetailsProxyFloat::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 150 · function

```
bool UAnimDetailsProxyFloat::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 150–155

```
152 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimDetailsFloat, Float)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyFloat, Float))
```

<a id="sym-44486"></a>

## UAnimDetailsProxyFloat::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 157 · function

```
void UAnimDetailsProxyFloat::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 157–199

```
159 Объявляет — const double Value = [this, RigControlValueType]() -> double { UControlRig* ControlRig = GetControlRig(); FRigControlElement* ControlElement = GetControlElement(); if (ControlRig && ControlElement) { const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType); return ControlValue.Get<float>(); } else if (SequencerItem.IsValid()) { if (FProperty* Property = SequencerItem.GetProperty()) { if (Property->IsA(FDoubleProperty::StaticClass())) { const TOptional<double> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<double>(*SequencerItem.GetBoundObject()); if (OptionalValue.IsSet()) { return OptionalValue.GetValue(); } } else if (Property->IsA(FFloatProperty::StaticClass())) { const TOptional<float> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<float>(*SequencerItem.GetBoundObject()); if (OptionalValue.IsSet()) { return OptionalValue.GetValue(); } } } } return 0.0; }();
194 Объявляет — const FAnimDetailsFloat AnimDetailProxyFloat(Value);
196 Объявляет — constexpr const TCHAR* PropertyName = TEXT("Float");
197 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
198 Вызывает Binding.CallFunction<FAnimDetailsFloat>(*this, AnimDetailProxyFloat)
```

<a id="sym-44487"></a>

## UAnimDetailsProxyFloat::AdoptValues::__anon86da91610102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 160 · function

```
double UAnimDetailsProxyFloat::AdoptValues::__anon86da91610102()
```

Лямбда AST · строки 160–192

```
159 Захват лямбды — [this, RigControlValueType]
161 Объявляет — UControlRig* ControlRig = GetControlRig();
162 Объявляет — FRigControlElement* ControlElement = GetControlElement();
163 Если (ControlRig && ControlElement)
165   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
166   Возвращает ControlValue.Get<float>()
168 Иначе
168   Если (SequencerItem.IsValid())
170     Если (FProperty* Property = SequencerItem.GetProperty())
172       Если (Property->IsA(FDoubleProperty::StaticClass()))
174         Объявляет — const TOptional<double> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<double>(*SequencerItem.GetBoundObject());
175         Если (OptionalValue.IsSet())
177           Возвращает OptionalValue.GetValue()
180       Иначе
180         Если (Property->IsA(FFloatProperty::StaticClass()))
182           Объявляет — const TOptional<float> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<float>(*SequencerItem.GetBoundObject());
183           Если (OptionalValue.IsSet())
185             Возвращает OptionalValue.GetValue()
191 Возвращает 0.0
```

<a id="sym-44488"></a>

## UAnimDetailsProxyFloat::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 201 · function

```
void UAnimDetailsProxyFloat::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 201–211

```
203 Если (const FRigControlElement* ControlElement = GetControlElement())
205   Вызывает AdoptValues(ERigControlValueType::Initial)
207 Иначе
209   Записывает в Float значение FAnimDetailsFloat()
```

<a id="sym-44489"></a>

## UAnimDetailsProxyFloat::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 213 · function

```
bool UAnimDetailsProxyFloat::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 213–224

```
215 Объявляет — UControlRig* ControlRig = GetControlRig();
216 Объявляет — FRigControlElement* ControlElement = GetControlElement();
217 Если (ControlRig && ControlElement)
219   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
220   Возвращает Float.Float == ControlValue.Get<float>()
223 Возвращает Float.Float == 0.0
```

<a id="sym-44490"></a>

## UAnimDetailsProxyFloat::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 226 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyFloat::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 226–234

```
228 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsFloat, Float))
230   Возвращает EControlRigContextChannelToKey::TranslationX
233 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44491"></a>

## UAnimDetailsProxyFloat::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 236 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyFloat::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 236–253

```
238 Если (InChannelName == TEXT("Float"))
240   Возвращает EControlRigContextChannelToKey::TranslationX
243 Объявляет — const UControlRig* ControlRig = GetControlRig();
244 Объявляет — const FRigElementKey ElementKey = GetControlElementKey();
246 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ElementKey.Name) : nullptr;
247 Если (ControlElement && ControlElement->GetDisplayName() == InChannelName)
249   Возвращает EControlRigContextChannelToKey::TranslationX
252 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44492"></a>

## UAnimDetailsProxyFloat::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 255 · function

```
void UAnimDetailsProxyFloat::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 255–267

```
257 Объявляет — UControlRig* ControlRig = GetControlRig();
258 Объявляет — FRigControlElement* ControlElement = GetControlElement();
259 Если (ControlRig && ControlElement)
261   Объявляет — float Value = Float.Float;
263   Объявляет — constexpr bool bNotify = true;
264   Объявляет — constexpr bool bSetupUndo = false;
265   Вызывает ControlRig->SetControlValue<float>(ControlElement->GetKey().Name, Value, bNotify, Context, bSetupUndo)
```

<a id="sym-44493"></a>

## UAnimDetailsProxyFloat::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.cpp, строка 269 · function

```
void UAnimDetailsProxyFloat::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 269–290

```
271 Объявляет — const TSharedPtr<FTrackInstancePropertyBindings> Binding = SequencerItem.GetBinding();
272 Объявляет — UObject* BoundObject = SequencerItem.GetBoundObject();
273 Если (Binding.IsValid() && BoundObject)
275   Если (FProperty* Property = Binding->GetProperty(*BoundObject))
277     Объявляет — const UE::ControlRigEditor::Private::FFloatScopedPropertyPathChangedEvent ScopedPropertyChangedEvent(*BoundObject, Binding->GetPropertyPath(), *Property);
279     Если (Property->IsA(FDoubleProperty::StaticClass()))
281       Вызывает Binding->SetCurrentValue<double>(*BoundObject, Float.Float)
283     Иначе
283       Если (Property->IsA(FFloatProperty::StaticClass()))
285         Объявляет — float FVal = (float)Float.Float;
286         Вызывает Binding->SetCurrentValue<float>(*BoundObject, FVal)
```

<a id="sym-44494"></a>

## UAnimDetailsProxyFloat::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 33 · prototype

```
FName UAnimDetailsProxyFloat::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44482)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44495"></a>

## UAnimDetailsProxyFloat::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 34 · prototype

```
TArray<FName> UAnimDetailsProxyFloat::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44483)

<a id="sym-44496"></a>

## UAnimDetailsProxyFloat::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 35 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyFloat::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44484)

<a id="sym-44497"></a>

## UAnimDetailsProxyFloat::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 36 · prototype

```
bool UAnimDetailsProxyFloat::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44485)

<a id="sym-44498"></a>

## UAnimDetailsProxyFloat::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 37 · prototype

```
void UAnimDetailsProxyFloat::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44486)

<a id="sym-44499"></a>

## UAnimDetailsProxyFloat::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 38 · prototype

```
void UAnimDetailsProxyFloat::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44488)

<a id="sym-44500"></a>

## UAnimDetailsProxyFloat::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 39 · prototype

```
bool UAnimDetailsProxyFloat::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44489)

<a id="sym-44501"></a>

## UAnimDetailsProxyFloat::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 40 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyFloat::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44490)

<a id="sym-44502"></a>

## UAnimDetailsProxyFloat::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 41 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyFloat::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44491)

<a id="sym-44503"></a>

## UAnimDetailsProxyFloat::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 42 · prototype

```
void UAnimDetailsProxyFloat::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44492)

<a id="sym-44504"></a>

## UAnimDetailsProxyFloat::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyFloat.h, строка 43 · prototype

```
void UAnimDetailsProxyFloat::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44493)

<a id="sym-44505"></a>

## UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::FIntegerScopedPropertyPathChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 20 · function

```
UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::FIntegerScopedPropertyPathChangedEvent(UObject & InObject,const FString & InPropertyPath,FProperty & InProperty)
```

AST · строки 20–35

```
21 Инициализирует — : Property(InProperty)
23 Вызывает InitObjectsToNotify(InObject)
24 Вызывает InitPropertyChain(InObject, InPropertyPath)
26 Если (PropertyChain.Num() == 0)
28   Вызывает PropertyChain.AddHead(&Property)
31 Перебор — for (UObject* const ObjectToNotify : ObjectsToNotify)
33   Вызывает ObjectToNotify->PreEditChange(PropertyChain)
```

<a id="sym-44506"></a>

## UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::~FIntegerScopedPropertyPathChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 37 · function

```
UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::~FIntegerScopedPropertyPathChangedEvent()
```

AST · строки 37–46

```
39 Объявляет — FPropertyChangedEvent PropertyChangedEvent(&Property, EPropertyChangeType::ValueSet, MakeArrayView(ObjectsToNotify));
40 Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
42 Перебор — for (UObject* const ObjectToNotify : ObjectsToNotify)
44   Вызывает ObjectToNotify->PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-44507"></a>

## UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::InitObjectsToNotify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 49 · function

```
void UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::InitObjectsToNotify(UObject & InObject)
```

AST · строки 49–68

```
51 Вызывает ObjectsToNotify.Add(&InObject)
53 Объявляет — AActor* const Actor = InObject.IsA(AActor::StaticClass()) ? Cast<AActor>(&InObject) : InObject.GetTypedOuter<AActor>();
54 Если (Actor)
56   Вызывает ObjectsToNotify.AddUnique(Actor)
58   Если (USceneComponent* const RootComponent = Actor->GetRootComponent())
60     Вызывает ObjectsToNotify.AddUnique(RootComponent)
64 Если (USceneComponent* const OuterSceneComponent = InObject.GetTypedOuter<USceneComponent>())
66   Вызывает ObjectsToNotify.AddUnique(OuterSceneComponent)
```

<a id="sym-44508"></a>

## UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::InitPropertyChain

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 70 · function

```
void UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent::InitPropertyChain(UObject & InObject,const FString & InPropertyPath)
```

AST · строки 70–118

```
72 Объявляет — TArray<FString> PropertyPathSegments;
73 Вызывает InPropertyPath.ParseIntoArray(PropertyPathSegments, TEXT("."), true)
74 Если (PropertyPathSegments.Num() <= 1)
76   Завершает вызов без значения
79 Объявляет — TArray<FProperty*> ResolvedProperties;
80 Вызывает ResolvedProperties.Reserve(PropertyPathSegments.Num())
82 Объявляет — UStruct* Struct = InObject.GetClass();
83 Перебор — for (const FString& PropertyPathSegment : PropertyPathSegments)
85   Если (!Struct)
87     Завершает вызов без значения
90   Объявляет — FString PropertyName = PropertyPathSegment;
91   Объявляет — int32 ArrayIndexStart = INDEX_NONE;
92   Если (PropertyName.FindChar(TEXT('['), ArrayIndexStart))
94     Вызывает PropertyName.LeftInline(ArrayIndexStart)
97   Объявляет — FProperty* const ResolvedProperty = FindFProperty<FProperty>(Struct, *PropertyName);
98   Если (!ResolvedProperty)
100     Завершает вызов без значения
103   Вызывает ResolvedProperties.Add(ResolvedProperty)
105   Объявляет — const FStructProperty* const StructProperty = CastField<FStructProperty>(ResolvedProperty);
106   Записывает в Struct значение StructProperty ? StructProperty->Struct.Get() : nullptr
109 Если (ResolvedProperties.Last() != &Property)
111   Завершает вызов без значения
114 Перебор — for (FProperty* const ResolvedProperty : ResolvedProperties)
116   Вызывает PropertyChain.AddHead(ResolvedProperty)
```

<a id="sym-44509"></a>

## UAnimDetailsProxyInteger::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 126 · function

```
FName UAnimDetailsProxyInteger::GetCategoryName() const
```

AST · строки 126–129

```
128 Возвращает "Integer"
```

<a id="sym-44510"></a>

## UAnimDetailsProxyInteger::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 131 · function

```
TArray<FName> UAnimDetailsProxyInteger::GetPropertyNames() const
```

AST · строки 131–137

```
133 Возвращает { GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyInteger, Integer) }
```

<a id="sym-44511"></a>

## UAnimDetailsProxyInteger::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 139 · function

```
TSet<ERigControlType> UAnimDetailsProxyInteger::GetSupportedControlTypes() const
```

AST · строки 139–143

```
141 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Integer };
142 Возвращает SupportedControlTypes
```

<a id="sym-44512"></a>

## UAnimDetailsProxyInteger::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 145 · function

```
bool UAnimDetailsProxyInteger::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 145–149

```
147 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimDetailsInteger, Integer)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyInteger, Integer))
```

<a id="sym-44513"></a>

## UAnimDetailsProxyInteger::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 151 · function

```
void UAnimDetailsProxyInteger::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 151–181

```
153 Объявляет — const int64 Value = [this, RigControlValueType]() -> int64 { UControlRig* ControlRig = GetControlRig(); FRigControlElement* ControlElement = GetControlElement(); if (ControlRig && ControlElement) { const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType); return ControlValue.Get<int32>(); } else if (SequencerItem.IsValid()) { if (const TOptional<int64> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<int64>(*SequencerItem.GetBoundObject())) { if (OptionalValue.IsSet()) { return OptionalValue.GetValue(); } } } return 0; }();
176 Объявляет — const FAnimDetailsInteger AnimDetailProxyInteger(Value);
178 Объявляет — constexpr const TCHAR* PropertyName = TEXT("Integer");
179 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
180 Вызывает Binding.CallFunction<FAnimDetailsInteger>(*this, AnimDetailProxyInteger)
```

<a id="sym-44514"></a>

## UAnimDetailsProxyInteger::AdoptValues::__anoncfe6f3190102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 154 · function

```
int64 UAnimDetailsProxyInteger::AdoptValues::__anoncfe6f3190102()
```

Лямбда AST · строки 154–174

```
153 Захват лямбды — [this, RigControlValueType]
155 Объявляет — UControlRig* ControlRig = GetControlRig();
156 Объявляет — FRigControlElement* ControlElement = GetControlElement();
157 Если (ControlRig && ControlElement)
159   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
160   Возвращает ControlValue.Get<int32>()
162 Иначе
162   Если (SequencerItem.IsValid())
164     Если (const TOptional<int64> OptionalValue = SequencerItem.GetBinding()->GetOptionalValue<int64>(*SequencerItem.GetBoundObject()))
166       Если (OptionalValue.IsSet())
168         Возвращает OptionalValue.GetValue()
173 Возвращает 0
```

<a id="sym-44515"></a>

## UAnimDetailsProxyInteger::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 183 · function

```
void UAnimDetailsProxyInteger::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 183–193

```
185 Если (const FRigControlElement* ControlElement = GetControlElement())
187   Вызывает AdoptValues(ERigControlValueType::Initial)
189 Иначе
191   Записывает в Integer значение FAnimDetailsInteger()
```

<a id="sym-44516"></a>

## UAnimDetailsProxyInteger::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 195 · function

```
bool UAnimDetailsProxyInteger::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 195–206

```
197 Объявляет — UControlRig* ControlRig = GetControlRig();
198 Объявляет — FRigControlElement* ControlElement = GetControlElement();
199 Если (ControlRig && ControlElement)
201   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
202   Возвращает Integer.Integer == ControlValue.Get<int32>()
205 Возвращает Integer.Integer == 0
```

<a id="sym-44517"></a>

## UAnimDetailsProxyInteger::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 208 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyInteger::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 208–216

```
210 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyInteger, Integer))
212   Возвращает EControlRigContextChannelToKey::TranslationX
215 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44518"></a>

## UAnimDetailsProxyInteger::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 218 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyInteger::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 218–235

```
220 Если (InChannelName == TEXT("Integer"))
222   Возвращает EControlRigContextChannelToKey::TranslationX
225 Объявляет — const UControlRig* ControlRig = GetControlRig();
226 Объявляет — const FRigElementKey ElementKey = GetControlElementKey();
228 Объявляет — const FRigControlElement* ControlElement = ControlRig ? ControlRig->FindControl(ElementKey.Name) : nullptr;
229 Если (ControlElement && ControlElement->GetDisplayName() == InChannelName)
231   Возвращает EControlRigContextChannelToKey::TranslationX
234 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44519"></a>

## UAnimDetailsProxyInteger::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 237 · function

```
void UAnimDetailsProxyInteger::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 237–249

```
239 Объявляет — UControlRig* ControlRig = GetControlRig();
240 Объявляет — FRigControlElement* ControlElement = GetControlElement();
241 Если (ControlRig && ControlElement)
243   Объявляет — int32 Val = (int32)Integer.Integer;
245   Объявляет — constexpr bool bNotify = true;
246   Объявляет — constexpr bool bSetupUndo = false;
247   Вызывает ControlRig->SetControlValue<int32>(ControlElement->GetKey().Name, Val, bNotify, Context, bSetupUndo)
```

<a id="sym-44520"></a>

## UAnimDetailsProxyInteger::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.cpp, строка 251 · function

```
void UAnimDetailsProxyInteger::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 251–264

```
253 Объявляет — const TSharedPtr<FTrackInstancePropertyBindings> Binding = SequencerItem.GetBinding();
254 Объявляет — UObject* BoundObject = SequencerItem.GetBoundObject();
255 Если (Binding.IsValid() && BoundObject)
257   Если (FProperty* Property = Binding->GetProperty(*BoundObject))
259     Объявляет — const UE::ControlRigEditor::Private::FIntegerScopedPropertyPathChangedEvent ScopedPropertyChangedEvent(*BoundObject, Binding->GetPropertyPath(), *Property);
261     Вызывает Binding->SetCurrentValue<int64>(*BoundObject, Integer.Integer)
```

<a id="sym-44521"></a>

## UAnimDetailsProxyInteger::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 28 · prototype

```
FName UAnimDetailsProxyInteger::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44509)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44522"></a>

## UAnimDetailsProxyInteger::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 29 · prototype

```
TArray<FName> UAnimDetailsProxyInteger::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44510)

<a id="sym-44523"></a>

## UAnimDetailsProxyInteger::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 30 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyInteger::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44511)

<a id="sym-44524"></a>

## UAnimDetailsProxyInteger::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 31 · prototype

```
bool UAnimDetailsProxyInteger::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44512)

<a id="sym-44525"></a>

## UAnimDetailsProxyInteger::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 32 · prototype

```
void UAnimDetailsProxyInteger::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44513)

<a id="sym-44526"></a>

## UAnimDetailsProxyInteger::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 33 · prototype

```
void UAnimDetailsProxyInteger::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44515)

<a id="sym-44527"></a>

## UAnimDetailsProxyInteger::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 34 · prototype

```
bool UAnimDetailsProxyInteger::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44516)

<a id="sym-44528"></a>

## UAnimDetailsProxyInteger::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 35 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyInteger::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44517)

<a id="sym-44529"></a>

## UAnimDetailsProxyInteger::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 36 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyInteger::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44518)

<a id="sym-44530"></a>

## UAnimDetailsProxyInteger::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 37 · prototype

```
void UAnimDetailsProxyInteger::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44519)

<a id="sym-44531"></a>

## UAnimDetailsProxyInteger::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyInteger.h, строка 38 · prototype

```
void UAnimDetailsProxyInteger::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44520)

<a id="sym-44532"></a>

## UE::ControlRigEditor::LocationUtils::SetLocationValuesFromContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 12 · function

```
void UE::ControlRigEditor::LocationUtils::SetLocationValuesFromContext(UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context,FVector3f & TLocation)
```

AST · строки 12–30

```
14 Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Current);
15 Объявляет — const FVector3f Value = ControlValue.Get<FVector3f>();
17 Объявляет — const EControlRigContextChannelToKey ChannelsToKey = (EControlRigContextChannelToKey)Context.KeyMask;
18 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationX))
20   Записывает в TLocation.X значение Value.X
22 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationY))
24   Записывает в TLocation.Y значение Value.Y
26 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationZ))
28   Записывает в TLocation.Z значение Value.Z
```

<a id="sym-44533"></a>

## UE::ControlRigEditor::LocationUtils::GetDefaultLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 33 · function

```
FAnimDetailsLocation UE::ControlRigEditor::LocationUtils::GetDefaultLocation(const UAnimDetailsProxyLocation & Proxy)
```

AST · строки 33–46

```
35 Объявляет — UControlRig* ControlRig = Proxy.GetControlRig();
36 Объявляет — FRigControlElement* ControlElement = Proxy.GetControlElement();
37 Если (ControlRig && ControlElement)
39   Объявляет — const FRigControlValue InitialControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
40   Объявляет — const FVector3f InitialValue = InitialControlValue.Get<FVector3f>();
42   Возвращает FAnimDetailsLocation(InitialValue)
45 Возвращает FAnimDetailsLocation()
```

<a id="sym-44534"></a>

## FAnimDetailsLocation::FAnimDetailsLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 49 · function

```
FAnimDetailsLocation::FAnimDetailsLocation(const FVector & InVector)
```

AST · строки 49–53

```
50 Инициализирует — : LX(InVector.X) , LY(InVector.Y) , LZ(InVector.Z)
53 Пустое тело функции.
```

<a id="sym-44535"></a>

## FAnimDetailsLocation::FAnimDetailsLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 55 · function

```
FAnimDetailsLocation::FAnimDetailsLocation(const FVector3f & InVector)
```

AST · строки 55–59

```
56 Инициализирует — : LX(InVector.X) , LY(InVector.Y) , LZ(InVector.Z)
59 Пустое тело функции.
```

<a id="sym-44536"></a>

## UAnimDetailsProxyLocation::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 61 · function

```
FName UAnimDetailsProxyLocation::GetCategoryName() const
```

AST · строки 61–64

```
63 Возвращает "Location"
```

<a id="sym-44537"></a>

## UAnimDetailsProxyLocation::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 66 · function

```
TArray<FName> UAnimDetailsProxyLocation::GetPropertyNames() const
```

AST · строки 66–74

```
68 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX), GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY), GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ) }
```

<a id="sym-44538"></a>

## UAnimDetailsProxyLocation::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 76 · function

```
void UAnimDetailsProxyLocation::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

AST · строки 76–96

```
78 Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyLocation::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyLocation, Location))->GetDisplayNameText()
80 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))
82   Записывает в OutPropertyDisplayName значение FAnimDetailsLocation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))->GetDisplayNameText()
84 Иначе
84   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))
86     Записывает в OutPropertyDisplayName значение FAnimDetailsLocation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))->GetDisplayNameText()
88   Иначе
88     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))
90       Записывает в OutPropertyDisplayName значение FAnimDetailsLocation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))->GetDisplayNameText()
92     Иначе
94       Вызывает ensureMsgf(0, TEXT("Cannot find member property for anim details proxy, cannot get property name text"))
```

<a id="sym-44539"></a>

## UAnimDetailsProxyLocation::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 98 · function

```
TSet<ERigControlType> UAnimDetailsProxyLocation::GetSupportedControlTypes() const
```

AST · строки 98–102

```
100 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Position };
101 Возвращает SupportedControlTypes
```

<a id="sym-44540"></a>

## UAnimDetailsProxyLocation::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 104 · function

```
bool UAnimDetailsProxyLocation::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 104–108

```
106 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyLocation, Location)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyLocation, Location))
```

<a id="sym-44541"></a>

## UAnimDetailsProxyLocation::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 110 · function

```
void UAnimDetailsProxyLocation::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 110–128

```
112 Объявляет — UControlRig* ControlRig = GetControlRig();
113 Объявляет — FRigControlElement* ControlElement = GetControlElement();
114 Если (ControlRig && ControlElement)
116   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
117   Объявляет — const FVector3f Value = ControlValue.Get<FVector3f>();
120   Объявляет — const FAnimDetailsLocation AnimDetailProxyLocation(Value);
122   Объявляет — constexpr const TCHAR* PropertyName = TEXT("Location");
123   Объявляет — FTrackInstancePropertyBindings LocationBinding(PropertyName, PropertyName);
124   Вызывает LocationBinding.CallFunction<FAnimDetailsLocation>(*this, AnimDetailProxyLocation)
```

<a id="sym-44542"></a>

## UAnimDetailsProxyLocation::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 130 · function

```
void UAnimDetailsProxyLocation::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 130–155

```
132 Объявляет — using namespace UE::ControlRigEditor;
133 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyLocation, Location);
134 Если (PropertyName == StructName)
136   Записывает в Location значение LocationUtils::GetDefaultLocation(*this)
138 Иначе
140   Объявляет — FProperty* Property = FAnimDetailsLocation::StaticStruct()->FindPropertyByName(PropertyName);
141   Если (!ensureMsgf(Property, TEXT("Cannot find property in struct, cannot reset anim details property to default")))
143     Завершает вызов без значения
147   Объявляет — const FAnimDetailsLocation DefaultLocation = LocationUtils::GetDefaultLocation(*this);
149   Записывает в *Property->ContainerPtrToValuePtr<double>(&Location) значение *Property->ContainerPtrToValuePtr<double>(&DefaultLocation)
151   Объявляет — constexpr const TCHAR* StructPropertyName = TEXT("Location");
152   Объявляет — FTrackInstancePropertyBindings Binding(StructPropertyName, StructPropertyName);
153   Вызывает Binding.CallFunction<FAnimDetailsLocation>(*this, Location)
```

<a id="sym-44543"></a>

## UAnimDetailsProxyLocation::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 157 · function

```
bool UAnimDetailsProxyLocation::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 157–187

```
159 Объявляет — using namespace UE::ControlRigEditor;
161 Объявляет — const FAnimDetailsLocation DefaultLocation = LocationUtils::GetDefaultLocation(*this);
163 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyLocation, Location);
164 Если (PropertyName == StructName)
166   Возвращает Location.LX == DefaultLocation.LX && Location.LY == DefaultLocation.LY && Location.LZ == DefaultLocation.LZ
171 Иначе
171   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))
173     Возвращает Location.LX == DefaultLocation.LX
175   Иначе
175     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))
177       Возвращает Location.LY == DefaultLocation.LY
179     Иначе
179       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))
181         Возвращает Location.LZ == DefaultLocation.LZ
184 Вызывает ensureMsgf(0, TEXT("Failed finding property for anim details location. Cannot determine if property has its default value"))
186 Возвращает true
```

<a id="sym-44544"></a>

## UAnimDetailsProxyLocation::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 189 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyLocation::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 189–205

```
191 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))
193   Возвращает EControlRigContextChannelToKey::TranslationX
195 Иначе
195   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))
197     Возвращает EControlRigContextChannelToKey::TranslationY
199   Иначе
199     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))
201       Возвращает EControlRigContextChannelToKey::TranslationZ
204 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44545"></a>

## UAnimDetailsProxyLocation::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 207 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyLocation::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 207–223

```
209 Если (InChannelName == TEXT("Location.X"))
211   Возвращает EControlRigContextChannelToKey::TranslationX
213 Иначе
213   Если (InChannelName == TEXT("Location.Y"))
215     Возвращает EControlRigContextChannelToKey::TranslationY
217   Иначе
217     Если (InChannelName == TEXT("Location.Z"))
219       Возвращает EControlRigContextChannelToKey::TranslationZ
222 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44546"></a>

## UAnimDetailsProxyLocation::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.cpp, строка 225 · function

```
void UAnimDetailsProxyLocation::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 225–240

```
227 Объявляет — using namespace UE::ControlRigEditor;
229 Объявляет — UControlRig* ControlRig = GetControlRig();
230 Объявляет — FRigControlElement* ControlElement = GetControlElement();
231 Если (ControlRig && ControlElement)
233   Объявляет — FVector3f TLocation = Location.ToVector3f();
234   Вызывает LocationUtils::SetLocationValuesFromContext(ControlRig, ControlElement, Context, TLocation)
236   Объявляет — constexpr bool bNotify = true;
237   Объявляет — constexpr bool bSetupUndo = false;
238   Вызывает ControlRig->SetControlValue<FVector3f>(ControlElement->GetKey().Name, TLocation, bNotify, Context, bSetupUndo)
```

<a id="sym-44547"></a>

## FAnimDetailsLocation::FAnimDetailsLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 24 · prototype

```
FAnimDetailsLocation::FAnimDetailsLocation()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44548"></a>

## FAnimDetailsLocation::FAnimDetailsLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 25 · prototype

```
FAnimDetailsLocation::FAnimDetailsLocation(const FVector & InVector)
```

[Разбор связанной реализации](symbols-0045.md#sym-44534)

<a id="sym-44549"></a>

## FAnimDetailsLocation::FAnimDetailsLocation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 26 · prototype

```
FAnimDetailsLocation::FAnimDetailsLocation(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-0045.md#sym-44535)

<a id="sym-44550"></a>

## FAnimDetailsLocation::ToVector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 28 · function

```
FVector FAnimDetailsLocation::ToVector() const
```

Возвращает результат FVector с аргументами LX, LY, LZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FVector(LX, LY, LZ)
```

<a id="sym-44551"></a>

## FAnimDetailsLocation::ToVector3f

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 29 · function

```
FVector3f FAnimDetailsLocation::ToVector3f() const
```

Возвращает результат FVector3f с аргументами LX, LY, LZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FVector3f(LX, LY, LZ)
```

<a id="sym-44552"></a>

## UAnimDetailsProxyLocation::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 41 · prototype

```
FName UAnimDetailsProxyLocation::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44536)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44553"></a>

## UAnimDetailsProxyLocation::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 42 · prototype

```
TArray<FName> UAnimDetailsProxyLocation::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44537)

<a id="sym-44554"></a>

## UAnimDetailsProxyLocation::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 43 · prototype

```
void UAnimDetailsProxyLocation::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44538)

<a id="sym-44555"></a>

## UAnimDetailsProxyLocation::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 44 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyLocation::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44539)

<a id="sym-44556"></a>

## UAnimDetailsProxyLocation::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 45 · prototype

```
bool UAnimDetailsProxyLocation::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44540)

<a id="sym-44557"></a>

## UAnimDetailsProxyLocation::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 46 · prototype

```
void UAnimDetailsProxyLocation::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44541)

<a id="sym-44558"></a>

## UAnimDetailsProxyLocation::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 47 · prototype

```
void UAnimDetailsProxyLocation::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44542)

<a id="sym-44559"></a>

## UAnimDetailsProxyLocation::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 48 · prototype

```
bool UAnimDetailsProxyLocation::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44543)

<a id="sym-44560"></a>

## UAnimDetailsProxyLocation::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 49 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyLocation::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44544)

<a id="sym-44561"></a>

## UAnimDetailsProxyLocation::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 50 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyLocation::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44545)

<a id="sym-44562"></a>

## UAnimDetailsProxyLocation::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyLocation.h, строка 51 · prototype

```
void UAnimDetailsProxyLocation::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44546)

<a id="sym-44563"></a>

## UE::ControlRigEditor::RotationUtils::SetRotationValuesFromContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 12 · function

```
void UE::ControlRigEditor::RotationUtils::SetRotationValuesFromContext(UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context,FVector3f & Val)
```

AST · строки 12–30

```
14 Объявляет — FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Current);
15 Объявляет — FVector3f Value = ControlValue.Get<FVector3f>();
17 Объявляет — EControlRigContextChannelToKey ChannelsToKey = (EControlRigContextChannelToKey)Context.KeyMask;
18 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationX))
20   Записывает в Val.X значение Value.X
22 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationZ))
24   Записывает в Val.Y значение Value.Y
26 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationY))
28   Записывает в Val.Z значение Value.Z
```

<a id="sym-44564"></a>

## UE::ControlRigEditor::RotationUtils::GetDefaultRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 33 · function

```
FAnimDetailsRotation UE::ControlRigEditor::RotationUtils::GetDefaultRotation(const UAnimDetailsProxyRotation & Proxy)
```

AST · строки 33–44

```
35 Объявляет — UControlRig* ControlRig = Proxy.GetControlRig();
36 Объявляет — FRigControlElement* ControlElement = Proxy.GetControlElement();
37 Если (ControlRig && ControlElement)
39   Объявляет — const FRigControlValue InitialControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
40   Возвращает FAnimDetailsRotation(InitialControlValue.Get<FVector3f>())
43 Возвращает FAnimDetailsRotation()
```

<a id="sym-44565"></a>

## FAnimDetailsRotation::FAnimDetailsRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 47 · function

```
FAnimDetailsRotation::FAnimDetailsRotation(const FRotator & InRotator)
```

Передаёт управление FromRotator с аргументами InRotator. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FromRotator(InRotator)
```

<a id="sym-44566"></a>

## FAnimDetailsRotation::FAnimDetailsRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 52 · function

```
FAnimDetailsRotation::FAnimDetailsRotation(const FVector3f & InVector)
```

AST · строки 52–56

```
53 Инициализирует — : RX(InVector.X) , RY(InVector.Y) , RZ(InVector.Z)
56 Пустое тело функции.
```

<a id="sym-44567"></a>

## FAnimDetailsRotation::ToVector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 58 · function

```
FVector FAnimDetailsRotation::ToVector() const
```

Возвращает результат FVector с аргументами RX, RY, RZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FVector(RX, RY, RZ)
```

<a id="sym-44568"></a>

## FAnimDetailsRotation::ToVector3f

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 63 · function

```
FVector3f FAnimDetailsRotation::ToVector3f() const
```

Возвращает результат FVector3f с аргументами RX, RY, RZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FVector3f(RX, RY, RZ)
```

<a id="sym-44569"></a>

## FAnimDetailsRotation::ToRotator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 68 · function

```
FRotator FAnimDetailsRotation::ToRotator() const
```

AST · строки 68–74

```
70 Объявляет — FRotator Rot;
71 Записывает в Rot значение Rot.MakeFromEuler(ToVector())
73 Возвращает Rot
```

<a id="sym-44570"></a>

## FAnimDetailsRotation::FromRotator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 76 · function

```
void FAnimDetailsRotation::FromRotator(const FRotator & InRotator)
```

AST · строки 76–82

```
78 Объявляет — FVector Vec(InRotator.Euler());
79 Записывает в RX значение Vec.X
80 Записывает в RY значение Vec.Y
81 Записывает в RZ значение Vec.Z
```

<a id="sym-44571"></a>

## UAnimDetailsProxyRotation::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 84 · function

```
FName UAnimDetailsProxyRotation::GetCategoryName() const
```

AST · строки 84–87

```
86 Возвращает "Rotation"
```

<a id="sym-44572"></a>

## UAnimDetailsProxyRotation::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 89 · function

```
TArray<FName> UAnimDetailsProxyRotation::GetPropertyNames() const
```

AST · строки 89–97

```
91 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX), GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY), GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ), }
```

<a id="sym-44573"></a>

## UAnimDetailsProxyRotation::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 99 · function

```
void UAnimDetailsProxyRotation::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

AST · строки 99–119

```
101 Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyRotation::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyRotation, Rotation))->GetDisplayNameText()
103 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))
105   Записывает в OutPropertyDisplayName значение FAnimDetailsRotation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))->GetDisplayNameText()
107 Иначе
107   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))
109     Записывает в OutPropertyDisplayName значение FAnimDetailsRotation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))->GetDisplayNameText()
111   Иначе
111     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))
113       Записывает в OutPropertyDisplayName значение FAnimDetailsRotation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))->GetDisplayNameText()
115     Иначе
117       Вызывает ensureMsgf(0, TEXT("Cannot find member property for anim details proxy, cannot get property name text"))
```

<a id="sym-44574"></a>

## UAnimDetailsProxyRotation::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 121 · function

```
TSet<ERigControlType> UAnimDetailsProxyRotation::GetSupportedControlTypes() const
```

AST · строки 121–125

```
123 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Rotator };
124 Возвращает SupportedControlTypes
```

<a id="sym-44575"></a>

## UAnimDetailsProxyRotation::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 127 · function

```
bool UAnimDetailsProxyRotation::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 127–131

```
129 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyRotation, Rotation)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyRotation, Rotation))
```

<a id="sym-44576"></a>

## UAnimDetailsProxyRotation::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 133 · function

```
void UAnimDetailsProxyRotation::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 133–150

```
135 Объявляет — UControlRig* ControlRig = GetControlRig();
136 Объявляет — FRigControlElement* ControlElement = GetControlElement();
137 Если (ControlRig && ControlElement)
139   Объявляет — FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
140   Объявляет — const FVector3f Value = ControlValue.Get<FVector3f>();
142   Объявляет — const FAnimDetailsRotation AnimDetailProxyRotation(Value);
144   Объявляет — constexpr const TCHAR* PropertyName = TEXT("Rotation");
145   Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
146   Вызывает Binding.CallFunction<FAnimDetailsRotation>(*this, AnimDetailProxyRotation)
```

<a id="sym-44577"></a>

## UAnimDetailsProxyRotation::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 152 · function

```
void UAnimDetailsProxyRotation::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 152–179

```
154 Объявляет — using namespace UE::ControlRigEditor;
156 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyRotation, Rotation);
157 Если (PropertyName == StructName)
160   Записывает в Rotation значение RotationUtils::GetDefaultRotation(*this)
162 Иначе
164   Объявляет — FProperty* Property = FAnimDetailsRotation::StaticStruct()->FindPropertyByName(PropertyName);
165   Если (!ensureMsgf(Property, TEXT("Cannot find property in struct, cannot reset anim details property to default")))
167     Завершает вызов без значения
171   Объявляет — const FAnimDetailsRotation DefaultRotation = RotationUtils::GetDefaultRotation(*this);
173   Записывает в *Property->ContainerPtrToValuePtr<double>(&Rotation) значение *Property->ContainerPtrToValuePtr<double>(&DefaultRotation)
175   Объявляет — constexpr const TCHAR* StructPropertyName = TEXT("Rotation");
176   Объявляет — FTrackInstancePropertyBindings Binding(StructPropertyName, StructPropertyName);
177   Вызывает Binding.CallFunction<FAnimDetailsRotation>(*this, Rotation)
```

<a id="sym-44578"></a>

## UAnimDetailsProxyRotation::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 180 · function

```
bool UAnimDetailsProxyRotation::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 180–209

```
182 Объявляет — using namespace UE::ControlRigEditor;
184 Объявляет — const FAnimDetailsRotation DefaultRotation = RotationUtils::GetDefaultRotation(*this);
185 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyRotation, Rotation);
186 Если (PropertyName == StructName)
188   Возвращает Rotation.RX == DefaultRotation.RX && Rotation.RY == DefaultRotation.RY && Rotation.RZ == DefaultRotation.RZ
193 Иначе
193   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))
195     Возвращает Rotation.RX == DefaultRotation.RX
197   Иначе
197     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))
199       Возвращает Rotation.RY == DefaultRotation.RY
201     Иначе
201       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))
203         Возвращает Rotation.RZ == DefaultRotation.RZ
206 Вызывает ensureMsgf(0, TEXT("Failed finding property for anim details rotation. Cannot determine if property has its default value"))
208 Возвращает true
```

<a id="sym-44579"></a>

## UAnimDetailsProxyRotation::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 210 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyRotation::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 210–226

```
212 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))
214   Возвращает EControlRigContextChannelToKey::RotationX
216 Иначе
216   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))
218     Возвращает EControlRigContextChannelToKey::RotationY
220   Иначе
220     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))
222       Возвращает EControlRigContextChannelToKey::RotationZ
225 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44580"></a>

## UAnimDetailsProxyRotation::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 228 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyRotation::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 228–244

```
230 Если (InChannelName == TEXT("Rotation.X") || InChannelName == TEXT("Rotation.Roll"))
232   Возвращает EControlRigContextChannelToKey::RotationX
234 Иначе
234   Если (InChannelName == TEXT("Rotation.Y") || InChannelName == TEXT("Rotation.Pitch"))
236     Возвращает EControlRigContextChannelToKey::RotationY
238   Иначе
238     Если (InChannelName == TEXT("Rotation.Z") || InChannelName == TEXT("Rotation.Yaw"))
240       Возвращает EControlRigContextChannelToKey::RotationZ
243 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44581"></a>

## UAnimDetailsProxyRotation::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.cpp, строка 246 · function

```
void UAnimDetailsProxyRotation::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 246–269

```
248 Объявляет — using namespace UE::ControlRigEditor;
250 Объявляет — UControlRig* ControlRig = GetControlRig();
251 Объявляет — URigHierarchy* Hierarchy = ControlRig ? ControlRig->GetHierarchy() : nullptr;
252 Объявляет — FRigControlElement* ControlElement = GetControlElement();
253 Если (ControlRig && Hierarchy && ControlElement)
255   Объявляет — FVector3f Value = Rotation.ToVector3f();
256   Вызывает RotationUtils::SetRotationValuesFromContext(ControlRig, ControlElement, Context, Value)
258   Объявляет — const FVector EulerAngle(Rotation.ToRotator().Roll, Rotation.ToRotator().Pitch, Rotation.ToRotator().Yaw);
259   Объявляет — const FRotator Rotator(Hierarchy->GetControlQuaternion(ControlElement, EulerAngle));
261   Вызывает Hierarchy->SetControlSpecifiedEulerAngle(ControlElement, EulerAngle)
263   Объявляет — constexpr bool bNotify = true;
264   Объявляет — constexpr bool bSetupUndo = false;
265   Вызывает ControlRig->SetControlValue<FRotator>(ControlElement->GetKey().Name, Rotator, bNotify, Context, bSetupUndo)
267   Вызывает ControlRig->Evaluate_AnyThread()
```

<a id="sym-44582"></a>

## FAnimDetailsRotation::FAnimDetailsRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 24 · prototype

```
FAnimDetailsRotation::FAnimDetailsRotation()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44583"></a>

## FAnimDetailsRotation::FAnimDetailsRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 25 · prototype

```
FAnimDetailsRotation::FAnimDetailsRotation(const FRotator & InRotator)
```

[Разбор связанной реализации](symbols-0045.md#sym-44565)

<a id="sym-44584"></a>

## FAnimDetailsRotation::FAnimDetailsRotation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 26 · prototype

```
FAnimDetailsRotation::FAnimDetailsRotation(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-0045.md#sym-44566)

<a id="sym-44585"></a>

## FAnimDetailsRotation::ToVector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 28 · prototype

```
FVector FAnimDetailsRotation::ToVector() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44567)

<a id="sym-44586"></a>

## FAnimDetailsRotation::ToVector3f

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 29 · prototype

```
FVector3f FAnimDetailsRotation::ToVector3f() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44568)

<a id="sym-44587"></a>

## FAnimDetailsRotation::ToRotator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 30 · prototype

```
FRotator FAnimDetailsRotation::ToRotator() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44569)

<a id="sym-44588"></a>

## FAnimDetailsRotation::FromRotator

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 31 · prototype

```
void FAnimDetailsRotation::FromRotator(const FRotator & InRotator)
```

[Разбор связанной реализации](symbols-0045.md#sym-44570)

<a id="sym-44589"></a>

## UAnimDetailsProxyRotation::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 43 · prototype

```
FName UAnimDetailsProxyRotation::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44571)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44590"></a>

## UAnimDetailsProxyRotation::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 44 · prototype

```
TArray<FName> UAnimDetailsProxyRotation::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44572)

<a id="sym-44591"></a>

## UAnimDetailsProxyRotation::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 45 · prototype

```
void UAnimDetailsProxyRotation::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44573)

<a id="sym-44592"></a>

## UAnimDetailsProxyRotation::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 46 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyRotation::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44574)

<a id="sym-44593"></a>

## UAnimDetailsProxyRotation::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 47 · prototype

```
bool UAnimDetailsProxyRotation::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44575)

<a id="sym-44594"></a>

## UAnimDetailsProxyRotation::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 48 · prototype

```
void UAnimDetailsProxyRotation::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44576)

<a id="sym-44595"></a>

## UAnimDetailsProxyRotation::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 49 · prototype

```
void UAnimDetailsProxyRotation::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44577)

<a id="sym-44596"></a>

## UAnimDetailsProxyRotation::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 50 · prototype

```
bool UAnimDetailsProxyRotation::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44578)

<a id="sym-44597"></a>

## UAnimDetailsProxyRotation::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 51 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyRotation::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44579)

<a id="sym-44598"></a>

## UAnimDetailsProxyRotation::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 52 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyRotation::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44580)

<a id="sym-44599"></a>

## UAnimDetailsProxyRotation::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyRotation.h, строка 53 · prototype

```
void UAnimDetailsProxyRotation::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44581)

<a id="sym-44600"></a>

## UE::ControlRigEditor::ScaleUtils::SetScaleValuesFromContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 12 · function

```
void UE::ControlRigEditor::ScaleUtils::SetScaleValuesFromContext(UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context,FVector3f & TScale)
```

AST · строки 12–31

```
14 Объявляет — FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Current);
15 Объявляет — FVector3f Value = ControlValue.Get<FVector3f>();
17 Объявляет — EControlRigContextChannelToKey ChannelsToKey = (EControlRigContextChannelToKey)Context.KeyMask;
19 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleX))
21   Записывает в TScale.X значение Value.X
23 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleY))
25   Записывает в TScale.Y значение Value.Y
27 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleZ))
29   Записывает в TScale.Z значение Value.Z
```

<a id="sym-44601"></a>

## UE::ControlRigEditor::ScaleUtils::GetDefaultScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 34 · function

```
FAnimDetailsScale UE::ControlRigEditor::ScaleUtils::GetDefaultScale(const UAnimDetailsProxyScale & Proxy)
```

AST · строки 34–45

```
36 Объявляет — UControlRig* ControlRig = Proxy.GetControlRig();
37 Объявляет — FRigControlElement* ControlElement = Proxy.GetControlElement();
38 Если (ControlRig && ControlElement)
40   Объявляет — const FRigControlValue InitialControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
41   Возвращает InitialControlValue.Get<FVector3f>()
44 Возвращает FAnimDetailsScale()
```

<a id="sym-44602"></a>

## FAnimDetailsScale::FAnimDetailsScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 48 · function

```
FAnimDetailsScale::FAnimDetailsScale(const FVector & InVector)
```

AST · строки 48–52

```
49 Инициализирует — : SX(InVector.X) , SY(InVector.Y) , SZ(InVector.Z)
52 Пустое тело функции.
```

<a id="sym-44603"></a>

## FAnimDetailsScale::FAnimDetailsScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 54 · function

```
FAnimDetailsScale::FAnimDetailsScale(const FVector3f & InVector)
```

AST · строки 54–58

```
55 Инициализирует — : SX(InVector.X) , SY(InVector.Y) , SZ(InVector.Z)
58 Пустое тело функции.
```

<a id="sym-44604"></a>

## FAnimDetailsScale::ToVector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 60 · function

```
FVector FAnimDetailsScale::ToVector() const
```

Возвращает результат FVector с аргументами SX, SY, SZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FVector(SX, SY, SZ)
```

<a id="sym-44605"></a>

## FAnimDetailsScale::ToVector3f

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 65 · function

```
FVector3f FAnimDetailsScale::ToVector3f() const
```

Возвращает результат FVector3f с аргументами SX, SY, SZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FVector3f(SX, SY, SZ)
```

<a id="sym-44606"></a>

## UAnimDetailsProxyScale::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 70 · function

```
FName UAnimDetailsProxyScale::GetCategoryName() const
```

AST · строки 70–73

```
72 Возвращает "Scale"
```

<a id="sym-44607"></a>

## UAnimDetailsProxyScale::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 75 · function

```
TArray<FName> UAnimDetailsProxyScale::GetPropertyNames() const
```

AST · строки 75–83

```
77 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX), GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY), GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ), }
```

<a id="sym-44608"></a>

## UAnimDetailsProxyScale::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 85 · function

```
void UAnimDetailsProxyScale::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

AST · строки 85–105

```
87 Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyScale::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyScale, Scale))->GetDisplayNameText()
89 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))
91   Записывает в OutPropertyDisplayName значение FAnimDetailsScale::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))->GetDisplayNameText()
93 Иначе
93   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))
95     Записывает в OutPropertyDisplayName значение FAnimDetailsScale::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))->GetDisplayNameText()
97   Иначе
97     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))
99       Записывает в OutPropertyDisplayName значение FAnimDetailsScale::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))->GetDisplayNameText()
101     Иначе
103       Вызывает ensureMsgf(0, TEXT("Cannot find member property for anim details proxy, cannot get property name text"))
```

<a id="sym-44609"></a>

## UAnimDetailsProxyScale::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 107 · function

```
TSet<ERigControlType> UAnimDetailsProxyScale::GetSupportedControlTypes() const
```

AST · строки 107–111

```
109 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Scale };
110 Возвращает SupportedControlTypes
```

<a id="sym-44610"></a>

## UAnimDetailsProxyScale::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 113 · function

```
bool UAnimDetailsProxyScale::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 113–117

```
115 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyScale, Scale)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyScale, Scale))
```

<a id="sym-44611"></a>

## UAnimDetailsProxyScale::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 119 · function

```
void UAnimDetailsProxyScale::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 119–136

```
121 Объявляет — UControlRig* ControlRig = GetControlRig();
122 Объявляет — FRigControlElement* ControlElement = GetControlElement();
123 Если (ControlRig && ControlElement)
125   Объявляет — FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
126   Объявляет — const FVector3f Value = ControlValue.Get<FVector3f>();
128   Объявляет — const FAnimDetailsScale AnimDetailProxyScale(Value);
130   Объявляет — constexpr const TCHAR* PropertyName = TEXT("Scale");
131   Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
132   Вызывает Binding.CallFunction<FAnimDetailsScale>(*this, AnimDetailProxyScale)
```

<a id="sym-44612"></a>

## UAnimDetailsProxyScale::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 138 · function

```
void UAnimDetailsProxyScale::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 138–164

```
140 Объявляет — using namespace UE::ControlRigEditor;
141 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyScale, Scale);
142 Если (PropertyName == StructName)
145   Записывает в Scale значение ScaleUtils::GetDefaultScale(*this)
147 Иначе
149   Объявляет — FProperty* Property = FAnimDetailsScale::StaticStruct()->FindPropertyByName(PropertyName);
150   Если (!ensureMsgf(Property, TEXT("Cannot find property in struct, cannot reset anim details property to default")))
152     Завершает вызов без значения
156   Объявляет — const FAnimDetailsScale DefaultScale = ScaleUtils::GetDefaultScale(*this);
158   Записывает в *Property->ContainerPtrToValuePtr<double>(&Scale) значение *Property->ContainerPtrToValuePtr<double>(&DefaultScale)
160   Объявляет — constexpr const TCHAR* StructPropertyName = TEXT("Scale");
161   Объявляет — FTrackInstancePropertyBindings Binding(StructPropertyName, StructPropertyName);
162   Вызывает Binding.CallFunction<FAnimDetailsScale>(*this, Scale)
```

<a id="sym-44613"></a>

## UAnimDetailsProxyScale::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 166 · function

```
bool UAnimDetailsProxyScale::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 166–196

```
168 Объявляет — using namespace UE::ControlRigEditor;
170 Объявляет — const FAnimDetailsScale DefaultScale = ScaleUtils::GetDefaultScale(*this);
172 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyScale, Scale);
173 Если (PropertyName == StructName)
175   Возвращает Scale.SX == DefaultScale.SX && Scale.SY == DefaultScale.SY && Scale.SZ == DefaultScale.SZ
180 Иначе
180   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))
182     Возвращает Scale.SX == DefaultScale.SX
184   Иначе
184     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))
186       Возвращает Scale.SY == DefaultScale.SY
188     Иначе
188       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))
190         Возвращает Scale.SZ == DefaultScale.SZ
193 Вызывает ensureMsgf(0, TEXT("Failed finding property for anim details scale. Cannot determine if property has its default value"))
195 Возвращает true
```

<a id="sym-44614"></a>

## UAnimDetailsProxyScale::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 198 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyScale::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 198–214

```
200 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))
202   Возвращает EControlRigContextChannelToKey::ScaleX
204 Иначе
204   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))
206     Возвращает EControlRigContextChannelToKey::ScaleY
208   Иначе
208     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))
210       Возвращает EControlRigContextChannelToKey::ScaleZ
213 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44615"></a>

## UAnimDetailsProxyScale::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 216 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyScale::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 216–232

```
218 Если (InChannelName == TEXT("Scale.X"))
220   Возвращает EControlRigContextChannelToKey::ScaleX
222 Иначе
222   Если (InChannelName == TEXT("Scale.Y"))
224     Возвращает EControlRigContextChannelToKey::ScaleY
226   Иначе
226     Если (InChannelName == TEXT("Scale.Z"))
228       Возвращает EControlRigContextChannelToKey::ScaleZ
231 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44616"></a>

## UAnimDetailsProxyScale::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.cpp, строка 234 · function

```
void UAnimDetailsProxyScale::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 234–251

```
236 Объявляет — using namespace UE::ControlRigEditor;
238 Объявляет — UControlRig* ControlRig = GetControlRig();
239 Объявляет — FRigControlElement* ControlElement = GetControlElement();
240 Если (ControlRig && ControlElement)
242   Объявляет — FVector3f Val = Scale.ToVector3f();
243   Вызывает ScaleUtils::SetScaleValuesFromContext(ControlRig, ControlElement, Context, Val)
245   Объявляет — constexpr bool bNotify = true;
246   Объявляет — constexpr bool bSetupUndo = false;
247   Вызывает ControlRig->SetControlValue<FVector3f>(ControlElement->GetKey().Name, Val, bNotify, Context, bSetupUndo)
249   Вызывает ControlRig->Evaluate_AnyThread()
```

<a id="sym-44617"></a>

## FAnimDetailsScale::FAnimDetailsScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 24 · prototype

```
FAnimDetailsScale::FAnimDetailsScale()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44618"></a>

## FAnimDetailsScale::FAnimDetailsScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 25 · prototype

```
FAnimDetailsScale::FAnimDetailsScale(const FVector & InVector)
```

[Разбор связанной реализации](symbols-0045.md#sym-44602)

<a id="sym-44619"></a>

## FAnimDetailsScale::FAnimDetailsScale

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 26 · prototype

```
FAnimDetailsScale::FAnimDetailsScale(const FVector3f & InVector)
```

[Разбор связанной реализации](symbols-0045.md#sym-44603)

<a id="sym-44620"></a>

## FAnimDetailsScale::ToVector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 28 · prototype

```
FVector FAnimDetailsScale::ToVector() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44604)

<a id="sym-44621"></a>

## FAnimDetailsScale::ToVector3f

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 29 · prototype

```
FVector3f FAnimDetailsScale::ToVector3f() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44605)

<a id="sym-44622"></a>

## UAnimDetailsProxyScale::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 41 · prototype

```
FName UAnimDetailsProxyScale::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44606)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44623"></a>

## UAnimDetailsProxyScale::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 42 · prototype

```
TArray<FName> UAnimDetailsProxyScale::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44607)

<a id="sym-44624"></a>

## UAnimDetailsProxyScale::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 43 · prototype

```
void UAnimDetailsProxyScale::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44608)

<a id="sym-44625"></a>

## UAnimDetailsProxyScale::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 44 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyScale::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44609)

<a id="sym-44626"></a>

## UAnimDetailsProxyScale::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 45 · prototype

```
bool UAnimDetailsProxyScale::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44610)

<a id="sym-44627"></a>

## UAnimDetailsProxyScale::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 46 · prototype

```
void UAnimDetailsProxyScale::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44611)

<a id="sym-44628"></a>

## UAnimDetailsProxyScale::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 47 · prototype

```
void UAnimDetailsProxyScale::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44612)

<a id="sym-44629"></a>

## UAnimDetailsProxyScale::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 48 · prototype

```
bool UAnimDetailsProxyScale::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44613)

<a id="sym-44630"></a>

## UAnimDetailsProxyScale::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 49 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyScale::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44614)

<a id="sym-44631"></a>

## UAnimDetailsProxyScale::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 50 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyScale::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44615)

<a id="sym-44632"></a>

## UAnimDetailsProxyScale::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyScale.h, строка 51 · prototype

```
void UAnimDetailsProxyScale::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44616)

<a id="sym-44633"></a>

## UE::ControlRigEditor::TransformUtils::SetValuesFromContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 24 · function

```
void UE::ControlRigEditor::TransformUtils::SetValuesFromContext(const FEulerTransform & EulerTransform,const FRigControlModifiedContext & Context,FVector & TLocation,FRotator & TRotation,FVector & TScale)
```

AST · строки 24–63

```
26 Объявляет — EControlRigContextChannelToKey ChannelsToKey = (EControlRigContextChannelToKey)Context.KeyMask;
27 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationX))
29   Записывает в TLocation.X значение EulerTransform.Location.X
31 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationY))
33   Записывает в TLocation.Y значение EulerTransform.Location.Y
35 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationZ))
37   Записывает в TLocation.Z значение EulerTransform.Location.Z
39 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationX))
41   Записывает в TRotation.Roll значение EulerTransform.Rotation.Roll
43 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationZ))
45   Записывает в TRotation.Yaw значение EulerTransform.Rotation.Yaw
47 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationY))
49   Записывает в TRotation.Pitch значение EulerTransform.Rotation.Pitch
51 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleX))
53   Записывает в TScale.X значение EulerTransform.Scale.X
55 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleY))
57   Записывает в TScale.Y значение EulerTransform.Scale.Y
59 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleZ))
61   Записывает в TScale.Z значение EulerTransform.Scale.Z
```

<a id="sym-44634"></a>

## UE::ControlRigEditor::TransformUtils::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 65 · function

```
FEulerTransform UE::ControlRigEditor::TransformUtils::GetValue(UControlRig * ControlRig,FRigControlElement * ControlElement,const ERigControlValueType ValueType)
```

AST · строки 65–100

```
67 Объявляет — FEulerTransform EulerTransform = FEulerTransform::Identity;
69 Выбор ветви — switch (ControlElement->Settings.ControlType)
71   Ветка ERigControlType::Transform
73     Объявляет — const FTransform NewTransform = ControlRig->GetControlValue(ControlElement, ValueType).Get<FRigControlValue::FTransform_Float>().ToTransform();
74     Записывает в EulerTransform значение FEulerTransform(NewTransform)
75     Выходит из ближайшего цикла или switch — break;
78   Ветка ERigControlType::TransformNoScale
80     Объявляет — const FTransformNoScale NewTransform = ControlRig->GetControlValue(ControlElement, ValueType).Get<FRigControlValue::FTransformNoScale_Float>().ToTransform();
81     Записывает в EulerTransform.Location значение NewTransform.Location
82     Записывает в EulerTransform.Rotation значение FRotator(NewTransform.Rotation)
83     Выходит из ближайшего цикла или switch — break;
86   Ветка ERigControlType::EulerTransform
88     Записывает в EulerTransform значение ControlRig->GetControlValue(ControlElement, ValueType).Get<FRigControlValue::FEulerTransform_Float>().ToTransform()
89     Выходит из ближайшего цикла или switch — break;
91 Операция — ;
93 Если (ControlRig->GetHierarchy()->UsesPreferredEulerAngles())
95   Объявляет — const bool bInitial = ValueType == ERigControlValueType::Initial;
96   Записывает в EulerTransform.Rotation значение ControlRig->GetHierarchy()->GetControlPreferredRotator(ControlElement, bInitial)
99 Возвращает EulerTransform
```

<a id="sym-44635"></a>

## UE::ControlRigEditor::TransformUtils::GetActorAndSceneComponentFromObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 102 · function

```
void UE::ControlRigEditor::TransformUtils::GetActorAndSceneComponentFromObject(UObject * Object,AActor * & OutActor,USceneComponent * & OutSceneComponent)
```

AST · строки 102–118

```
104 Записывает в OutActor значение Cast<AActor>(Object)
105 Если (OutActor && OutActor->GetRootComponent())
107   Записывает в OutSceneComponent значение OutActor->GetRootComponent()
109 Иначе
112   Записывает в OutSceneComponent значение Cast<USceneComponent>(Object)
113   Если (OutSceneComponent)
115     Записывает в OutActor значение Cast<AActor>(OutSceneComponent->GetOuter())
```

<a id="sym-44636"></a>

## UE::ControlRigEditor::TransformUtils::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 120 · function

```
FEulerTransform UE::ControlRigEditor::TransformUtils::GetValue(UObject * InObject,const TSharedPtr<FTrackInstancePropertyBindings> & Binding)
```

AST · строки 120–151

```
122 Объявляет — const FStructProperty* TransformProperty = Binding.IsValid() ? CastField<FStructProperty>(Binding->GetProperty(*InObject)) : nullptr;
123 Если (TransformProperty && TransformProperty->Struct == TBaseStructure<FTransform>::Get())
125   Если (const TOptional<FTransform> Transform = Binding->GetOptionalValue<FTransform>(*InObject))
127     Возвращает FEulerTransform(Transform.GetValue())
130 Иначе
130   Если (TransformProperty && TransformProperty->Struct == TBaseStructure<FEulerTransform>::Get())
132     Если (const TOptional<FEulerTransform> EulerTransform = Binding->GetOptionalValue<FEulerTransform>(*InObject))
134       Возвращает EulerTransform.GetValue()
138 Объявляет — AActor* ActorThatChanged = nullptr;
139 Объявляет — USceneComponent* SceneComponentThatChanged = nullptr;
140 Вызывает GetActorAndSceneComponentFromObject(InObject, ActorThatChanged, SceneComponentThatChanged)
142 Объявляет — FEulerTransform EulerTransform = FEulerTransform::Identity;
143 Если (SceneComponentThatChanged)
145   Записывает в EulerTransform.Location значение SceneComponentThatChanged->GetRelativeLocation()
146   Записывает в EulerTransform.Rotation значение SceneComponentThatChanged->GetRelativeRotation()
147   Записывает в EulerTransform.Scale значение SceneComponentThatChanged->GetRelativeScale3D()
150 Возвращает EulerTransform
```

<a id="sym-44637"></a>

## UE::ControlRigEditor::TransformUtils::GetControlRigComponentTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 153 · function

```
FTransform UE::ControlRigEditor::TransformUtils::GetControlRigComponentTransform(UControlRig * ControlRig)
```

AST · строки 153–166

```
155 Объявляет — FTransform Transform = FTransform::Identity;
156 Объявляет — TSharedPtr<IControlRigObjectBinding> ObjectBinding = ControlRig->GetObjectBinding();
157 Если (ObjectBinding.IsValid())
159   Если (USceneComponent* BoundSceneComponent = Cast<USceneComponent>(ObjectBinding->GetBoundObject()))
161     Возвращает BoundSceneComponent->GetComponentTransform()
165 Возвращает Transform
```

<a id="sym-44638"></a>

## UE::ControlRigEditor::TransformUtils::SetConstrainedTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 168 · function

```
bool UE::ControlRigEditor::TransformUtils::SetConstrainedTransform(FTransform LocalTransform,UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & InContext)
```

AST · строки 168–221

```
170 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(ControlRig->GetWorld());
171 Объявляет — const uint32 ControlHash = UTransformableControlHandle::ComputeHash(ControlRig, ControlElement->GetFName());
172 Объявляет — const TArray< TWeakObjectPtr<UTickableConstraint> > Constraints = Controller.GetParentConstraints(ControlHash, true);
173 Если (Constraints.IsEmpty())
175   Возвращает false
178 Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints);
179 Объявляет — const bool bNeedsConstraintPostProcess = Constraints.IsValidIndex(LastActiveIndex);
181 Если (!bNeedsConstraintPostProcess)
183   Возвращает false
186 Объявляет — constexpr bool bNotify = true;
187 Объявляет — constexpr bool bUndo = true;
188 Объявляет — constexpr bool bFixEuler = true;
190 Объявляет — FRigControlModifiedContext Context = InContext;
191 Записывает в Context.EventName значение FRigUnit_BeginExecution::EventName
192 Записывает в Context.bConstraintUpdate значение true
193 Записывает в Context.SetKey значение EControlRigSetKey::Never
198 Объявляет — const TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
199 Вызывает ControlRig->SetControlLocalTransform( ControlElement->GetKey().Name, LocalTransform, bNotify, Context, bUndo, bFixEuler)
202 Объявляет — FTransform GlobalTransform = ControlRig->GetControlGlobalTransform(ControlElement->GetKey().Name);
205 Объявляет — FTransform ToWorldTransform = GetControlRigComponentTransform(ControlRig);
206 Объявляет — const FTransform WorldTransform = GlobalTransform * ToWorldTransform;
208 Объявляет — const TOptional<FTransform> RelativeTransform = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, LocalTransform, WorldTransform);
209 Если (RelativeTransform)
211   Записывает в LocalTransform значение *RelativeTransform
214 Записывает в Context.bConstraintUpdate значение false
215 Записывает в Context.SetKey значение InContext.SetKey
216 Вызывает ControlRig->SetControlLocalTransform(ControlElement->GetKey().Name, LocalTransform, bNotify, Context, bUndo, bFixEuler)
217 Вызывает ControlRig->Evaluate_AnyThread()
218 Вызывает Controller.EvaluateAllConstraints()
220 Возвращает true
```

<a id="sym-44639"></a>

## UE::ControlRigEditor::TransformUtils::GetDefaultTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 224 · function

```
FEulerTransform UE::ControlRigEditor::TransformUtils::GetDefaultTransform(const UAnimDetailsProxyTransform & Proxy)
```

AST · строки 224–234

```
226 Объявляет — UControlRig* ControlRig = Proxy.GetControlRig();
227 Объявляет — FRigControlElement* ControlElement = Proxy.GetControlElement();
228 Если (ControlRig && ControlElement)
230   Возвращает TransformUtils::GetValue(ControlRig, ControlElement, ERigControlValueType::Initial)
233 Возвращает FEulerTransform()
```

<a id="sym-44640"></a>

## UAnimDetailsProxyTransform::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 238 · function

```
FName UAnimDetailsProxyTransform::GetCategoryName() const
```

AST · строки 238–241

```
240 Возвращает "Transform"
```

<a id="sym-44641"></a>

## UAnimDetailsProxyTransform::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 243 · function

```
TArray<FName> UAnimDetailsProxyTransform::GetPropertyNames() const
```

AST · строки 243–259

```
245 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX), GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY), GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ), GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX), GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY), GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ), GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX), GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY), GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ) }
```

<a id="sym-44642"></a>

## UAnimDetailsProxyTransform::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 261 · function

```
void UAnimDetailsProxyTransform::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

AST · строки 261–312

```
263 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))
265   Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location))->GetDisplayNameText()
266   Записывает в OutPropertyDisplayName значение FAnimDetailsLocation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))->GetDisplayNameText()
268 Иначе
268   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))
270     Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location))->GetDisplayNameText()
271     Записывает в OutPropertyDisplayName значение FAnimDetailsLocation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))->GetDisplayNameText()
273   Иначе
273     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))
275       Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location))->GetDisplayNameText()
276       Записывает в OutPropertyDisplayName значение FAnimDetailsLocation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))->GetDisplayNameText()
278     Иначе
278       Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))
280         Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation))->GetDisplayNameText()
281         Записывает в OutPropertyDisplayName значение FAnimDetailsRotation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))->GetDisplayNameText()
283       Иначе
283         Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))
285           Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation))->GetDisplayNameText()
286           Записывает в OutPropertyDisplayName значение FAnimDetailsRotation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))->GetDisplayNameText()
288         Иначе
288           Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))
290             Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation))->GetDisplayNameText()
291             Записывает в OutPropertyDisplayName значение FAnimDetailsRotation::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))->GetDisplayNameText()
293           Иначе
293             Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))
295               Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale))->GetDisplayNameText()
296               Записывает в OutPropertyDisplayName значение FAnimDetailsScale::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))->GetDisplayNameText()
298             Иначе
298               Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))
300                 Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale))->GetDisplayNameText()
301                 Записывает в OutPropertyDisplayName значение FAnimDetailsScale::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))->GetDisplayNameText()
303               Иначе
303                 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))
305                   Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyTransform::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale))->GetDisplayNameText()
306                   Записывает в OutPropertyDisplayName значение FAnimDetailsScale::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))->GetDisplayNameText()
308                 Иначе
310                   Вызывает ensureMsgf(0, TEXT("Cannot find member property for anim details proxy, cannot get property name text"))
```

<a id="sym-44643"></a>

## UAnimDetailsProxyTransform::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 314 · function

```
TSet<ERigControlType> UAnimDetailsProxyTransform::GetSupportedControlTypes() const
```

AST · строки 314–324

```
316 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Transform, ERigControlType::EulerTransform, ERigControlType::TransformNoScale };
323 Возвращает SupportedControlTypes
```

<a id="sym-44644"></a>

## UAnimDetailsProxyTransform::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 326 · function

```
bool UAnimDetailsProxyTransform::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 326–334

```
328 Возвращает ((Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location)) || (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation)) || (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale)))
```

<a id="sym-44645"></a>

## UAnimDetailsProxyTransform::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 336 · function

```
void UAnimDetailsProxyTransform::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 336–368

```
338 Объявляет — using namespace UE::ControlRigEditor;
340 Объявляет — FEulerTransform Value;
342 Объявляет — UControlRig* ControlRig = GetControlRig();
343 Объявляет — FRigControlElement* ControlElement = GetControlElement();
344 Если (ControlRig && ControlElement)
346   Записывает в Value значение TransformUtils::GetValue(ControlRig, ControlElement, RigControlValueType)
348 Иначе
348   Если (SequencerItem.IsValid())
350     Записывает в Value значение TransformUtils::GetValue(SequencerItem.GetBoundObject(), SequencerItem.GetBinding())
353 Объявляет — const FAnimDetailsLocation TLocation(Value.Location);
354 Объявляет — const FAnimDetailsRotation TRotation(Value.Rotation);
355 Объявляет — const FAnimDetailsScale TScale(Value.Scale);
357 Объявляет — constexpr const TCHAR* LocationPropertyName = TEXT("Location");
358 Объявляет — FTrackInstancePropertyBindings LocationBinding(LocationPropertyName, LocationPropertyName);
359 Вызывает LocationBinding.CallFunction<FAnimDetailsLocation>(*this, TLocation)
361 Объявляет — constexpr const TCHAR* RotationPropertyName = TEXT("Rotation");
362 Объявляет — FTrackInstancePropertyBindings RotationBinding(RotationPropertyName, RotationPropertyName);
363 Вызывает RotationBinding.CallFunction<FAnimDetailsRotation>(*this, TRotation)
365 Объявляет — constexpr const TCHAR* ScalePropertyName = TEXT("Scale");
366 Объявляет — FTrackInstancePropertyBindings ScaleBinding(ScalePropertyName, ScalePropertyName);
367 Вызывает ScaleBinding.CallFunction<FAnimDetailsScale>(*this, TScale)
```

<a id="sym-44646"></a>

## UAnimDetailsProxyTransform::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 370 · function

```
void UAnimDetailsProxyTransform::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 370–434

```
372 Объявляет — using namespace UE::ControlRigEditor;
374 Объявляет — FEulerTransform CurrentValue;
375 Записывает в CurrentValue.Location значение Location.ToVector()
376 Записывает в CurrentValue.Rotation значение Rotation.ToRotator()
377 Записывает в CurrentValue.Scale значение Scale.ToVector()
379 Объявляет — const FEulerTransform DefaulTransform = TransformUtils::GetDefaultTransform(*this);
381 Объявляет — TOptional<FAnimDetailsLocation> NewLocation;
382 Объявляет — TOptional<FAnimDetailsRotation> NewRotation;
383 Объявляет — TOptional<FAnimDetailsScale> NewScale;
385 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location))
387   Записывает в NewLocation значение FAnimDetailsLocation(DefaulTransform.Location)
389 Иначе
389   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation))
391     Записывает в NewRotation значение FAnimDetailsRotation(DefaulTransform.Rotation)
393   Иначе
393     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale))
395       Записывает в NewScale значение FAnimDetailsScale(DefaulTransform.Scale)
397     Иначе
397       Если (FProperty* LocationProperty = FAnimDetailsLocation::StaticStruct()->FindPropertyByName(PropertyName))
399         Записывает в NewLocation значение Location
400         Записывает в *LocationProperty->ContainerPtrToValuePtr<double>(&NewLocation.GetValue()) значение *LocationProperty->ContainerPtrToValuePtr<double>(&DefaulTransform.Location)
403       Иначе
403         Если (FProperty* RotationProperty = FAnimDetailsRotation::StaticStruct()->FindPropertyByName(PropertyName))
405           Записывает в NewRotation значение Rotation
406           Записывает в *RotationProperty->ContainerPtrToValuePtr<double>(&NewRotation.GetValue()) значение *RotationProperty->ContainerPtrToValuePtr<double>(&DefaulTransform.Rotation)
409         Иначе
409           Если (FProperty* ScaleProperty = FAnimDetailsScale::StaticStruct()->FindPropertyByName(PropertyName))
411             Записывает в NewScale значение Scale
412             Записывает в *ScaleProperty->ContainerPtrToValuePtr<double>(&NewScale.GetValue()) значение *ScaleProperty->ContainerPtrToValuePtr<double>(&DefaulTransform.Scale)
416 Если (NewLocation.IsSet())
418   Объявляет — constexpr const TCHAR* LocationPropertyName = TEXT("Location");
419   Объявляет — FTrackInstancePropertyBindings LocationBinding(LocationPropertyName, LocationPropertyName);
420   Вызывает LocationBinding.CallFunction<FAnimDetailsLocation>(*this, NewLocation.GetValue())
422 Иначе
422   Если (NewRotation.IsSet())
424     Объявляет — constexpr const TCHAR* RotationPropertyName = TEXT("Rotation");
425     Объявляет — FTrackInstancePropertyBindings RotationBinding(RotationPropertyName, RotationPropertyName);
426     Вызывает RotationBinding.CallFunction<FAnimDetailsRotation>(*this, NewRotation.GetValue())
428   Иначе
428     Если (NewScale.IsSet())
430       Объявляет — constexpr const TCHAR* ScalePropertyName = TEXT("Scale");
431       Объявляет — FTrackInstancePropertyBindings ScaleBinding(ScalePropertyName, ScalePropertyName);
432       Вызывает ScaleBinding.CallFunction<FAnimDetailsScale>(*this, NewScale.GetValue())
```

<a id="sym-44647"></a>

## UAnimDetailsProxyTransform::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 436 · function

```
bool UAnimDetailsProxyTransform::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 436–476

```
438 Объявляет — using namespace UE::ControlRigEditor;
440 Объявляет — const FEulerTransform DefaulTransform = TransformUtils::GetDefaultTransform(*this);
442 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location))
444   Возвращает Location.ToVector() == DefaulTransform.Location
446 Иначе
446   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation))
448     Возвращает Rotation.ToRotator() == DefaulTransform.Rotation
450   Иначе
450     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale))
452       Возвращает Scale.ToVector() == DefaulTransform.Scale
454     Иначе
454       Если (FProperty* LocationProperty = FAnimDetailsLocation::StaticStruct()->FindPropertyByName(PropertyName))
456         Объявляет — const FAnimDetailsLocation& DefaultLocation = DefaulTransform.Location;
457         Возвращает (*LocationProperty->ContainerPtrToValuePtr<double>(&Location)) == (*LocationProperty->ContainerPtrToValuePtr<double>(&DefaultLocation))
460       Иначе
460         Если (FProperty* RotationProperty = FAnimDetailsRotation::StaticStruct()->FindPropertyByName(PropertyName))
462           Объявляет — const FAnimDetailsRotation& DefaultRotation = DefaulTransform.Rotation;
463           Возвращает (*RotationProperty->ContainerPtrToValuePtr<double>(&Rotation)) == (*RotationProperty->ContainerPtrToValuePtr<double>(&DefaultRotation))
466         Иначе
466           Если (FProperty* ScaleProperty = FAnimDetailsScale::StaticStruct()->FindPropertyByName(PropertyName))
468             Объявляет — const FAnimDetailsScale& DefaultScale = DefaulTransform.Scale;
469             Возвращает (*ScaleProperty->ContainerPtrToValuePtr<double>(&Scale)) == (*ScaleProperty->ContainerPtrToValuePtr<double>(&DefaultScale))
473 Вызывает ensureMsgf(0, TEXT("Failed finding property %s for anim details transform. Cannot determine if property has its default value"), *PropertyName.ToString())
475 Возвращает true
```

<a id="sym-44648"></a>

## UAnimDetailsProxyTransform::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 478 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyTransform::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 478–530

```
480 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Location))
482   Возвращает EControlRigContextChannelToKey::Translation
484 Иначе
484   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LX))
486     Возвращает EControlRigContextChannelToKey::TranslationX
488   Иначе
488     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LY))
490       Возвращает EControlRigContextChannelToKey::TranslationY
492     Иначе
492       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsLocation, LZ))
494         Возвращает EControlRigContextChannelToKey::TranslationZ
496       Иначе
496         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Rotation))
498           Возвращает EControlRigContextChannelToKey::Rotation
500         Иначе
500           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RX))
502             Возвращает EControlRigContextChannelToKey::RotationX
504           Иначе
504             Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RY))
506               Возвращает EControlRigContextChannelToKey::RotationY
508             Иначе
508               Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsRotation, RZ))
510                 Возвращает EControlRigContextChannelToKey::RotationZ
512               Иначе
512                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyTransform, Scale))
514                   Возвращает EControlRigContextChannelToKey::Scale
516                 Иначе
516                   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SX))
518                     Возвращает EControlRigContextChannelToKey::ScaleX
520                   Иначе
520                     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SY))
522                       Возвращает EControlRigContextChannelToKey::ScaleY
524                     Иначе
524                       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsScale, SZ))
526                         Возвращает EControlRigContextChannelToKey::ScaleZ
529 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44649"></a>

## UAnimDetailsProxyTransform::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 532 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyTransform::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 532–571

```
534 Если (InChannelName == TEXT("Location.X"))
536   Возвращает EControlRigContextChannelToKey::TranslationX
538 Иначе
538   Если (InChannelName == TEXT("Location.Y"))
540     Возвращает EControlRigContextChannelToKey::TranslationY
542   Иначе
542     Если (InChannelName == TEXT("Location.Z"))
544       Возвращает EControlRigContextChannelToKey::TranslationZ
546     Иначе
546       Если (InChannelName == TEXT("Rotation.X") || InChannelName == TEXT("Rotation.Roll"))
548         Возвращает EControlRigContextChannelToKey::RotationX
550       Иначе
550         Если (InChannelName == TEXT("Rotation.Y") || InChannelName == TEXT("Rotation.Pitch"))
552           Возвращает EControlRigContextChannelToKey::RotationY
554         Иначе
554           Если (InChannelName == TEXT("Rotation.Z") || InChannelName == TEXT("Rotation.Yaw"))
556             Возвращает EControlRigContextChannelToKey::RotationZ
558           Иначе
558             Если (InChannelName == TEXT("Scale.X"))
560               Возвращает EControlRigContextChannelToKey::ScaleX
562             Иначе
562               Если (InChannelName == TEXT("Scale.Y"))
564                 Возвращает EControlRigContextChannelToKey::ScaleY
566               Иначе
566                 Если (InChannelName == TEXT("Scale.Z"))
568                   Возвращает EControlRigContextChannelToKey::ScaleZ
570 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44650"></a>

## UAnimDetailsProxyTransform::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 573 · function

```
void UAnimDetailsProxyTransform::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 573–648

```
575 Объявляет — using namespace UE::ControlRigEditor;
577 Объявляет — UControlRig* ControlRig = GetControlRig();
578 Объявляет — FRigControlElement* ControlElement = GetControlElement();
579 Если (!ControlElement || !ControlRig)
581   Завершает вызов без значения
584 Объявляет — constexpr bool bNotify = true;
585 Объявляет — constexpr bool bSetupUndo = false;
587 Объявляет — FVector TLocation = Location.ToVector();
588 Объявляет — FRotator TRotation = Rotation.ToRotator();
589 Объявляет — FVector TScale = Scale.ToVector();
590 Объявляет — FEulerTransform EulerTransform = TransformUtils::GetValue(ControlRig, ControlElement, ERigControlValueType::Current);
592 Вызывает TransformUtils::SetValuesFromContext(EulerTransform, Context, TLocation, TRotation, TScale)
595 Объявляет — const FTransform RealTransform(TRotation, TLocation, TScale);
596 Если (TransformUtils::SetConstrainedTransform(RealTransform, ControlRig, ControlElement, Context))
598   Вызывает AdoptValues(ERigControlValueType::Current)
599   Завершает вызов без значения
601 Выбор ветви — switch (ControlElement->Settings.ControlType)
603   Ветка ERigControlType::Transform
605     Объявляет — const FVector EulerAngle(TRotation.Roll, TRotation.Pitch, TRotation.Yaw);
606     Вызывает ControlRig->GetHierarchy()->SetControlSpecifiedEulerAngle(ControlElement, EulerAngle)
608     Вызывает ControlRig->SetControlValue<FRigControlValue::FTransform_Float>(ControlElement->GetKey().Name, RealTransform, bNotify, Context, bSetupUndo)
609     Вызывает ControlRig->GetHierarchy()->SetControlSpecifiedEulerAngle(ControlElement, EulerAngle)
610     Выходит из ближайшего цикла или switch — break;
613   Ветка ERigControlType::TransformNoScale
615     Объявляет — FTransformNoScale NoScale(TLocation, TRotation.Quaternion());
617     Вызывает ControlRig->SetControlValue<FRigControlValue::FTransformNoScale_Float>(ControlElement->GetKey().Name, NoScale, bNotify, Context, bSetupUndo)
618     Выходит из ближайшего цикла или switch — break;
621   Ветка ERigControlType::EulerTransform
623     Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
625     Если (Hierarchy && Hierarchy->UsesPreferredEulerAngles())
627       Объявляет — const FVector EulerAngle(TRotation.Roll, TRotation.Pitch, TRotation.Yaw);
628       Объявляет — const FQuat Quat = Hierarchy->GetControlQuaternion(ControlElement, EulerAngle);
630       Вызывает Hierarchy->SetControlSpecifiedEulerAngle(ControlElement, EulerAngle)
632       Объявляет — const FRotator UERotator(Quat);
633       Объявляет — FEulerTransform UETransform(UERotator, TLocation, TScale);
634       Записывает в UETransform.Rotation значение UERotator
636       Вызывает ControlRig->SetControlValue<FRigControlValue::FEulerTransform_Float>(ControlElement->GetKey().Name, UETransform, bNotify, Context, bSetupUndo)
637       Вызывает Hierarchy->SetControlSpecifiedEulerAngle(ControlElement, EulerAngle)
639     Иначе
641       Вызывает ControlRig->SetControlValue<FRigControlValue::FEulerTransform_Float>(ControlElement->GetKey().Name, FEulerTransform(RealTransform), bNotify, Context, bSetupUndo)
643     Выходит из ближайшего цикла или switch — break;
647 Вызывает ControlRig->Evaluate_AnyThread()
```

<a id="sym-44651"></a>

## UAnimDetailsProxyTransform::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.cpp, строка 650 · function

```
void UAnimDetailsProxyTransform::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 650–751

```
652 Объявляет — using namespace UE::ControlRigEditor;
654 Объявляет — const TSharedPtr<FTrackInstancePropertyBindings> Binding = SequencerItem.GetBinding();
655 Объявляет — UObject* BoundObject = SequencerItem.GetBoundObject();
656 Если (!Binding.IsValid() || !BoundObject)
658   Завершает вызов без значения
661 Объявляет — FVector TLocation = Location.ToVector();
662 Объявляет — FRotator TRotation = Rotation.ToRotator();
663 Объявляет — FVector TScale = Scale.ToVector();
664 Объявляет — FEulerTransform EulerTransform = TransformUtils::GetValue(BoundObject, Binding);
666 Вызывает TransformUtils::SetValuesFromContext(EulerTransform, Context, TLocation, TRotation, TScale)
668 Объявляет — const FTransform RealTransform(TRotation, TLocation, TScale);
670 Объявляет — const FStructProperty* TransformProperty = Binding.IsValid() ? CastField<FStructProperty>(Binding->GetProperty(*BoundObject)) : nullptr;
671 Если (TransformProperty)
673   Если (TransformProperty->Struct == TBaseStructure<FEulerTransform>::Get())
675     Записывает в EulerTransform значение FEulerTransform(TLocation, TRotation, TScale)
676     Вызывает Binding->SetCurrentValue<FTransform>(*BoundObject, RealTransform)
680 Объявляет — AActor* ActorThatChanged = nullptr;
681 Объявляет — USceneComponent* SceneComponentThatChanged = nullptr;
682 Вызывает TransformUtils::GetActorAndSceneComponentFromObject(BoundObject, ActorThatChanged, SceneComponentThatChanged)
683 Если (SceneComponentThatChanged)
685   Объявляет — FStructProperty* StructProperty = nullptr;
686   Объявляет — FProperty* AxisProperty = nullptr;
687   Если (Context.SetKey != EControlRigSetKey::Never)
689     Объявляет — EControlRigContextChannelToKey ChannelsToKey = (EControlRigContextChannelToKey)Context.KeyMask;
690     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationX))
692       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName()))
693       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, X))
695     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationY))
697       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName()))
698       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Y))
700     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationZ))
702       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName()))
703       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Z))
706     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationX))
708       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName()))
709       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FRotator>::Get(), GET_MEMBER_NAME_CHECKED(FRotator, Roll))
711     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationY))
713       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName()))
714       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FRotator>::Get(), GET_MEMBER_NAME_CHECKED(FRotator, Pitch))
716     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::RotationZ))
718       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName()))
719       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FRotator>::Get(), GET_MEMBER_NAME_CHECKED(FRotator, Yaw))
721     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleX))
723       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName()))
724       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, X))
726     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleY))
728       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName()))
729       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Y))
731     Если (EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::ScaleZ))
733       Записывает в StructProperty значение CastField<FStructProperty>(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName()))
734       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Z))
738   Если (StructProperty && AxisProperty)
740     Объявляет — const UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent ScopedPropertyChangedEvent(*BoundObject, *StructProperty, *AxisProperty);
742     Вызывает SceneComponentThatChanged->SetRelativeTransform(RealTransform, false, nullptr, ETeleportType::None)
745     Вызывает SceneComponentThatChanged->SetRelativeLocation_Direct(TLocation)
746     Вызывает SceneComponentThatChanged->SetRelativeRotationExact(TRotation)
749   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
```

<a id="sym-44652"></a>

## UAnimDetailsProxyTransform::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 21 · prototype

```
FName UAnimDetailsProxyTransform::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44640)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44653"></a>

## UAnimDetailsProxyTransform::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 22 · prototype

```
TArray<FName> UAnimDetailsProxyTransform::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44641)

<a id="sym-44654"></a>

## UAnimDetailsProxyTransform::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 23 · prototype

```
void UAnimDetailsProxyTransform::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44642)

<a id="sym-44655"></a>

## UAnimDetailsProxyTransform::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 24 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyTransform::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44643)

<a id="sym-44656"></a>

## UAnimDetailsProxyTransform::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 25 · prototype

```
bool UAnimDetailsProxyTransform::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44644)

<a id="sym-44657"></a>

## UAnimDetailsProxyTransform::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 26 · prototype

```
void UAnimDetailsProxyTransform::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44645)

<a id="sym-44658"></a>

## UAnimDetailsProxyTransform::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 27 · prototype

```
void UAnimDetailsProxyTransform::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44646)

<a id="sym-44659"></a>

## UAnimDetailsProxyTransform::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 28 · prototype

```
bool UAnimDetailsProxyTransform::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44647)

<a id="sym-44660"></a>

## UAnimDetailsProxyTransform::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 29 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyTransform::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44648)

<a id="sym-44661"></a>

## UAnimDetailsProxyTransform::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 30 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyTransform::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44649)

<a id="sym-44662"></a>

## UAnimDetailsProxyTransform::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 31 · prototype

```
void UAnimDetailsProxyTransform::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44650)

<a id="sym-44663"></a>

## UAnimDetailsProxyTransform::SetSequencerBindingValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyTransform.h, строка 32 · prototype

```
void UAnimDetailsProxyTransform::SetSequencerBindingValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44651)

<a id="sym-44664"></a>

## UE::ControlRigEditor::Vector2DUtils::SetVector2DValuesFromContext

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 12 · function

```
void UE::ControlRigEditor::Vector2DUtils::SetVector2DValuesFromContext(UControlRig * ControlRig,FRigControlElement * ControlElement,const FRigControlModifiedContext & Context,FVector2D & Val)
```

AST · строки 12–26

```
14 Объявляет — FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Current);
15 Объявляет — FVector3f Value = ControlValue.Get<FVector3f>();
17 Объявляет — EControlRigContextChannelToKey ChannelsToKey = (EControlRigContextChannelToKey)Context.KeyMask;
18 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationX))
20   Записывает в Val.X значение Value.X
22 Если (!EnumHasAnyFlags(ChannelsToKey, EControlRigContextChannelToKey::TranslationY))
24   Записывает в Val.Y значение Value.Y
```

<a id="sym-44665"></a>

## FAnimDetailsVector2D::FAnimDetailsVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 29 · function

```
FAnimDetailsVector2D::FAnimDetailsVector2D(const FVector2D & InVector)
```

AST · строки 29–32

```
30 Инициализирует — : X(InVector.X) , Y(InVector.Y)
32 Пустое тело функции.
```

<a id="sym-44666"></a>

## FAnimDetailsVector2D::ToVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 34 · function

```
FVector2D FAnimDetailsVector2D::ToVector2D() const
```

Возвращает результат FVector2D с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FVector2D(X, Y)
```

<a id="sym-44667"></a>

## UAnimDetailsProxyVector2D::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 39 · function

```
FName UAnimDetailsProxyVector2D::GetCategoryName() const
```

AST · строки 39–42

```
41 Возвращает "Vector2D"
```

<a id="sym-44668"></a>

## UAnimDetailsProxyVector2D::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 44 · function

```
TArray<FName> UAnimDetailsProxyVector2D::GetPropertyNames() const
```

AST · строки 44–51

```
46 Возвращает { GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, X), GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, Y) }
```

<a id="sym-44669"></a>

## UAnimDetailsProxyVector2D::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 53 · function

```
void UAnimDetailsProxyVector2D::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

AST · строки 53–69

```
55 Записывает в OutOptionalStructDisplayName значение UAnimDetailsProxyVector2D::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyVector2D, Vector2D))->GetDisplayNameText()
57 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, X))
59   Записывает в OutPropertyDisplayName значение FAnimDetailsVector2D::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, X))->GetDisplayNameText()
61 Иначе
61   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, Y))
63     Записывает в OutPropertyDisplayName значение FAnimDetailsVector2D::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, Y))->GetDisplayNameText()
65   Иначе
67     Вызывает ensureMsgf(0, TEXT("Cannot find member property for anim details proxy, cannot get property name text"))
```

<a id="sym-44670"></a>

## UAnimDetailsProxyVector2D::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 71 · function

```
TSet<ERigControlType> UAnimDetailsProxyVector2D::GetSupportedControlTypes() const
```

AST · строки 71–75

```
73 Объявляет — static const TSet<ERigControlType> SupportedControlTypes = { ERigControlType::Vector2D };
74 Возвращает SupportedControlTypes
```

<a id="sym-44671"></a>

## UAnimDetailsProxyVector2D::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 77 · function

```
bool UAnimDetailsProxyVector2D::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

AST · строки 77–81

```
79 Возвращает (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyVector2D, Vector2D)) || (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyVector2D, Vector2D))
```

<a id="sym-44672"></a>

## UAnimDetailsProxyVector2D::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 83 · function

```
void UAnimDetailsProxyVector2D::AdoptValues(const ERigControlValueType RigControlValueType)
```

AST · строки 83–103

```
85 Объявляет — FVector2D Value = FVector2D::ZeroVector;
87 Объявляет — UControlRig* ControlRig = GetControlRig();
88 Объявляет — FRigControlElement* ControlElement = GetControlElement();
89 Если (ControlRig && ControlElement && ControlElement->Settings.ControlType == ERigControlType::Vector2D)
93   Объявляет — const FRigControlValue ControlValue = ControlRig->GetControlValue(ControlElement, RigControlValueType);
94   Объявляет — const FVector3f Vec3Value = ControlValue.Get<FVector3f>();
95   Записывает в Value значение FVector2D(Vec3Value.X, Vec3Value.Y)
98 Объявляет — const FAnimDetailsVector2D AnimDetailProxyVector2D(Value);
100 Объявляет — constexpr const TCHAR* PropertyName = TEXT("Vector2D");
101 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName);
102 Вызывает Binding.CallFunction<FAnimDetailsVector2D>(*this, AnimDetailProxyVector2D)
```

<a id="sym-44673"></a>

## UAnimDetailsProxyVector2D::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 105 · function

```
void UAnimDetailsProxyVector2D::ResetPropertyToDefault(const FName & PropertyName)
```

AST · строки 105–140

```
107 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyVector2D, Vector2D);
108 Если (PropertyName == StructName)
111   Вызывает AdoptValues(ERigControlValueType::Initial)
113 Иначе
115   Объявляет — FProperty* Property = FAnimDetailsVector2D::StaticStruct()->FindPropertyByName(PropertyName);
116   Если (!ensureMsgf(Property, TEXT("Cannot find property in struct, cannot reset anim details property to default")))
118     Завершает вызов без значения
122   Объявляет — UControlRig* ControlRig = GetControlRig();
123   Объявляет — FRigControlElement* ControlElement = GetControlElement();
124   Если (ControlRig && ControlElement && ControlElement->Settings.ControlType == ERigControlType::Vector2D)
128     Объявляет — const FRigControlValue InitialControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
129     Объявляет — const FVector3f InitialVec3Value = InitialControlValue.Get<FVector3f>();
130     Объявляет — const FVector2D InitialValue = FVector2D(InitialVec3Value.X, InitialVec3Value.Y);
131     Объявляет — const FAnimDetailsVector2D InitialVector2D(InitialValue);
133     Записывает в *Property->ContainerPtrToValuePtr<double>(&Vector2D) значение *Property->ContainerPtrToValuePtr<double>(&InitialVector2D)
135     Объявляет — constexpr const TCHAR* StructPropertName = TEXT("Vector2D");
136     Объявляет — FTrackInstancePropertyBindings Binding(StructPropertName, StructPropertName);
137     Вызывает Binding.CallFunction<FAnimDetailsVector2D>(*this, InitialVector2D)
```

<a id="sym-44674"></a>

## UAnimDetailsProxyVector2D::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 142 · function

```
bool UAnimDetailsProxyVector2D::HasDefaultValue(const FName & PropertyName) const
```

AST · строки 142–178

```
144 Объявляет — const FAnimDetailsVector2D DefaultVector2D = [this]() -> FAnimDetailsVector2D { UControlRig* ControlRig = GetControlRig(); FRigControlElement* ControlElement = GetControlElement(); if (ControlRig && ControlElement) { const FRigControlValue InitialControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial); const FVector3f InitialVec3Value = InitialControlValue.Get<FVector3f>(); return FVector2D(InitialVec3Value.X, InitialVec3Value.Y); } return FAnimDetailsVector2D(); }();
158 Объявляет — const FName StructName = GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyVector2D, Vector2D);
160 Если (PropertyName == StructName)
162   Возвращает Vector2D.X == DefaultVector2D.X && Vector2D.Y == DefaultVector2D.Y
166 Иначе
166   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, X))
168     Возвращает Vector2D.X == DefaultVector2D.X
170   Иначе
170     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, Y))
172       Возвращает Vector2D.Y == DefaultVector2D.Y
175 Вызывает ensureMsgf(0, TEXT("Failed finding property for anim details vector 2D. Cannot determine if property has its default value"))
177 Возвращает true
```

<a id="sym-44675"></a>

## UAnimDetailsProxyVector2D::HasDefaultValue::__anonde6019740102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 145 · function

```
FAnimDetailsVector2D UAnimDetailsProxyVector2D::HasDefaultValue::__anonde6019740102()
```

Лямбда AST · строки 145–157

```
144 Захват лямбды — [this]
147 Объявляет — UControlRig* ControlRig = GetControlRig();
148 Объявляет — FRigControlElement* ControlElement = GetControlElement();
149 Если (ControlRig && ControlElement)
151   Объявляет — const FRigControlValue InitialControlValue = ControlRig->GetControlValue(ControlElement, ERigControlValueType::Initial);
152   Объявляет — const FVector3f InitialVec3Value = InitialControlValue.Get<FVector3f>();
153   Возвращает FVector2D(InitialVec3Value.X, InitialVec3Value.Y)
156 Возвращает FAnimDetailsVector2D()
```

<a id="sym-44676"></a>

## UAnimDetailsProxyVector2D::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 180 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyVector2D::GetChannelToKeyFromPropertyName(const FName & PropertyName) const
```

AST · строки 180–192

```
182 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, X))
184   Возвращает EControlRigContextChannelToKey::TranslationX
186 Иначе
186   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimDetailsVector2D, Y))
188     Возвращает EControlRigContextChannelToKey::TranslationY
191 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44677"></a>

## UAnimDetailsProxyVector2D::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 194 · function

```
EControlRigContextChannelToKey UAnimDetailsProxyVector2D::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

AST · строки 194–206

```
196 Если (InChannelName == TEXT("X"))
198   Возвращает EControlRigContextChannelToKey::TranslationX
200 Иначе
200   Если (InChannelName == TEXT("Y"))
202     Возвращает EControlRigContextChannelToKey::TranslationY
205 Возвращает EControlRigContextChannelToKey::AllTransform
```

<a id="sym-44678"></a>

## UAnimDetailsProxyVector2D::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.cpp, строка 208 · function

```
void UAnimDetailsProxyVector2D::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

AST · строки 208–225

```
210 Объявляет — using namespace UE::ControlRigEditor;
212 Объявляет — UControlRig* ControlRig = GetControlRig();
213 Объявляет — FRigControlElement* ControlElement = GetControlElement();
214 Если (ControlRig && ControlElement)
216   Объявляет — FVector2D Value = Vector2D.ToVector2D();
217   Вызывает Vector2DUtils::SetVector2DValuesFromContext(ControlRig, ControlElement, Context, Value)
219   Объявляет — constexpr bool bNotify = true;
220   Объявляет — constexpr bool bSetupUndo = false;
221   Вызывает ControlRig->SetControlValue<FVector2D>(ControlElement->GetKey().Name, Value, bNotify, Context, bSetupUndo)
223   Вызывает ControlRig->Evaluate_AnyThread()
```

<a id="sym-44679"></a>

## FAnimDetailsVector2D::FAnimDetailsVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 21 · prototype

```
FAnimDetailsVector2D::FAnimDetailsVector2D()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44680"></a>

## FAnimDetailsVector2D::FAnimDetailsVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 22 · prototype

```
FAnimDetailsVector2D::FAnimDetailsVector2D(const FVector2D & InVector)
```

[Разбор связанной реализации](symbols-0045.md#sym-44665)

<a id="sym-44681"></a>

## FAnimDetailsVector2D::ToVector2D

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 24 · prototype

```
FVector2D FAnimDetailsVector2D::ToVector2D() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44666)

<a id="sym-44682"></a>

## UAnimDetailsProxyVector2D::GetCategoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 36 · prototype

```
FName UAnimDetailsProxyVector2D::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44667)

Комментарий исходника

```
~ Begin UAnimDetailsProxyBase interface
```

<a id="sym-44683"></a>

## UAnimDetailsProxyVector2D::GetPropertyNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 37 · prototype

```
TArray<FName> UAnimDetailsProxyVector2D::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44668)

<a id="sym-44684"></a>

## UAnimDetailsProxyVector2D::GetLocalizedPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 38 · prototype

```
void UAnimDetailsProxyVector2D::GetLocalizedPropertyName(const FName & InPropertyName,FText & OutPropertyDisplayName,TOptional<FText> & OutOptionalStructDisplayName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44669)

<a id="sym-44685"></a>

## UAnimDetailsProxyVector2D::GetSupportedControlTypes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 39 · prototype

```
TSet<ERigControlType> UAnimDetailsProxyVector2D::GetSupportedControlTypes() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44670)

<a id="sym-44686"></a>

## UAnimDetailsProxyVector2D::PropertyIsOnProxy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 40 · prototype

```
bool UAnimDetailsProxyVector2D::PropertyIsOnProxy(const FProperty * Property,const FProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44671)

<a id="sym-44687"></a>

## UAnimDetailsProxyVector2D::AdoptValues

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 41 · prototype

```
void UAnimDetailsProxyVector2D::AdoptValues(const ERigControlValueType RigControlValueType=ERigControlValueType::Current)
```

[Разбор связанной реализации](symbols-0045.md#sym-44672)

<a id="sym-44688"></a>

## UAnimDetailsProxyVector2D::ResetPropertyToDefault

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 42 · prototype

```
void UAnimDetailsProxyVector2D::ResetPropertyToDefault(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44673)

<a id="sym-44689"></a>

## UAnimDetailsProxyVector2D::HasDefaultValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 43 · prototype

```
bool UAnimDetailsProxyVector2D::HasDefaultValue(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44674)

<a id="sym-44690"></a>

## UAnimDetailsProxyVector2D::GetChannelToKeyFromPropertyName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 44 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyVector2D::GetChannelToKeyFromPropertyName(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44676)

<a id="sym-44691"></a>

## UAnimDetailsProxyVector2D::GetChannelToKeyFromChannelName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 45 · prototype

```
EControlRigContextChannelToKey UAnimDetailsProxyVector2D::GetChannelToKeyFromChannelName(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44677)

<a id="sym-44692"></a>

## UAnimDetailsProxyVector2D::SetControlRigElementValueFromCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsProxyVector2D.h, строка 46 · prototype

```
void UAnimDetailsProxyVector2D::SetControlRigElementValueFromCurrent(const FRigControlModifiedContext & Context)
```

[Разбор связанной реализации](symbols-0045.md#sym-44678)

<a id="sym-44693"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.cpp, строка 10 · function

```
UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent(UObject & Object,FProperty & InProperty)
```

AST · строки 10–21

```
11 Инициализирует — : Property(InProperty)
13 Вызывает InitObjectToNotify(Object)
15 Вызывает PropertyChain.AddHead(&Property)
17 Перебор — for (UObject* ObjectToNotify : ObjectsToNotify)
19   Вызывает ObjectToNotify->PreEditChange(PropertyChain)
```

<a id="sym-44694"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.cpp, строка 23 · function

```
UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent(UObject & Object,FStructProperty & InStructProperty,FProperty & InProperty)
```

AST · строки 23–35

```
24 Инициализирует — : Property(InProperty)
26 Вызывает InitObjectToNotify(Object)
28 Вызывает PropertyChain.AddHead(&InStructProperty)
29 Вызывает PropertyChain.AddHead(&Property)
31 Перебор — for (UObject* ObjectToNotify : ObjectsToNotify)
33   Вызывает ObjectToNotify->PreEditChange(PropertyChain)
```

<a id="sym-44695"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::~FAnimDetailsScopedPropertyChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.cpp, строка 37 · function

```
UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::~FAnimDetailsScopedPropertyChangedEvent()
```

AST · строки 37–47

```
39 Объявляет — FPropertyChangedEvent PropertyChangedEvent(&Property, EPropertyChangeType::ValueSet, MakeArrayView(ObjectsToNotify));
41 Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
43 Перебор — for (UObject* ObjectToNotify : ObjectsToNotify)
45   Вызывает ObjectToNotify->PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-44696"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::InitObjectToNotify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.cpp, строка 49 · function

```
void UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::InitObjectToNotify(UObject & Object)
```

AST · строки 49–69

```
51 Вызывает ObjectsToNotify.Add(&Object)
54 Объявляет — AActor* Actor = Object.IsA(AActor::StaticClass()) ? Cast<AActor>(&Object) : Object.GetTypedOuter<AActor>();
55 Если (Actor)
57   Вызывает ObjectsToNotify.AddUnique(Actor)
59   Если (USceneComponent* RootComponent = Actor->GetRootComponent())
61     Вызывает ObjectsToNotify.AddUnique(Actor->GetRootComponent())
65 Если (USceneComponent* OuterSceneComponent = Object.GetTypedOuter<USceneComponent>())
67   Вызывает ObjectsToNotify.AddUnique(OuterSceneComponent)
```

<a id="sym-44697"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.h, строка 20 · prototype

```
UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent(UObject & Object,FProperty & InProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44693)

Комментарий исходника

```
Instantiates a scoped property change for object properties
```

<a id="sym-44698"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.h, строка 23 · prototype

```
UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::FAnimDetailsScopedPropertyChangedEvent(UObject & Object,FStructProperty & InStructProperty,FProperty & InProperty)
```

[Разбор связанной реализации](symbols-0045.md#sym-44694)

Комментарий исходника

```
** Instantiates a scoped property change for struct properties */
```

<a id="sym-44699"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::~FAnimDetailsScopedPropertyChangedEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.h, строка 25 · prototype

```
UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::~FAnimDetailsScopedPropertyChangedEvent()
```

[Разбор связанной реализации](symbols-0045.md#sym-44695)

<a id="sym-44700"></a>

## UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::InitObjectToNotify

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsScopedPropertyChangedEvent.h, строка 29 · prototype

```
void UE::ControlRigEditor::FAnimDetailsScopedPropertyChangedEvent::InitObjectToNotify(UObject & Object)
```

[Разбор связанной реализации](symbols-0045.md#sym-44696)

Комментарий исходника

```
Initializes the ObjectsToNotify member
```

<a id="sym-44701"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::FAnimDetailsSequencerProxyItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.cpp, строка 10 · function

```
UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::FAnimDetailsSequencerProxyItem(UObject & InBoundObject,UMovieSceneTrack & InMovieSceneTrack,const TSharedRef<FTrackInstancePropertyBindings> & InBinding)
```

AST · строки 10–14

```
11 Инициализирует — : WeakBoundObject(&InBoundObject) , WeakMovieSceneTrack(&InMovieSceneTrack) , Binding(InBinding)
14 Пустое тело функции.
```

<a id="sym-44702"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetBoundObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.cpp, строка 16 · function

```
UObject * UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetBoundObject() const
```

Возвращает результат WeakBoundObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает WeakBoundObject.Get()
```

<a id="sym-44703"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetMovieSceneTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.cpp, строка 21 · function

```
UMovieSceneTrack * UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetMovieSceneTrack() const
```

Возвращает результат WeakMovieSceneTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает WeakMovieSceneTrack.Get()
```

<a id="sym-44704"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.cpp, строка 26 · function

```
FProperty * UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetProperty() const
```

AST · строки 26–29

```
28 Возвращает IsValid() ? Binding->GetProperty(*WeakBoundObject.Get()) : nullptr
```

<a id="sym-44705"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.cpp, строка 31 · function

```
bool UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::IsValid() const
```

AST · строки 31–37

```
33 Возвращает WeakBoundObject.IsValid() && WeakMovieSceneTrack.IsValid() && Binding.IsValid()
```

<a id="sym-44706"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.cpp, строка 39 · function

```
void UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::Reset()
```

AST · строки 39–44

```
41 Вызывает WeakBoundObject.Reset()
42 Вызывает WeakMovieSceneTrack.Reset()
43 Вызывает Binding.Reset()
```

<a id="sym-44707"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::FAnimDetailsSequencerProxyItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 15 · prototype

```
UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::FAnimDetailsSequencerProxyItem()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-44708"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::FAnimDetailsSequencerProxyItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 24 · prototype

```
UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::FAnimDetailsSequencerProxyItem(UObject & InBoundObject,UMovieSceneTrack & InMovieSceneTrack,const TSharedRef<FTrackInstancePropertyBindings> & InBinding)
```

[Разбор связанной реализации](symbols-0045.md#sym-44701)

Комментарий исходника

```
Constructs a valid item

@param InBoundObject			The object the sequencer track is bound to. Should be an actor or a scene component.
@param InMovieSceneTrack		The movie scene track.
@param InBinding				The property binding for this item.
```

<a id="sym-44709"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetBoundObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 27 · prototype

```
UObject * UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetBoundObject() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44702)

Комментарий исходника

```
Returns the object the sequencer track is bound to or nullptr if the bound object is not valid.
```

<a id="sym-44710"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetMovieSceneTrack

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 30 · prototype

```
UMovieSceneTrack * UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetMovieSceneTrack() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44703)

Комментарий исходника

```
Returns the movie scene track  or nullptr if the movie scene track is not valid.
```

<a id="sym-44711"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetBinding

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 33 · function

```
const TSharedPtr<FTrackInstancePropertyBindings> & UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetBinding() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Binding
```

<a id="sym-44712"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 36 · prototype

```
FProperty * UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::GetProperty() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44704)

Комментарий исходника

```
Returns the bound property or nullptr if no property is bound
```

<a id="sym-44713"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 39 · prototype

```
bool UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::IsValid() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44705)

Комментарий исходника

```
Returns true if this points to a live bound object of a track
```

<a id="sym-44714"></a>

## UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Proxies/AnimDetailsSequencerProxyItem.h, строка 42 · prototype

```
void UE::ControlRigEditor::FAnimDetailsSequencerProxyItem::Reset()
```

[Разбор связанной реализации](symbols-0045.md#sym-44706)

Комментарий исходника

```
Resets this item irrevocably
```

<a id="sym-44715"></a>

## UE::ControlRigEditor::SAnimDetailsView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 35 · function

```
void UE::ControlRigEditor::SAnimDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 35–132

```
37 Объявляет — const FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
38 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
39 Если (!EditMode || !ProxyManager)
41   Завершает вызов без значения
44 Объявляет — FDetailsViewArgs DetailsViewArgs;
46 Записывает в DetailsViewArgs.bAllowSearch значение false
47 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
48 Записывает в DetailsViewArgs.bHideSelectionTip значение true
49 Записывает в DetailsViewArgs.bLockable значение false
50 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
51 Записывает в DetailsViewArgs.bShowOptions значение false
52 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение true
53 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение false
54 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
55 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
56 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
57 Записывает в DetailsViewArgs.bShowScrollBar значение false
60 Объявляет — const TSharedRef<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
61 Записывает в WeakDetailsView значение DetailsView
63 Вызывает DetailsView->SetKeyframeHandler(EditMode->DetailKeyFrameCache)
64 Вызывает DetailsView->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FAnimDetailProxyManagerDetails::MakeInstance))
65 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SAnimDetailsView::ShouldDisplayProperty))
66 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SAnimDetailsView::IsReadOnlyProperty))
67 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UAnimDetailsProxyBase::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FAnimDetailsProxyDetails::MakeInstance))
68 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsFloat::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
69 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsInteger::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
70 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsBool::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
71 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsVector2D::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
72 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsLocation::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
73 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsRotation::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
74 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsScale::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueCustomization::MakeInstance))
75 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FAnimDetailsEnum::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsValueEnumCustomization::MakeInstance))
77 Вызывает DetailsView->SetObjects({ TWeakObjectPtr<UObject>(ProxyManager) })
79 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(6.f) .FillWidth(1.f) [ SAssignNew(SearchBox, SAnimDetailsSearchBox) .OnSearchTextChanged(this, &SAnimDetailsView::RefreshDetailsView) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SAnimDetailsOptions) .OnOptionsChanged(this, &SAnimDetailsView::RefreshDetailsView) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBox) .ScrollBarRightClickDragAllowed(true) + SScrollBox::Slot() [ DetailsView ] + SScrollBox::Slot() [ SNew(SAnimOverrideDetailsView) .OnRequestRefreshDetails(this, &SAnimDetailsView::RefreshDetailsView) .Visibility_Lambda([]() { return CVarControlRigEnableOverrides.GetValueOnAnyThread() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
131 Вызывает ProxyManager->GetOnProxiesChanged().AddSP(this, &SAnimDetailsView::RefreshDetailsView)
```

<a id="sym-44716"></a>

## UE::ControlRigEditor::SAnimDetailsView::Construct::__anon96f60afb0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 124 · function

```
UE::ControlRigEditor::SAnimDetailsView::Construct::__anon96f60afb0102()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает CVarControlRigEnableOverrides.GetValueOnAnyThread() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-44717"></a>

## UE::ControlRigEditor::SAnimDetailsView::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 134 · function

```
FReply UE::ControlRigEditor::SAnimDetailsView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 134–156

```
136 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
137 Объявляет — const TSharedPtr<ISequencer> Sequencer = EditMode ? EditMode->GetWeakSequencer().Pin() : nullptr;
138 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
140 Если (EditMode && ProxyManager && Sequencer.IsValid())
142   Объявляет — using namespace UE::Sequencer;
143   Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer->GetViewModel();
144   Объявляет — const FCurveEditorExtension* CurveEditorExtension = SequencerViewModel.IsValid() ? SequencerViewModel->CastDynamic<FCurveEditorExtension>() : nullptr;
145   Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorExtension ? CurveEditorExtension->GetCurveEditor() : nullptr;
146   Если (CurveEditor.IsValid() && CurveEditor->GetCommands()->ProcessCommandBindings(InKeyEvent))
149     Вызывает ProxyManager->RequestUpdateProxyValues()
151     Возвращает FReply::Handled()
155 Возвращает FReply::Unhandled()
```

<a id="sym-44718"></a>

## UE::ControlRigEditor::SAnimDetailsView::RefreshDetailsView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 158 · function

```
void UE::ControlRigEditor::SAnimDetailsView::RefreshDetailsView()
```

AST · строки 158–171

```
160 Объявляет — const FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
161 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
162 Если (!EditMode || !ProxyManager)
164   Завершает вызов без значения
167 Объявляет — const FText SearchText = SearchBox->GetSearchText();
168 Вызывает ProxyManager->GetAnimDetailsFilter().Update(SearchText, ProxyManager->GetExternalSelection())
170 Вызывает OnOptionsChanged()
```

<a id="sym-44719"></a>

## UE::ControlRigEditor::SAnimDetailsView::OnOptionsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 173 · function

```
void UE::ControlRigEditor::SAnimDetailsView::OnOptionsChanged()
```

AST · строки 173–179

```
175 Если (WeakDetailsView.IsValid())
177   Вызывает WeakDetailsView.Pin()->ForceRefresh()
```

<a id="sym-44720"></a>

## UE::ControlRigEditor::SAnimDetailsView::ShouldDisplayProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 181 · function

```
bool UE::ControlRigEditor::SAnimDetailsView::ShouldDisplayProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 181–203

```
183 Объявляет — auto ShouldPropertyBeVisible = [](const FProperty& InProperty) { const bool bShow = InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName) || InProperty.HasMetaData(FRigVMStruct::OutputMetaName); return bShow; };
189 Если (InPropertyAndParent.Property.IsA<FStructProperty>())
191   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(&InPropertyAndParent.Property);
192   Цикл — for (TFieldIterator<FProperty> PropertyIt(StructProperty->Struct); PropertyIt; ++PropertyIt)
194     Если (ShouldPropertyBeVisible(**PropertyIt))
196       Возвращает true
201 Возвращает ShouldPropertyBeVisible(InPropertyAndParent.Property) || (InPropertyAndParent.ParentProperties.Num() > 0 && ShouldPropertyBeVisible(*InPropertyAndParent.ParentProperties[0]))
```

<a id="sym-44721"></a>

## UE::ControlRigEditor::SAnimDetailsView::ShouldDisplayProperty::__anon96f60afb0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 184 · function

```
UE::ControlRigEditor::SAnimDetailsView::ShouldDisplayProperty::__anon96f60afb0202(const FProperty& InProperty)
```

Лямбда AST · строки 184–187

```
183 Захват лямбды — []
185 Объявляет — const bool bShow = InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName) || InProperty.HasMetaData(FRigVMStruct::OutputMetaName);
186 Возвращает bShow
```

<a id="sym-44722"></a>

## UE::ControlRigEditor::SAnimDetailsView::IsReadOnlyProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 205 · function

```
bool UE::ControlRigEditor::SAnimDetailsView::IsReadOnlyProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 205–241

```
207 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
208 Если (!EditMode || !EditMode->GetWeakSequencer().IsValid())
210   Возвращает true
213 Объявляет — const TSharedRef<ISequencer> Sequencer = EditMode->GetWeakSequencer().Pin().ToSharedRef();
214 Объявляет — const bool bIsPlaying = Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing;
215 Если (bIsPlaying)
217   Возвращает true
220 Объявляет — auto ShouldPropertyBeEnabledLambda = [](const FProperty& InProperty) { const bool bShouldPropertyBeEnabled = InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName); return bShouldPropertyBeEnabled; };
226 Если (InPropertyAndParent.Property.IsA<FStructProperty>())
228   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(&InPropertyAndParent.Property);
229   Цикл — for (TFieldIterator<FProperty> PropertyIt(StructProperty->Struct); PropertyIt; ++PropertyIt)
231     Если (ShouldPropertyBeEnabledLambda(**PropertyIt))
233       Возвращает false
238 Объявляет — const bool bReadOnlyProperty = !ShouldPropertyBeEnabledLambda(InPropertyAndParent.Property);
240 Возвращает bReadOnlyProperty
```

<a id="sym-44723"></a>

## UE::ControlRigEditor::SAnimDetailsView::IsReadOnlyProperty::__anon96f60afb0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.cpp, строка 221 · function

```
UE::ControlRigEditor::SAnimDetailsView::IsReadOnlyProperty::__anon96f60afb0302(const FProperty& InProperty)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — []
222 Объявляет — const bool bShouldPropertyBeEnabled = InProperty.HasAnyPropertyFlags(CPF_Interp) || InProperty.HasMetaData(FRigVMStruct::InputMetaName);
223 Возвращает bShouldPropertyBeEnabled
```

<a id="sym-44724"></a>

## UE::ControlRigEditor::SAnimDetailsView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 17 · function

```
UE::ControlRigEditor::SAnimDetailsView::SLATE_BEGIN_ARGS(SAnimDetailsView)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-44725"></a>

## UE::ControlRigEditor::SAnimDetailsView::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 20 · prototype

```
UE::ControlRigEditor::SAnimDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-44726"></a>

## UE::ControlRigEditor::SAnimDetailsView::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 27 · function

```
bool UE::ControlRigEditor::SAnimDetailsView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-44727"></a>

## UE::ControlRigEditor::SAnimDetailsView::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 28 · prototype

```
FReply UE::ControlRigEditor::SAnimDetailsView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44717)

<a id="sym-44728"></a>

## UE::ControlRigEditor::SAnimDetailsView::RefreshDetailsView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 32 · prototype

```
void UE::ControlRigEditor::SAnimDetailsView::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-0045.md#sym-44718)

Комментарий исходника

```
Refreshes the details view
```

<a id="sym-44729"></a>

## UE::ControlRigEditor::SAnimDetailsView::OnOptionsChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 35 · prototype

```
void UE::ControlRigEditor::SAnimDetailsView::OnOptionsChanged()
```

[Разбор связанной реализации](symbols-0045.md#sym-44719)

Комментарий исходника

```
Called when options changed
```

<a id="sym-44730"></a>

## UE::ControlRigEditor::SAnimDetailsView::ShouldDisplayProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 38 · prototype

```
bool UE::ControlRigEditor::SAnimDetailsView::ShouldDisplayProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44720)

Комментарий исходника

```
Returns ture if the propery should be displayed
```

<a id="sym-44731"></a>

## UE::ControlRigEditor::SAnimDetailsView::IsReadOnlyProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimDetailsView.h, строка 41 · prototype

```
bool UE::ControlRigEditor::SAnimDetailsView::IsReadOnlyProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44722)

Комментарий исходника

```
Returns ture if the propery is ready-only
```

<a id="sym-44732"></a>

## UE::ControlRigEditor::SLATE_IMPLEMENT_WIDGET

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 32 · function

```
UE::ControlRigEditor::SLATE_IMPLEMENT_WIDGET(SAnimOverrideDetailsView)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-44733"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 37 · function

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 37–112

```
39 Объявляет — const FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
40 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
41 Если (!EditMode || !ProxyManager)
43   Завершает вызов без значения
46 Записывает в RequestRefreshDetailsDelegate значение InArgs._OnRequestRefreshDetails
48 Записывает в ProxyPropertyToControl значение { { TEXT("DisplayName"), TEXT("Settings->DisplayName"), }, { TEXT("Shape->bVisible"), TEXT("Settings->bShapeVisible"), }, { TEXT("Shape->Name"), TEXT("Settings->ShapeName"), }, { TEXT("Shape->Color"), TEXT("Settings->ShapeColor"), }, { TEXT("Shape->Transform"), TEXT("Settings->ShapeTransform"), }, { TEXT("Rotation"), TEXT("Settings->ShapeTransform->Rotation"), } }
75 Объявляет — FDetailsViewArgs DetailsViewArgs;
77 Записывает в DetailsViewArgs.bAllowSearch значение false
78 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
79 Записывает в DetailsViewArgs.bHideSelectionTip значение true
80 Записывает в DetailsViewArgs.bLockable значение false
81 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
82 Записывает в DetailsViewArgs.bShowOptions значение false
83 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение true
84 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение false
85 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
86 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
87 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
88 Записывает в DetailsViewArgs.bShowScrollBar значение false
91 Объявляет — const TSharedPtr<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
92 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SAnimOverrideDetailsView::ShouldDisplayProperty))
93 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SAnimOverrideDetailsView::IsReadOnlyProperty))
94 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FRigUnit_HierarchyAddControl_ShapeSettings::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimDetailsOverrideDetails::MakeInstance))
95 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &SAnimOverrideDetailsView::OnFinishedChangingOverride)
96 Записывает в WeakDetailsView значение DetailsView
98 Записывает в ObjectFilter значение FOverrideStatusDetailsViewObjectFilter::Create()
99 Вызывает ObjectFilter->OnCanMergeObjects().BindSP(this, &SAnimOverrideDetailsView::CanMergeObjects)
100 Вызывает ObjectFilter->OnCanCreateWidget().BindSP(this, &SAnimOverrideDetailsView::CanCreateWidget)
101 Вызывает ObjectFilter->OnGetStatus().BindSP(this, &SAnimOverrideDetailsView::GetOverrideStatus)
102 Вызывает ObjectFilter->OnAddOverride().BindSP(this, &SAnimOverrideDetailsView::OnAddOverride)
103 Вызывает ObjectFilter->OnClearOverride().BindSP(this, &SAnimOverrideDetailsView::OnClearOverride)
104 Вызывает DetailsView->SetObjectFilter(ObjectFilter)
106 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
111 Вызывает ProxyManager->GetOnProxiesChanged().AddSP(this, &SAnimOverrideDetailsView::RefreshDetailsView)
```

<a id="sym-44734"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::RefreshDetailsView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 114 · function

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::RefreshDetailsView()
```

AST · строки 114–137

```
116 Если (WeakDetailsView.IsValid())
118   Объявляет — const FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
119   Объявляет — const UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
120   Объявляет — TArray<UObject*> OverrideableProxies;
121   Если (ProxyManager)
123     Объявляет — const TArray<TObjectPtr<UAnimDetailsProxyBase>>& SelectedProxies = ProxyManager->GetExternalSelection();
124     Перебор — for(const TObjectPtr<UAnimDetailsProxyBase>& SelectedProxy : SelectedProxies)
126       Объявляет — const FRigControlElement* ControlElement = SelectedProxy->GetControlElement();
127       Если (!ControlElement || ControlElement->IsAnimationChannel())
129         Переходит к следующей итерации — continue;
131       Вызывает SelectedProxy->UpdateOverrideableProperties()
132       Вызывает OverrideableProxies.Add(SelectedProxy)
135   Вызывает WeakDetailsView.Pin()->SetObjects(OverrideableProxies)
```

<a id="sym-44735"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::ShouldDisplayProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 139 · function

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::ShouldDisplayProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 139–155

```
141 Объявляет — static const FLazyName CategoryName = TEXT("Category");
142 Объявляет — static const FString OverrideCategoryName = TEXT("Overrides");
143 Если (InPropertyAndParent.Property.GetMetaData(CategoryName) == OverrideCategoryName)
145   Возвращает true
147 Если (!InPropertyAndParent.ParentProperties.IsEmpty())
149   Если (InPropertyAndParent.ParentProperties.Last()->GetMetaData(CategoryName) == OverrideCategoryName)
151     Возвращает true
154 Возвращает false
```

<a id="sym-44736"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::IsReadOnlyProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 157 · function

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::IsReadOnlyProperty(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 157–167

```
160 Объявляет — static const FProperty* DisplayNameProperty = UAnimDetailsProxyBase::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAnimDetailsProxyBase, DisplayName));
161 Если (&InPropertyAndParent.Property == DisplayNameProperty)
163   Возвращает InPropertyAndParent.Objects.Num() > 1
166 Возвращает false
```

<a id="sym-44737"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnFinishedChangingOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 169 · function

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::OnFinishedChangingOverride(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 169–277

```
171 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
172 Если (!ensure(Property))
174   Завершает вызов без значения
176 Объявляет — FString PropertyPathString = Property->GetName();
178 Объявляет — TMap<FString, int32> PropertyNameStack;
179 Вызывает PropertyChangedEvent.GetArrayIndicesPerObject(0, PropertyNameStack)
180 Если (PropertyNameStack.Num() > 0)
182   Объявляет — TArray<FString> PropertyNames;
183   Вызывает PropertyNameStack.GetKeys(PropertyNames)
184   Цикл — for(int32 Index = 0; Index < PropertyNames.Num(); Index++)
186     Объявляет — const int32 ArrayIndex = PropertyNameStack.FindChecked(PropertyNames[Index]);
187     Если (ArrayIndex != INDEX_NONE)
189       Записывает в PropertyNames[Index] значение FString::Printf(TEXT("%s[%d]"), *PropertyNames[Index], ArrayIndex)
192   Вызывает Algo::Reverse(PropertyNames)
193   Записывает в PropertyPathString значение FString::Join(PropertyNames, TEXT("->"))
195 Вызывает MapPropertyFromProxyToControl(PropertyPathString)
197 Объявляет — TMap<TWeakObjectPtr<UControlRig>, TArray<FRigElementKey>> PreviousSelection;
198 Если (PropertyPathString.Contains(TEXT("DisplayName")))
200   Цикл — for(int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); Index++)
202     Если (const UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(PropertyChangedEvent.GetObjectBeingEdited(Index)))
204       Если (UControlRig* ControlRig = Proxy->GetControlRig())
206         Если (const URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
208           Вызывает PreviousSelection.Add(ControlRig, Hierarchy->GetSelectedKeys())
216 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("SAnimOverrideDetailsView", "EditOverrideValue", "Edit Override Value"));
217 Цикл — for(int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); Index++)
219   Если (const UAnimDetailsProxyBase* Proxy = Cast<UAnimDetailsProxyBase>(PropertyChangedEvent.GetObjectBeingEdited(Index)))
221     Если (UControlRig* ControlRig = Proxy->GetControlRig())
223       Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
225         Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(Proxy->GetControlElementKey()))
227           Если (const URigHierarchyController* Controller = Hierarchy->GetController())
230             Объявляет — FRigControlSettings Settings = ControlElement->Settings;
231             Объявляет — const FText DisplayNameText = Proxy->GetDisplayNameText();
232             Записывает в Settings.DisplayName значение DisplayNameText.IsEmpty() ? FName(NAME_None) : FName(*DisplayNameText.ToString())
233             Вызывает Proxy->Shape.Configure(Settings)
234             Операция — (void)Controller->SetControlSettings(ControlElement->GetKey(), Settings)
235             Вызывает Hierarchy->SetControlShapeTransform(ControlElement->GetKey(), Proxy->Shape.Transform)
237           Если (UControlRigOverrideAsset* DefaultOverrideAsset = GetOrCreateOverrideAsset(ControlRig))
239             Вызывает DefaultOverrideAsset->Modify()
240             Если (FControlRigOverrideValue* Override = DefaultOverrideAsset->Overrides.Find(PropertyPathString, ControlElement->GetFName()))
242               Операция — (void)Override->SetFromSubject(ControlElement, FRigControlElement::StaticStruct())
244             Иначе
246               Вызывает DefaultOverrideAsset->Overrides.FindOrAdd(FControlRigOverrideValue(PropertyPathString, FRigControlElement::StaticStruct(), ControlElement, ControlElement->GetFName()))
249             Вызывает DefaultOverrideAsset->BroadcastChanged()
257 Если (PropertyPathString.Contains(TEXT("DisplayName")))
260   Вызывает RefreshDetailsView()
261   Операция — (void)RequestRefreshDetailsDelegate.ExecuteIfBound()
264 Перебор — for(const TPair<TWeakObjectPtr<UControlRig>, TArray<FRigElementKey>>& Pair : PreviousSelection)
266   Если (UControlRig* ControlRig = Pair.Key.Get())
268     Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
270       Если (URigHierarchyController* Controller = Hierarchy->GetController())
272         Вызывает Controller->SetSelection(Pair.Value)
```

<a id="sym-44738"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::CanMergeObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 279 · function

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::CanMergeObjects(const UObject * InObjectA,const UObject * InObjectB) const
```

AST · строки 279–286

```
281 Если (InObjectA && InObjectB)
283   Возвращает InObjectA->IsA<UAnimDetailsProxyBase>() && InObjectB->IsA<UAnimDetailsProxyBase>()
285 Возвращает false
```

<a id="sym-44739"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::CanCreateWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 288 · function

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::CanCreateWidget(const FOverrideStatusSubject & InSubject) const
```

AST · строки 288–291

```
290 Возвращает InSubject.Contains<UAnimDetailsProxyBase>()
```

<a id="sym-44740"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::GetOverrideStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 293 · function

```
EOverrideWidgetStatus::Type UE::ControlRigEditor::SAnimOverrideDetailsView::GetOverrideStatus(const FOverrideStatusSubject & InSubject) const
```

AST · строки 293–332

```
295 Объявляет — FString PropertyPathString = InSubject.GetPropertyPathString();
296 Вызывает MapPropertyFromProxyToControl(PropertyPathString)
297 Возвращает InSubject.GetStatus<UAnimDetailsProxyBase>( [PropertyPathString](const FOverrideStatusObjectHandle<UAnimDetailsProxyBase>& InControlsProxy) -> TOptional<EOverrideWidgetStatus::Type> { const UControlRig* ControlRig = InControlsProxy->GetControlRig(); if(ControlRig == nullptr) { return {}; } for(int32 AssetIndex = 0; AssetIndex < ControlRig->NumOverrideAssets(); AssetIndex++) { const UControlRigOverrideAsset* Asset = ControlRig->GetOverrideAsset(AssetIndex); check(Asset); if(PropertyPathString.IsEmpty()) { if(Asset->Overrides.ContainsAnyPathForSubject(InControlsProxy->GetControlName())) { return EOverrideWidgetStatus::ChangedInside; } } else if(Asset->Overrides.Contains(PropertyPathString, InControlsProxy->GetControlName())) { return EOverrideWidgetStatus::ChangedHere; } else if(Asset->Overrides.ContainsChildPathOf(PropertyPathString, InControlsProxy->GetControlName())) { return EOverrideWidgetStatus::ChangedInside; } else if(Asset->Overrides.ContainsParentPathOf(PropertyPathString, InControlsProxy->GetControlName())) { return EOverrideWidgetStatus::ChangedOutside; } } return {}; } ).Get(EOverrideWidgetStatus::None)
```

<a id="sym-44741"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::GetOverrideStatus::__anon5b1de67b0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 299 · function

```
TOptional<EOverrideWidgetStatus::Type> UE::ControlRigEditor::SAnimOverrideDetailsView::GetOverrideStatus::__anon5b1de67b0102(const FOverrideStatusObjectHandle<UAnimDetailsProxyBase>& InControlsProxy)
```

Лямбда AST · строки 299–330

```
298 Захват лямбды — [PropertyPathString]
300 Объявляет — const UControlRig* ControlRig = InControlsProxy->GetControlRig();
301 Если (ControlRig == nullptr)
303   Возвращает {}
305 Цикл — for(int32 AssetIndex = 0; AssetIndex < ControlRig->NumOverrideAssets(); AssetIndex++)
307   Объявляет — const UControlRigOverrideAsset* Asset = ControlRig->GetOverrideAsset(AssetIndex);
308   Вызывает check(Asset)
309   Если (PropertyPathString.IsEmpty())
311     Если (Asset->Overrides.ContainsAnyPathForSubject(InControlsProxy->GetControlName()))
313       Возвращает EOverrideWidgetStatus::ChangedInside
316   Иначе
316     Если (Asset->Overrides.Contains(PropertyPathString, InControlsProxy->GetControlName()))
318       Возвращает EOverrideWidgetStatus::ChangedHere
320     Иначе
320       Если (Asset->Overrides.ContainsChildPathOf(PropertyPathString, InControlsProxy->GetControlName()))
322         Возвращает EOverrideWidgetStatus::ChangedInside
324       Иначе
324         Если (Asset->Overrides.ContainsParentPathOf(PropertyPathString, InControlsProxy->GetControlName()))
326           Возвращает EOverrideWidgetStatus::ChangedOutside
329 Возвращает {}
```

<a id="sym-44742"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnAddOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 334 · function

```
FReply UE::ControlRigEditor::SAnimOverrideDetailsView::OnAddOverride(const FOverrideStatusSubject & InSubject)
```

AST · строки 334–382

```
336 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("SAnimOverrideDetailsView", "AddOverride", "Add Override"));
338 Объявляет — FString PropertyPathString = InSubject.GetPropertyPathString();
339 Вызывает MapPropertyFromProxyToControl(PropertyPathString)
340 Объявляет — TArray<UControlRig*> AffectedControlRigs;
341 Объявляет — TArray<UControlRigOverrideAsset*> AffectedAssets;
342 Вызывает InSubject.ForEach<UAnimDetailsProxyBase>( [InSubject, PropertyPathString, &AffectedAssets, &AffectedControlRigs](const FOverrideStatusObjectHandle<UAnimDetailsProxyBase>& InControlsProxy) { if(InSubject.HasPropertyPath()) { UControlRig* ControlRig = InControlsProxy->GetControlRig(); if(ControlRig == nullptr) { return; } if(const FRigControlElement* ControlElement = ControlRig->FindControl(InControlsProxy->GetControlName())) { if(UControlRigOverrideAsset* DefaultOverrideAsset = GetOrCreateOverrideAsset(ControlRig)) { const FControlRigOverrideValue Value(PropertyPathString, FRigControlElement::StaticStruct(), ControlElement, ControlElement->GetFName()); if(Value.IsValid()) { DefaultOverrideAsset->Modify(); DefaultOverrideAsset->Overrides.Add(Value); AffectedControlRigs.AddUnique(ControlRig); AffectedAssets.AddUnique(DefaultOverrideAsset); } } } } } )
369 Перебор — for(UControlRig* AffectedControlRig : AffectedControlRigs)
371   Вызывает AffectedControlRig->SetSuspendOverrideAssetChangedDelegate(true)
373 Перебор — for(UControlRigOverrideAsset* AffectedAsset : AffectedAssets)
375   Вызывает AffectedAsset->BroadcastChanged()
377 Перебор — for(UControlRig* AffectedControlRig : AffectedControlRigs)
379   Вызывает AffectedControlRig->SetSuspendOverrideAssetChangedDelegate(false)
381 Возвращает FReply::Handled()
```

<a id="sym-44743"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnAddOverride::__anon5b1de67b0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 344 · function

```
UE::ControlRigEditor::SAnimOverrideDetailsView::OnAddOverride::__anon5b1de67b0202(const FOverrideStatusObjectHandle<UAnimDetailsProxyBase>& InControlsProxy)
```

Лямбда AST · строки 344–367

```
343 Захват лямбды — [InSubject, PropertyPathString, &AffectedAssets, &AffectedControlRigs]
345 Если (InSubject.HasPropertyPath())
347   Объявляет — UControlRig* ControlRig = InControlsProxy->GetControlRig();
348   Если (ControlRig == nullptr)
350     Завершает вызов без значения
352   Если (const FRigControlElement* ControlElement = ControlRig->FindControl(InControlsProxy->GetControlName()))
354     Если (UControlRigOverrideAsset* DefaultOverrideAsset = GetOrCreateOverrideAsset(ControlRig))
356       Объявляет — const FControlRigOverrideValue Value(PropertyPathString, FRigControlElement::StaticStruct(), ControlElement, ControlElement->GetFName());
357       Если (Value.IsValid())
359         Вызывает DefaultOverrideAsset->Modify()
360         Вызывает DefaultOverrideAsset->Overrides.Add(Value)
361         Вызывает AffectedControlRigs.AddUnique(ControlRig)
362         Вызывает AffectedAssets.AddUnique(DefaultOverrideAsset)
```

<a id="sym-44744"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnClearOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 384 · function

```
FReply UE::ControlRigEditor::SAnimOverrideDetailsView::OnClearOverride(const FOverrideStatusSubject & InSubject)
```

AST · строки 384–418

```
386 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("SAnimOverrideDetailsView", "ClearOverride", "Clear Override"));
388 Объявляет — FString PropertyPathString = InSubject.GetPropertyPathString();
389 Вызывает MapPropertyFromProxyToControl(PropertyPathString)
390 Объявляет — TArray<UControlRigOverrideAsset*> AffectedAssets;
391 Вызывает InSubject.ForEach<UAnimDetailsProxyBase>( [InSubject, PropertyPathString, &AffectedAssets](const FOverrideStatusObjectHandle<UAnimDetailsProxyBase>& InControlsProxy) { if(InSubject.HasPropertyPath()) { UControlRig* ControlRig = InControlsProxy->GetControlRig(); if(ControlRig == nullptr) { return; } if(UControlRigOverrideAsset* OverrideAsset = GetOrCreateOverrideAsset(ControlRig)) { if(OverrideAsset->Overrides.Contains(PropertyPathString, InControlsProxy->GetControlName())) { OverrideAsset->Modify(); OverrideAsset->Overrides.Remove(PropertyPathString, InControlsProxy->GetControlName()); AffectedAssets.AddUnique(OverrideAsset); } } } } )
413 Перебор — for(UControlRigOverrideAsset* AffectedAsset : AffectedAssets)
415   Вызывает AffectedAsset->BroadcastChanged()
417 Возвращает FReply::Handled()
```

<a id="sym-44745"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnClearOverride::__anon5b1de67b0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 393 · function

```
UE::ControlRigEditor::SAnimOverrideDetailsView::OnClearOverride::__anon5b1de67b0302(const FOverrideStatusObjectHandle<UAnimDetailsProxyBase>& InControlsProxy)
```

Лямбда AST · строки 393–411

```
392 Захват лямбды — [InSubject, PropertyPathString, &AffectedAssets]
394 Если (InSubject.HasPropertyPath())
396   Объявляет — UControlRig* ControlRig = InControlsProxy->GetControlRig();
397   Если (ControlRig == nullptr)
399     Завершает вызов без значения
401   Если (UControlRigOverrideAsset* OverrideAsset = GetOrCreateOverrideAsset(ControlRig))
403     Если (OverrideAsset->Overrides.Contains(PropertyPathString, InControlsProxy->GetControlName()))
405       Вызывает OverrideAsset->Modify()
406       Вызывает OverrideAsset->Overrides.Remove(PropertyPathString, InControlsProxy->GetControlName())
407       Вызывает AffectedAssets.AddUnique(OverrideAsset)
```

<a id="sym-44746"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::MapPropertyFromProxyToControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 420 · function

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::MapPropertyFromProxyToControl(FString & InOutPropertyPath) const
```

AST · строки 420–436

```
422 Если (const FString* MappedPath = ProxyPropertyToControl.Find(InOutPropertyPath))
424   Записывает в InOutPropertyPath значение *MappedPath
426 Иначе
428   Перебор — for(const TPair<FString,FString>& Pair : ProxyPropertyToControl)
430     Если (InOutPropertyPath.StartsWith(Pair.Key))
432       Вызывает InOutPropertyPath.ReplaceInline(*Pair.Key, *Pair.Value)
```

<a id="sym-44747"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::GetOrCreateOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 438 · function

```
UControlRigOverrideAsset * UE::ControlRigEditor::SAnimOverrideDetailsView::GetOrCreateOverrideAsset(UControlRig * InControlRig)
```

AST · строки 438–474

```
440 Вызывает check(InControlRig)
441 Если (!CVarControlRigEnableOverrides.GetValueOnAnyThread())
443   Возвращает nullptr
446 Если (InControlRig->NumOverrideAssets() == 0)
448   Если (UControlRigOverrideAsset* OverrideAsset = UControlRigOverrideAsset::CreateOverrideAssetInDeveloperFolder(InControlRig))
450     Вызывает OverrideAsset->Overrides.SetUsesKeyForSubject(false)
451     Вызывает InControlRig->LinkOverrideAsset(OverrideAsset)
452     Объявляет — const FSoftObjectPath SoftObjectPath(OverrideAsset->GetOutermost());
453     Объявляет — static const FString Message = TEXT("An override asset has been created.");
454     Объявляет — FNotificationInfo Info(FText::FromString(Message));
455     Записывает в Info.bUseSuccessFailIcons значение true
456     Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Info"))
457     Записывает в Info.bFireAndForget значение true
458     Записывает в Info.bUseThrobber значение true
459     Записывает в Info.FadeOutDuration значение 8.0f
460     Записывает в Info.ExpireDuration значение Info.FadeOutDuration
461     Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([SoftObjectPath] { // Select the cloud in Content Browser when the hyperlink is clicked TArray<FAssetData> AssetData; AssetData.Add(FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get().GetAssetByObjectPath(SoftObjectPath.GetWithoutSubPath())); FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(AssetData); })
467     Записывает в Info.HyperlinkText значение FText::FromString(FPaths::GetBaseFilename(SoftObjectPath.ToString()))
469     Объявляет — TSharedPtr<SNotificationItem> NotificationPtr = FSlateNotificationManager::Get().AddNotification(Info);
470     Вызывает NotificationPtr->SetCompletionState(SNotificationItem::CS_Fail)
473 Возвращает InControlRig->GetLastOverrideAsset()
```

<a id="sym-44748"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::GetOrCreateOverrideAsset::__anon5b1de67b0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.cpp, строка 461 · function

```
UE::ControlRigEditor::SAnimOverrideDetailsView::GetOrCreateOverrideAsset::__anon5b1de67b0402
```

Лямбда AST · строки 461–466

```
461 Захват лямбды — [SoftObjectPath]
463 Объявляет — TArray<FAssetData> AssetData;
464 Вызывает AssetData.Add(FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get().GetAssetByObjectPath(SoftObjectPath.GetWithoutSubPath()))
465 Вызывает FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().SyncBrowserToAssets(AssetData)
```

<a id="sym-44749"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::SLATE_DECLARE_WIDGET

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 21 · function

```
UE::ControlRigEditor::SAnimOverrideDetailsView::SLATE_DECLARE_WIDGET(SAnimOverrideDetailsView,SCompoundWidget)
```

Границы Ctags · строки 21–24

```
24 Пустое тело функции.
```

<a id="sym-44750"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 25 · prototype

```
UE::ControlRigEditor::SAnimOverrideDetailsView::SLATE_EVENT(FSimpleDelegate,OnRequestRefreshDetails)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-44751"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::RefreshDetailsView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 34 · prototype

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-0045.md#sym-44734)

Комментарий исходника

```
Refreshes the details view
```

<a id="sym-44752"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::ShouldDisplayProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 37 · prototype

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::ShouldDisplayProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44735)

Комментарий исходника

```
Returns ture if the property should be displayed
```

<a id="sym-44753"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::IsReadOnlyProperty

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 40 · prototype

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::IsReadOnlyProperty(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44736)

Комментарий исходника

```
Returns ture if the property is ready-only
```

<a id="sym-44754"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnFinishedChangingOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 43 · prototype

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::OnFinishedChangingOverride(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44737)

Комментарий исходника

```
Called when editing a property in the override details panel has finished
```

<a id="sym-44755"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::CanMergeObjects

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 46 · prototype

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::CanMergeObjects(const UObject * InObjectA,const UObject * InObjectB) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44738)

Комментарий исходника

```
Returns true if two objects can be merged for display on the details panel
```

<a id="sym-44756"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::CanCreateWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 49 · prototype

```
bool UE::ControlRigEditor::SAnimOverrideDetailsView::CanCreateWidget(const FOverrideStatusSubject & InSubject) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44739)

Комментарий исходника

```
Returns true if we can create the override widget for a given subject
```

<a id="sym-44757"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::GetOverrideStatus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 52 · prototype

```
EOverrideWidgetStatus::Type UE::ControlRigEditor::SAnimOverrideDetailsView::GetOverrideStatus(const FOverrideStatusSubject & InSubject) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44740)

Комментарий исходника

```
Returns the override status for a given subject
```

<a id="sym-44758"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnAddOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 55 · prototype

```
FReply UE::ControlRigEditor::SAnimOverrideDetailsView::OnAddOverride(const FOverrideStatusSubject & InSubject)
```

[Разбор связанной реализации](symbols-0045.md#sym-44742)

Комментарий исходника

```
React to the user interface request to add an override on a given subject
```

<a id="sym-44759"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::OnClearOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 58 · prototype

```
FReply UE::ControlRigEditor::SAnimOverrideDetailsView::OnClearOverride(const FOverrideStatusSubject & InSubject)
```

[Разбор связанной реализации](symbols-0045.md#sym-44744)

Комментарий исходника

```
React to the user interface request to clear all overrides on a given subject
```

<a id="sym-44760"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::MapPropertyFromProxyToControl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 61 · prototype

```
void UE::ControlRigEditor::SAnimOverrideDetailsView::MapPropertyFromProxyToControl(FString & InOutPropertyPath) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44746)

Комментарий исходника

```
Updates a property path from what it is on the proxy to what it is on the control settings
```

<a id="sym-44761"></a>

## UE::ControlRigEditor::SAnimOverrideDetailsView::GetOrCreateOverrideAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Views/SAnimOverrideDetailsView.h, строка 64 · prototype

```
UControlRigOverrideAsset * UE::ControlRigEditor::SAnimOverrideDetailsView::GetOrCreateOverrideAsset(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0045.md#sym-44747)

Комментарий исходника

```
Returns the override asset for a given control rig to record changes to
```

<a id="sym-44762"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 19 · function

```
void UE::ControlRigEditor::SAnimDetailsOptions::Construct(const FArguments & InArgs)
```

AST · строки 19–42

```
21 Записывает в OnOptionsChangedDelegate значение InArgs._OnOptionsChanged
23 Операция — ChildSlot [ SNew(SComboButton) .HasDownArrow(false) .ContentPadding(0.0f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ MakeOptionsMenu() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-44763"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::MakeOptionsMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 44 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SAnimDetailsOptions::MakeOptionsMenu()
```

AST · строки 44–65

```
46 Объявляет — constexpr const TCHAR* AnimDetailsOptionsMenuName = TEXT("AnimDetails.Options");
48 Если (!UToolMenus::Get()->IsMenuRegistered(AnimDetailsOptionsMenuName))
50   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AnimDetailsOptionsMenuName);
52   Вызывает Menu->AddDynamicSection("PopulateAnimDetailsMenu", FNewToolMenuDelegate::CreateStatic(&SAnimDetailsOptions::PopulateMenu))
55 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
56 Объявляет — const TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
58 Объявляет — UAnimDetailsOptionsMenuContext* ContextObject = NewObject<UAnimDetailsOptionsMenuContext>();
59 Записывает в ContextObject->WeakAnimDetailsOptions значение SharedThis(this)
61 Объявляет — const FToolMenuContext MenuContext(CommandList, TSharedPtr<FExtender>(), ContextObject);
62 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->GenerateMenu(AnimDetailsOptionsMenuName, MenuContext);
64 Возвращает UToolMenus::Get()->GenerateWidget(AnimDetailsOptionsMenuName, MenuContext)
```

<a id="sym-44764"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::PopulateMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 67 · function

```
void UE::ControlRigEditor::SAnimDetailsOptions::PopulateMenu(UToolMenu * InMenu)
```

AST · строки 67–163

```
69 Объявляет — constexpr const TCHAR* AnimDetailsOptionsMenuName = TEXT("AnimDetails.Options");
71 Объявляет — UAnimDetailsOptionsMenuContext* ContextObject = InMenu ? InMenu->FindContext<UAnimDetailsOptionsMenuContext>() : nullptr;
72 Объявляет — SAnimDetailsOptions* This = ContextObject && ContextObject->WeakAnimDetailsOptions.IsValid() ? ContextObject->WeakAnimDetailsOptions.Pin().Get() : nullptr;
76 Если (!InMenu || !This)
79   Завершает вызов без значения
82 Объявляет — FToolMenuSection& OptionsSection = InMenu->AddSection("Options");
84 Объявляет — constexpr bool bIndent = false;
85 Объявляет — constexpr bool bSearchable = false;
86 Объявляет — constexpr bool bNoPadding = true;
90 Объявляет — const TSharedRef<SWidget> ExpandTransformPropertiesOptionWidget = SNew(SBox) .MinDesiredWidth(40.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .HAlign(HAlign_Right) .IsChecked(This, &SAnimDetailsOptions::GetExpandTransformPropertiesCheckState) .OnCheckStateChanged(This, &SAnimDetailsOptions::OnExpandTransformPropertiesCheckStateChanged) ];
102 Вызывает OptionsSection.AddEntry( FToolMenuEntry::InitWidget( "ExpandTransformPropertiesOptionWidget", ExpandTransformPropertiesOptionWidget, LOCTEXT("ExpandTransformPropertiesLabel", "Expand Transform Properties"), bIndent, bSearchable, bNoPadding, LOCTEXT("ExpandTransformPropertiesTooltip", "When checked, expands Location, Rotation, and Scale properties in anim details")) )
116 Объявляет — const TSharedRef<SWidget> NumFractionalDigitsOptionWidget = SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Justification(ETextJustify::Right) .MinDesiredWidth(40.f) .SelectAllTextWhenFocused(true) .Text(This, &SAnimDetailsOptions::GetNumFractionalDigitsText) .OnTextCommitted(This, &SAnimDetailsOptions::OnNumFractionalDigitsCommitted);
125 Вызывает OptionsSection.AddEntry( FToolMenuEntry::InitWidget( "NumFractionalDigitsOptionWidget", NumFractionalDigitsOptionWidget, LOCTEXT("NumFractionalDigitsLabel", "Num Fractional Digits"), bIndent, bSearchable, bNoPadding, LOCTEXT("NumFractionalDigitsTooltip", "Sets the displayed num fractional digits")) )
139 Объявляет — const TSharedRef<SWidget> LMBSelectsRangeOptionWidget = SNew(SBox) .MinDesiredWidth(40.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .HAlign(HAlign_Right) .IsChecked(This, &SAnimDetailsOptions::GetLMBSelectsRangeCheckState) .OnCheckStateChanged(This, &SAnimDetailsOptions::OnLMBSelectsRangeCheckStateChanged) ];
151 Вызывает OptionsSection.AddEntry( FToolMenuEntry::InitWidget( "LMBSelectsRangeOptionWidget", LMBSelectsRangeOptionWidget, LOCTEXT("LMBSelectsRangeLabel", "LMB selects range"), bIndent, bSearchable, bNoPadding, LOCTEXT("LMBSelectsRangeTooltip", "When checked, selects a range when the left mouse button is down")) )
```

<a id="sym-44765"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::GetExpandTransformPropertiesCheckState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 165 · function

```
ECheckBoxState UE::ControlRigEditor::SAnimDetailsOptions::GetExpandTransformPropertiesCheckState() const
```

AST · строки 165–169

```
167 Возвращает GetDefault<UAnimDetailsSettings>()->bExpandTransformProperties ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-44766"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::OnExpandTransformPropertiesCheckStateChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 171 · function

```
void UE::ControlRigEditor::SAnimDetailsOptions::OnExpandTransformPropertiesCheckStateChanged(const ECheckBoxState InCheckBoxState)
```

AST · строки 171–178

```
173 Объявляет — UAnimDetailsSettings* const Settings = GetMutableDefault<UAnimDetailsSettings>();
174 Записывает в Settings->bExpandTransformProperties значение InCheckBoxState == ECheckBoxState::Checked
175 Вызывает Settings->SaveConfig()
177 Вызывает OnOptionsChangedDelegate.ExecuteIfBound()
```

<a id="sym-44767"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::GetNumFractionalDigitsText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 180 · function

```
FText UE::ControlRigEditor::SAnimDetailsOptions::GetNumFractionalDigitsText() const
```

AST · строки 180–184

```
182 Объявляет — const int32 NumFractionalDigits = GetDefault<UAnimDetailsSettings>()->NumFractionalDigits;
183 Возвращает FText::FromString(FString::FromInt(NumFractionalDigits))
```

<a id="sym-44768"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::OnNumFractionalDigitsCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 186 · function

```
void UE::ControlRigEditor::SAnimDetailsOptions::OnNumFractionalDigitsCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 186–198

```
188 Объявляет — uint8 Value = 0.f;
189 Если (LexTryParseString(Value, *NewText.ToString()))
191   Объявляет — UAnimDetailsSettings* Settings = GetMutableDefault<UAnimDetailsSettings>();
192   Записывает в Settings->NumFractionalDigits значение Value
194   Вызывает Settings->SaveConfig()
196   Вызывает OnOptionsChangedDelegate.ExecuteIfBound()
```

<a id="sym-44769"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::GetLMBSelectsRangeCheckState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 200 · function

```
ECheckBoxState UE::ControlRigEditor::SAnimDetailsOptions::GetLMBSelectsRangeCheckState() const
```

AST · строки 200–205

```
202 Возвращает GetDefault<UAnimDetailsSettings>()->bLMBSelectsRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-44770"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::OnLMBSelectsRangeCheckStateChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.cpp, строка 207 · function

```
void UE::ControlRigEditor::SAnimDetailsOptions::OnLMBSelectsRangeCheckStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 207–215

```
209 Объявляет — UAnimDetailsSettings* Settings = GetMutableDefault<UAnimDetailsSettings>();
210 Записывает в Settings->bLMBSelectsRange значение CheckBoxState == ECheckBoxState::Checked ? true : false
212 Вызывает Settings->SaveConfig()
214 Вызывает OnOptionsChangedDelegate.ExecuteIfBound()
```

<a id="sym-44771"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 16 · function

```
UE::ControlRigEditor::SAnimDetailsOptions::SLATE_BEGIN_ARGS(SAnimDetailsOptions)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-44772"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 20 · prototype

```
UE::ControlRigEditor::SAnimDetailsOptions::SLATE_EVENT(FSimpleDelegate,OnOptionsChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Event raised when options changed
```

<a id="sym-44773"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::MakeOptionsMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::ControlRigEditor::SAnimDetailsOptions::MakeOptionsMenu()
```

[Разбор связанной реализации](symbols-0045.md#sym-44763)

Комментарий исходника

```
Creates the options menu
```

<a id="sym-44774"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::PopulateMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 32 · prototype

```
void UE::ControlRigEditor::SAnimDetailsOptions::PopulateMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0045.md#sym-44764)

Комментарий исходника

```
Populates the menu
```

<a id="sym-44775"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::GetExpandTransformPropertiesCheckState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 35 · prototype

```
ECheckBoxState UE::ControlRigEditor::SAnimDetailsOptions::GetExpandTransformPropertiesCheckState() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44765)

Комментарий исходника

```
Returns the check box state for the expand transform properties option
```

<a id="sym-44776"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::OnExpandTransformPropertiesCheckStateChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 38 · prototype

```
void UE::ControlRigEditor::SAnimDetailsOptions::OnExpandTransformPropertiesCheckStateChanged(const ECheckBoxState InCheckBoxState)
```

[Разбор связанной реализации](symbols-0045.md#sym-44766)

Комментарий исходника

```
Called when the check state for the expand transform properties option changed
```

<a id="sym-44777"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::GetNumFractionalDigitsText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 41 · prototype

```
FText UE::ControlRigEditor::SAnimDetailsOptions::GetNumFractionalDigitsText() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44767)

Комментарий исходника

```
Returns text for the num fractional digits option
```

<a id="sym-44778"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::OnNumFractionalDigitsCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 44 · prototype

```
void UE::ControlRigEditor::SAnimDetailsOptions::OnNumFractionalDigitsCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0045.md#sym-44768)

Комментарий исходника

```
Called when num fractional digits were committed
```

<a id="sym-44779"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::GetLMBSelectsRangeCheckState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 47 · prototype

```
ECheckBoxState UE::ControlRigEditor::SAnimDetailsOptions::GetLMBSelectsRangeCheckState() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44769)

Комментарий исходника

```
Returns the check box state for the LMB selects range option
```

<a id="sym-44780"></a>

## UE::ControlRigEditor::SAnimDetailsOptions::OnLMBSelectsRangeCheckStateChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsOptions.h, строка 50 · prototype

```
void UE::ControlRigEditor::SAnimDetailsOptions::OnLMBSelectsRangeCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0045.md#sym-44770)

Комментарий исходника

```
Called when the check state for the LMB selects range option changed
```

<a id="sym-44781"></a>

## UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::LMBDownScopeInteractiveSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 36 · function

```
void UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::LMBDownScopeInteractiveSelection(const TSharedRef<SWidget> & InstigatorWidget)
```

AST · строки 36–50

```
38 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
39 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
41 Объявляет — const bool bLMBDown = FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton);
43 Если (ProxyManager && ensureMsgf(bLMBDown, TEXT("Trying to create an interactive selection, but LMB is not pressed. This is not supported.")))
46   Записывает в Instance значение MakeUnique<FAnimDetailsInteractiveSelection>()
48   Вызывает FCoreDelegates::OnEndFrame.AddRaw(Instance.Get(), &FAnimDetailsInteractiveSelection::TickInteractiveSelection)
```

<a id="sym-44782"></a>

## UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::IsChangingSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 53 · function

```
bool UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::IsChangingSelection()
```

Возвращает результат Instance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Instance.IsValid()
```

<a id="sym-44783"></a>

## UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::TickInteractiveSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 60 · function

```
void UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::TickInteractiveSelection()
```

AST · строки 60–67

```
63 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
65   Вызывает EndInteractiveSelection()
```

<a id="sym-44784"></a>

## UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::EndInteractiveSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 70 · function

```
void UE::ControlRigEditor::Private::FAnimDetailsInteractiveSelection::EndInteractiveSelection()
```

AST · строки 70–78

```
72 Если (Instance.IsValid())
74   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(Instance.Get())
76   Вызывает Instance.Reset()
```

<a id="sym-44785"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 87 · function

```
void UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct(const FArguments & InArgs,UAnimDetailsProxyManager & InProxyManager,const TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 87–164

```
92 Вызывает SetCanTick(true)
94 Записывает в WeakProxyManager значение &InProxyManager
95 Записывает в PropertyName значение PropertyHandle->GetProperty()->GetFName()
97 Если (InArgs._NavigateToWidget.IsValid())
99   Вызывает NavigableWidgetRegistrar.RegisterAsNavigator(InProxyManager, AsShared(), InArgs._NavigateToWidget.ToSharedRef())
102 Объявляет — TArray<UObject*> OuterObjects;
103 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
105 Вызывает Algo::Transform(OuterObjects, WeakProxies, [](UObject* OuterObject) { return CastChecked<UAnimDetailsProxyBase>(OuterObject); })
111 Записывает в bRequiresModifierKeys значение InArgs._RequiresModifierKeys
113 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor_Lambda([this]() { const UAnimDetailsProxyBase* AnyProxy = WeakProxies.IsEmpty() || !WeakProxies[0].IsValid() ? nullptr : WeakProxies[0].Get(); if (AnyProxy && IsSelected(AnyProxy)) { return FStyleColors::Select; } else { return FStyleColors::Transparent; } }) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ InArgs._Content.Widget ] ] ] + SOverlay::Slot() [ SNew(SBorder) .Visibility_Lambda([this]() { if (bRequiresModifierKeys) { const bool bModifierKeyDown = FSlateApplication::Get().GetModifierKeys().IsControlDown() || FSlateApplication::Get().GetModifierKeys().IsShiftDown(); return bModifierKeyDown ? EVisibility::Visible : EVisibility::Collapsed; } else { return EVisibility::Visible; } }) .OnMouseButtonDown(this, &SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown) .BorderImage(FAppStyle::GetBrush("NoBorder")) ] ]
```

<a id="sym-44786"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct::__anon4974ab320102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 107 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct::__anon4974ab320102(UObject* OuterObject)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает CastChecked<UAnimDetailsProxyBase>(OuterObject)
```

<a id="sym-44787"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct::__anon4974ab320202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 122 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct::__anon4974ab320202()
```

Лямбда AST · строки 122–132

```
121 Захват лямбды — [this]
123 Объявляет — const UAnimDetailsProxyBase* AnyProxy = WeakProxies.IsEmpty() || !WeakProxies[0].IsValid() ? nullptr : WeakProxies[0].Get();
124 Если (AnyProxy && IsSelected(AnyProxy))
126   Возвращает FStyleColors::Select
128 Иначе
130   Возвращает FStyleColors::Transparent
```

<a id="sym-44788"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct::__anon4974ab320302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 149 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::Construct::__anon4974ab320302()
```

Лямбда AST · строки 149–159

```
148 Захват лямбды — [this]
150 Если (bRequiresModifierKeys)
152   Объявляет — const bool bModifierKeyDown = FSlateApplication::Get().GetModifierKeys().IsControlDown() || FSlateApplication::Get().GetModifierKeys().IsShiftDown();
153   Возвращает bModifierKeyDown ? EVisibility::Visible : EVisibility::Collapsed
155 Иначе
157   Возвращает EVisibility::Visible
```

<a id="sym-44789"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnMouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 166 · function

```
void UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 166–190

```
168 Объявляет — using namespace UE::ControlRigEditor::Private;
171 Объявляет — const UAnimDetailsSettings* Settings = GetDefault<UAnimDetailsSettings>();
172 Если (!Settings || !Settings->bLMBSelectsRange || !FAnimDetailsInteractiveSelection::IsChangingSelection())
174   Завершает вызов без значения
177 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
178 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
179 Объявляет — UAnimDetailsSelection* Selection = ProxyManager ? ProxyManager->GetAnimDetailsSelection() : nullptr;
180 Если (!EditMode || !ProxyManager || !Selection)
182   Завершает вызов без значения
185 Объявляет — const TArray<UAnimDetailsProxyBase*> Proxies = MakeProxyArray();
186 Если (!Proxies.IsEmpty() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
188   Вызывает Selection->SelectPropertyInProxies(Proxies, PropertyName, EAnimDetailsSelectionType::SelectRange)
```

<a id="sym-44790"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 192 · function

```
FReply UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 192–216

```
194 Объявляет — using namespace UE::ControlRigEditor::Private;
196 Если (InKeyEvent.GetKey() == EKeys::Tab)
199   Объявляет — const TSharedPtr<SWidget> NavigateToWidget = WeakProxyManager.IsValid() ? WeakProxyManager->GetNavigableWidgetRegistry().GetNext(AsShared()) : nullptr;
203   Если (NavigateToWidget.IsValid())
205     Возвращает FReply::Handled().SetNavigation(NavigateToWidget.ToSharedRef(), ENavigationGenesis::Keyboard)
210 Если (FAnimDetailsInteractiveSelection::IsChangingSelection())
212   Возвращает FReply::Handled()
215 Возвращает FReply::Unhandled()
```

<a id="sym-44791"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 218 · function

```
FReply UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 218–271

```
220 Объявляет — using namespace UE::Sequencer;
221 Объявляет — using namespace UE::ControlRigEditor::Private;
223 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
224 Если (!EditMode)
226   Возвращает FReply::Handled()
229 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
231   Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode->GetAnimDetailsProxyManager();
232   Объявляет — UAnimDetailsSelection* Selection = ProxyManager ? ProxyManager->GetAnimDetailsSelection() : nullptr;
233   Объявляет — const TSharedPtr<ISequencer> ISequencer = ProxyManager ? ProxyManager->GetSequencer() : nullptr;
234   Если (!ProxyManager || !Selection || !ISequencer)
236     Возвращает FReply::Handled()
239   Объявляет — TArray<UAnimDetailsProxyBase*> Proxies;
240   Вызывает Algo::TransformIf(WeakProxies, Proxies, [](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid(); }, [](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.Get(); })
250   Объявляет — const bool bIsShiftDown = MouseEvent.GetModifierKeys().IsShiftDown();
251   Объявляет — const bool bIsCtrlDown = MouseEvent.GetModifierKeys().IsControlDown();
253   Объявляет — const EAnimDetailsSelectionType SelectionType = bIsShiftDown ? EAnimDetailsSelectionType::SelectRange : (bIsCtrlDown ? EAnimDetailsSelectionType::Toggle : EAnimDetailsSelectionType::Select);
259   Объявляет — const bool bClearSelection = SelectionType == EAnimDetailsSelectionType::Select && Selection->GetNumSelectedProperties() > 0;
260   Если (bClearSelection)
262     Вызывает Selection->ClearSelection()
265   Вызывает FAnimDetailsInteractiveSelection::LMBDownScopeInteractiveSelection(AsShared())
266   Вызывает Selection->SelectPropertyInProxies(Proxies, PropertyName, SelectionType)
270 Возвращает FReply::Handled()
```

<a id="sym-44792"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown::__anon4974ab320402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 242 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown::__anon4974ab320402(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — []
243 Возвращает WeakProxy.IsValid()
```

<a id="sym-44793"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown::__anon4974ab320502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 246 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown::__anon4974ab320502(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — []
247 Возвращает WeakProxy.Get()
```

<a id="sym-44794"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::IsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 273 · function

```
bool UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::IsSelected(const UAnimDetailsProxyBase * Proxy) const
```

AST · строки 273–280

```
275 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
276 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
277 Объявляет — UAnimDetailsSelection* Selection = ProxyManager ? ProxyManager->GetAnimDetailsSelection() : nullptr;
279 Возвращает Selection ? Selection->IsPropertySelected(Proxy, PropertyName) : false
```

<a id="sym-44795"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 282 · function

```
const TArray<UAnimDetailsProxyBase * > UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray() const
```

AST · строки 282–296

```
284 Объявляет — TArray<UAnimDetailsProxyBase*> Proxies;
285 Вызывает Algo::TransformIf(WeakProxies, Proxies, [](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.IsValid(); }, [](const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy) { return WeakProxy.Get(); })
295 Возвращает Proxies
```

<a id="sym-44796"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray::__anon4974ab320602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 287 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray::__anon4974ab320602(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — []
288 Возвращает WeakProxy.IsValid()
```

<a id="sym-44797"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray::__anon4974ab320702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.cpp, строка 291 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray::__anon4974ab320702(const TWeakObjectPtr<UAnimDetailsProxyBase>& WeakProxy)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — []
292 Возвращает WeakProxy.Get()
```

<a id="sym-44798"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 21 · function

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::SLATE_BEGIN_ARGS(SAnimDetailsPropertySelectionBorder)
```

AST · строки 21–23

```
22 Инициализирует — : _RequiresModifierKeys(false)
23 Пустое тело функции.
```

<a id="sym-44799"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::SLATE_DEFAULT_SLOT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 26 · prototype

```
UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
The content that can be selected
```

<a id="sym-44800"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnMouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 50 · prototype

```
void UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44789)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-44801"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 51 · function

```
bool UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-44802"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 52 · prototype

```
FReply UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44790)

<a id="sym-44803"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 57 · prototype

```
FReply UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::OnBorderMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44791)

Комментарий исходника

```
Called when the border receives a mouse button down event
```

<a id="sym-44804"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::IsSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 60 · prototype

```
bool UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::IsSelected(const UAnimDetailsProxyBase * Proxy) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44794)

Комментарий исходника

```
Tests if the specified proxy is selected
```

<a id="sym-44805"></a>

## UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsPropertySelectionBorder.h, строка 63 · prototype

```
const TArray<UAnimDetailsProxyBase * > UE::ControlRigEditor::SAnimDetailsPropertySelectionBorder::MakeProxyArray() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44795)

Комментарий исходника

```
Convenience function to create an array of proxy object ptrs
```

<a id="sym-44806"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.cpp, строка 10 · function

```
void UE::ControlRigEditor::SAnimDetailsSearchBox::Construct(const FArguments & InArgs)
```

AST · строки 10–23

```
12 Записывает в OnSearchTextChangedDelegate значение InArgs._OnSearchTextChanged
14 Операция — ChildSlot [ SNew(SSearchBox) .OnTextChanged(this, &SAnimDetailsSearchBox::OnSearchTextChanged) .OnTextCommitted(this, &SAnimDetailsSearchBox::OnSearchTextCommitted) ]
22 Вызывает OnSearchTextCommitted(FText::GetEmpty(), ETextCommit::Default)
```

<a id="sym-44807"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.cpp, строка 25 · function

```
void UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextChanged(const FText & NewText)
```

AST · строки 25–30

```
27 Записывает в SearchText значение NewText
29 Вызывает OnSearchTextChangedDelegate.ExecuteIfBound()
```

<a id="sym-44808"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.cpp, строка 32 · function

```
void UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 32–37

```
34 Записывает в SearchText значение NewText
36 Вызывает OnSearchTextChangedDelegate.ExecuteIfBound()
```

<a id="sym-44809"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.h, строка 14 · function

```
UE::ControlRigEditor::SAnimDetailsSearchBox::SLATE_BEGIN_ARGS(SAnimDetailsSearchBox)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-44810"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.h, строка 18 · prototype

```
UE::ControlRigEditor::SAnimDetailsSearchBox::SLATE_EVENT(FSimpleDelegate,OnSearchTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Event raised when the search text changed
```

<a id="sym-44811"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::GetSearchText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.h, строка 26 · function

```
const FText & UE::ControlRigEditor::SAnimDetailsSearchBox::GetSearchText() const
```

Границы Ctags · строки 26–26

```
26 Возвращает SearchText
```

<a id="sym-44812"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.h, строка 30 · prototype

```
void UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0045.md#sym-44807)

Комментарий исходника

```
Called when the search text changed
```

<a id="sym-44813"></a>

## UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsSearchBox.h, строка 33 · prototype

```
void UE::ControlRigEditor::SAnimDetailsSearchBox::OnSearchTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0045.md#sym-44808)

Комментарий исходника

```
Called when the search text was committed
```

<a id="sym-44814"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::~SAnimDetailsValueBoolean

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.cpp, строка 16 · function

```
UE::ControlRigEditor::SAnimDetailsValueBoolean::~SAnimDetailsValueBoolean()
```

AST · строки 16–19

```
18 Вызывает FAnimDetailsMultiEditUtil::Get().Leave(WeakPropertyHandle)
```

<a id="sym-44815"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.cpp, строка 21 · function

```
void UE::ControlRigEditor::SAnimDetailsValueBoolean::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 21–50

```
23 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
24 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
25 Если (!ProxyManager)
27   Завершает вызов без значения
30 Записывает в WeakProxyManager значение ProxyManager
31 Записывает в WeakPropertyHandle значение InPropertyHandle
33 Записывает в CheckBox значение SNew(SCheckBox) .Type(ESlateCheckBoxType::CheckBox) .IsChecked(this, &SAnimDetailsValueBoolean::GetCheckState) .OnCheckStateChanged(this, &SAnimDetailsValueBoolean::OnCheckStateChanged)
38 Операция — ChildSlot [ SAssignNew(SelectionBorder, SAnimDetailsPropertySelectionBorder, *ProxyManager, InPropertyHandle) .RequiresModifierKeys(true) [ CheckBox.ToSharedRef() ] ]
47 Вызывает NavigableWidgetRegistrar.RegisterAsNavigable(*ProxyManager, AsShared(), CheckBox.ToSharedRef())
49 Вызывает FAnimDetailsMultiEditUtil::Get().Join(ProxyManager, InPropertyHandle)
```

<a id="sym-44816"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::OnNavigation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.cpp, строка 52 · function

```
FNavigationReply UE::ControlRigEditor::SAnimDetailsValueBoolean::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 52–78

```
54 Если (InNavigationEvent.GetNavigationType() != EUINavigation::Next)
56   Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
58 Иначе
60   Возвращает FNavigationReply::Custom(FNavigationDelegate::CreateLambda([WeakThis = AsWeak(), this](EUINavigation UINaviagation) { if (!WeakThis.IsValid() || !WeakProxyManager.IsValid() || !CheckBox.IsValid()) { return SNullWidget::NullWidget; } const TSharedPtr<SWidget> NextWidget = WeakProxyManager->GetNavigableWidgetRegistry().GetNext(AsShared()); if (!NextWidget.IsValid()) { return SNullWidget::NullWidget; } return NextWidget.ToSharedRef(); }))
```

<a id="sym-44817"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::OnNavigation::__anon722d3cc60102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.cpp, строка 61 · function

```
UE::ControlRigEditor::SAnimDetailsValueBoolean::OnNavigation::__anon722d3cc60102(EUINavigation UINaviagation)
```

Лямбда AST · строки 61–76

```
60 Захват лямбды — [WeakThis = AsWeak(), this]
62 Если (!WeakThis.IsValid() || !WeakProxyManager.IsValid() || !CheckBox.IsValid())
66   Возвращает SNullWidget::NullWidget
69 Объявляет — const TSharedPtr<SWidget> NextWidget = WeakProxyManager->GetNavigableWidgetRegistry().GetNext(AsShared());
70 Если (!NextWidget.IsValid())
72   Возвращает SNullWidget::NullWidget
75 Возвращает NextWidget.ToSharedRef()
```

<a id="sym-44818"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::GetCheckState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.cpp, строка 80 · function

```
ECheckBoxState UE::ControlRigEditor::SAnimDetailsValueBoolean::GetCheckState() const
```

AST · строки 80–90

```
82 Объявляет — bool bChecked{};
83 Если (WeakPropertyHandle.IsValid() && WeakPropertyHandle.Pin()->GetValue(bChecked) == FPropertyAccess::Success)
86   Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
89 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-44819"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::OnCheckStateChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.cpp, строка 92 · function

```
void UE::ControlRigEditor::SAnimDetailsValueBoolean::OnCheckStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 92–99

```
94 Если (WeakProxyManager.IsValid() && WeakPropertyHandle.IsValid())
96   Объявляет — const bool bEnabled = CheckBoxState == ECheckBoxState::Checked;
97   Вызывает UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get().MultiEditSet(*WeakProxyManager.Get(), bEnabled, WeakPropertyHandle.Pin().ToSharedRef())
```

<a id="sym-44820"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.h, строка 20 · function

```
UE::ControlRigEditor::SAnimDetailsValueBoolean::SLATE_BEGIN_ARGS(SAnimDetailsValueBoolean)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-44821"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.h, строка 24 · prototype

```
UE::ControlRigEditor::SAnimDetailsValueBoolean::SLATE_ARGUMENT(FLinearColor,LabelColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The label color of the widget, only when displaying values
```

<a id="sym-44822"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.h, строка 37 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueBoolean::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44815)

Комментарий исходника

```
Constructs this widget

@param ProxyManager					The proxy manager that holds the displayed property
@param StructurePropertyHandle		PropertyHandle or the outer struct prooperty
@param PropertyHandle				The property that will be displayed
```

<a id="sym-44823"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::OnNavigation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.h, строка 41 · prototype

```
FNavigationReply UE::ControlRigEditor::SAnimDetailsValueBoolean::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44816)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-44824"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::GetCheckState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.h, строка 45 · prototype

```
ECheckBoxState UE::ControlRigEditor::SAnimDetailsValueBoolean::GetCheckState() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44818)

Комментарий исходника

```
Returns the current check box state
```

<a id="sym-44825"></a>

## UE::ControlRigEditor::SAnimDetailsValueBoolean::OnCheckStateChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueBoolean.h, строка 48 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueBoolean::OnCheckStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0045.md#sym-44819)

Комментарий исходника

```
Called when the check box state changed
```

<a id="sym-44826"></a>

## UE::ControlRigEditor::PropertyUtils::FAnimDetailsPropertyMetadata::FAnimDetailsPropertyMetadata

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 25 · prototype

```
UE::ControlRigEditor::PropertyUtils::FAnimDetailsPropertyMetadata::FAnimDetailsPropertyMetadata(const TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44827)

<a id="sym-44827"></a>

## UE::ControlRigEditor::PropertyUtils::FAnimDetailsPropertyMetadata::FAnimDetailsPropertyMetadata

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 40 · function

```
UE::ControlRigEditor::PropertyUtils::FAnimDetailsPropertyMetadata::FAnimDetailsPropertyMetadata(const TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 40–106

```
42 Объявляет — const FString& MetaUIMinString = PropertyHandle->GetMetaData(TEXT("UIMin"));
43 Объявляет — const FString& MetaUIMaxString = PropertyHandle->GetMetaData(TEXT("UIMax"));
44 Объявляет — const FString& SliderExponentString = PropertyHandle->GetMetaData(TEXT("SliderExponent"));
45 Объявляет — const FString& DeltaString = PropertyHandle->GetMetaData(TEXT("Delta"));
46 Объявляет — const FString& ShiftMultiplierString = PropertyHandle->GetMetaData(TEXT("ShiftMultiplier"));
47 Объявляет — const FString& CtrlMultiplierString = PropertyHandle->GetMetaData(TEXT("CtrlMultiplier"));
48 Объявляет — const FString& SupportDynamicSliderMaxValueString = PropertyHandle->GetMetaData(TEXT("SupportDynamicSliderMaxValue"));
49 Объявляет — const FString& SupportDynamicSliderMinValueString = PropertyHandle->GetMetaData(TEXT("SupportDynamicSliderMinValue"));
50 Объявляет — const FString& ClampMinString = PropertyHandle->GetMetaData(TEXT("ClampMin"));
51 Объявляет — const FString& ClampMaxString = PropertyHandle->GetMetaData(TEXT("ClampMax"));
54 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
55 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
57 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
58 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
60 Если (!ClampMinString.IsEmpty())
62   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *ClampMinString)
65 Если (!ClampMaxString.IsEmpty())
67   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *ClampMaxString)
70 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
71 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
72 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *UIMinString)
73 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *UIMaxString)
76 Если (SliderExponentString.Len())
78   Вызывает TTypeFromString<double>::FromString(SliderExponent, *SliderExponentString)
81 Если (DeltaString.Len())
83   Вызывает TTypeFromString<double>::FromString(Delta, *DeltaString)
86 Если (ShiftMultiplierString.Len())
88   Вызывает TTypeFromString<float>::FromString(ShiftMultiplier, *ShiftMultiplierString)
91 Если (CtrlMultiplierString.Len())
93   Вызывает TTypeFromString<float>::FromString(CtrlMultiplier, *CtrlMultiplierString)
96 Объявляет — const double ActualUIMin = FMath::Max(UIMin, ClampMin);
97 Объявляет — const double ActualUIMax = FMath::Min(UIMax, ClampMax);
99 Записывает в MinValue значение ClampMinString.Len() ? ClampMin : TOptional<NumericType>()
100 Записывает в MaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
101 Записывает в SliderMinValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
102 Записывает в SliderMaxValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
104 Записывает в SupportDynamicSliderMaxValue значение SupportDynamicSliderMaxValueString.Len() > 0 && SupportDynamicSliderMaxValueString.ToBool()
105 Записывает в SupportDynamicSliderMinValue значение SupportDynamicSliderMinValueString.Len() > 0 && SupportDynamicSliderMinValueString.ToBool()
```

<a id="sym-44828"></a>

## UE::ControlRigEditor::TAnimDetailsNumericTypeInterface::TAnimDetailsNumericTypeInterface

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 116 · function

```
UE::ControlRigEditor::TAnimDetailsNumericTypeInterface::TAnimDetailsNumericTypeInterface(const TSharedRef<SAnimDetailsValueNumeric<NumericType>> & InValueWidget)
```

AST · строки 116–118

```
117 Инициализирует — : WeakValueWidget(InValueWidget)
118 Пустое тело функции.
```

<a id="sym-44829"></a>

## UE::ControlRigEditor::TAnimDetailsNumericTypeInterface::FromString

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 121 · function

```
TOptional<NumericType> UE::ControlRigEditor::TAnimDetailsNumericTypeInterface::FromString(const FString & InString,const NumericType & InExistingValue)
```

AST · строки 121–130

```
123 Если (!WeakValueWidget.IsValid())
125   Возвращает TOptional<NumericType>()
127 Вызывает WeakValueWidget.Pin()->SetDisplayText(FText::FromString(InString))
129 Возвращает TDefaultNumericTypeInterface<NumericType>::FromString(InString, InExistingValue)
```

<a id="sym-44830"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::~SAnimDetailsValueNumeric

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 143 · function

```
UE::ControlRigEditor::SAnimDetailsValueNumeric::~SAnimDetailsValueNumeric()
```

AST · строки 143–146

```
145 Вызывает FAnimDetailsMultiEditUtil::Get().Leave(WeakPropertyHandle)
```

<a id="sym-44831"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::~SAnimDetailsValueNumeric

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 148 · prototype

```
UE::ControlRigEditor::SAnimDetailsValueNumeric::~SAnimDetailsValueNumeric()
```

[Разбор связанной реализации](symbols-0045.md#sym-44830)

<a id="sym-44832"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::~SAnimDetailsValueNumeric

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 149 · prototype

```
UE::ControlRigEditor::SAnimDetailsValueNumeric::~SAnimDetailsValueNumeric()
```

[Разбор связанной реализации](symbols-0045.md#sym-44830)

<a id="sym-44833"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 152 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 152–171

```
154 Объявляет — FControlRigEditMode* EditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
155 Объявляет — UAnimDetailsProxyManager* ProxyManager = EditMode ? EditMode->GetAnimDetailsProxyManager() : nullptr;
157 Записывает в WeakProxyManager значение ProxyManager
158 Записывает в WeakPropertyHandle значение InPropertyHandle
160 Записывает в Label значение InArgs._Label
161 Записывает в LabelVAlign значение InArgs._LabelVAlign
162 Записывает в LabelLocation значение InArgs._LabelLocation
163 Записывает в LabelPadding значение InArgs._LabelPadding
165 Записывает в TypeInterface значение MakeShared<TAnimDetailsNumericTypeInterface<NumericType>>(SharedThis(this))
167 Вызывает ForceRefresh()
170 Вызывает FAnimDetailsMultiEditUtil::Get().Join(ProxyManager, InPropertyHandle)
```

<a id="sym-44834"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 173 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44833)

<a id="sym-44835"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 174 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44833)

<a id="sym-44836"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::RequestRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 177 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::RequestRefresh()
```

AST · строки 177–183

```
179 Если (!RefreshTimerHandle.IsValid())
181   Записывает в RefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SAnimDetailsValueNumeric<NumericType>::ForceRefresh))
```

<a id="sym-44837"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 186 · function

```
FNavigationReply UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 186–212

```
188 Если (InNavigationEvent.GetNavigationType() != EUINavigation::Next)
190   Возвращает SCompoundWidget::OnNavigation(MyGeometry, InNavigationEvent)
192 Иначе
194   Возвращает FNavigationReply::Custom(FNavigationDelegate::CreateLambda([WeakThis = AsWeak(), this](EUINavigation UINaviagation) { if (!WeakThis.IsValid() || !WeakProxyManager.IsValid() || !SpinBox.IsValid()) { return SNullWidget::NullWidget; } const TSharedPtr<SWidget> NextWidget = WeakProxyManager->GetNavigableWidgetRegistry().GetNext(AsShared()); if (!NextWidget.IsValid()) { return SNullWidget::NullWidget; } return NextWidget.ToSharedRef(); }))
```

<a id="sym-44838"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation::__anon6696bbb90102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 195 · function

```
UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation::__anon6696bbb90102(EUINavigation UINaviagation)
```

Лямбда AST · строки 195–210

```
194 Захват лямбды — [WeakThis = AsWeak(), this]
196 Если (!WeakThis.IsValid() || !WeakProxyManager.IsValid() || !SpinBox.IsValid())
200   Возвращает SNullWidget::NullWidget
203 Объявляет — const TSharedPtr<SWidget> NextWidget = WeakProxyManager->GetNavigableWidgetRegistry().GetNext(AsShared());
204 Если (!NextWidget.IsValid())
206   Возвращает SNullWidget::NullWidget
209 Возвращает NextWidget.ToSharedRef()
```

<a id="sym-44839"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 214 · prototype

```
FNavigationReply UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44837)

<a id="sym-44840"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 215 · prototype

```
FNavigationReply UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44837)

<a id="sym-44841"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::ForceRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 218 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::ForceRefresh()
```

AST · строки 218–319

```
220 Вызывает RefreshTimerHandle.Invalidate()
222 Если (!WeakProxyManager.IsValid() || !WeakPropertyHandle.IsValid())
225   Операция — ChildSlot [ SNullWidget::NullWidget ]
230   Завершает вызов без значения
232 Объявляет — UAnimDetailsProxyManager* ProxyManager = WeakProxyManager.Get();
234 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin().ToSharedRef();
235 Объявляет — const PropertyUtils::FAnimDetailsPropertyMetadata<NumericType>& PropertyMetaData = PropertyUtils::FAnimDetailsPropertyMetadata<NumericType>(PropertyHandle);
237 Объявляет — const uint8 NumFractionalDigits = GetDefault<UAnimDetailsSettings>()->NumFractionalDigits;
239 Записывает в SpinBox значение SNew(SSpinBox<NumericType>) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Value(this, &SAnimDetailsValueNumeric<NumericType>::GetValue) .OnGetDisplayValue(this, &SAnimDetailsValueNumeric<NumericType>::OnGetDisplayValue) .OnEditEditableText(this, &SAnimDetailsValueNumeric<NumericType>::OnGetDisplayValue) .OnValueChanged(this, &SAnimDetailsValueNumeric<NumericType>::OnValueChanged) .OnValueCommitted(this, &SAnimDetailsValueNumeric<NumericType>::OnValueCommitted) .OnBeginSliderMovement(this, &SAnimDetailsValueNumeric<NumericType>::OnBeginSliderMovement) .OnEndSliderMovement(this, &SAnimDetailsValueNumeric<NumericType>::OnEndSliderMovement) .MinFractionalDigits(NumFractionalDigits) .MaxFractionalDigits(NumFractionalDigits) .SupportDynamicSliderMinValue(PropertyMetaData.SupportDynamicSliderMinValue) .SupportDynamicSliderMaxValue(PropertyMetaData.SupportDynamicSliderMaxValue) .MinValue(PropertyMetaData.MinValue) .MaxValue(PropertyMetaData.MaxValue) .MinSliderValue(PropertyMetaData.SliderMinValue) .MaxSliderValue(PropertyMetaData.SliderMaxValue) .ShiftMultiplier(PropertyMetaData.ShiftMultiplier) .CtrlMultiplier(PropertyMetaData.CtrlMultiplier) .SliderExponent(PropertyMetaData.SliderExponent) .Delta(PropertyMetaData.Delta) .LinearDeltaSensitivity(1) .ClearKeyboardFocusOnCommit(false) .TypeInterface(TypeInterface)
264 Вызывает NavigableWidgetRegistrar.RegisterAsNavigable(*ProxyManager, AsShared(), SpinBox.ToSharedRef())
266 Объявляет — const TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
268 Объявляет — const bool bHasLabel = Label.Widget != SNullWidget::NullWidget;
269 Если (bHasLabel && LabelLocation == ELabelLocation::Inside)
271   Операция — ContentBox->AddSlot() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SpinBox.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(LabelVAlign) .Padding(LabelPadding) [ Label.Widget ] ]
291 Иначе
291   Если (bHasLabel && LabelLocation == ELabelLocation::Outside)
293     Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(LabelVAlign) .Padding(LabelPadding) [ Label.Widget ]
302     Операция — ContentBox->AddSlot() [ SpinBox.ToSharedRef() ]
307   Иначе
309     Операция — ContentBox->AddSlot() [ SpinBox.ToSharedRef() ]
315 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-44842"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::SetDisplayText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 322 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::SetDisplayText(const FText & Text)
```

Выполняет присваивание DisplayText из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 322–325

```
324 Записывает в DisplayText значение Text
```

<a id="sym-44843"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 328 · function

```
NumericType UE::ControlRigEditor::SAnimDetailsValueNumeric::GetValue() const
```

AST · строки 328–359

```
330 Если (!WeakPropertyHandle.IsValid())
332   Возвращает NumericType()
334 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin().ToSharedRef();
336 Объявляет — NumericType Value;
337 Если (PropertyHandle->GetValue(Value) == FPropertyAccess::Success)
339   Возвращает Value
341 Иначе
341   Если (PropertyHandle->GetNumPerObjectValues() > 1)
346     Объявляет — FString FirstObjectValueString;
347     Вызывает WeakPropertyHandle.Pin()->GetPerObjectValue(0, FirstObjectValueString)
349     Если (!FirstObjectValueString.IsEmpty())
351       Объявляет — NumericType FirstObjectValue;
352       Вызывает TTypeFromString<NumericType>::FromString(FirstObjectValue, *FirstObjectValueString)
354       Возвращает FirstObjectValue
358 Возвращает NumericType()
```

<a id="sym-44844"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnGetDisplayValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 362 · function

```
TOptional<FText> UE::ControlRigEditor::SAnimDetailsValueNumeric::OnGetDisplayValue(NumericType SpinBoxValue)
```

AST · строки 362–408

```
364 Объявляет — NumericType Value;
365 Если (WeakPropertyHandle.IsValid() && WeakPropertyHandle.Pin()->GetValue(Value) == FPropertyAccess::Success)
369   Возвращает TOptional<FText>()
371 Иначе
373   Объявляет — NumericType InteractiveDelta{};
375   Если (std::is_floating_point_v<NumericType>)
377     Если (WeakPropertyHandle.IsValid() && FAnimDetailsMultiEditUtil::Get().GetInteractiveDelta(WeakPropertyHandle.Pin().ToSharedRef(), InteractiveDelta))
380       Объявляет — const uint8 NumFractionalDigits = GetDefault<UAnimDetailsSettings>()->NumFractionalDigits;
382       Объявляет — FNumberFormattingOptions Options;
383       Записывает в Options.MinimumFractionalDigits значение NumFractionalDigits
384       Записывает в Options.MaximumFractionalDigits значение NumFractionalDigits
386       Объявляет — const bool bGreaterZero = InteractiveDelta >= 0.0;
388       Возвращает bGreaterZero ? FText::Format(LOCTEXT("MultiEditAddToFloat", "Multiple Values: + {0}"), FText::AsNumber(InteractiveDelta, &Options)) : FText::Format(LOCTEXT("MultiEditSubstractFromFloat", "Multiple Values: - {0}"), FText::AsNumber(FMath::Abs(InteractiveDelta), &Options))
393   Иначе
393     Если (std::is_integral_v<NumericType>)
395       Если (WeakPropertyHandle.IsValid() && FAnimDetailsMultiEditUtil::Get().GetInteractiveDelta(WeakPropertyHandle.Pin().ToSharedRef(), InteractiveDelta))
398         Объявляет — const bool bGreaterZero = InteractiveDelta >= 0.0;
400         Возвращает bGreaterZero ? FText::Format(LOCTEXT("MultiEditAddToInt", "Multiple Values: + {0}"), FText::AsNumber(InteractiveDelta)) : FText::Format(LOCTEXT("MultiEditSubstractFromInt", "Multiple Values: - {0}"), FText::AsNumber(FMath::Abs(InteractiveDelta)))
407 Возвращает LOCTEXT("MultipleValuesInfo", "Multiple Values")
```

<a id="sym-44845"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 411 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueChanged(NumericType Value)
```

AST · строки 411–418

```
413 Если (bIsUsingSlider)
415   Объявляет — constexpr bool bInteractive = true;
416   Вызывает MultiEditChangePropertyValue(Value, bInteractive)
```

<a id="sym-44846"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 421 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueCommitted(NumericType Value,ETextCommit::Type CommitType)
```

AST · строки 421–438

```
423 Если (bIsUsingSlider)
425   Объявляет — constexpr bool bInteractive = false;
426   Вызывает MultiEditChangePropertyValue(Value, bInteractive)
428 Иначе
428   Если (WeakProxyManager.IsValid() && WeakPropertyHandle.IsValid())
431     Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin().ToSharedRef();
433     Если (!FAnimDetailsMultiEditUtil::Get().MultiEditMath<NumericType>(*WeakProxyManager.Get(), DisplayText.ToString(), PropertyHandle))
435       Вызывает FAnimDetailsMultiEditUtil::Get().MultiEditSet(*WeakProxyManager.Get(), Value, PropertyHandle)
```

<a id="sym-44847"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnBeginSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 441 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnBeginSliderMovement()
```

Выполняет присваивание bIsUsingSlider из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–444

```
443 Записывает в bIsUsingSlider значение true
```

<a id="sym-44848"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnEndSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 447 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnEndSliderMovement(NumericType Value)
```

Выполняет присваивание bIsUsingSlider из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 447–450

```
449 Записывает в bIsUsingSlider значение false
```

<a id="sym-44849"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::MultiEditChangePropertyValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 453 · function

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::MultiEditChangePropertyValue(const NumericType Value,const bool bInteractive)
```

AST · строки 453–489

```
455 Если (!WeakPropertyHandle.IsValid())
457   Завершает вызов без значения
459 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin().ToSharedRef();
461 Если (bIsUsingSlider)
464   Объявляет — const TOptional<NumericType> OldPropertyValue = [&PropertyHandle, this]() -> const TOptional<NumericType> { NumericType PropertyValue; if (PropertyHandle->GetValue(PropertyValue) == FPropertyAccess::Success) { return PropertyValue; } TArray<FString> PerObjectValues; if (WeakPropertyHandle.Pin()->GetPerObjectValues(PerObjectValues) == FPropertyAccess::Success && !PerObjectValues.IsEmpty()) { TTypeFromString<NumericType>::FromString(PropertyValue, *PerObjectValues[0]); return PropertyValue; } return TOptional<NumericType>(); }();
483   Если (OldPropertyValue.IsSet() && WeakProxyManager.IsValid())
485     Объявляет — const NumericType Delta = Value - OldPropertyValue.GetValue();
486     Вызывает UE::ControlRigEditor::FAnimDetailsMultiEditUtil::Get().MultiEditChange<NumericType>(*WeakProxyManager.Get(), Delta, PropertyHandle, bInteractive)
```

<a id="sym-44850"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::MultiEditChangePropertyValue::__anon6696bbb90202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.cpp, строка 465 · function

```
const TOptional<NumericType> UE::ControlRigEditor::SAnimDetailsValueNumeric::MultiEditChangePropertyValue::__anon6696bbb90202()
```

Лямбда AST · строки 465–481

```
464 Захват лямбды — [&PropertyHandle, this]
466 Объявляет — NumericType PropertyValue;
467 Если (PropertyHandle->GetValue(PropertyValue) == FPropertyAccess::Success)
469   Возвращает PropertyValue
472 Объявляет — TArray<FString> PerObjectValues;
473 Если (WeakPropertyHandle.Pin()->GetPerObjectValues(PerObjectValues) == FPropertyAccess::Success && !PerObjectValues.IsEmpty())
476   Вызывает TTypeFromString<NumericType>::FromString(PropertyValue, *PerObjectValues[0])
477   Возвращает PropertyValue
480 Возвращает TOptional<NumericType>()
```

<a id="sym-44851"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 39 · function

```
UE::ControlRigEditor::SAnimDetailsValueNumeric::SLATE_BEGIN_ARGS(SAnimDetailsValueNumeric<NumericType>)
```

AST · строки 39–44

```
40 Инициализирует — : _Label() , _LabelVAlign(VAlign_Fill) , _LabelLocation(ELabelLocation::Outside) , _LabelPadding(FMargin(3.f, 0.f))
44 Пустое тело функции.
```

<a id="sym-44852"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::SLATE_NAMED_SLOT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 47 · prototype

```
UE::ControlRigEditor::SAnimDetailsValueNumeric::SLATE_NAMED_SLOT(FArguments,Label)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-44853"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 63 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0045.md#sym-44833)

Комментарий исходника

```
Constructs this widget. Edits the provided property handle
```

<a id="sym-44854"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::SetDisplayText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 66 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::SetDisplayText(const FText & Text)
```

[Разбор связанной реализации](symbols-0045.md#sym-44842)

Комментарий исходника

```
Sets the currently displayed text
```

<a id="sym-44855"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::BuildLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 69 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SAnimDetailsValueNumeric::BuildLabel(TAttribute<FText> LabelText,const FSlateColor & ForegroundColor,const FSlateColor & BackgroundColor)
```

AST · строки 69–84

```
71 Возвращает SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FCoreStyle::Get().GetBrush("NumericEntrySpinBox.Decorator")) .BorderBackgroundColor(BackgroundColor) .ForegroundColor(ForegroundColor) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(1.f, 0.f, 6.f, 0.f)) [ SNew(STextBlock) .Text(LabelText) ]
```

<a id="sym-44856"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::BuildNarrowColorLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 87 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::SAnimDetailsValueNumeric::BuildNarrowColorLabel(FLinearColor LabelColor)
```

AST · строки 87–96

```
89 Возвращает SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage(FAppStyle::Get().GetBrush("NumericEntrySpinBox.NarrowDecorator")) .BorderBackgroundColor(LabelColor) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-44857"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 100 · prototype

```
FNavigationReply UE::ControlRigEditor::SAnimDetailsValueNumeric::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-0045.md#sym-44837)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-44858"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::RequestRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 104 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::RequestRefresh()
```

[Разбор связанной реализации](symbols-0045.md#sym-44836)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-44859"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::ForceRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 107 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::ForceRefresh()
```

[Разбор связанной реализации](symbols-0045.md#sym-44841)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-44860"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 110 · prototype

```
NumericType UE::ControlRigEditor::SAnimDetailsValueNumeric::GetValue() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44843)

Комментарий исходника

```
Returns the current widget value
```

<a id="sym-44861"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnGetDisplayValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 113 · prototype

```
TOptional<FText> UE::ControlRigEditor::SAnimDetailsValueNumeric::OnGetDisplayValue(NumericType SpinBoxValue)
```

[Разбор связанной реализации](symbols-0045.md#sym-44844)

Комментарий исходника

```
Returns the display value
```

<a id="sym-44862"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 116 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueChanged(NumericType Value)
```

[Разбор связанной реализации](symbols-0045.md#sym-44845)

Комментарий исходника

```
Called when the value changed
```

<a id="sym-44863"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 119 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnValueCommitted(NumericType Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0045.md#sym-44846)

Комментарий исходника

```
Called when a value was committed
```

<a id="sym-44864"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnBeginSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 122 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0045.md#sym-44847)

Комментарий исходника

```
Called when slider movement begins
```

<a id="sym-44865"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::OnEndSliderMovement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 125 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::OnEndSliderMovement(NumericType Value)
```

[Разбор связанной реализации](symbols-0045.md#sym-44848)

Комментарий исходника

```
Called when slider movement ends
```

<a id="sym-44866"></a>

## UE::ControlRigEditor::SAnimDetailsValueNumeric::MultiEditChangePropertyValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimDetails/Widgets/SAnimDetailsValueNumeric.h, строка 128 · prototype

```
void UE::ControlRigEditor::SAnimDetailsValueNumeric::MultiEditChangePropertyValue(const NumericType Value,const bool bInteractive)
```

[Разбор связанной реализации](symbols-0045.md#sym-44849)

Комментарий исходника

```
Sets the property value
```

<a id="sym-44867"></a>

## UAnimSequenceConverterFactory::ConfigureProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AnimSequenceConverterFactory.h, строка 16 · function

```
bool UAnimSequenceConverterFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-44868"></a>

## UAssetDefinition_ControlRig::UAssetDefinition_ControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.cpp, строка 12 · function

```
UAssetDefinition_ControlRig::UAssetDefinition_ControlRig()
```

Передаёт управление Categories.Add с аргументами EAssetCategoryPaths::Animation. Сам вызов записан как отдельная инструкция.

AST · строки 12–16

```
15 Вызывает Categories.Add(EAssetCategoryPaths::Animation)
```

<a id="sym-44869"></a>

## UAssetDefinition_ControlRig::GetAssetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.cpp, строка 18 · function

```
FText UAssetDefinition_ControlRig::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_ControlRig", "Control Rig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AssetTypeActions_ControlRig", "Control Rig")
```

<a id="sym-44870"></a>

## UAssetDefinition_ControlRig::GetAssetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.cpp, строка 23 · function

```
FLinearColor UAssetDefinition_ControlRig::GetAssetColor() const
```

AST · строки 23–27

```
26 Возвращает FLinearColor(FColor(140, 116, 0))
```

<a id="sym-44871"></a>

## UAssetDefinition_ControlRig::GetAssetClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.cpp, строка 29 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ControlRig::GetAssetClass() const
```

Возвращает результат UControlRigBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–34

```
33 Возвращает UControlRigBlueprint::StaticClass()
```

<a id="sym-44872"></a>

## UAssetDefinition_ControlRig::GetAssetCategories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.cpp, строка 36 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ControlRig::GetAssetCategories() const
```

AST · строки 36–39

```
38 Возвращает Categories
```

<a id="sym-44873"></a>

## UAssetDefinition_ControlRig::BuildFilters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.cpp, строка 41 · function

```
void UAssetDefinition_ControlRig::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

AST · строки 41–56

```
45 Объявляет — FAssetFilterData ControlRigFilter;
46 Записывает в ControlRigFilter.Name значение UControlRigBlueprint::StaticClass()->GetClassPathName().ToString()
47 Записывает в ControlRigFilter.DisplayText значение LOCTEXT("AssetTypeActions_ControlRigFilter", "Control Rig")
48 Записывает в ControlRigFilter.FilterCategories значение Categories
51 Вызывает ControlRigFilter.Filter.ClassPaths.Add(UControlRigBlueprint::StaticClass()->GetClassPathName())
52 Вызывает ControlRigFilter.Filter.ClassPaths.Add(UControlRigRuntimeAsset::StaticClass()->GetClassPathName())
53 Записывает в ControlRigFilter.Filter.bRecursiveClasses значение true
55 Вызывает OutFilters.Add(MoveTemp(ControlRigFilter))
```

<a id="sym-44874"></a>

## UAssetDefinition_ControlRig::UAssetDefinition_ControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 21 · prototype

```
UAssetDefinition_ControlRig::UAssetDefinition_ControlRig()
```

[Разбор связанной реализации](symbols-0045.md#sym-44868)

<a id="sym-44875"></a>

## UAssetDefinition_ControlRig::GetAssetDisplayName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 24 · prototype

```
FText UAssetDefinition_ControlRig::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44869)

Комментарий исходника

```
UAssetDefinition interface
```

<a id="sym-44876"></a>

## UAssetDefinition_ControlRig::GetAssetColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 25 · prototype

```
FLinearColor UAssetDefinition_ControlRig::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44870)

<a id="sym-44877"></a>

## UAssetDefinition_ControlRig::GetAssetClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 26 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ControlRig::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44871)

<a id="sym-44878"></a>

## UAssetDefinition_ControlRig::GetAssetCategories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 27 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ControlRig::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44872)

<a id="sym-44879"></a>

## UAssetDefinition_ControlRig::CanRegisterStatically

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 28 · function

```
bool UAssetDefinition_ControlRig::CanRegisterStatically() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-44880"></a>

## UAssetDefinition_ControlRig::BuildFilters

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/AssetDefinition_ControlRig.h, строка 32 · prototype

```
void UAssetDefinition_ControlRig::BuildFilters(TArray<FAssetFilterData> & OutFilters) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44873)

Комментарий исходника

```
Build a single filter that matches both Control Rig Blueprint and Control Rig Runtime Asset
```

<a id="sym-44881"></a>

## SBakeToControlRigOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 45 · function

```
SBakeToControlRigOptionsWindow::SLATE_BEGIN_ARGS(SBakeToControlRigOptionsWindow)
```

AST · строки 45–47

```
46 Инициализирует — : _ExportOptions(nullptr), _BakeSettings(nullptr), _WidgetWindow()
47 Пустое тело функции.
```

<a id="sym-44882"></a>

## SBakeToControlRigOptionsWindow::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 48 · function

```
SBakeToControlRigOptionsWindow::SLATE_ARGUMENT(UAnimSeqExportOption *,ExportOptions)
```

Границы Ctags · строки 48–95

```
55 Записывает в ExportOptions значение InArgs._ExportOptions
56 Записывает в BakeSettings значение InArgs._BakeSettings
57 Записывает в WidgetWindow значение InArgs._WidgetWindow
58 Вызывает check(ExportOptions)
60 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
61 Объявляет — FDetailsViewArgs DetailsViewArgs;
62 Записывает в DetailsViewArgs.bAllowSearch значение false
63 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
65 Объявляет — TSharedPtr<IDetailsView> ExportDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
66 Вызывает ExportDetailsView->SetObject(ExportOptions)
67 Объявляет — TSharedPtr<IDetailsView> BakeDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
68 Вызывает BakeDetailsView->SetObject(BakeSettings)
70 Операция — ChildSlot [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot().FillHeight(1.0f).Padding(2) [ ExportDetailsView.ToSharedRef() ] + SVerticalBox::Slot().AutoHeight().Padding(2) [ BakeDetailsView.ToSharedRef() ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(2) [ SNew(SUniformGridPanel).SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton).HAlign(HAlign_Center) .Text(LOCTEXT("Create", "Create")) .OnClicked(this, &SBakeToControlRigOptionsWindow::OnExport) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton).HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SBakeToControlRigOptionsWindow::OnCancel) ] ] ] ]
```

<a id="sym-44883"></a>

## SBakeToControlRigOptionsWindow::SupportsKeyboardFocus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 97 · function

```
bool SBakeToControlRigOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-44884"></a>

## SBakeToControlRigOptionsWindow::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 98 · function

```
FReply SBakeToControlRigOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 98–102

```
100 Если (InKeyEvent.GetKey() == EKeys::Escape)
100   Возвращает OnCancel()
101 Возвращает FReply::Unhandled()
```

<a id="sym-44885"></a>

## SBakeToControlRigOptionsWindow::ShouldExport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 103 · function

```
bool SBakeToControlRigOptionsWindow::ShouldExport() const
```

AST · строки 103–103

```
103 Возвращает bShouldExport
```

<a id="sym-44886"></a>

## SBakeToControlRigOptionsWindow::OnExport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 106 · function

```
FReply SBakeToControlRigOptionsWindow::OnExport()
```

AST · строки 106–106

```
106 Записывает в bShouldExport значение true
106 Если (WidgetWindow.IsValid())
106   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
106 Возвращает FReply::Handled()
```

<a id="sym-44887"></a>

## SBakeToControlRigOptionsWindow::OnCancel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 107 · function

```
FReply SBakeToControlRigOptionsWindow::OnCancel()
```

AST · строки 107–107

```
107 Записывает в bShouldExport значение false
107 Если (WidgetWindow.IsValid())
107   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
107 Возвращает FReply::Handled()
```

<a id="sym-44888"></a>

## BakeHelperAssetSortPredicate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 119 · function

```
bool BakeHelperAssetSortPredicate(const TSharedRef<FControlRigAssetSoftReference> A,const TSharedRef<FControlRigAssetSoftReference> B)
```

AST · строки 119–128

```
121 Объявляет — const bool bAIsFK = A->Get() == UFKControlRig::StaticClass();
122 Объявляет — const bool bBIsFK = B->Get() == UFKControlRig::StaticClass();
123 Если (!bAIsFK && !bBIsFK)
125   Возвращает A->GetName().Compare(B->GetName(), ESearchCase::IgnoreCase) < 0
127 Возвращает bAIsFK
```

<a id="sym-44889"></a>

## UE::ControlRig::InitControlRigFromAnimSequence

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 137 · function

```
FBakeToControlRigResult UE::ControlRig::InitControlRigFromAnimSequence(const TSharedPtr<ISequencer> & Sequencer,UMovieScene * MovieScene,UMovieSceneControlRigParameterTrack * Track,const FControlRigAssetStrongReference & AssetReference,UObject * BoundActor,USkeletalMeshComponent * SkelMeshComp,UAnimSequence * AnimSequence,bool bReduceKeys,const FSmartReduceParams & SmartReduceParams)
```

AST · строки 137–220

```
148 Объявляет — FBakeToControlRigResult Result;
150 Если (!Track || !AssetReference.IsValid() || !MovieScene || !AnimSequence || !SkelMeshComp)
152   Возвращает Result
155 Вызывает Track->Modify()
157 Объявляет — FString ObjectName = AssetReference.GetName();
158 Вызывает ObjectName.RemoveFromEnd(TEXT("_C"))
160 Объявляет — UControlRig* ControlRig = AssetReference.CreateInstance(Track, FName(*ObjectName), RF_Transactional);
161 Если (!ControlRig)
163   Возвращает Result
166 Если (AssetReference.GetRigClass() != UFKControlRig::StaticClass() && !ControlRig->SupportsEvent(FRigUnit_InverseExecution::EventName))
168   Возвращает Result
171 Вызывает ControlRig->Modify()
172 Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
173 Вызывает ControlRig->GetObjectBinding()->BindToObject(BoundActor)
174 Вызывает ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, ControlRig->GetObjectBinding()->GetBoundObject())
175 Вызывает ControlRig->Initialize()
176 Вызывает ControlRig->RequestInit()
177 Вызывает ControlRig->SetBoneInitialTransformsFromSkeletalMeshComponent(SkelMeshComp, true)
178 Вызывает ControlRig->Evaluate_AnyThread()
180 Объявляет — constexpr bool bSequencerOwnsControlRig = true;
181 Объявляет — UMovieSceneSection* NewSection = Track->CreateControlRigSection(0, ControlRig, bSequencerOwnsControlRig);
182 Объявляет — UMovieSceneControlRigParameterSection* ParamSection = Cast<UMovieSceneControlRigParameterSection>(NewSection);
183 Если (!ParamSection)
185   Возвращает Result
188 Вызывает Track->SetTrackName(FName(*ObjectName))
189 Вызывает Track->SetDisplayName(FText::FromString(ObjectName))
191 Если (Sequencer)
193   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
196 Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = Sequencer ? Sequencer->GetSubSequenceRange() : TOptional<TRange<FFrameNumber>>();
197 Объявляет — FFrameNumber StartFrame = OptionalRange.IsSet() ? OptionalRange.GetValue().GetLowerBoundValue() : MovieScene->GetPlaybackRange().GetLowerBoundValue();
199 Объявляет — EMovieSceneKeyInterpolation DefaultInterpolation = Sequencer ? Sequencer->GetKeyInterpolation() : EMovieSceneKeyInterpolation::SmartAuto;
201 Объявляет — UMovieSceneControlRigParameterSection::FLoadAnimSequenceData LoadData;
202 Записывает в LoadData.bKeyReduce значение false
203 Записывает в LoadData.Tolerance значение 0.0
204 Записывает в LoadData.bResetControls значение true
205 Записывает в LoadData.StartFrame значение StartFrame
207 Вызывает ParamSection->LoadAnimSequenceIntoThisSection(AnimSequence, FFrameNumber(0), MovieScene, SkelMeshComp, LoadData, DefaultInterpolation)
209 Если (bReduceKeys)
211   Объявляет — FSmartReduceParams Params = SmartReduceParams;
212   Вызывает UControlRigSequencerEditorLibrary::SmartReduce(Params, ParamSection)
215 Записывает в Result.Track значение Track
216 Записывает в Result.Section значение ParamSection
217 Записывает в Result.ControlRig значение ControlRig
218 Записывает в Result.bSuccess значение true
219 Возвращает Result
```

<a id="sym-44890"></a>

## UE::ControlRig::HandleBakeToControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 222 · function

```
FBakeToControlRigResult UE::ControlRig::HandleBakeToControlRig(const FControlRigAssetStrongReference & AssetReference,const TSharedPtr<ISequencer> & Sequencer,FGuid ObjectBinding,UObject * BoundActor,USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,const FPopulateAnimSequenceDelegate & PopulateDelegate,TFunction<UMovieSceneControlRigParameterTrack * (UMovieScene *)> TrackFactory)
```

AST с фрагментами · строки 222–326

```
232 Объявляет — FBakeToControlRigResult Result;
234 Вызывает FSlateApplication::Get().DismissAllMenus()
236 Если (!AssetReference.IsValid() || !Sequencer || !SkelMeshComp || !Skeleton)
238   Возвращает Result
241 Объявляет — UMovieSceneSequence* OwnerSequence = Sequencer->GetFocusedMovieSceneSequence();
242 Объявляет — UMovieScene* OwnerMovieScene = OwnerSequence ? OwnerSequence->GetMovieScene() : nullptr;
243 Если (!ensure(OwnerMovieScene))
245   Возвращает Result
249 Объявляет — UAnimSequence* TempAnimSequence = NewObject<UAnimSequence>(GetTransientPackage(), NAME_None);
250 Вызывает TempAnimSequence->SetSkeleton(Skeleton)
252 Объявляет — UAnimSeqExportOption* AnimSeqExportOption = NewObject<UAnimSeqExportOption>(GetTransientPackage(), NAME_None);
253 Объявляет — UBakeToControlRigSettings* BakeSettings = GetMutableDefault<UBakeToControlRigSettings>();
254 Записывает в AnimSeqExportOption->bTransactRecording значение false
255 Записывает в AnimSeqExportOption->CustomDisplayRate значение Sequencer->GetFocusedDisplayRate()
258 Объявляет — TSharedPtr<SWindow> ParentWindow;
259 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
261   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
262   Записывает в ParentWindow значение MainFrame.GetParentWindow()
265 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("BakeOptionsTitle", "Options For Baking")) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PrimaryWorkArea) .ClientSize(FVector2D(500, 445));
271 Объявляет — TSharedPtr<SBakeToControlRigOptionsWindow> OptionWindow;
272 Вызывает Window->SetContent( SAssignNew(OptionWindow, SBakeToControlRigOptionsWindow) .ExportOptions(AnimSeqExportOption) .BakeSettings(BakeSettings) .WidgetWindow(Window))
278 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
280 Если (!OptionWindow->ShouldExport())
282   Вызывает TempAnimSequence->MarkAsGarbage()
283   Вызывает AnimSeqExportOption->MarkAsGarbage()
284   Возвращает Result
288 Объявляет — TArray<IMovieSceneAnimSequenceBakeScope*> BakeScopes = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimSequenceBakeScope>( IMovieSceneAnimSequenceBakeScope::GetModularFeatureName());
291 Перебор — for (IMovieSceneAnimSequenceBakeScope* Scope : BakeScopes)
291   Если (Scope)
291     Вызывает Scope->BeginBakeScope()
292 Операция — ON_SCOPE_EXIT { for (IMovieSceneAnimSequenceBakeScope* Scope : BakeScopes) { if (Scope) { Scope->EndBakeScope(); } } }
294 Если (!PopulateDelegate.IsBound() || !PopulateDelegate.Execute(TempAnimSequence, AnimSeqExportOption, SkelMeshComp))
296   Вызывает TempAnimSequence->MarkAsGarbage()
297   Вызывает AnimSeqExportOption->MarkAsGarbage()
298   Возвращает Result
302 Вызывает OwnerMovieScene->Modify()
304 Объявляет — UMovieSceneControlRigParameterTrack* Track = TrackFactory ? TrackFactory(OwnerMovieScene) : nullptr;
305 Если (!Track)
307   Вызывает TempAnimSequence->MarkAsGarbage()
308   Вызывает AnimSeqExportOption->MarkAsGarbage()
309   Возвращает Result
313 Записывает в Result значение InitControlRigFromAnimSequence( Sequencer, OwnerMovieScene, Track, AssetReference, BoundActor, SkelMeshComp, TempAnimSequence, BakeSettings->bReduceKeys, BakeSettings->SmartReduce)
318 Если (!Result.bSuccess)
320   Вызывает OwnerMovieScene->RemoveTrack(*Track)
323 Вызывает TempAnimSequence->MarkAsGarbage()
324 Вызывает AnimSeqExportOption->MarkAsGarbage()
325 Возвращает Result
```

<a id="sym-44891"></a>

## UE::ControlRig::BuildBakeToControlRigMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 328 · function

```
void UE::ControlRig::BuildBakeToControlRigMenu(FMenuBuilder & MenuBuilder,USkeleton * Skeleton,bool & bFilterAssetBySkeleton,const FPopulateAnimSequenceDelegate & PopulateDelegate,const TSharedPtr<ISequencer> & Sequencer,FGuid ObjectBinding,UObject * BoundActor,USkeletalMeshComponent * SkelMeshComp,TFunction<UMovieSceneControlRigParameterTrack * (UMovieScene *)> TrackFactory,TFunction<void (const FBakeToControlRigResult &)> OnComplete,const FText & SubmenuLabelOverride)
```

AST · строки 328–403

```
341 Если (!Skeleton)
343   Завершает вызов без значения
350 Объявляет — const FText SubmenuLabel = SubmenuLabelOverride.IsEmpty() ? LOCTEXT("BakeToControlRig", "Bake To Control Rig") : SubmenuLabelOverride;
354 Вызывает MenuBuilder.AddSubMenu( SubmenuLabel, LOCTEXT("BakeToControlRigTooltip", "Bake to an invertible Control Rig that matches this skeleton"), FNewMenuDelegate::CreateLambda( [&bFilterAssetBySkeleton, Skeleton, PopulateDelegate, Sequencer, ObjectBinding, BoundActor, SkelMeshComp, TrackFactory, OnComplete] (FMenuBuilder& SubMenuBuilder) { // Filter Asset By Skeleton toggle (scoped to this submenu so it sits next to the picker it controls) SubMenuBuilder.AddMenuEntry( LOCTEXT("FilterAssetBySkeleton", "Filter Asset By Skeleton"), LOCTEXT("FilterAssetBySkeletonTooltip", "Filters Control Rig assets to match current skeleton"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([&bFilterAssetBySkeleton]() { bFilterAssetBySkeleton = !bFilterAssetBySkeleton; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&bFilterAssetBySkeleton]() { return bFilterAssetBySkeleton; })), NAME_None, EUserInterfaceActionType::ToggleButton); const TSharedPtr<FControlRigClassFilter> ClassFilter = MakeShareable( new FControlRigClassFilter(bFilterAssetBySkeleton, false, true, Skeleton)); TArray<FControlRigAssetSoftReference> ExtraAssets = { UFKControlRig::StaticClass() }; SubMenuBuilder.AddWidget( SNew(SControlRigAssetReferencePicker) .OnSelectionChanged_Lambda( [PopulateDelegate, Sequencer, ObjectBinding, BoundActor, SkelMeshComp, Skeleton, TrackFactory, OnComplete] (FControlRigAssetSoftReference InReference) { FScopedTransaction Transaction(LOCTEXT("BakeToControlRig_Transaction", "Bake To Control Rig")); FBakeToControlRigResult Result = HandleBakeToControlRig( InReference.LoadStrongReference(), Sequencer, ObjectBinding, BoundActor, SkelMeshComp, Skeleton, PopulateDelegate, TrackFactory); if (Result.bSuccess && OnComplete) { OnComplete(Result); } if (Result.bSuccess == false) { Transaction.Cancel(); } }) .Filter(ClassFilter) .ExtraAssets(ExtraAssets) .SortPredicate(BakeHelperAssetSortPredicate), FText::GetEmpty()); }))
```

<a id="sym-44892"></a>

## UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 360 · function

```
UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 360–402

```
358 Захват лямбды — [&bFilterAssetBySkeleton, Skeleton, PopulateDelegate, Sequencer, ObjectBinding, BoundActor, SkelMeshComp, TrackFactory, OnComplete]
362 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("FilterAssetBySkeleton", "Filter Asset By Skeleton"), LOCTEXT("FilterAssetBySkeletonTooltip", "Filters Control Rig assets to match current skeleton"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([&bFilterAssetBySkeleton]() { bFilterAssetBySkeleton = !bFilterAssetBySkeleton; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&bFilterAssetBySkeleton]() { return bFilterAssetBySkeleton; })), NAME_None, EUserInterfaceActionType::ToggleButton)
373 Объявляет — const TSharedPtr<FControlRigClassFilter> ClassFilter = MakeShareable( new FControlRigClassFilter(bFilterAssetBySkeleton, false, true, Skeleton));
375 Объявляет — TArray<FControlRigAssetSoftReference> ExtraAssets = { UFKControlRig::StaticClass() };
377 Вызывает SubMenuBuilder.AddWidget( SNew(SControlRigAssetReferencePicker) .OnSelectionChanged_Lambda( [PopulateDelegate, Sequencer, ObjectBinding, BoundActor, SkelMeshComp, Skeleton, TrackFactory, OnComplete] (FControlRigAssetSoftReference InReference) { FScopedTransaction Transaction(LOCTEXT("BakeToControlRig_Transaction", "Bake To Control Rig")); FBakeToControlRigResult Result = HandleBakeToControlRig( InReference.LoadStrongReference(), Sequencer, ObjectBinding, BoundActor, SkelMeshComp, Skeleton, PopulateDelegate, TrackFactory); if (Result.bSuccess && OnComplete) { OnComplete(Result); } if (Result.bSuccess == false) { Transaction.Cancel(); } }) .Filter(ClassFilter) .ExtraAssets(ExtraAssets) .SortPredicate(BakeHelperAssetSortPredicate), FText::GetEmpty())
```

<a id="sym-44893"></a>

## UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102::__anon060cc0840202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 367 · function

```
UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102::__anon060cc0840202()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [&bFilterAssetBySkeleton]
367 Записывает в bFilterAssetBySkeleton значение !bFilterAssetBySkeleton
```

<a id="sym-44894"></a>

## UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102::__anon060cc0840302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 369 · function

```
UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102::__anon060cc0840302()
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [&bFilterAssetBySkeleton]
369 Возвращает bFilterAssetBySkeleton
```

<a id="sym-44895"></a>

## UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102::__anon060cc0840402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigHelper.cpp, строка 382 · function

```
UE::ControlRig::BuildBakeToControlRigMenu::__anon060cc0840102::__anon060cc0840402(FControlRigAssetSoftReference InReference)
```

Лямбда AST · строки 382–397

```
380 Захват лямбды — [PopulateDelegate, Sequencer, ObjectBinding, BoundActor, SkelMeshComp, Skeleton, TrackFactory, OnComplete]
383 Объявляет — FScopedTransaction Transaction(LOCTEXT("BakeToControlRig_Transaction", "Bake To Control Rig"));
384 Объявляет — FBakeToControlRigResult Result = HandleBakeToControlRig( InReference.LoadStrongReference(), Sequencer, ObjectBinding, BoundActor, SkelMeshComp, Skeleton, PopulateDelegate, TrackFactory);
389 Если (Result.bSuccess && OnComplete)
391   Вызывает OnComplete(Result)
393 Если (Result.bSuccess == false)
395   Вызывает Transaction.Cancel()
```

<a id="sym-44896"></a>

## UBakeToControlRigSettings::UBakeToControlRigSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigSettings.cpp, строка 7 · function

```
UBakeToControlRigSettings::UBakeToControlRigSettings(const FObjectInitializer & Initializer)
```

AST · строки 7–9

```
8 Инициализирует — : Super(Initializer)
9 Пустое тело функции.
```

<a id="sym-44897"></a>

## UBakeToControlRigSettings::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigSettings.cpp, строка 11 · function

```
void UBakeToControlRigSettings::Reset()
```

AST · строки 11–15

```
13 Записывает в bReduceKeys значение false
14 Вызывает SmartReduce.Reset()
```

<a id="sym-44898"></a>

## UBakeToControlRigSettings::UBakeToControlRigSettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigSettings.h, строка 14 · prototype

```
UBakeToControlRigSettings::UBakeToControlRigSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0045.md#sym-44896)

<a id="sym-44899"></a>

## UBakeToControlRigSettings::Reset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/BakeToControlRigSettings.h, строка 35 · prototype

```
void UBakeToControlRigSettings::Reset()
```

[Разбор связанной реализации](symbols-0045.md#sym-44897)

Комментарий исходника

```
Resets the default properties.
```

<a id="sym-44900"></a>

## FControlRigAnimNodeEventNameDetails::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 16 · function

```
void FControlRigAnimNodeEventNameDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–76

```
18 Записывает в AnimNodeBeingCustomized значение nullptr
20 Объявляет — TArray<UObject*> Objects;
21 Вызывает InStructPropertyHandle->GetOuterObjects(Objects)
22 Перебор — for (UObject* Object : Objects)
24   Если (UAnimGraphNode_ControlRig* GraphNode = Cast<UAnimGraphNode_ControlRig>(Object))
26     Записывает в AnimNodeBeingCustomized значение &GraphNode->Node
27     Выходит из ближайшего цикла или switch — break;
31 Если (AnimNodeBeingCustomized == nullptr)
33   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InStructPropertyHandle->CreatePropertyValueWidget() ]
43 Иначе
45   Записывает в NameHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FControlRigAnimNodeEventName, EventName))
46   Вызывает UpdateEntryNameList()
48   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) [ SAssignNew(SearchableComboBox, SSearchableComboBox) .OptionsSource(&EntryNameList) .OnSelectionChanged(this, &FControlRigAnimNodeEventNameDetails::OnEntryNameChanged) .OnGenerateWidget(this, &FControlRigAnimNodeEventNameDetails::OnGetEntryNameWidget) .IsEnabled(!NameHandle->IsEditConst()) .Content() [ SNew(STextBlock) .Text(this, &FControlRigAnimNodeEventNameDetails::GetEntryNameAsText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-44901"></a>

## FControlRigAnimNodeEventNameDetails::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 78 · function

```
void FControlRigAnimNodeEventNameDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 78–94

```
80 Если (InStructPropertyHandle->IsValidHandle())
83   Если (AnimNodeBeingCustomized == nullptr)
85     Объявляет — uint32 NumChildren = 0;
86     Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
88     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
90       Вызывает StructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
```

<a id="sym-44902"></a>

## FControlRigAnimNodeEventNameDetails::GetEntryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 96 · function

```
FString FControlRigAnimNodeEventNameDetails::GetEntryName() const
```

AST · строки 96–117

```
98 Объявляет — FString EntryNameStr;
99 Если (NameHandle.IsValid())
101   Цикл — for(int32 ObjectIndex = 0; ObjectIndex < NameHandle->GetNumPerObjectValues(); ObjectIndex++)
103     Объявляет — FString PerObjectValue;
104     Вызывает NameHandle->GetPerObjectValue(ObjectIndex, PerObjectValue)
106     Если (ObjectIndex == 0)
108       Записывает в EntryNameStr значение PerObjectValue
110     Иначе
110       Если (EntryNameStr != PerObjectValue)
112         Возвращает ControlRigAnimDetailsMultipleValues.ToString()
116 Возвращает EntryNameStr
```

<a id="sym-44903"></a>

## FControlRigAnimNodeEventNameDetails::SetEntryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 119 · function

```
void FControlRigAnimNodeEventNameDetails::SetEntryName(FString InName)
```

AST · строки 119–125

```
121 Если (NameHandle.IsValid())
123   Вызывает NameHandle->SetValue(InName)
```

<a id="sym-44904"></a>

## FControlRigAnimNodeEventNameDetails::UpdateEntryNameList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 127 · function

```
void FControlRigAnimNodeEventNameDetails::UpdateEntryNameList()
```

AST · строки 127–152

```
129 Вызывает EntryNameList.Reset()
131 Если (AnimNodeBeingCustomized)
133   Объявляет — FControlRigAssetStrongReference RigSource = AnimNodeBeingCustomized->GetControlRigAssetReference();
134   Если (RigSource.IsValid())
136     Объявляет — TArray<FName> SupportedEvents = RigSource.GetSupportedEvents();
139     Вызывает SupportedEvents.Remove(FRigUnit_PreBeginExecution::EventName)
140     Вызывает SupportedEvents.Remove(FRigUnit_PostBeginExecution::EventName)
142     Вызывает Algo::Transform(SupportedEvents, EntryNameList,[](const FName& InEntryName) { return MakeShareable(new FString(InEntryName.ToString())); })
146     Если (SearchableComboBox.IsValid())
148       Вызывает SearchableComboBox->RefreshOptions()
```

<a id="sym-44905"></a>

## FControlRigAnimNodeEventNameDetails::UpdateEntryNameList::__anonf819692b0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 143 · function

```
FControlRigAnimNodeEventNameDetails::UpdateEntryNameList::__anonf819692b0102(const FName& InEntryName)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — []
144 Возвращает MakeShareable(new FString(InEntryName.ToString()))
```

<a id="sym-44906"></a>

## FControlRigAnimNodeEventNameDetails::OnEntryNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 154 · function

```
void FControlRigAnimNodeEventNameDetails::OnEntryNameChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionInfo)
```

AST · строки 154–164

```
156 Если (InItem.IsValid())
158   Вызывает SetEntryName(*InItem)
160 Иначе
162   Вызывает SetEntryName(FString())
```

<a id="sym-44907"></a>

## FControlRigAnimNodeEventNameDetails::OnGetEntryNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 166 · function

```
TSharedRef<SWidget> FControlRigAnimNodeEventNameDetails::OnGetEntryNameWidget(TSharedPtr<FString> InItem)
```

AST · строки 166–171

```
168 Возвращает SNew(STextBlock) .Text(FText::FromString(InItem.IsValid() ? *InItem : FString())) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-44908"></a>

## FControlRigAnimNodeEventNameDetails::GetEntryNameAsText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.cpp, строка 173 · function

```
FText FControlRigAnimNodeEventNameDetails::GetEntryNameAsText() const
```

AST · строки 173–176

```
175 Возвращает FText::FromString(GetEntryName())
```

<a id="sym-44909"></a>

## FControlRigAnimNodeEventNameDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FControlRigAnimNodeEventNameDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FControlRigAnimNodeEventNameDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FControlRigAnimNodeEventNameDetails)
```

<a id="sym-44910"></a>

## FControlRigAnimNodeEventNameDetails::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 26 · prototype

```
void FControlRigAnimNodeEventNameDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44900)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-44911"></a>

## FControlRigAnimNodeEventNameDetails::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 27 · prototype

```
void FControlRigAnimNodeEventNameDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44901)

<a id="sym-44912"></a>

## FControlRigAnimNodeEventNameDetails::GetEntryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 31 · prototype

```
FString FControlRigAnimNodeEventNameDetails::GetEntryName() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44902)

<a id="sym-44913"></a>

## FControlRigAnimNodeEventNameDetails::SetEntryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 32 · prototype

```
void FControlRigAnimNodeEventNameDetails::SetEntryName(FString InName)
```

[Разбор связанной реализации](symbols-0045.md#sym-44903)

<a id="sym-44914"></a>

## FControlRigAnimNodeEventNameDetails::UpdateEntryNameList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 33 · prototype

```
void FControlRigAnimNodeEventNameDetails::UpdateEntryNameList()
```

[Разбор связанной реализации](symbols-0045.md#sym-44904)

<a id="sym-44915"></a>

## FControlRigAnimNodeEventNameDetails::OnEntryNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 34 · prototype

```
void FControlRigAnimNodeEventNameDetails::OnEntryNameChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionInfo)
```

[Разбор связанной реализации](symbols-0045.md#sym-44906)

<a id="sym-44916"></a>

## FControlRigAnimNodeEventNameDetails::OnGetEntryNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 35 · prototype

```
TSharedRef<SWidget> FControlRigAnimNodeEventNameDetails::OnGetEntryNameWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0045.md#sym-44907)

<a id="sym-44917"></a>

## FControlRigAnimNodeEventNameDetails::GetEntryNameAsText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAnimGraphDetails.h, строка 36 · prototype

```
FText FControlRigAnimNodeEventNameDetails::GetEntryNameAsText() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44908)

<a id="sym-44918"></a>

## FControlRigAssetActions::OpenAssetEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 48 · function

```
void FControlRigAssetActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 48–80

```
50 Если (IsEngineExitRequested())
52   Завершает вызов без значения
55 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
57 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
59   Если (UControlRigRuntimeAsset* ControlRigAsset = Cast<UControlRigRuntimeAsset>(*ObjIt))
61     Если (UControlRigEditorAsset* EditorAsset = Cast<UControlRigEditorAsset>(ControlRigAsset->GetEditorAsset()))
63       Объявляет — const bool bBringToFrontIfOpen = true;
64       Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
65       Если (IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(EditorAsset, bBringToFrontIfOpen))
67         Вызывает EditorInstance->FocusWindow(EditorAsset)
69       Иначе
72         Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(EditorAsset)
74         Объявляет — IControlRigEditorModule& ControlRigEditorModule = FModuleManager::LoadModuleChecked<IControlRigEditorModule>("ControlRigEditor");
75         Вызывает ControlRigEditorModule.CreateControlRigEditor(Mode, EditWithinLevelEditor, ControlRigAsset)
```

<a id="sym-44919"></a>

## FControlRigAssetActions::GetThumbnailOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 82 · function

```
TSharedPtr<SWidget> FControlRigAssetActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 82–96

```
84 Объявляет — const FSlateBrush* Icon = FSlateIconFinder::FindIconBrushForClass(UControlRigRuntimeAsset::StaticClass());
86 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Visibility(EVisibility::HitTestInvisible) .Padding(FMargin(0.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SImage) .Image(Icon) ]
```

<a id="sym-44920"></a>

## FControlRigAssetActions::PerformAssetDiff

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 98 · function

```
void FControlRigAssetActions::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision) const
```

AST · строки 98–144

```
100 Объявляет — UBlueprint* OldBlueprint = Cast<UBlueprint>(OldAsset);
101 Объявляет — UBlueprint* NewBlueprint = Cast<UBlueprint>(NewAsset);
103 Объявляет — static const FText DiffWindowMessage = LOCTEXT("ControlRigDiffWindow", "Opening a diff window will close the control rig editor. {0}.\nAre you sure?");
105 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
106 Если (OldAsset)
108   Перебор — for (IAssetEditorInstance* Editor : AssetEditorSubsystem->FindEditorsForAsset(OldAsset))
110     Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(DiffWindowMessage, FText::FromString(OldBlueprint->GetName())));
112     Если (Answer == EAppReturnType::No)
114       Завершает вызов без значения
118 Если (NewAsset)
120   Перебор — for (IAssetEditorInstance* Editor : AssetEditorSubsystem->FindEditorsForAsset(NewAsset))
122     Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(DiffWindowMessage, FText::FromString(NewBlueprint->GetName())));
124     Если (Answer == EAppReturnType::No)
126       Завершает вызов без значения
131 Если (OldAsset)
133   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(OldAsset)
136 Если (NewAsset)
138   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(NewAsset)
141 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
142   Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, OldRevision, NewRevision, GetSupportedClass())
```

<a id="sym-44921"></a>

## FControlRigAssetActions::GetClassTypeActions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 146 · function

```
TWeakPtr<IClassTypeActions> FControlRigAssetActions::GetClassTypeActions(const FAssetData & AssetData) const
```

AST · строки 146–150

```
148 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
149 Возвращает AssetToolsModule.Get().GetClassTypeActionsForClass(UControlRigEditorAsset::StaticClass())
```

<a id="sym-44922"></a>

## FControlRigAssetActions::ExtendSketalMeshToolMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 152 · function

```
void FControlRigAssetActions::ExtendSketalMeshToolMenu()
```

AST · строки 152–236

```
154 Объявляет — TArray<UToolMenu*> MenusToExtend;
155 Вызывает MenusToExtend.Add(UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.SkeletalMesh.CreateSkeletalMeshSubmenu"))
156 Вызывает MenusToExtend.Add(UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.Skeleton.CreateSkeletalMeshSubmenu"))
158 Перебор — for(UToolMenu* Menu : MenusToExtend)
160   Если (Menu == nullptr)
162     Переходит к следующей итерации — continue;
165   Объявляет — FToolMenuSection* Section = Menu->FindSection("ControlRig");
166   Если (!Section)
168     Записывает в Section значение &Menu->AddSection("ControlRig", LOCTEXT("ControlRigSectionName", "Control Rig"))
170   Вызывает Section->AddDynamicEntry("CreateControlRigAsset", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (!CVarRigVMBlueprintIndependentAssets->GetBool()) { return; } UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context) { if (Context->SelectedAssets.Num() > 0) { static constexpr bool bModularRig = true; InSection.AddMenuEntry( "CreateControlRigAsset", LOCTEXT("CreateControlRig", "Control Rig"), LOCTEXT("CreateControlRig_ToolTip", "Creates a control rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, !bModularRig); } }) ); InSection.AddMenuEntry( "CreateModularRigAsset", LOCTEXT("CreateModularRig", "Modular Rig"), LOCTEXT("CreateModularRig_ToolTip", "Creates a modular rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, bModularRig); } }) ); } } }))
```

<a id="sym-44923"></a>

## FControlRigAssetActions::ExtendSketalMeshToolMenu::__anon10cab4bf0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 171 · function

```
FControlRigAssetActions::ExtendSketalMeshToolMenu::__anon10cab4bf0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 171–234

```
170 Захват лямбды — []
172 Если (!CVarRigVMBlueprintIndependentAssets->GetBool())
174   Завершает вызов без значения
177 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
178 Если (Context)
180   Если (Context->SelectedAssets.Num() > 0)
182     Объявляет — static constexpr bool bModularRig = true;
183     Вызывает InSection.AddMenuEntry( "CreateControlRigAsset", LOCTEXT("CreateControlRig", "Control Rig"), LOCTEXT("CreateControlRig_ToolTip", "Creates a control rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, !bModularRig); } }) )
208     Вызывает InSection.AddMenuEntry( "CreateModularRigAsset", LOCTEXT("CreateModularRig", "Modular Rig"), LOCTEXT("CreateModularRig_ToolTip", "Creates a modular rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, bModularRig); } }) )
```

<a id="sym-44924"></a>

## FControlRigAssetActions::ExtendSketalMeshToolMenu::__anon10cab4bf0102::__anon10cab4bf0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 189 · function

```
FControlRigAssetActions::ExtendSketalMeshToolMenu::__anon10cab4bf0102::__anon10cab4bf0202()
```

Лямбда AST · строки 189–206

```
188 Захват лямбды — [InSelectedAssets = Context->SelectedAssets]
190 Объявляет — TArray<UObject*> SelectedObjects;
191 Вызывает SelectedObjects.Reserve(InSelectedAssets.Num())
193 Перебор — for (const FAssetData& Asset : InSelectedAssets)
195   Если (UObject* LoadedAsset = Asset.GetAsset())
197     Вызывает SelectedObjects.Add(LoadedAsset)
202 Перебор — for (UObject* SelectedObject : SelectedObjects)
204   Вызывает CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, !bModularRig)
```

<a id="sym-44925"></a>

## FControlRigAssetActions::ExtendSketalMeshToolMenu::__anon10cab4bf0102::__anon10cab4bf0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 214 · function

```
FControlRigAssetActions::ExtendSketalMeshToolMenu::__anon10cab4bf0102::__anon10cab4bf0302()
```

Лямбда AST · строки 214–230

```
213 Захват лямбды — [InSelectedAssets = Context->SelectedAssets]
215 Объявляет — TArray<UObject*> SelectedObjects;
216 Вызывает SelectedObjects.Reserve(InSelectedAssets.Num())
218 Перебор — for (const FAssetData& Asset : InSelectedAssets)
220   Если (UObject* LoadedAsset = Asset.GetAsset())
222     Вызывает SelectedObjects.Add(LoadedAsset)
226 Перебор — for (UObject* SelectedObject : SelectedObjects)
228   Вызывает CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, bModularRig)
```

<a id="sym-44926"></a>

## FControlRigAssetActions::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 238 · function

```
UControlRigRuntimeAsset * FControlRigAssetActions::CreateNewControlRigAsset(const FString & InDesiredPackagePath,const bool bModularRig)
```

AST · строки 238–256

```
240 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
242 Объявляет — UControlRigAssetFactory* Factory = NewObject<UControlRigAssetFactory>();
243 Записывает в Factory->ParentClass значение bModularRig ? UModularRig::StaticClass() : UControlRig::StaticClass()
245 Объявляет — FString UniquePackageName;
246 Объявляет — FString UniqueAssetName;
247 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(InDesiredPackagePath, TEXT(""), UniquePackageName, UniqueAssetName)
249 Если (UniquePackageName.EndsWith(UniqueAssetName))
251   Записывает в UniquePackageName значение UniquePackageName.LeftChop(UniqueAssetName.Len() + 1)
254 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(*UniqueAssetName, *UniquePackageName, nullptr, Factory);
255 Возвращает Cast<UControlRigRuntimeAsset>(NewAsset)
```

<a id="sym-44927"></a>

## FControlRigAssetActions::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 258 · function

```
UControlRigRuntimeAsset * FControlRigAssetActions::CreateNewControlRigAsset(UControlRigBlueprint * InBlueprint)
```

AST · строки 258–272

```
260 Объявляет — FString AssetPath;
261 Объявляет — FString BlueprintName;
262 Объявляет — FString Extension;
263 Вызывает FPaths::Split(InBlueprint->GetPackage()->GetPathName(), AssetPath, BlueprintName, Extension)
264 Объявляет — FString DesiredAssetPath = FString::Printf(TEXT("%s/%s_Asset"), *AssetPath, *BlueprintName);
266 Объявляет — UControlRigRuntimeAsset* NewAsset = CreateNewControlRigAsset(DesiredAssetPath, InBlueprint->IsModularRig());
267 Вызывает UE_LOGF(LogRigVM, Display, "Created asset %ls", *NewAsset->GetPackage()->GetPathName())
269 Вызывает UControlRigBlueprint::CopyBlueprintToAsset(InBlueprint, NewAsset)
271 Возвращает NewAsset
```

<a id="sym-44928"></a>

## FControlRigAssetActions::CreateControlRigFromSkeletalMeshOrSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 275 · function

```
UControlRigRuntimeAsset * FControlRigAssetActions::CreateControlRigFromSkeletalMeshOrSkeleton(UObject * InSelectedObject,const bool bModularRig)
```

AST · строки 275–351

```
277 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InSelectedObject);
278 Объявляет — USkeleton* Skeleton = Cast<USkeleton>(InSelectedObject);
279 Объявляет — const FReferenceSkeleton* RefSkeleton = nullptr;
281 Если (SkeletalMesh)
283   Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
284   Записывает в RefSkeleton значение &SkeletalMesh->GetRefSkeleton()
286 Иначе
286   Если (Skeleton)
288     Записывает в RefSkeleton значение &Skeleton->GetReferenceSkeleton()
290   Иначе
292     Вызывает UE_LOGF(LogControlRigEditor, Error, "CreateControlRigFromSkeletalMeshOrSkeleton: Provided object has to be a SkeletalMesh or Skeleton.")
293     Возвращает nullptr
296 Вызывает check(RefSkeleton)
298 Объявляет — FString PackagePath = InSelectedObject->GetPathName();
300 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
301 Объявляет — const TOptional<FString> DefaultControlRigName = AssetToolsModule.Get().GetDefaultAssetNameForClass(UControlRigRuntimeAsset::StaticClass(), nullptr, InSelectedObject);
303 Объявляет — FString ControlRigName = DefaultControlRigName.IsSet() ? DefaultControlRigName.GetValue() : FString::Printf(TEXT("%s_CtrlRig"), *InSelectedObject->GetName());
305 Объявляет — int32 LastSlashPos = INDEX_NONE;
306 Если (PackagePath.FindLastChar('/', LastSlashPos))
308   Записывает в PackagePath значение PackagePath.Left(LastSlashPos)
311 Объявляет — UControlRigRuntimeAsset* NewControlRigRuntimeAsset = CreateNewControlRigAsset(PackagePath / ControlRigName, bModularRig);
312 Если (NewControlRigRuntimeAsset == nullptr)
314   Возвращает nullptr
317 Объявляет — UControlRigEditorAsset* NewControlRigEditorAsset = Cast<UControlRigEditorAsset>(NewControlRigRuntimeAsset->GetEditorOnlyData());
318 Если (NewControlRigEditorAsset == nullptr)
320   Возвращает nullptr
322 Вызывает FControlRigEditorModule::Get().CreateRootGraphIfRequired(NewControlRigEditorAsset)
324 Если (URigHierarchyController* Controller = Cast<IControlRigEditorAssetInterface>(NewControlRigEditorAsset)->GetHierarchyController())
326   Вызывает Controller->ImportBones(*RefSkeleton, NAME_None, false, false, false, false)
327   Если (SkeletalMesh)
329     Вызывает Controller->ImportCurvesFromSkeletalMesh(SkeletalMesh, NAME_None, false, false)
331   Иначе
333     Вызывает Controller->ImportCurves(Skeleton, NAME_None, false, false)
336 Записывает в NewControlRigRuntimeAsset->SourceHierarchyImport значение Skeleton
337 Записывает в NewControlRigRuntimeAsset->SourceCurveImport значение Skeleton
338 Вызывает NewControlRigEditorAsset->PropagateHierarchyFromBPToInstances()
340 Если (SkeletalMesh)
342   Вызывает NewControlRigEditorAsset->SetPreviewMesh(SkeletalMesh)
345 Если (!bModularRig)
347   Вызывает NewControlRigEditorAsset->RecompileVM()
350 Возвращает NewControlRigRuntimeAsset
```

<a id="sym-44929"></a>

## FControlRigAssetActions::GetSkeletalMeshFromControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 353 · function

```
USkeletalMesh * FControlRigAssetActions::GetSkeletalMeshFromControlRigAsset(const FAssetData & InAsset)
```

AST · строки 353–382

```
357 Если (InAsset.GetClass() != UControlRigRuntimeAsset::StaticClass())
359   Возвращает nullptr
362 Если (const UControlRigRuntimeAsset* RuntimeAsset = Cast<UControlRigRuntimeAsset>(InAsset.GetAsset()))
364   Если (const UControlRigEditorAsset* EditorAsset = Cast<UControlRigEditorAsset>(RuntimeAsset->GetEditorOnlyData()))
366     Возвращает EditorAsset->GetPreviewMesh()
368   Иначе
372     Объявляет — TSoftObjectPtr<USkeletalMesh> SkeletalMesh = RuntimeAsset->GetPreviewSkeletalMesh();
373     Если (!SkeletalMesh.IsValid())
375       Операция — (void)SkeletalMesh.LoadSynchronous()
378     Возвращает SkeletalMesh.Get()
381 Возвращает nullptr
```

<a id="sym-44930"></a>

## FControlRigAssetActions::PostSpawningSkeletalMeshActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 384 · function

```
void FControlRigAssetActions::PostSpawningSkeletalMeshActor(AActor * InSpawnedActor,UObject * InAsset)
```

AST · строки 384–392

```
386 Если (InSpawnedActor->HasAnyFlags(RF_Transient) || InSpawnedActor->bIsEditorPreviewActor)
388   Завершает вызов без значения
391 Записывает в OnSpawnedSkeletalMeshActorChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddStatic(&FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged, InAsset)
```

<a id="sym-44931"></a>

## FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 394 · function

```
void FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged(UObject * InObject,FPropertyChangedEvent & InEvent,UObject * InAsset)
```

AST · строки 394–562

```
396 Если (!OnSpawnedSkeletalMeshActorChangedHandle.IsValid())
398   Завершает вызов без значения
403 Если (InEvent.Property != nullptr)
405   Завершает вызов без значения
408 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnSpawnedSkeletalMeshActorChangedHandle)
409 Вызывает OnSpawnedSkeletalMeshActorChangedHandle.Reset()
412 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([InObject, InAsset]() { ASkeletalMeshActor* MeshActor = Cast<ASkeletalMeshActor>(InObject); check(MeshActor); FControlRigAssetStrongReference ControlRigClass(Cast<UControlRigRuntimeAsset>(InAsset)); if (!ControlRigClass.IsValid()) { return; } TGuardValue<bool> DisableTrackCreation(FControlRigParameterTrackEditor::bAutoGenerateControlRigTrack, false); // find a level sequence in the world, if can't find that, create one ULevelSequence* Sequence = ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence(); if (Sequence == nullptr) { FString SequenceName = FString::Printf(TEXT("%s_Take1"), *InAsset->GetName()); FString PackagePath; const FString DefaultDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET); FPackageName::TryConvertFilenameToLongPackageName(DefaultDirectory, PackagePath); if (PackagePath.IsEmpty()) { PackagePath = TEXT("/Game"); } FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); FString UniquePackageName; FString UniqueAssetName; AssetToolsModule.Get().CreateUniqueAssetName(PackagePath / SequenceName, TEXT(""), UniquePackageName, UniqueAssetName); UPackage* Package = CreatePackage(*UniquePackageName); Sequence = NewObject<ULevelSequence>(Package, *UniqueAssetName, RF_Public | RF_Standalone); Sequence->Initialize(); //creates movie scene Sequence->MarkPackageDirty(); // Notify the asset registry FAssetRegistryModule::AssetCreated(Sequence); // Set up some sensible defaults const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>(); FFrameRate TickResolution = Sequence->GetMovieScene()->GetTickResolution(); Sequence->GetMovieScene()->SetPlaybackRange((ProjectSettings->DefaultStartTime * TickResolution).FloorToFrame(), (ProjectSettings->DefaultDuration * TickResolution).FloorToFrame().Value); if (UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ALevelSequenceActor::StaticClass())) { if (ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(GEditor->UseActorFactory(ActorFactory, FAssetData(Sequence), &FTransform::Identity))) { LevelSequenceActor->SetSequence(Sequence); } } } if (Sequence == nullptr) { return; } UMovieScene* MovieScene = Sequence->GetMovieScene(); GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Sequence); IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Sequence, false); ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor); TWeakPtr<ISequencer> WeakSequencer = LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr; if (WeakSequencer.IsValid()) { TArray<TWeakObjectPtr<AActor> > ActorsToAdd; ActorsToAdd.Add(MeshActor); TArray<FGuid> ActorTracks = WeakSequencer.Pin()->AddActors(ActorsToAdd, false); FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName)); for (FGuid ActorTrackGuid : ActorTracks) { //Delete binding from default animating rig FGuid CompGuid = WeakSequencer.Pin()->FindObjectId(*(MeshActor->GetSkeletalMeshComponent()), WeakSequencer.Pin()->GetFocusedTemplateID()); if (CompGuid.IsValid()) { if (ControlRigEditMode) { UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>(MovieScene->FindTrack(UMovieSceneControlRigParameterTrack::StaticClass(), CompGuid, NAME_None)); if (Track && Track->GetControlRig()) { ControlRigEditMode->RemoveControlRig(Track->GetControlRig()); } } if (!MovieScene->RemovePossessable(CompGuid)) { MovieScene->RemoveSpawnable(CompGuid); } } UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>(MovieScene->FindTrack(UMovieSceneControlRigParameterTrack::StaticClass(), ActorTrackGuid)); if (!Track) { Track = MovieScene->AddTrack<UMovieSceneControlRigParameterTrack>(ActorTrackGuid); } UControlRig* ControlRig = Track->GetControlRig(); FString ObjectName = (ControlRigClass.GetName()); if (!ControlRig || !ControlRigClass.IsSourceOf(ControlRig)) { USkeletalMesh* SkeletalMesh = MeshActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset(); USkeleton* Skeleton = SkeletalMesh->GetSkeleton(); ObjectName.RemoveFromEnd(TEXT("_C")); // This is either a UControlRig or a UModularRig ControlRig = Cast<UControlRig>(ControlRigClass.CreateInstance(Track, FName(*ObjectName), RF_Transactional)); ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>()); ControlRig->GetObjectBinding()->BindToObject(MeshActor->GetSkeletalMeshComponent()); ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, ControlRig->GetObjectBinding()->GetBoundObject()); ControlRig->Initialize(); ControlRig->Evaluate_AnyThread(); ControlRig->CreateRigControlsForCurveContainer(); WeakSequencer.Pin()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } UMovieSceneSection* Section = Track->GetAllSections().Num() ? Track->GetAllSections()[0] : nullptr; if (!Section) { Track->Modify(); Section = Track->CreateControlRigSection(0, ControlRig, true); //mz todo need to have multiple rigs with same class Track->SetTrackName(FName(*ObjectName)); Track->SetDisplayName(FText::FromString(ObjectName)); WeakSequencer.Pin()->EmptySelection(); WeakSequencer.Pin()->SelectSection(Section); WeakSequencer.Pin()->ThrobSectionSelection(); WeakSequencer.Pin()->ObjectImplicitlyAdded(ControlRig); } WeakSequencer.Pin()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); if (!ControlRigEditMode) { GLevelEditorModeTools().ActivateMode(FControlRigEditMode::ModeName); ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName)); } if (ControlRigEditMode) { ControlRigEditMode->AddControlRigObject(ControlRig, WeakSequencer.Pin()); } } } })
```

<a id="sym-44932"></a>

## FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged::__anon10cab4bf0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 413 · function

```
FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged::__anon10cab4bf0402()
```

Лямбда AST · строки 413–561

```
412 Захват лямбды — [InObject, InAsset]
414 Объявляет — ASkeletalMeshActor* MeshActor = Cast<ASkeletalMeshActor>(InObject);
415 Вызывает check(MeshActor)
416 Объявляет — FControlRigAssetStrongReference ControlRigClass(Cast<UControlRigRuntimeAsset>(InAsset));
418 Если (!ControlRigClass.IsValid())
420   Завершает вызов без значения
423 Объявляет — TGuardValue<bool> DisableTrackCreation(FControlRigParameterTrackEditor::bAutoGenerateControlRigTrack, false);
426 Объявляет — ULevelSequence* Sequence = ULevelSequenceEditorBlueprintLibrary::GetFocusedLevelSequence();
427 Если (Sequence == nullptr)
429   Объявляет — FString SequenceName = FString::Printf(TEXT("%s_Take1"), *InAsset->GetName());
431   Объявляет — FString PackagePath;
432   Объявляет — const FString DefaultDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
433   Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultDirectory, PackagePath)
434   Если (PackagePath.IsEmpty())
436     Записывает в PackagePath значение TEXT("/Game")
439   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
440   Объявляет — FString UniquePackageName;
441   Объявляет — FString UniqueAssetName;
442   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackagePath / SequenceName, TEXT(""), UniquePackageName, UniqueAssetName)
444   Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
445   Записывает в Sequence значение NewObject<ULevelSequence>(Package, *UniqueAssetName, RF_Public | RF_Standalone)
446   Вызывает Sequence->Initialize()
447   Вызывает Sequence->MarkPackageDirty()
450   Вызывает FAssetRegistryModule::AssetCreated(Sequence)
453   Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
454   Объявляет — FFrameRate TickResolution = Sequence->GetMovieScene()->GetTickResolution();
455   Вызывает Sequence->GetMovieScene()->SetPlaybackRange((ProjectSettings->DefaultStartTime * TickResolution).FloorToFrame(), (ProjectSettings->DefaultDuration * TickResolution).FloorToFrame().Value)
457   Если (UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ALevelSequenceActor::StaticClass()))
459     Если (ALevelSequenceActor* LevelSequenceActor = Cast<ALevelSequenceActor>(GEditor->UseActorFactory(ActorFactory, FAssetData(Sequence), &FTransform::Identity)))
461       Вызывает LevelSequenceActor->SetSequence(Sequence)
466 Если (Sequence == nullptr)
468   Завершает вызов без значения
471 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
473 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Sequence)
475 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Sequence, false);
476 Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
477 Объявляет — TWeakPtr<ISequencer> WeakSequencer = LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr;
479 Если (WeakSequencer.IsValid())
481   Объявляет — TArray<TWeakObjectPtr<AActor> > ActorsToAdd;
482   Вызывает ActorsToAdd.Add(MeshActor)
483   Объявляет — TArray<FGuid> ActorTracks = WeakSequencer.Pin()->AddActors(ActorsToAdd, false);
484   Объявляет — FControlRigEditMode* ControlRigEditMode = static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName));
486   Перебор — for (FGuid ActorTrackGuid : ActorTracks)
489     Объявляет — FGuid CompGuid = WeakSequencer.Pin()->FindObjectId(*(MeshActor->GetSkeletalMeshComponent()), WeakSequencer.Pin()->GetFocusedTemplateID());
490     Если (CompGuid.IsValid())
492       Если (ControlRigEditMode)
494         Объявляет — UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>(MovieScene->FindTrack(UMovieSceneControlRigParameterTrack::StaticClass(), CompGuid, NAME_None));
495         Если (Track && Track->GetControlRig())
497           Вызывает ControlRigEditMode->RemoveControlRig(Track->GetControlRig())
500       Если (!MovieScene->RemovePossessable(CompGuid))
502         Вызывает MovieScene->RemoveSpawnable(CompGuid)
506     Объявляет — UMovieSceneControlRigParameterTrack* Track = Cast<UMovieSceneControlRigParameterTrack>(MovieScene->FindTrack(UMovieSceneControlRigParameterTrack::StaticClass(), ActorTrackGuid));
507     Если (!Track)
509       Записывает в Track значение MovieScene->AddTrack<UMovieSceneControlRigParameterTrack>(ActorTrackGuid)
512     Объявляет — UControlRig* ControlRig = Track->GetControlRig();
514     Объявляет — FString ObjectName = (ControlRigClass.GetName());
515     Если (!ControlRig || !ControlRigClass.IsSourceOf(ControlRig))
517       Объявляет — USkeletalMesh* SkeletalMesh = MeshActor->GetSkeletalMeshComponent()->GetSkeletalMeshAsset();
518       Объявляет — USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
520       Вызывает ObjectName.RemoveFromEnd(TEXT("_C"))
523       Записывает в ControlRig значение Cast<UControlRig>(ControlRigClass.CreateInstance(Track, FName(*ObjectName), RF_Transactional))
524       Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
525       Вызывает ControlRig->GetObjectBinding()->BindToObject(MeshActor->GetSkeletalMeshComponent())
526       Вызывает ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, ControlRig->GetObjectBinding()->GetBoundObject())
527       Вызывает ControlRig->Initialize()
528       Вызывает ControlRig->Evaluate_AnyThread()
529       Вызывает ControlRig->CreateRigControlsForCurveContainer()
531       Вызывает WeakSequencer.Pin()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
534     Объявляет — UMovieSceneSection* Section = Track->GetAllSections().Num() ? Track->GetAllSections()[0] : nullptr;
535     Если (!Section)
537       Вызывает Track->Modify()
538       Записывает в Section значение Track->CreateControlRigSection(0, ControlRig, true)
540       Вызывает Track->SetTrackName(FName(*ObjectName))
541       Вызывает Track->SetDisplayName(FText::FromString(ObjectName))
543       Вызывает WeakSequencer.Pin()->EmptySelection()
544       Вызывает WeakSequencer.Pin()->SelectSection(Section)
545       Вызывает WeakSequencer.Pin()->ThrobSectionSelection()
546       Вызывает WeakSequencer.Pin()->ObjectImplicitlyAdded(ControlRig)
549     Вызывает WeakSequencer.Pin()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
550     Если (!ControlRigEditMode)
552       Вызывает GLevelEditorModeTools().ActivateMode(FControlRigEditMode::ModeName)
553       Записывает в ControlRigEditMode значение static_cast<FControlRigEditMode*>(GLevelEditorModeTools().GetActiveMode(FControlRigEditMode::ModeName))
555     Если (ControlRigEditMode)
557       Вызывает ControlRigEditMode->AddControlRigObject(ControlRig, WeakSequencer.Pin())
```

<a id="sym-44933"></a>

## FControlRigAssetActions::GetSubMenus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.cpp, строка 564 · function

```
const TArray<FText> & FControlRigAssetActions::GetSubMenus() const
```

Границы Ctags · строки 564–571

```
566 Объявляет — static const TArray<FText> SubMenus { LOCTEXT("AnimControlRigSubMenu", "Control Rig") };
570 Возвращает SubMenus
```

<a id="sym-44934"></a>

## FControlRigAssetActions::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 20 · function

```
FText FControlRigAssetActions::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "ControlRigAssetActions", "Control Rig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "ControlRigAssetActions", "Control Rig")
```

<a id="sym-44935"></a>

## FControlRigAssetActions::GetTypeColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 21 · function

```
FColor FControlRigAssetActions::GetTypeColor() const
```

Возвращает результат FColor с аргументами 140, 116, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FColor(140, 116, 0)
```

<a id="sym-44936"></a>

## FControlRigAssetActions::GetSupportedClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 22 · function

```
UClass * FControlRigAssetActions::GetSupportedClass() const
```

Возвращает результат UControlRigRuntimeAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UControlRigRuntimeAsset::StaticClass()
```

<a id="sym-44937"></a>

## FControlRigAssetActions::OpenAssetEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 23 · prototype

```
void FControlRigAssetActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0045.md#sym-44918)

<a id="sym-44938"></a>

## FControlRigAssetActions::GetCategories

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 24 · function

```
uint32 FControlRigAssetActions::GetCategories()
```

AST · строки 24–24

```
24 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-44939"></a>

## FControlRigAssetActions::CanFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 25 · function

```
bool FControlRigAssetActions::CanFilter()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-44940"></a>

## FControlRigAssetActions::GetSubMenus

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 26 · prototype

```
const TArray<FText> & FControlRigAssetActions::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44933)

<a id="sym-44941"></a>

## FControlRigAssetActions::GetThumbnailOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 27 · prototype

```
TSharedPtr<SWidget> FControlRigAssetActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44919)

<a id="sym-44942"></a>

## FControlRigAssetActions::PerformAssetDiff

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 28 · prototype

```
void FControlRigAssetActions::PerformAssetDiff(UObject * Asset1,UObject * Asset2,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44920)

<a id="sym-44943"></a>

## FControlRigAssetActions::GetClassTypeActions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 29 · prototype

```
TWeakPtr<IClassTypeActions> FControlRigAssetActions::GetClassTypeActions(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0045.md#sym-44921)

<a id="sym-44944"></a>

## FControlRigAssetActions::ExtendSketalMeshToolMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 31 · prototype

```
void FControlRigAssetActions::ExtendSketalMeshToolMenu()
```

[Разбор связанной реализации](symbols-0045.md#sym-44922)

<a id="sym-44945"></a>

## FControlRigAssetActions::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 33 · prototype

```
UControlRigRuntimeAsset * FControlRigAssetActions::CreateNewControlRigAsset(const FString & InDesiredPackagePath,const bool bModularRig)
```

[Разбор связанной реализации](symbols-0045.md#sym-44926)

<a id="sym-44946"></a>

## FControlRigAssetActions::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 34 · prototype

```
UControlRigRuntimeAsset * FControlRigAssetActions::CreateNewControlRigAsset(UControlRigBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0045.md#sym-44927)

<a id="sym-44947"></a>

## FControlRigAssetActions::CreateControlRigFromSkeletalMeshOrSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 35 · prototype

```
UControlRigRuntimeAsset * FControlRigAssetActions::CreateControlRigFromSkeletalMeshOrSkeleton(UObject * InSelectedObject,const bool bModularRig)
```

[Разбор связанной реализации](symbols-0045.md#sym-44928)

<a id="sym-44948"></a>

## FControlRigAssetActions::GetSkeletalMeshFromControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 39 · prototype

```
USkeletalMesh * FControlRigAssetActions::GetSkeletalMeshFromControlRigAsset(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0045.md#sym-44929)

<a id="sym-44949"></a>

## FControlRigAssetActions::PostSpawningSkeletalMeshActor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 40 · prototype

```
void FControlRigAssetActions::PostSpawningSkeletalMeshActor(AActor * InSpawnedActor,UObject * InAsset)
```

[Разбор связанной реализации](symbols-0045.md#sym-44930)

<a id="sym-44950"></a>

## FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetActions.h, строка 41 · prototype

```
void FControlRigAssetActions::OnSpawnedSkeletalMeshActorChanged(UObject * InObject,FPropertyChangedEvent & InEvent,UObject * InAsset)
```

[Разбор связанной реализации](symbols-0045.md#sym-44931)

<a id="sym-44951"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::FControlRigAssetCreateDialogResult::FControlRigAssetCreateDialogResult

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 53 · function

```
UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::FControlRigAssetCreateDialogResult::FControlRigAssetCreateDialogResult(TSubclassOf<UControlRig> InRigClass,const bool bInCreateAsRigModule)
```

AST · строки 53–65

```
55 Объявляет — const bool bValid = !bInCreateAsRigModule || InRigClass != UModularRig::StaticClass();
56 Если (ensureMsgf(bValid, TEXT("Cannot create a Modular Rig as Rig Module, creating a Modular Rig instead")))
58   Записывает в RigClass значение InRigClass
59   Записывает в bCreateAsRigModule значение bInCreateAsRigModule
61 Иначе
63   Записывает в RigClass значение InRigClass
```

<a id="sym-44952"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::FControlRigAssetCreateDialogResult::GetRigClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 67 · function

```
const TSubclassOf<UControlRig> & UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::FControlRigAssetCreateDialogResult::GetRigClass() const
```

Границы Ctags · строки 67–67

```
67 Возвращает RigClass
```

<a id="sym-44953"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::FControlRigAssetCreateDialogResult::ShouldCreateAsRigModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 69 · function

```
bool UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::FControlRigAssetCreateDialogResult::ShouldCreateAsRigModule() const
```

AST · строки 69–69

```
69 Возвращает bCreateAsRigModule
```

<a id="sym-44954"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 80 · function

```
UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::SLATE_BEGIN_ARGS(SControlRigAssetCreateDialog)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-44955"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 82 · function

```
UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 82–111

```
87 Записывает в ControlRigAssetFactory значение InControlRigAssetFactory
89 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CreateControlRigAssetOptions", "Create Control Rig Asset")) .ClientSize(FVector2D(400, 400)) .SupportsMinimize(false) .SupportsMaximize(false) [ AsShared() ];
98 Записывает в PickerWindow значение Window
100 Вызывает GEditor->EditorAddModalWindow(Window)
102 Если (Result.IsSet())
104   Записывает в ControlRigAssetFactory->ParentClass значение Result.GetValue().GetRigClass()
105   Записывает в ControlRigAssetFactory->bCreateAsControlRigModule значение Result.GetValue().ShouldCreateAsRigModule()
107   Возвращает true
110 Возвращает false
```

<a id="sym-44956"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 114 · function

```
void UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::Construct(const FArguments & InArgs)
```

AST · строки 114–198

```
116 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SBox) .Visibility(EVisibility::Visible) .WidthOverride(500.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GenerateCoreTypeList() ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(UserClassContent, SVerticalBox) ] ] ] // Ok/Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SControlRigAssetCreateDialog::OkClicked) .Text(LOCTEXT("CreateControlRigBlueprintCreate", "Create")) ] + SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SControlRigAssetCreateDialog::CancelClicked) .Text(LOCTEXT("CreateControlRigBlueprintCancel", "Cancel")) ] ] ] ] ]
185 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
187   Объявляет — const UClass* Class = *ClassIt;
188   Если (IsSupportedParentClass(Class) && Class != UControlRig::StaticClass() && Class != UModularRig::StaticClass())
192     Записывает в bShouldShowUserClassPicker значение true
193     Выходит из ближайшего цикла или switch — break;
197 Вызывает RefreshUserClassPicker()
```

<a id="sym-44957"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 202 · function

```
FReply UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 202–210

```
204 Если (InKeyEvent.GetKey() == EKeys::Escape)
206   Вызывает CloseDialog()
207   Возвращает FReply::Handled()
209 Возвращает SWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-44958"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::OkClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 214 · function

```
FReply UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::OkClicked()
```

AST · строки 214–220

```
216 Объявляет — constexpr bool bCommit = true;
217 Вызывает CloseDialog(bCommit)
219 Возвращает FReply::Handled()
```

<a id="sym-44959"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::CancelClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 223 · function

```
FReply UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::CancelClicked()
```

AST · строки 223–229

```
225 Вызывает Result.Reset()
227 Вызывает CloseDialog()
228 Возвращает FReply::Handled()
```

<a id="sym-44960"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::CloseDialog

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 232 · function

```
void UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::CloseDialog(const bool bCommit=false)
```

AST · строки 232–243

```
234 Если (!bCommit)
236   Вызывает Result.Reset()
239 Если (PickerWindow.IsValid())
241   Вызывает PickerWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-44961"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::GenerateCoreTypeList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 246 · function

```
TSharedRef<SWidget> UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::GenerateCoreTypeList()
```

AST · строки 246–273

```
248 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.f, 8.f, 2.f, 2.f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) [ SNew(STextBlock) .Text(LOCTEXT("DefaultTypes", "Default Types")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CoreTypeList, SListView<TSharedPtr<FString>>) .ListItemsSource(&CoreTypes) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SControlRigAssetCreateDialog::GenerateCoreTypeRow) .OnSelectionChanged(this, &SControlRigAssetCreateDialog::OnCoreTypeRowSelected) ]
```

<a id="sym-44962"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::GenerateCoreTypeRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 276 · function

```
TSharedRef<ITableRow> UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::GenerateCoreTypeRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 276–318

```
278 Объявляет — const FSlateBrush* Icon = [&InItem]() -> const FSlateBrush* { if (*InItem == "Control Rig" || *InItem == "Control Rig Module") { return FSlateIconFinder::FindIconBrushForClass(UControlRig::StaticClass()); } else if (*InItem == "Modular Rig") { return FSlateIconFinder::FindIconBrushForClass(UModularRig::StaticClass()); } else { ensureMsgf(0, TEXT("Unhandled rig type")); return nullptr; } }();
296 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(2.f) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.f, 4.f, 0.f) [ SNew(SImage) .Image(Icon) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(*InItem)) ] ]
```

<a id="sym-44963"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::GenerateCoreTypeRow::__anon17d6f6e60102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 279 · function

```
const FSlateBrush * UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::GenerateCoreTypeRow::__anon17d6f6e60102()
```

Лямбда AST · строки 279–294

```
278 Захват лямбды — [&InItem]
280 Если (*InItem == "Control Rig" || *InItem == "Control Rig Module")
283   Возвращает FSlateIconFinder::FindIconBrushForClass(UControlRig::StaticClass())
285 Иначе
285   Если (*InItem == "Modular Rig")
287     Возвращает FSlateIconFinder::FindIconBrushForClass(UModularRig::StaticClass())
289   Иначе
291     Вызывает ensureMsgf(0, TEXT("Unhandled rig type"))
292     Возвращает nullptr
```

<a id="sym-44964"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::OnCoreTypeRowSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 321 · function

```
void UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::OnCoreTypeRowSelected(TSharedPtr<FString> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 321–345

```
323 Если (SelectedItem.IsValid())
325   Если (*SelectedItem == TEXT("Control Rig"))
327     Объявляет — constexpr bool bCreateAsRigModule = false;
328     Записывает в Result значение FControlRigAssetCreateDialogResult(UControlRig::StaticClass(), bCreateAsRigModule)
330   Иначе
330     Если (*SelectedItem == TEXT("Control Rig Module"))
332       Объявляет — constexpr bool bCreateAsRigModule = true;
333       Записывает в Result значение FControlRigAssetCreateDialogResult(UControlRig::StaticClass(), bCreateAsRigModule)
335     Иначе
335       Если (*SelectedItem == TEXT("Modular Rig"))
337         Объявляет — constexpr bool bCreateAsRigModule = false;
338         Записывает в Result значение FControlRigAssetCreateDialogResult(UModularRig::StaticClass(), bCreateAsRigModule)
343   Вызывает RefreshUserClassPicker()
```

<a id="sym-44965"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 351 · function

```
void UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker()
```

AST · строки 351–475

```
354 Операция — class FControlRigBlueprintParentFilterImpl : public IClassViewerFilter { public: /** All children of these classes will be included unless filtered out by another setting. */ TSet< const UClass* > AllowedChildrenOfClasses; virtual bool IsClassAllowed( const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { // If it appears on the allowed child-of classes list (or there is nothing on that list) if (InClass) { if (InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) == EFilterReturn::Failed) { return false; } // Don't allow for the base classes self, these are displayed in a separate list top-most to have three entries,
						// So we can display Rig Module there, as it is not a specific class.
						const bool bDisplayedInCoreTypeList = 
							InClass == UControlRig::StaticClass() || 
							InClass == UModularRig::StaticClass();
						if (bDisplayedInCoreTypeList)
						{
							return false;
						}

						// in the future we might allow it to parent to BP classes, but right now, it won't work well because of multi rig graph // for now we disable it and only allow native class. if (IsSupportedParentClass(InClass)) { return true; } } return false; } virtual bool IsUnloadedClassAllowed( const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const IUnloadedBlueprintData > InUnloadedClassData, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { // If it appears on the allowed child-of classes list (or there is nothing on that list) // in the future we might allow it to parent to BP classes, but right now, it won't work well because of multi rig graph // for now we disable it and only allow native class. return false; // InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed; } }
407 Если (!bShouldShowUserClassPicker)
409   Завершает вызов без значения
412 Если (UserClassViewer.IsValid())
414   Вызывает UserClassContent->RemoveSlot(UserClassViewer.ToSharedRef())
418 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
421 Объявляет — FClassViewerInitializationOptions Options;
422 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
424 Объявляет — const TSharedRef<FControlRigBlueprintParentFilterImpl> Filter = MakeShared<FControlRigBlueprintParentFilterImpl>();
425 Вызывает Options.ClassFilters.Add(Filter)
428 Вызывает Filter->AllowedChildrenOfClasses.Add(UControlRig::StaticClass())
430 Записывает в UserClassViewer значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() .Padding(2.f, 8.f, 2.f, 2.f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) [ SNew(STextBlock) .Text(LOCTEXT("UserDefinedTypes", "User Defined Types")) .ShadowOffset(FVector2D(1.f, 1.f)) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateLambda( [this](UClass* ChosenClass) { constexpr bool bCreateAsRigModule = false; Result = FControlRigAssetCreateDialogResult(ChosenClass, bCreateAsRigModule); if (CoreTypeList.IsValid()) { CoreTypeList->ClearSelection(); } })) ]
469 Операция — UserClassContent->AddSlot() .Padding(2.f) .FillHeight(1.f) [ UserClassViewer.ToSharedRef() ]
```

<a id="sym-44966"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker::FControlRigBlueprintParentFilterImpl::IsClassAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 361 · function

```
bool UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker::FControlRigBlueprintParentFilterImpl::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 361–393

```
367 Если (InClass)
369   Если (InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) == EFilterReturn::Failed)
371     Возвращает false
376   Объявляет — const bool bDisplayedInCoreTypeList = InClass == UControlRig::StaticClass() || InClass == UModularRig::StaticClass();
379   Если (bDisplayedInCoreTypeList)
381     Возвращает false
386   Если (IsSupportedParentClass(InClass))
388     Возвращает true
392 Возвращает false
```

<a id="sym-44967"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker::FControlRigBlueprintParentFilterImpl::IsUnloadedClassAllowed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 395 · function

```
bool UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker::FControlRigBlueprintParentFilterImpl::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 395–404

```
403 Возвращает false
```

<a id="sym-44968"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker::__anon17d6f6e60202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 458 · function

```
UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::RefreshUserClassPicker::__anon17d6f6e60202(UClass* ChosenClass)
```

Лямбда AST · строки 458–466

```
457 Захват лямбды — [this]
459 Объявляет — constexpr bool bCreateAsRigModule = false;
460 Записывает в Result значение FControlRigAssetCreateDialogResult(ChosenClass, bCreateAsRigModule)
462 Если (CoreTypeList.IsValid())
464   Вызывает CoreTypeList->ClearSelection()
```

<a id="sym-44969"></a>

## UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::IsSupportedParentClass

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 478 · function

```
bool UE::ControlRigEditor::Private::SControlRigAssetCreateDialog::IsSupportedParentClass(const UClass * ParentClass)
```

AST · строки 478–489

```
482 Возвращает ParentClass && !ParentClass->HasAnyClassFlags(CLASS_Deprecated) && ParentClass->HasAnyClassFlags(CLASS_Native) && ParentClass->GetOutermost() != GetTransientPackage() && ParentClass->GetBoolMetaDataHierarchical(FBlueprintMetadata::MD_IsBlueprintBase) && ParentClass->IsChildOf(UControlRig::StaticClass())
```

<a id="sym-44970"></a>

## UControlRigAssetFactory::UControlRigAssetFactory

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 522 · function

```
UControlRigAssetFactory::UControlRigAssetFactory()
```

AST · строки 522–529

```
524 Записывает в bCreateNew значение true
525 Записывает в bEditAfterNew значение true
526 Записывает в SupportedClass значение UControlRigRuntimeAsset::StaticClass()
527 Записывает в ParentClass значение UControlRig::StaticClass()
528 Записывает в EditorOnlyClass значение UControlRigEditorAsset::StaticClass()
```

<a id="sym-44971"></a>

## UControlRigAssetFactory::ConfigureProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 531 · function

```
bool UControlRigAssetFactory::ConfigureProperties()
```

AST · строки 531–541

```
533 Объявляет — using namespace UE::ControlRigEditor::Private;
534 Если (CVarControlRigHierarchyEnableModules.GetValueOnAnyThread())
536   Объявляет — const TSharedRef<SControlRigAssetCreateDialog> Dialog = SNew(SControlRigAssetCreateDialog);
537   Возвращает Dialog->ConfigureProperties(this)
540 Возвращает true
```

<a id="sym-44972"></a>

## UControlRigAssetFactory::FactoryCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 543 · function

```
UObject * UControlRigAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 543–606

```
546 Вызывает check(Class->IsChildOf(UControlRigRuntimeAsset::StaticClass()))
548 Если ((ParentClass == nullptr) || !ParentClass->IsChildOf(UControlRig::StaticClass()))
550   Объявляет — FFormatNamedArguments Args;
551   Вызывает Args.Add( TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString( ParentClass->GetName() ) : LOCTEXT("Null", "(null)") )
552   Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("CannotCreateControlRigAsset", "Cannot create an Control Rig Asset based on the class '{0}'."), Args ) )
553   Возвращает nullptr
556 Объявляет — UControlRigRuntimeAsset* ControlRigAsset = NewObject<UControlRigRuntimeAsset>(InParent, Name, RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted);
557 Вызывает ControlRigAsset->Initialize(EditorOnlyClass)
558 Вызывает FControlRigEditorModule::Get().CreateRootGraphIfRequired(FRigVMEditorAssetInterfacePtr(ControlRigAsset))
561 Если (ParentClass->IsChildOf(UModularRig::StaticClass()))
563   Записывает в ControlRigAsset->ControlRigType значение EControlRigType::ModularRig
564   Объявляет — FSoftObjectPath DefaultRootModulePath = UControlRigSettings::Get()->DefaultRootModule;
565   Объявляет — UObject* DefaultRootModuleObj = DefaultRootModulePath.TryLoad();
566   Если (!DefaultRootModuleObj)
568     Записывает в DefaultRootModulePath значение FString::Printf(TEXT("%s_C"), *UControlRigSettings::Get()->DefaultRootModule.GetAssetPathString())
569     Записывает в DefaultRootModuleObj значение DefaultRootModulePath.TryLoad()
572   Если (UControlRigRuntimeAsset* DefaultRootModule = Cast<UControlRigRuntimeAsset>(DefaultRootModuleObj))
574     Объявляет — static const FName RootName = TEXT("Root");
575     Вызывает ControlRigAsset->ModularRigModel.GetController()->AddModuleFromAssetReference(RootName, DefaultRootModule->GetControlRigAssetReference(), NAME_None, false)
577   Иначе
577     Если (const UControlRigBlueprint* DefaultRootModuleBlueprint = Cast<UControlRigBlueprint>(DefaultRootModuleObj))
579       Объявляет — FControlRigAssetStrongReference Source = DefaultRootModuleBlueprint->GetControlRigAssetReference();
580       Если (UClass* DefaultRootModuleClass = Cast<UClass>(Source.GetBlueprintClass()))
582         Если (DefaultRootModuleClass->IsChildOf(UControlRig::StaticClass()))
584           Объявляет — static const FName RootName = TEXT("Root");
585           Вызывает ControlRigAsset->ModularRigModel.GetController()->AddModule(RootName, DefaultRootModuleClass, NAME_None, false)
589     Иначе
589       Если (UControlRigBlueprintGeneratedClass* DefaultRootModuleGeneratedClass = Cast<UControlRigBlueprintGeneratedClass>(DefaultRootModuleObj))
591         Объявляет — static const FName RootName = TEXT("Root");
592         Вызывает ControlRigAsset->ModularRigModel.GetController()->AddModule(RootName, DefaultRootModuleGeneratedClass, NAME_None, false)
595 Иначе
595   Если (bCreateAsControlRigModule)
597     Объявляет — constexpr bool bAutoConvertHierarchy = true;
598     Объявляет — FString ErrorMessage;
599     Вызывает FControlRigAssetInterfacePtr(ControlRigAsset->GetEditorOnlyData())->TurnIntoControlRigModule(bAutoConvertHierarchy, &ErrorMessage)
601     Вызывает ensureMsgf(ErrorMessage.IsEmpty(), TEXT("Failed to create Control Rig Module: %s"), *ErrorMessage)
604 Возвращает ControlRigAsset
```

<a id="sym-44973"></a>

## UControlRigAssetFactory::FactoryCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 608 · function

```
UObject * UControlRigAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-44974"></a>

## UControlRigAssetFactory::CanCreateNew

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 613 · function

```
bool UControlRigAssetFactory::CanCreateNew() const
```

Возвращает результат CVarRigVMBlueprintIndependentAssets->GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает CVarRigVMBlueprintIndependentAssets->GetBool()
```

<a id="sym-44975"></a>

## UControlRigAssetFactory::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 618 · function

```
UControlRigRuntimeAsset * UControlRigAssetFactory::CreateNewControlRigAsset(const FString & InDesiredPackagePath,const bool bModularRig)
```

Возвращает результат FControlRigAssetActions::CreateNewControlRigAsset с аргументами InDesiredPackagePath, bModularRig. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает FControlRigAssetActions::CreateNewControlRigAsset(InDesiredPackagePath, bModularRig)
```

<a id="sym-44976"></a>

## UControlRigAssetFactory::CreateControlRigFromSkeletalMeshOrSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetFactory.cpp, строка 623 · function

```
UControlRigRuntimeAsset * UControlRigAssetFactory::CreateControlRigFromSkeletalMeshOrSkeleton(UObject * InSelectedObject,const bool bModularRig)
```

Возвращает результат FControlRigAssetActions::CreateControlRigFromSkeletalMeshOrSkeleton с аргументами InSelectedObject, bModularRig. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает FControlRigAssetActions::CreateControlRigFromSkeletalMeshOrSkeleton(InSelectedObject, bModularRig)
```

<a id="sym-44977"></a>

## FUFunctionAssetFilter::FUFunctionAssetFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 27 · function

```
FUFunctionAssetFilter::FUFunctionAssetFilter(FFilterDelegate InDelegate)
```

AST · строки 27–30

```
28 Инициализирует — : FControlRigClassFilter(false, false, false, nullptr) , FilterDelegate(MoveTemp(InDelegate))
30 Пустое тело функции.
```

<a id="sym-44978"></a>

## FUFunctionAssetFilter::MatchesFilter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 32 · function

```
bool FUFunctionAssetFilter::MatchesFilter(const FAssetData & AssetData)
```

AST · строки 32–39

```
34 Если (FilterDelegate.IsBound())
36   Возвращает !FilterDelegate.Execute(AssetData)
38 Возвращает FControlRigClassFilter::MatchesFilter(AssetData)
```

<a id="sym-44979"></a>

## FControlRigAssetReferenceDetails::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 45 · function

```
void FControlRigAssetReferenceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 45–146

```
47 Записывает в WeakStructPropertyHandle значение InStructPropertyHandle
49 Объявляет — FProperty* Property = InStructPropertyHandle->GetProperty();
50 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
52   Если (StructProperty->Struct == FControlRigAssetStrongReference::StaticStruct())
54     Записывает в bPropertyIsStrongReference значение true
56   Иначе
56     Если (StructProperty->Struct == FControlRigAssetSoftReference::StaticStruct())
58       Записывает в bPropertyIsStrongReference значение false
60     Иначе
62       Завершает вызов без значения
65 Иначе
67   Завершает вызов без значения
70 Объявляет — void* StructData = nullptr;
71 Объявляет — const FPropertyAccess::Result Result = InStructPropertyHandle->GetValueData(StructData);
72 Если (Result == FPropertyAccess::Success)
74   Вызывает check(StructData)
75   Если (bPropertyIsStrongReference)
77     Объявляет — FControlRigAssetStrongReference* StrongReference = static_cast<FControlRigAssetStrongReference*>(StructData);
78     Записывает в SelectedSource значение StrongReference->Get()
80   Иначе
82     Объявляет — FControlRigAssetSoftReference* SoftReference = static_cast<FControlRigAssetSoftReference*>(StructData);
83     Записывает в SelectedSource значение *SoftReference
90 Объявляет — static const FName GetAssetFilterMetaName = TEXT("GetAssetFilter");
91 Если (InStructPropertyHandle->HasMetaData(GetAssetFilterMetaName))
93   Объявляет — const FString FilterFunctionName = InStructPropertyHandle->GetMetaData(GetAssetFilterMetaName);
94   Если (!FilterFunctionName.IsEmpty())
96     Объявляет — TArray<UObject*> OuterObjects;
97     Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
98     Объявляет — UObject** FoundObject = OuterObjects.FindByPredicate( [&FilterFunctionName](const UObject* Obj) { return Obj && Obj->FindFunction(*FilterFunctionName) != nullptr; });
103     Если (FoundObject)
105       Записывает в AssetFilter значение MakeShared<FUFunctionAssetFilter>( FUFunctionAssetFilter::FFilterDelegate::CreateUFunction(*FoundObject, FName(*FilterFunctionName)) )
112 Операция — InHeaderRow .NameContent() [ SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(InStructPropertyHandle, &IPropertyHandle::GetPropertyDisplayName))) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &FControlRigAssetReferenceDetails::MakeComboMenuContent) //.OnComboBoxOpened(this, &FControlRigAssetReferenceDetails::OnComboBoxOpened) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return SControlRigAssetReferencePicker::GetDisplayName(SelectedSource); }) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FControlRigAssetReferenceDetails::OnBrowseToAssetClicked)) ] ]
```

<a id="sym-44980"></a>

## FControlRigAssetReferenceDetails::CustomizeHeader::__anon80d597830102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 100 · function

```
FControlRigAssetReferenceDetails::CustomizeHeader::__anon80d597830102(const UObject* Obj)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&FilterFunctionName]
101 Возвращает Obj && Obj->FindFunction(*FilterFunctionName) != nullptr
```

<a id="sym-44981"></a>

## FControlRigAssetReferenceDetails::CustomizeHeader::__anon80d597830202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 133 · function

```
FControlRigAssetReferenceDetails::CustomizeHeader::__anon80d597830202()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this]
134 Возвращает SControlRigAssetReferencePicker::GetDisplayName(SelectedSource)
```

<a id="sym-44982"></a>

## FControlRigAssetReferenceDetails::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 148 · function

```
void FControlRigAssetReferenceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 148–163

```
150 Если (InStructPropertyHandle->IsValidHandle())
154   Объявляет — uint32 NumChildren = 0;
155   Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
157   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
159     Вызывает InStructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
```

<a id="sym-44983"></a>

## FControlRigAssetReferenceDetails::MakeComboMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 165 · function

```
TSharedRef<SWidget> FControlRigAssetReferenceDetails::MakeComboMenuContent()
```

AST · строки 165–202

```
167 Возвращает SNew(SControlRigAssetReferencePicker) .Filter(AssetFilter) .OnSelectionChanged_Lambda([this](FControlRigAssetSoftReference InReference) { if (TSharedPtr<IPropertyHandle> PropertyHandle = WeakStructPropertyHandle.Pin()) { void* StructData = nullptr; const FPropertyAccess::Result Result = PropertyHandle->GetValueData(StructData); if(Result == FPropertyAccess::Success) { PropertyHandle->NotifyPreChange(); check(StructData); if (bPropertyIsStrongReference) { FControlRigAssetStrongReference* Data = static_cast<FControlRigAssetStrongReference*>(StructData); *Data = InReference.LoadStrongReference(); } else { FControlRigAssetSoftReference* Data = static_cast<FControlRigAssetSoftReference*>(StructData); *Data = InReference; } SelectedSource = InReference; PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); } if (ComboButton.IsValid()) { ComboButton->SetIsOpen(false); } } })
```

<a id="sym-44984"></a>

## FControlRigAssetReferenceDetails::MakeComboMenuContent::__anon80d597830302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 170 · function

```
FControlRigAssetReferenceDetails::MakeComboMenuContent::__anon80d597830302(FControlRigAssetSoftReference InReference)
```

Лямбда AST · строки 170–201

```
169 Захват лямбды — [this]
171 Если (TSharedPtr<IPropertyHandle> PropertyHandle = WeakStructPropertyHandle.Pin())
173   Объявляет — void* StructData = nullptr;
174   Объявляет — const FPropertyAccess::Result Result = PropertyHandle->GetValueData(StructData);
175   Если (Result == FPropertyAccess::Success)
177     Вызывает PropertyHandle->NotifyPreChange()
179     Вызывает check(StructData)
180     Если (bPropertyIsStrongReference)
182       Объявляет — FControlRigAssetStrongReference* Data = static_cast<FControlRigAssetStrongReference*>(StructData);
183       Записывает в *Data значение InReference.LoadStrongReference()
185     Иначе
187       Объявляет — FControlRigAssetSoftReference* Data = static_cast<FControlRigAssetSoftReference*>(StructData);
188       Записывает в *Data значение InReference
191     Записывает в SelectedSource значение InReference
192     Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
193     Вызывает PropertyHandle->NotifyFinishedChangingProperties()
196   Если (ComboButton.IsValid())
198     Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-44985"></a>

## FControlRigAssetReferenceDetails::OnBrowseToAssetClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.cpp, строка 204 · function

```
void FControlRigAssetReferenceDetails::OnBrowseToAssetClicked() const
```

AST · строки 204–220

```
206 Если (SelectedSource.IsValid())
208   Объявляет — const FSoftObjectPath SoftObjectPath = SelectedSource.ToSoftObjectPath();
210   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
211   Объявляет — FAssetData SelectedAsset = AssetRegistry.GetAssetByObjectPath(SoftObjectPath.GetWithoutSubPath());
212   Если (!SelectedAsset.IsValid())
214     Записывает в SelectedAsset значение AssetRegistry.GetAssetByObjectPath(SelectedSource.LoadStrongReference().GetEditorAsset())
217   Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
218   Вызывает ContentBrowserSingleton.SyncBrowserToAssets({SelectedAsset})
```

<a id="sym-44986"></a>

## FControlRigAssetReferenceDetails::MakeInstance

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.h, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FControlRigAssetReferenceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FControlRigAssetReferenceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable(new FControlRigAssetReferenceDetails)
```

<a id="sym-44987"></a>

## FControlRigAssetReferenceDetails::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.h, строка 35 · prototype

```
void FControlRigAssetReferenceDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44979)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-44988"></a>

## FControlRigAssetReferenceDetails::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.h, строка 36 · prototype

```
void FControlRigAssetReferenceDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0045.md#sym-44982)

<a id="sym-44989"></a>

## FControlRigAssetReferenceDetails::MakeComboMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.h, строка 38 · prototype

```
TSharedRef<SWidget> FControlRigAssetReferenceDetails::MakeComboMenuContent()
```

[Разбор связанной реализации](symbols-0045.md#sym-44983)

<a id="sym-44990"></a>

## FControlRigAssetReferenceDetails::OnBrowseToAssetClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigAssetReferenceDetails.h, строка 39 · prototype

```
void FControlRigAssetReferenceDetails::OnBrowseToAssetClicked() const
```

[Разбор связанной реализации](symbols-0045.md#sym-44985)

<a id="sym-44991"></a>

## FControlRigBlueprintActions::GetFactoryForBlueprintType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 44 · function

```
UFactory * FControlRigBlueprintActions::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 44–50

```
46 Объявляет — UControlRigBlueprintFactory* ControlRigBlueprintFactory = NewObject<UControlRigBlueprintFactory>();
47 Объявляет — UControlRigBlueprint* ControlRigBlueprint = CastChecked<UControlRigBlueprint>(InBlueprint);
48 Записывает в ControlRigBlueprintFactory->ParentClass значение TSubclassOf<UControlRig>(*InBlueprint->GeneratedClass)
49 Возвращает ControlRigBlueprintFactory
```

<a id="sym-44992"></a>

## FControlRigBlueprintActions::OpenAssetEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 52 · function

```
void FControlRigBlueprintActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 52–81

```
54 Если (IsEngineExitRequested())
56   Завершает вызов без значения
59 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
61 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
63   Если (UControlRigBlueprint* ControlRigBlueprint = Cast<UControlRigBlueprint>(*ObjIt))
65     Объявляет — const bool bBringToFrontIfOpen = true;
66     Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
67     Если (IAssetEditorInstance* EditorInstance = AssetEditorSubsystem->FindEditorForAsset(ControlRigBlueprint, bBringToFrontIfOpen))
69       Вызывает EditorInstance->FocusWindow(ControlRigBlueprint)
71     Иначе
74       Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(ControlRigBlueprint)
76       Объявляет — IControlRigEditorModule& ControlRigEditorModule = FModuleManager::LoadModuleChecked<IControlRigEditorModule>("ControlRigEditor");
77       Вызывает ControlRigEditorModule.CreateControlRigEditor(Mode, EditWithinLevelEditor, ControlRigBlueprint)
```

<a id="sym-44993"></a>

## FControlRigBlueprintActions::GetThumbnailOverlay

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 83 · function

```
TSharedPtr<SWidget> FControlRigBlueprintActions::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 83–97

```
85 Объявляет — const FSlateBrush* Icon = FSlateIconFinder::FindIconBrushForClass(UControlRigBlueprint::StaticClass());
87 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Visibility(EVisibility::HitTestInvisible) .Padding(FMargin(0.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SImage) .Image(Icon) ]
```

<a id="sym-44994"></a>

## FControlRigBlueprintActions::PerformAssetDiff

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 99 · function

```
void FControlRigBlueprintActions::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision) const
```

AST · строки 99–145

```
101 Объявляет — UBlueprint* OldBlueprint = Cast<UBlueprint>(OldAsset);
102 Объявляет — UBlueprint* NewBlueprint = Cast<UBlueprint>(NewAsset);
104 Объявляет — static const FText DiffWindowMessage = LOCTEXT("ControlRigDiffWindow", "Opening a diff window will close the control rig editor. {0}.\nAre you sure?");
106 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
107 Если (OldAsset)
109   Перебор — for (IAssetEditorInstance* Editor : AssetEditorSubsystem->FindEditorsForAsset(OldAsset))
111     Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(DiffWindowMessage, FText::FromString(OldBlueprint->GetName())));
113     Если (Answer == EAppReturnType::No)
115       Завершает вызов без значения
119 Если (NewAsset)
121   Перебор — for (IAssetEditorInstance* Editor : AssetEditorSubsystem->FindEditorsForAsset(NewAsset))
123     Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(DiffWindowMessage, FText::FromString(NewBlueprint->GetName())));
125     Если (Answer == EAppReturnType::No)
127       Завершает вызов без значения
132 Если (OldAsset)
134   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(OldAsset)
137 Если (NewAsset)
139   Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(NewAsset)
142 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
143   Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, OldRevision, NewRevision, GetSupportedClass())
```

<a id="sym-44995"></a>

## FControlRigBlueprintActions::ExtendSketalMeshToolMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 147 · function

```
void FControlRigBlueprintActions::ExtendSketalMeshToolMenu()
```

AST · строки 147–227

```
149 Объявляет — TArray<UToolMenu*> MenusToExtend;
150 Вызывает MenusToExtend.Add(UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.SkeletalMesh.CreateSkeletalMeshSubmenu"))
151 Вызывает MenusToExtend.Add(UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.Skeleton.CreateSkeletalMeshSubmenu"))
153 Перебор — for(UToolMenu* Menu : MenusToExtend)
155   Если (Menu == nullptr)
157     Переходит к следующей итерации — continue;
160   Объявляет — FToolMenuSection& Section = Menu->AddSection("ControlRig", LOCTEXT("ControlRigSectionName", "Control Rig"));
161   Вызывает Section.AddDynamicEntry("CreateControlRig", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (CVarRigVMBlueprintIndependentAssets->GetBool()) { return; } UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (Context) { if (Context->SelectedAssets.Num() > 0) { static constexpr bool bModularRig = true; InSection.AddMenuEntry( "CreateControlRig", LOCTEXT("CreateControlRig", "Control Rig"), LOCTEXT("CreateControlRig_ToolTip", "Creates a control rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, !bModularRig); } }) ); InSection.AddMenuEntry( "CreateModularRig", LOCTEXT("CreateModularRig", "Modular Rig"), LOCTEXT("CreateModularRig_ToolTip", "Creates a modular rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, bModularRig); } }) ); } } }))
```

<a id="sym-44996"></a>

## FControlRigBlueprintActions::ExtendSketalMeshToolMenu::__anon0c60a2f40102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 162 · function

```
FControlRigBlueprintActions::ExtendSketalMeshToolMenu::__anon0c60a2f40102(FToolMenuSection& InSection)
```

Лямбда AST · строки 162–225

```
161 Захват лямбды — []
163 Если (CVarRigVMBlueprintIndependentAssets->GetBool())
165   Завершает вызов без значения
168 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
169 Если (Context)
171   Если (Context->SelectedAssets.Num() > 0)
173     Объявляет — static constexpr bool bModularRig = true;
174     Вызывает InSection.AddMenuEntry( "CreateControlRig", LOCTEXT("CreateControlRig", "Control Rig"), LOCTEXT("CreateControlRig_ToolTip", "Creates a control rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, !bModularRig); } }) )
199     Вызывает InSection.AddMenuEntry( "CreateModularRig", LOCTEXT("CreateModularRig", "Modular Rig"), LOCTEXT("CreateModularRig_ToolTip", "Creates a modular rig and preconfigures it for this asset"), FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM", "RigVM.Unit"), FExecuteAction::CreateLambda([InSelectedAssets = Context->SelectedAssets]() { TArray<UObject*> SelectedObjects; SelectedObjects.Reserve(InSelectedAssets.Num()); for (const FAssetData& Asset : InSelectedAssets) { if (UObject* LoadedAsset = Asset.GetAsset()) { SelectedObjects.Add(LoadedAsset); } } for (UObject* SelectedObject : SelectedObjects) { CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, bModularRig); } }) )
```

<a id="sym-44997"></a>

## FControlRigBlueprintActions::ExtendSketalMeshToolMenu::__anon0c60a2f40102::__anon0c60a2f40202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 180 · function

```
FControlRigBlueprintActions::ExtendSketalMeshToolMenu::__anon0c60a2f40102::__anon0c60a2f40202()
```

Лямбда AST · строки 180–197

```
179 Захват лямбды — [InSelectedAssets = Context->SelectedAssets]
181 Объявляет — TArray<UObject*> SelectedObjects;
182 Вызывает SelectedObjects.Reserve(InSelectedAssets.Num())
184 Перебор — for (const FAssetData& Asset : InSelectedAssets)
186   Если (UObject* LoadedAsset = Asset.GetAsset())
188     Вызывает SelectedObjects.Add(LoadedAsset)
193 Перебор — for (UObject* SelectedObject : SelectedObjects)
195   Вызывает CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, !bModularRig)
```

<a id="sym-44998"></a>

## FControlRigBlueprintActions::ExtendSketalMeshToolMenu::__anon0c60a2f40102::__anon0c60a2f40302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 205 · function

```
FControlRigBlueprintActions::ExtendSketalMeshToolMenu::__anon0c60a2f40102::__anon0c60a2f40302()
```

Лямбда AST · строки 205–221

```
204 Захват лямбды — [InSelectedAssets = Context->SelectedAssets]
206 Объявляет — TArray<UObject*> SelectedObjects;
207 Вызывает SelectedObjects.Reserve(InSelectedAssets.Num())
209 Перебор — for (const FAssetData& Asset : InSelectedAssets)
211   Если (UObject* LoadedAsset = Asset.GetAsset())
213     Вызывает SelectedObjects.Add(LoadedAsset)
217 Перебор — for (UObject* SelectedObject : SelectedObjects)
219   Вызывает CreateControlRigFromSkeletalMeshOrSkeleton(SelectedObject, bModularRig)
```

<a id="sym-44999"></a>

## FControlRigBlueprintActions::CreateNewControlRigAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 229 · function

```
UControlRigBlueprint * FControlRigBlueprintActions::CreateNewControlRigAsset(const FString & InDesiredPackagePath,const bool bModularRig)
```

AST · строки 229–247

```
231 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
233 Объявляет — UControlRigBlueprintFactory* Factory = NewObject<UControlRigBlueprintFactory>();
234 Записывает в Factory->ParentClass значение bModularRig ? UModularRig::StaticClass() : UControlRig::StaticClass()
236 Объявляет — FString UniquePackageName;
237 Объявляет — FString UniqueAssetName;
238 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(InDesiredPackagePath, TEXT(""), UniquePackageName, UniqueAssetName)
240 Если (UniquePackageName.EndsWith(UniqueAssetName))
242   Записывает в UniquePackageName значение UniquePackageName.LeftChop(UniqueAssetName.Len() + 1)
245 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(*UniqueAssetName, *UniquePackageName, nullptr, Factory);
246 Возвращает Cast<UControlRigBlueprint>(NewAsset)
```

<a id="sym-45000"></a>

## FControlRigBlueprintActions::CreateControlRigFromSkeletalMeshOrSkeleton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/ControlRigBlueprintActions.cpp, строка 249 · function

```
UControlRigBlueprint * FControlRigBlueprintActions::CreateControlRigFromSkeletalMeshOrSkeleton(UObject * InSelectedObject,const bool bModularRig)
```

AST · строки 249–318

```
251 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InSelectedObject);
252 Объявляет — USkeleton* Skeleton = Cast<USkeleton>(InSelectedObject);
253 Объявляет — const FReferenceSkeleton* RefSkeleton = nullptr;
255 Если (SkeletalMesh)
257   Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
258   Записывает в RefSkeleton значение &SkeletalMesh->GetRefSkeleton()
260 Иначе
260   Если (Skeleton)
262     Записывает в RefSkeleton значение &Skeleton->GetReferenceSkeleton()
264   Иначе
266     Вызывает UE_LOGF(LogControlRigEditor, Error, "CreateControlRigFromSkeletalMeshOrSkeleton: Provided object has to be a SkeletalMesh or Skeleton.")
267     Возвращает nullptr
270 Вызывает check(RefSkeleton)
272 Объявляет — FString PackagePath = InSelectedObject->GetPathName();
274 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
275 Объявляет — const TOptional<FString> DefaultControlRigName = AssetToolsModule.Get().GetDefaultAssetNameForClass(UControlRigBlueprint::StaticClass(), nullptr, InSelectedObject);
277 Объявляет — FString ControlRigName = DefaultControlRigName.Get(FString::Printf(TEXT("%s_CtrlRig"), *InSelectedObject->GetName()));
279 Объявляет — int32 LastSlashPos = INDEX_NONE;
280 Если (PackagePath.FindLastChar('/', LastSlashPos))
282   Записывает в PackagePath значение PackagePath.Left(LastSlashPos)
285 Объявляет — UControlRigBlueprint* NewControlRigBlueprint = CreateNewControlRigAsset(PackagePath / ControlRigName, bModularRig);
286 Если (NewControlRigBlueprint == nullptr)
288   Возвращает nullptr
291 Если (URigHierarchyController* Controller = NewControlRigBlueprint->GetHierarchyController())
293   Вызывает Controller->ImportBones(*RefSkeleton, NAME_None, false, false, false, false)
294   Если (SkeletalMesh)
296     Вызывает Controller->ImportCurvesFromSkeletalMesh(SkeletalMesh, NAME_None, false, false)
298   Иначе
300     Вызывает Controller->ImportCurves(Skeleton, NAME_None, false, false)
303 Записывает в NewControlRigBlueprint->SourceHierarchyImport значение Skeleton
304 Записывает в NewControlRigBlueprint->SourceCurveImport значение Skeleton
305 Вызывает NewControlRigBlueprint->PropagateHierarchyFromBPToInstances()
307 Если (SkeletalMesh)
309   Вызывает NewControlRigBlueprint->SetPreviewMesh(SkeletalMesh)
312 Если (!bModularRig)
314   Вызывает NewControlRigBlueprint->RecompileVM()
317 Возвращает NewControlRigBlueprint
```

