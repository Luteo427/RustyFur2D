# Записи 1008001–1009000

[По модулям](README.md) · [Предыдущий том](symbols-1008.md) · [Следующий том](symbols-1010.md)

<a id="sym-1008001"></a>

## UK2Node_EditablePinBase::UpdateEdGraphPinDefaultValue

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 238 · prototype

```
bool UK2Node_EditablePinBase::UpdateEdGraphPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010978)

Комментарий исходника

```
Internal function that just updates the UEdGraphPin, separate to avoid recursive update calls
```

<a id="sym-1008002"></a>

## UK2Node_EnumEquality::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 32 · prototype

```
void UK2Node_EnumEquality::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010997)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008003"></a>

## UK2Node_EnumEquality::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 33 · prototype

```
FText UK2Node_EnumEquality::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010998)

<a id="sym-1008004"></a>

## UK2Node_EnumEquality::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 34 · prototype

```
FText UK2Node_EnumEquality::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010999)

<a id="sym-1008005"></a>

## UK2Node_EnumEquality::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 38 · prototype

```
void UK2Node_EnumEquality::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1011000)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008006"></a>

## UK2Node_EnumEquality::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 39 · function

```
bool UK2Node_EnumEquality::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1008007"></a>

## UK2Node_EnumEquality::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 40 · function

```
bool UK2Node_EnumEquality::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1008008"></a>

## UK2Node_EnumEquality::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 41 · function

```
bool UK2Node_EnumEquality::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1008009"></a>

## UK2Node_EnumEquality::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 42 · function

```
FText UK2Node_EnumEquality::GetCompactNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "EqualEqual", "==". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает NSLOCTEXT("K2Node", "EqualEqual", "==")
```

<a id="sym-1008010"></a>

## UK2Node_EnumEquality::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 43 · prototype

```
void UK2Node_EnumEquality::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011001)

<a id="sym-1008011"></a>

## UK2Node_EnumEquality::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 44 · prototype

```
class:FNodeHandlingFunctor * UK2Node_EnumEquality::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011007)

<a id="sym-1008012"></a>

## UK2Node_EnumEquality::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 45 · prototype

```
void UK2Node_EnumEquality::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011008)

<a id="sym-1008013"></a>

## UK2Node_EnumEquality::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 46 · prototype

```
void UK2Node_EnumEquality::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011009)

<a id="sym-1008014"></a>

## UK2Node_EnumEquality::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 47 · prototype

```
FText UK2Node_EnumEquality::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011010)

<a id="sym-1008015"></a>

## UK2Node_EnumEquality::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 48 · function

```
int32 UK2Node_EnumEquality::GetNodeRefreshPriority() const
```

AST · строки 48–48

```
48 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008016"></a>

## UK2Node_EnumEquality::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 49 · prototype

```
bool UK2Node_EnumEquality::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011002)

<a id="sym-1008017"></a>

## UK2Node_EnumEquality::GetReturnValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 53 · prototype

```
UEdGraphPin * UK2Node_EnumEquality::GetReturnValuePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011003)

Комментарий исходника

```
Get the return value pin
```

<a id="sym-1008018"></a>

## UK2Node_EnumEquality::GetInput1Pin

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 55 · prototype

```
UEdGraphPin * UK2Node_EnumEquality::GetInput1Pin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011004)

Комментарий исходника

```
Get the first input pin
```

<a id="sym-1008019"></a>

## UK2Node_EnumEquality::GetInput2Pin

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 57 · prototype

```
UEdGraphPin * UK2Node_EnumEquality::GetInput2Pin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011005)

Комментарий исходника

```
Get the second input pin
```

<a id="sym-1008020"></a>

## UK2Node_EnumEquality::GetConditionalFunction

Source/Editor/BlueprintGraph/Classes/K2Node_EnumEquality.h, строка 60 · prototype

```
void UK2Node_EnumEquality::GetConditionalFunction(FName & FunctionName,UClass ** FunctionClass) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011006)

Комментарий исходника

```
Gets the name and class of the EqualEqual_ByteByte function
```

<a id="sym-1008021"></a>

## UK2Node_EnumInequality::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_EnumInequality.h, строка 25 · prototype

```
FText UK2Node_EnumInequality::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011012)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008022"></a>

## UK2Node_EnumInequality::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_EnumInequality.h, строка 26 · prototype

```
FText UK2Node_EnumInequality::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011013)

<a id="sym-1008023"></a>

## UK2Node_EnumInequality::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_EnumInequality.h, строка 30 · function

```
FText UK2Node_EnumInequality::GetCompactNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "K2Node", "NotEqual", "!=". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("K2Node", "NotEqual", "!=")
```

<a id="sym-1008024"></a>

## UK2Node_EnumInequality::GetConditionalFunction

Source/Editor/BlueprintGraph/Classes/K2Node_EnumInequality.h, строка 34 · prototype

```
void UK2Node_EnumInequality::GetConditionalFunction(FName & FunctionName,UClass ** FunctionClass) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011014)

Комментарий исходника

```
Gets the name and class of the EqualEqual_ByteByte function
```

<a id="sym-1008025"></a>

## UK2Node_EnumLiteral::GetEnumInputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 36 · prototype

```
const FName UK2Node_EnumLiteral::GetEnumInputPinName()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011015)

<a id="sym-1008026"></a>

## UK2Node_EnumLiteral::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 39 · prototype

```
void UK2Node_EnumLiteral::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011019)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008027"></a>

## UK2Node_EnumLiteral::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 40 · prototype

```
FText UK2Node_EnumLiteral::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011021)

<a id="sym-1008028"></a>

## UK2Node_EnumLiteral::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 41 · prototype

```
FText UK2Node_EnumLiteral::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011022)

<a id="sym-1008029"></a>

## UK2Node_EnumLiteral::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 42 · prototype

```
FSlateIcon UK2Node_EnumLiteral::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011020)

<a id="sym-1008030"></a>

## UK2Node_EnumLiteral::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 43 · prototype

```
void UK2Node_EnumLiteral::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011017)

<a id="sym-1008031"></a>

## UK2Node_EnumLiteral::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 44 · prototype

```
void UK2Node_EnumLiteral::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011018)

<a id="sym-1008032"></a>

## UK2Node_EnumLiteral::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 48 · function

```
bool UK2Node_EnumLiteral::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1008033"></a>

## UK2Node_EnumLiteral::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 49 · prototype

```
void UK2Node_EnumLiteral::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011023)

<a id="sym-1008034"></a>

## UK2Node_EnumLiteral::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 50 · prototype

```
void UK2Node_EnumLiteral::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011024)

<a id="sym-1008035"></a>

## UK2Node_EnumLiteral::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 51 · prototype

```
FText UK2Node_EnumLiteral::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011027)

<a id="sym-1008036"></a>

## UK2Node_EnumLiteral::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 55 · function

```
class:UEnum * UK2Node_EnumLiteral::GetEnum() const
```

AST · строки 55–55

```
55 Возвращает Enum
```

<a id="sym-1008037"></a>

## UK2Node_EnumLiteral::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 56 · prototype

```
void UK2Node_EnumLiteral::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011028)

<a id="sym-1008038"></a>

## UK2Node_EnumLiteral::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_EnumLiteral.h, строка 57 · function

```
bool UK2Node_EnumLiteral::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1008039"></a>

## UK2Node_Event::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 72 · prototype

```
void UK2Node_Event::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011031)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008040"></a>

## UK2Node_Event::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 73 · prototype

```
void UK2Node_Event::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011032)

<a id="sym-1008041"></a>

## UK2Node_Event::PostDuplicate

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 74 · prototype

```
void UK2Node_Event::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011033)

<a id="sym-1008042"></a>

## UK2Node_Event::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 78 · prototype

```
void UK2Node_Event::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011047)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008043"></a>

## UK2Node_Event::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 79 · prototype

```
FText UK2Node_Event::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011037)

<a id="sym-1008044"></a>

## UK2Node_Event::GetKeywords

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 80 · prototype

```
FText UK2Node_Event::GetKeywords() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011038)

<a id="sym-1008045"></a>

## UK2Node_Event::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 81 · prototype

```
FText UK2Node_Event::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011036)

<a id="sym-1008046"></a>

## UK2Node_Event::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 82 · prototype

```
FLinearColor UK2Node_Event::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011035)

<a id="sym-1008047"></a>

## UK2Node_Event::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 83 · prototype

```
bool UK2Node_Event::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011054)

<a id="sym-1008048"></a>

## UK2Node_Event::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 84 · prototype

```
bool UK2Node_Event::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011053)

<a id="sym-1008049"></a>

## UK2Node_Event::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 85 · prototype

```
FName UK2Node_Event::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011057)

<a id="sym-1008050"></a>

## UK2Node_Event::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 86 · prototype

```
bool UK2Node_Event::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011061)

<a id="sym-1008051"></a>

## UK2Node_Event::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 87 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_Event::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011062)

<a id="sym-1008052"></a>

## UK2Node_Event::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 88 · prototype

```
UObject * UK2Node_Event::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011063)

<a id="sym-1008053"></a>

## UK2Node_Event::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 89 · prototype

```
FSlateIcon UK2Node_Event::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011064)

<a id="sym-1008054"></a>

## UK2Node_Event::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 90 · prototype

```
FString UK2Node_Event::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011065)

<a id="sym-1008055"></a>

## UK2Node_Event::FindDiffs

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 91 · prototype

```
void UK2Node_Event::FindDiffs(UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011066)

<a id="sym-1008056"></a>

## UK2Node_Event::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 92 · prototype

```
bool UK2Node_Event::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011069)

<a id="sym-1008057"></a>

## UK2Node_Event::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 93 · prototype

```
void UK2Node_Event::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011070)

<a id="sym-1008058"></a>

## UK2Node_Event::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 97 · function

```
bool UK2Node_Event::DrawNodeAsEntry() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-1008059"></a>

## UK2Node_Event::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 98 · prototype

```
bool UK2Node_Event::NodeCausesStructuralBlueprintChange() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011049)

<a id="sym-1008060"></a>

## UK2Node_Event::GetRedirectPinNames

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 99 · prototype

```
void UK2Node_Event::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011050)

<a id="sym-1008061"></a>

## UK2Node_Event::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 100 · prototype

```
void UK2Node_Event::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011048)

<a id="sym-1008062"></a>

## UK2Node_Event::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 101 · prototype

```
void UK2Node_Event::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011044)

<a id="sym-1008063"></a>

## UK2Node_Event::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 102 · prototype

```
void UK2Node_Event::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011041)

<a id="sym-1008064"></a>

## UK2Node_Event::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 103 · prototype

```
FString UK2Node_Event::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011039)

<a id="sym-1008065"></a>

## UK2Node_Event::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 104 · prototype

```
FString UK2Node_Event::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011040)

<a id="sym-1008066"></a>

## UK2Node_Event::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 105 · prototype

```
FNodeHandlingFunctor * UK2Node_Event::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011034)

<a id="sym-1008067"></a>

## UK2Node_Event::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 106 · prototype

```
void UK2Node_Event::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011056)

<a id="sym-1008068"></a>

## UK2Node_Event::GetToolTipHeading

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 107 · prototype

```
FText UK2Node_Event::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011058)

<a id="sym-1008069"></a>

## UK2Node_Event::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 108 · prototype

```
void UK2Node_Event::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011059)

<a id="sym-1008070"></a>

## UK2Node_Event::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 109 · prototype

```
FText UK2Node_Event::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011060)

<a id="sym-1008071"></a>

## UK2Node_Event::GetEventNodeAction

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 113 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UK2Node_Event::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011071)

Комментарий исходника

```
~ Begin IK2Node_EventNodeInterface Interface.
```

<a id="sym-1008072"></a>

## UK2Node_Event::IsFunctionEntryCompatible

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 117 · prototype

```
bool UK2Node_Event::IsFunctionEntryCompatible(const class UK2Node_FunctionEntry * EntryNode) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011051)

Комментарий исходника

```
Checks whether the parameters for this event node are compatible with the specified function entry node
```

<a id="sym-1008073"></a>

## UK2Node_Event::IsInterfaceEventNode

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 119 · prototype

```
bool UK2Node_Event::IsInterfaceEventNode() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011052)

Комментарий исходника

```
Checks if this event node is implementing an interface event
```

<a id="sym-1008074"></a>

## UK2Node_Event::FindEventSignatureFunction

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 121 · prototype

```
UFunction * UK2Node_Event::FindEventSignatureFunction() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011046)

<a id="sym-1008075"></a>

## UK2Node_Event::UpdateDelegatePin

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 122 · prototype

```
void UK2Node_Event::UpdateDelegatePin(bool bSilent=false)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011043)

<a id="sym-1008076"></a>

## UK2Node_Event::GetFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 123 · prototype

```
FName UK2Node_Event::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011045)

<a id="sym-1008077"></a>

## UK2Node_Event::IsUsedByAuthorityOnlyDelegate

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 124 · function

```
bool UK2Node_Event::IsUsedByAuthorityOnlyDelegate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1008078"></a>

## UK2Node_Event::IsCosmeticTickEvent

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 125 · prototype

```
bool UK2Node_Event::IsCosmeticTickEvent() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011029)

<a id="sym-1008079"></a>

## UK2Node_Event::GetLocalizedNetString

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 130 · prototype

```
FText UK2Node_Event::GetLocalizedNetString(uint32 NetFlags,bool Calling)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011055)

Комментарий исходника

```
Returns localized string describing replication settings. 
	Calling - whether this function is being called ("sending") or showing implementation ("receiving"). Determined whether we output "Replicated To Server" or "Replicated From Client".
```

<a id="sym-1008080"></a>

## UK2Node_Event::AreEventNodesIdentical

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 133 · prototype

```
bool UK2Node_Event::AreEventNodesIdentical(const UK2Node_Event * InNodeA,const UK2Node_Event * InNodeB)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011068)

Комментарий исходника

```
Helper function to identify if two Event nodes are the same
```

<a id="sym-1008081"></a>

## UK2Node_Event::GetDelegatePin

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 136 · prototype

```
UEdGraphPin * UK2Node_Event::GetDelegatePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011067)

Комментарий исходника

```
Accessor to the delegate pin *
```

<a id="sym-1008082"></a>

## UK2Node_Event::FixupEventReference

Source/Editor/BlueprintGraph/Classes/K2Node_Event.h, строка 139 · prototype

```
void UK2Node_Event::FixupEventReference(bool bForce=false)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011042)

<a id="sym-1008083"></a>

## IK2Node_EventNodeInterface::GetEventNodeAction

Source/Editor/BlueprintGraph/Classes/K2Node_EventNodeInterface.h, строка 23 · prototype

```
TSharedPtr<FEdGraphSchemaAction> IK2Node_EventNodeInterface::GetEventNodeAction(const FText & ActionCategory)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1008084"></a>

## UK2Node_ExecutionSequence::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 32 · prototype

```
void UK2Node_ExecutionSequence::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011075)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008085"></a>

## UK2Node_ExecutionSequence::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 33 · prototype

```
FText UK2Node_ExecutionSequence::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011079)

<a id="sym-1008086"></a>

## UK2Node_ExecutionSequence::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 34 · prototype

```
FLinearColor UK2Node_ExecutionSequence::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011078)

<a id="sym-1008087"></a>

## UK2Node_ExecutionSequence::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 35 · prototype

```
FText UK2Node_ExecutionSequence::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011076)

<a id="sym-1008088"></a>

## UK2Node_ExecutionSequence::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 36 · prototype

```
FSlateIcon UK2Node_ExecutionSequence::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011077)

<a id="sym-1008089"></a>

## UK2Node_ExecutionSequence::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 40 · prototype

```
void UK2Node_ExecutionSequence::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011086)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008090"></a>

## UK2Node_ExecutionSequence::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 41 · prototype

```
class:FNodeHandlingFunctor * UK2Node_ExecutionSequence::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011088)

<a id="sym-1008091"></a>

## UK2Node_ExecutionSequence::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 42 · prototype

```
void UK2Node_ExecutionSequence::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011089)

<a id="sym-1008092"></a>

## UK2Node_ExecutionSequence::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 43 · prototype

```
FText UK2Node_ExecutionSequence::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011090)

<a id="sym-1008093"></a>

## UK2Node_ExecutionSequence::CanEverInsertExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 44 · function

```
bool UK2Node_ExecutionSequence::CanEverInsertExecutionPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1008094"></a>

## UK2Node_ExecutionSequence::CanEverRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 45 · function

```
bool UK2Node_ExecutionSequence::CanEverRemoveExecutionPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1008095"></a>

## UK2Node_ExecutionSequence::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 49 · prototype

```
void UK2Node_ExecutionSequence::AddInputPin()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011081)

Комментарий исходника

```
IK2Node_AddPinInterface interface
```

<a id="sym-1008096"></a>

## UK2Node_ExecutionSequence::GetUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 55 · prototype

```
FName UK2Node_ExecutionSequence::GetUniquePinName()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011080)

Комментарий исходника

```
Gets a unique pin name, the next in the sequence
```

<a id="sym-1008097"></a>

## UK2Node_ExecutionSequence::InsertPinIntoExecutionNode

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 62 · prototype

```
void UK2Node_ExecutionSequence::InsertPinIntoExecutionNode(UEdGraphPin * PinToInsertBefore,EPinInsertPosition Position)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011082)

Комментарий исходника

```
Inserts a new execution pin, before the specified execution pin, into an execution node

@param	PinToInsertBefore	The pin to insert a new pin before on the node
```

<a id="sym-1008098"></a>

## UK2Node_ExecutionSequence::RemovePinFromExecutionNode

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 69 · prototype

```
void UK2Node_ExecutionSequence::RemovePinFromExecutionNode(UEdGraphPin * TargetPin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011083)

Комментарий исходника

```
Removes the specified execution pin from an execution node

@param	TargetPin	The pin to remove from the node
```

<a id="sym-1008099"></a>

## UK2Node_ExecutionSequence::CanRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 72 · prototype

```
bool UK2Node_ExecutionSequence::CanRemoveExecutionPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011084)

Комментарий исходника

```
Whether an execution pin can be removed from the node or not
```

<a id="sym-1008100"></a>

## UK2Node_ExecutionSequence::GetThenPinGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 75 · prototype

```
UEdGraphPin * UK2Node_ExecutionSequence::GetThenPinGivenIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011087)

Комментарий исходника

```
@todo document
```

<a id="sym-1008101"></a>

## UK2Node_ExecutionSequence::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_ExecutionSequence.h, строка 79 · prototype

```
FName UK2Node_ExecutionSequence::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011085)

Комментарий исходника

```
Returns the exec output pin name for a given 0-based index
```

<a id="sym-1008102"></a>

## IK2Node_ExternalGraphInterface::GetExternalGraphs

Source/Editor/BlueprintGraph/Classes/K2Node_ExternalGraphInterface.h, строка 23 · prototype

```
TArray<UEdGraph * > IK2Node_ExternalGraphInterface::GetExternalGraphs() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1008103"></a>

## UK2Node_ForEachElementInEnum::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 38 · prototype

```
void UK2Node_ForEachElementInEnum::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011094)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008104"></a>

## UK2Node_ForEachElementInEnum::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 39 · prototype

```
FText UK2Node_ForEachElementInEnum::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011096)

<a id="sym-1008105"></a>

## UK2Node_ForEachElementInEnum::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 40 · prototype

```
FText UK2Node_ForEachElementInEnum::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011097)

<a id="sym-1008106"></a>

## UK2Node_ForEachElementInEnum::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 41 · prototype

```
FSlateIcon UK2Node_ForEachElementInEnum::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011098)

<a id="sym-1008107"></a>

## UK2Node_ForEachElementInEnum::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 45 · function

```
bool UK2Node_ForEachElementInEnum::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1008108"></a>

## UK2Node_ForEachElementInEnum::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 46 · prototype

```
void UK2Node_ForEachElementInEnum::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011099)

<a id="sym-1008109"></a>

## UK2Node_ForEachElementInEnum::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 47 · prototype

```
void UK2Node_ForEachElementInEnum::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011095)

<a id="sym-1008110"></a>

## UK2Node_ForEachElementInEnum::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 48 · prototype

```
void UK2Node_ForEachElementInEnum::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011100)

<a id="sym-1008111"></a>

## UK2Node_ForEachElementInEnum::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 49 · prototype

```
FText UK2Node_ForEachElementInEnum::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011103)

<a id="sym-1008112"></a>

## UK2Node_ForEachElementInEnum::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 50 · prototype

```
void UK2Node_ForEachElementInEnum::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011104)

<a id="sym-1008113"></a>

## UK2Node_ForEachElementInEnum::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 54 · function

```
class:UEnum * UK2Node_ForEachElementInEnum::GetEnum() const
```

AST · строки 54–54

```
54 Возвращает Enum
```

<a id="sym-1008114"></a>

## UK2Node_ForEachElementInEnum::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 55 · prototype

```
void UK2Node_ForEachElementInEnum::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011105)

<a id="sym-1008115"></a>

## UK2Node_ForEachElementInEnum::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_ForEachElementInEnum.h, строка 56 · function

```
bool UK2Node_ForEachElementInEnum::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1008116"></a>

## UK2Node_FormatText::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 29 · prototype

```
void UK2Node_FormatText::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011113)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008117"></a>

## UK2Node_FormatText::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 33 · prototype

```
void UK2Node_FormatText::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011108)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008118"></a>

## UK2Node_FormatText::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 34 · prototype

```
FText UK2Node_FormatText::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011110)

<a id="sym-1008119"></a>

## UK2Node_FormatText::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 35 · function

```
bool UK2Node_FormatText::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1008120"></a>

## UK2Node_FormatText::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 36 · prototype

```
void UK2Node_FormatText::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011114)

<a id="sym-1008121"></a>

## UK2Node_FormatText::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 37 · prototype

```
void UK2Node_FormatText::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011115)

<a id="sym-1008122"></a>

## UK2Node_FormatText::PinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 38 · prototype

```
void UK2Node_FormatText::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011117)

<a id="sym-1008123"></a>

## UK2Node_FormatText::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 39 · prototype

```
FText UK2Node_FormatText::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011118)

<a id="sym-1008124"></a>

## UK2Node_FormatText::GetPinDisplayName

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 40 · prototype

```
FText UK2Node_FormatText::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011111)

<a id="sym-1008125"></a>

## UK2Node_FormatText::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 44 · function

```
bool UK2Node_FormatText::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1008126"></a>

## UK2Node_FormatText::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 45 · function

```
bool UK2Node_FormatText::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1008127"></a>

## UK2Node_FormatText::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 46 · prototype

```
void UK2Node_FormatText::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011120)

<a id="sym-1008128"></a>

## UK2Node_FormatText::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 47 · prototype

```
void UK2Node_FormatText::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011122)

<a id="sym-1008129"></a>

## UK2Node_FormatText::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 48 · prototype

```
ERedirectType UK2Node_FormatText::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011125)

<a id="sym-1008130"></a>

## UK2Node_FormatText::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 49 · prototype

```
bool UK2Node_FormatText::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011126)

<a id="sym-1008131"></a>

## UK2Node_FormatText::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 50 · prototype

```
void UK2Node_FormatText::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011133)

<a id="sym-1008132"></a>

## UK2Node_FormatText::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 51 · prototype

```
FText UK2Node_FormatText::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011134)

<a id="sym-1008133"></a>

## UK2Node_FormatText::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 52 · function

```
int32 UK2Node_FormatText::GetNodeRefreshPriority() const
```

AST · строки 52–52

```
52 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008134"></a>

## UK2Node_FormatText::AddArgumentPin

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 57 · prototype

```
void UK2Node_FormatText::AddArgumentPin()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011128)

Комментарий исходника

```
Adds a new pin to the node
```

<a id="sym-1008135"></a>

## UK2Node_FormatText::GetArgumentCount

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 60 · function

```
int32 UK2Node_FormatText::GetArgumentCount() const
```

Возвращает результат PinNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает PinNames.Num()
```

<a id="sym-1008136"></a>

## UK2Node_FormatText::GetArgumentName

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 68 · prototype

```
FText UK2Node_FormatText::GetArgumentName(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011127)

Комментарий исходника

```
Returns argument name based on argument index

@param InIndex		The argument's index to find the name for
@return				Returns the argument's name if available
```

<a id="sym-1008137"></a>

## UK2Node_FormatText::RemoveArgument

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 71 · prototype

```
void UK2Node_FormatText::RemoveArgument(int32 InIndex)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011129)

Комментарий исходника

```
Removes the argument at a given index
```

<a id="sym-1008138"></a>

## UK2Node_FormatText::SetArgumentName

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 79 · prototype

```
void UK2Node_FormatText::SetArgumentName(int32 InIndex,FName InName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011130)

Комментарий исходника

```
Sets an argument name

@param InIndex		The argument's index to find the name for
@param InName		Name to set the argument to
```

<a id="sym-1008139"></a>

## UK2Node_FormatText::SwapArguments

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 82 · prototype

```
void UK2Node_FormatText::SwapArguments(int32 InIndexA,int32 InIndexB)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011131)

Комментарий исходника

```
Swaps two arguments by index
```

<a id="sym-1008140"></a>

## UK2Node_FormatText::GetFormatPin

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 85 · prototype

```
UEdGraphPin * UK2Node_FormatText::GetFormatPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011132)

Комментарий исходника

```
returns Format pin
```

<a id="sym-1008141"></a>

## UK2Node_FormatText::CanEditArguments

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 88 · function

```
bool UK2Node_FormatText::CanEditArguments() const
```

AST · строки 88–88

```
88 Возвращает GetFormatPin()->LinkedTo.Num() > 0
```

<a id="sym-1008142"></a>

## UK2Node_FormatText::FindArgumentPin

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 96 · prototype

```
UEdGraphPin * UK2Node_FormatText::FindArgumentPin(const FName InPinName) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011124)

Комментарий исходника

```
Finds an argument pin by name, checking strings in a strict, case sensitive fashion

@param InPinName		The pin name to check for
@return				NULL if the pin was not found, otherwise the found pin.
```

<a id="sym-1008143"></a>

## UK2Node_FormatText::SynchronizeArgumentPinType

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 100 · prototype

```
void UK2Node_FormatText::SynchronizeArgumentPinType(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011109)

Комментарий исходника

```
Synchronize the type of the given argument pin with the type its connected to, or reset it to a wildcard pin if there's no connection
```

<a id="sym-1008144"></a>

## UK2Node_FormatText::GetUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_FormatText.h, строка 103 · prototype

```
FName UK2Node_FormatText::GetUniquePinName()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011112)

Комментарий исходника

```
Returns a unique pin name to use for a pin
```

<a id="sym-1008145"></a>

## UK2Node_FunctionEntry::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 57 · prototype

```
void UK2Node_FunctionEntry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011145)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008146"></a>

## UK2Node_FunctionEntry::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 58 · prototype

```
void UK2Node_FunctionEntry::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011146)

<a id="sym-1008147"></a>

## UK2Node_FunctionEntry::PreSave

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 59 · prototype

```
void UK2Node_FunctionEntry::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011143)

<a id="sym-1008148"></a>

## UK2Node_FunctionEntry::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 60 · prototype

```
void UK2Node_FunctionEntry::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011144)

<a id="sym-1008149"></a>

## UK2Node_FunctionEntry::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 64 · prototype

```
void UK2Node_FunctionEntry::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011151)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008150"></a>

## UK2Node_FunctionEntry::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 65 · prototype

```
FText UK2Node_FunctionEntry::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011147)

<a id="sym-1008151"></a>

## UK2Node_FunctionEntry::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 66 · prototype

```
void UK2Node_FunctionEntry::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011148)

<a id="sym-1008152"></a>

## UK2Node_FunctionEntry::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 67 · prototype

```
TSharedPtr<class INameValidatorInterface> UK2Node_FunctionEntry::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011149)

<a id="sym-1008153"></a>

## UK2Node_FunctionEntry::GetCanRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 68 · prototype

```
bool UK2Node_FunctionEntry::GetCanRenameNode() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011150)

<a id="sym-1008154"></a>

## UK2Node_FunctionEntry::CanUserDeleteNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 69 · function

```
bool UK2Node_FunctionEntry::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1008155"></a>

## UK2Node_FunctionEntry::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 70 · prototype

```
bool UK2Node_FunctionEntry::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011164)

<a id="sym-1008156"></a>

## UK2Node_FunctionEntry::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 71 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_FunctionEntry::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011165)

<a id="sym-1008157"></a>

## UK2Node_FunctionEntry::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 72 · prototype

```
FText UK2Node_FunctionEntry::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011166)

<a id="sym-1008158"></a>

## UK2Node_FunctionEntry::FindDiffs

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 73 · prototype

```
void UK2Node_FunctionEntry::FindDiffs(UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011167)

<a id="sym-1008159"></a>

## UK2Node_FunctionEntry::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 74 · prototype

```
bool UK2Node_FunctionEntry::IsCompatibleWithGraph(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011170)

<a id="sym-1008160"></a>

## UK2Node_FunctionEntry::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 75 · prototype

```
void UK2Node_FunctionEntry::PostPasteNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011171)

<a id="sym-1008161"></a>

## UK2Node_FunctionEntry::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 76 · prototype

```
void UK2Node_FunctionEntry::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011172)

<a id="sym-1008162"></a>

## UK2Node_FunctionEntry::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 80 · function

```
bool UK2Node_FunctionEntry::DrawNodeAsEntry() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-1008163"></a>

## UK2Node_FunctionEntry::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 81 · prototype

```
class:FNodeHandlingFunctor * UK2Node_FunctionEntry::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011162)

<a id="sym-1008164"></a>

## UK2Node_FunctionEntry::GetRedirectPinNames

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 82 · prototype

```
void UK2Node_FunctionEntry::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011163)

<a id="sym-1008165"></a>

## UK2Node_FunctionEntry::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 83 · prototype

```
void UK2Node_FunctionEntry::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011174)

<a id="sym-1008166"></a>

## UK2Node_FunctionEntry::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 84 · prototype

```
void UK2Node_FunctionEntry::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011175)

<a id="sym-1008167"></a>

## UK2Node_FunctionEntry::ClearCachedBlueprintData

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 85 · prototype

```
void UK2Node_FunctionEntry::ClearCachedBlueprintData(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011159)

<a id="sym-1008168"></a>

## UK2Node_FunctionEntry::FixupPinStringDataReferences

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 86 · prototype

```
void UK2Node_FunctionEntry::FixupPinStringDataReferences(FArchive * SavingArchive)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011176)

<a id="sym-1008169"></a>

## UK2Node_FunctionEntry::RenameUserDefinedPinImpl

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 87 · prototype

```
ERenamePinResult UK2Node_FunctionEntry::RenameUserDefinedPinImpl(FName OldName,FName NewName,bool bTest)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011177)

<a id="sym-1008170"></a>

## UK2Node_FunctionEntry::CanUseRefParams

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 91 · function

```
bool UK2Node_FunctionEntry::CanUseRefParams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1008171"></a>

## UK2Node_FunctionEntry::ShouldUseConstRefParams

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 92 · prototype

```
bool UK2Node_FunctionEntry::ShouldUseConstRefParams() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011179)

<a id="sym-1008172"></a>

## UK2Node_FunctionEntry::ModifyUserDefinedPinDefaultValue

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 93 · prototype

```
bool UK2Node_FunctionEntry::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011178)

<a id="sym-1008173"></a>

## UK2Node_FunctionEntry::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 97 · prototype

```
bool UK2Node_FunctionEntry::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011154)

Комментарий исходника

```
~ Begin K2Node_FunctionTerminator Interface
```

<a id="sym-1008174"></a>

## UK2Node_FunctionEntry::CreatePinFromUserDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 98 · prototype

```
UEdGraphPin * UK2Node_FunctionEntry::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011155)

<a id="sym-1008175"></a>

## UK2Node_FunctionEntry::GetFunctionVariableCache

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 102 · prototype

```
TSharedPtr<FStructOnScope> UK2Node_FunctionEntry::GetFunctionVariableCache(bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011156)

Комментарий исходника

```
Gets the UFunction and function variable cache structure that should be used for serialization fixups for local variables. If bForceRefresh is true it will always recreate the cache
```

<a id="sym-1008176"></a>

## UK2Node_FunctionEntry::RefreshFunctionVariableCache

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 105 · prototype

```
bool UK2Node_FunctionEntry::RefreshFunctionVariableCache()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011157)

Комментарий исходника

```
Copies data from the local variable defaults into the variable cache
```

<a id="sym-1008177"></a>

## UK2Node_FunctionEntry::UpdateLoadedDefaultValues

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 108 · prototype

```
bool UK2Node_FunctionEntry::UpdateLoadedDefaultValues(bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011158)

Комментарий исходника

```
Handles updating loaded default values, by going default string into variable cache and back, if bForceRefresh it will happen even if the cache is already setup
```

<a id="sym-1008178"></a>

## UK2Node_FunctionEntry::RemoveOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 111 · prototype

```
void UK2Node_FunctionEntry::RemoveOutputPin(UEdGraphPin * PinToRemove)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011153)

Комментарий исходника

```
Removes an output pin from the node
```

<a id="sym-1008179"></a>

## UK2Node_FunctionEntry::GetAutoWorldContextPin

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 114 · prototype

```
UEdGraphPin * UK2Node_FunctionEntry::GetAutoWorldContextPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011152)

Комментарий исходника

```
Returns pin for the automatically added WorldContext parameter (used only by BlueprintFunctionLibrary).
```

<a id="sym-1008180"></a>

## UK2Node_FunctionEntry::GetFunctionFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 117 · prototype

```
int32 UK2Node_FunctionEntry::GetFunctionFlags() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011173)

Комментарий исходника

```
Retrieves the function flags from the UFunction that this function entry node represents
```

<a id="sym-1008181"></a>

## UK2Node_FunctionEntry::GetExtraFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 120 · function

```
int32 UK2Node_FunctionEntry::GetExtraFlags() const
```

AST · строки 120–123

```
122 Возвращает ExtraFlags
```

<a id="sym-1008182"></a>

## UK2Node_FunctionEntry::SetExtraFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 126 · function

```
void UK2Node_FunctionEntry::SetExtraFlags(int32 InFlags)
```

AST · строки 126–129

```
128 Записывает в ExtraFlags значение (InFlags & ~FUNC_Native)
```

<a id="sym-1008183"></a>

## UK2Node_FunctionEntry::AddExtraFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 131 · function

```
void UK2Node_FunctionEntry::AddExtraFlags(int32 InFlags)
```

AST · строки 131–134

```
133 Обновляет ExtraFlags операцией |= с InFlags
```

<a id="sym-1008184"></a>

## UK2Node_FunctionEntry::ClearExtraFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 136 · function

```
void UK2Node_FunctionEntry::ClearExtraFlags(int32 InFlags)
```

AST · строки 136–139

```
138 Обновляет ExtraFlags операцией &= с ~InFlags
```

<a id="sym-1008185"></a>

## UK2Node_FunctionEntry::HasAnyExtraFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 142 · function

```
bool UK2Node_FunctionEntry::HasAnyExtraFlags(int32 FlagsToCheck) const
```

AST · строки 142–145

```
144 Возвращает (ExtraFlags & FlagsToCheck) != 0 || FlagsToCheck == ~0
```

<a id="sym-1008186"></a>

## UK2Node_FunctionEntry::HasAllExtraFlags

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 148 · function

```
bool UK2Node_FunctionEntry::HasAllExtraFlags(int32 FlagsToCheck) const
```

AST · строки 148–151

```
150 Возвращает ((ExtraFlags & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1008187"></a>

## UK2Node_FunctionEntry::UpdateVariableStructFromDefaults

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 155 · prototype

```
bool UK2Node_FunctionEntry::UpdateVariableStructFromDefaults(const UStruct * VariableStruct,uint8 * VariableStructData)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011160)

Комментарий исходника

```
Copies data from any local variables matching properties in VariableStruct into the VariableStructData
```

<a id="sym-1008188"></a>

## UK2Node_FunctionEntry::UpdateDefaultsFromVariableStruct

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionEntry.h, строка 158 · prototype

```
bool UK2Node_FunctionEntry::UpdateDefaultsFromVariableStruct(const UStruct * VariableStruct,uint8 * VariableStructData)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011161)

Комментарий исходника

```
Copies data from VariableStruct into the local variables
```

<a id="sym-1008189"></a>

## UK2Node_FunctionResult::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 33 · prototype

```
void UK2Node_FunctionResult::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011191)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008190"></a>

## UK2Node_FunctionResult::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 34 · prototype

```
FText UK2Node_FunctionResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011190)

<a id="sym-1008191"></a>

## UK2Node_FunctionResult::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 35 · prototype

```
FText UK2Node_FunctionResult::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011197)

<a id="sym-1008192"></a>

## UK2Node_FunctionResult::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 36 · prototype

```
void UK2Node_FunctionResult::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011207)

<a id="sym-1008193"></a>

## UK2Node_FunctionResult::DrawNodeAsExit

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 40 · function

```
bool UK2Node_FunctionResult::DrawNodeAsExit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1008194"></a>

## UK2Node_FunctionResult::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 41 · function

```
bool UK2Node_FunctionResult::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1008195"></a>

## UK2Node_FunctionResult::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 42 · prototype

```
class:FNodeHandlingFunctor * UK2Node_FunctionResult::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011196)

<a id="sym-1008196"></a>

## UK2Node_FunctionResult::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 43 · prototype

```
void UK2Node_FunctionResult::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011198)

<a id="sym-1008197"></a>

## UK2Node_FunctionResult::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 44 · prototype

```
bool UK2Node_FunctionResult::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011199)

<a id="sym-1008198"></a>

## UK2Node_FunctionResult::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 45 · prototype

```
void UK2Node_FunctionResult::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011201)

<a id="sym-1008199"></a>

## UK2Node_FunctionResult::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 46 · prototype

```
void UK2Node_FunctionResult::PostPasteNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011202)

<a id="sym-1008200"></a>

## UK2Node_FunctionResult::CanUserDeleteNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 47 · prototype

```
bool UK2Node_FunctionResult::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011203)

<a id="sym-1008201"></a>

## UK2Node_FunctionResult::FixupPinStringDataReferences

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 48 · prototype

```
void UK2Node_FunctionResult::FixupPinStringDataReferences(FArchive * SavingArchive)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011194)

<a id="sym-1008202"></a>

## UK2Node_FunctionResult::RenameUserDefinedPinImpl

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 49 · prototype

```
ERenamePinResult UK2Node_FunctionResult::RenameUserDefinedPinImpl(FName OldName,FName NewName,bool bTest)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011195)

<a id="sym-1008203"></a>

## UK2Node_FunctionResult::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 53 · prototype

```
bool UK2Node_FunctionResult::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011192)

Комментарий исходника

```
~ Begin UK2Node_EditablePinBase Interface
```

<a id="sym-1008204"></a>

## UK2Node_FunctionResult::CreatePinFromUserDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 54 · prototype

```
UEdGraphPin * UK2Node_FunctionResult::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011193)

<a id="sym-1008205"></a>

## UK2Node_FunctionResult::PromoteFromInterfaceOverride

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 58 · prototype

```
void UK2Node_FunctionResult::PromoteFromInterfaceOverride(bool bIsPrimaryTerminator=true)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011208)

Комментарий исходника

```
~ Begin K2Node_FunctionTerminator Interface
```

<a id="sym-1008206"></a>

## UK2Node_FunctionResult::GetAllResultNodes

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 61 · prototype

```
TArray<UK2Node_FunctionResult * > UK2Node_FunctionResult::GetAllResultNodes() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011200)

<a id="sym-1008207"></a>

## UK2Node_FunctionResult::SyncWithEntryNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 64 · prototype

```
void UK2Node_FunctionResult::SyncWithEntryNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011204)

<a id="sym-1008208"></a>

## UK2Node_FunctionResult::SyncWithPrimaryResultNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 65 · prototype

```
void UK2Node_FunctionResult::SyncWithPrimaryResultNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011205)

<a id="sym-1008209"></a>

## UK2Node_FunctionResult::MakePinsEditable

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionResult.h, строка 66 · prototype

```
void UK2Node_FunctionResult::MakePinsEditable()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011206)

<a id="sym-1008210"></a>

## UK2Node_FunctionTerminator::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 35 · prototype

```
void UK2Node_FunctionTerminator::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011210)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008211"></a>

## UK2Node_FunctionTerminator::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 39 · prototype

```
FLinearColor UK2Node_FunctionTerminator::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011211)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008212"></a>

## UK2Node_FunctionTerminator::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 40 · prototype

```
FString UK2Node_FunctionTerminator::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011212)

<a id="sym-1008213"></a>

## UK2Node_FunctionTerminator::CreateUniquePinName

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 41 · prototype

```
FName UK2Node_FunctionTerminator::CreateUniquePinName(FName SourcePinName) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011213)

<a id="sym-1008214"></a>

## UK2Node_FunctionTerminator::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 42 · prototype

```
void UK2Node_FunctionTerminator::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011219)

<a id="sym-1008215"></a>

## UK2Node_FunctionTerminator::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 43 · prototype

```
bool UK2Node_FunctionTerminator::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011215)

<a id="sym-1008216"></a>

## UK2Node_FunctionTerminator::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 47 · function

```
bool UK2Node_FunctionTerminator::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1008217"></a>

## UK2Node_FunctionTerminator::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 48 · prototype

```
void UK2Node_FunctionTerminator::PostPasteNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011216)

<a id="sym-1008218"></a>

## UK2Node_FunctionTerminator::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 52 · prototype

```
bool UK2Node_FunctionTerminator::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011214)

Комментарий исходника

```
~ Begin UK2Node_EditablePinBase Interface
```

<a id="sym-1008219"></a>

## UK2Node_FunctionTerminator::PromoteFromInterfaceOverride

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 56 · prototype

```
void UK2Node_FunctionTerminator::PromoteFromInterfaceOverride(bool bIsPrimaryTerminator=true)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011217)

Комментарий исходника

```
Promotes the node from being a part of an interface override to a full function that allows for parameter and result pin additions
```

<a id="sym-1008220"></a>

## UK2Node_FunctionTerminator::FindSignatureFunction

Source/Editor/BlueprintGraph/Classes/K2Node_FunctionTerminator.h, строка 59 · prototype

```
UFunction * UK2Node_FunctionTerminator::FindSignatureFunction() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011218)

Комментарий исходника

```
Returns the UFunction that this node actually represents, this will work for both inherited and newly created functions
```

<a id="sym-1008221"></a>

## UK2Node_GeneratedBoundEvent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 49 · prototype

```
FText UK2Node_GeneratedBoundEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011220)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008222"></a>

## UK2Node_GeneratedBoundEvent::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 50 · prototype

```
void UK2Node_GeneratedBoundEvent::ReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011221)

<a id="sym-1008223"></a>

## UK2Node_GeneratedBoundEvent::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 54 · function

```
bool UK2Node_GeneratedBoundEvent::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1008224"></a>

## UK2Node_GeneratedBoundEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 55 · prototype

```
UClass * UK2Node_GeneratedBoundEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011223)

<a id="sym-1008225"></a>

## UK2Node_GeneratedBoundEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 56 · prototype

```
void UK2Node_GeneratedBoundEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011224)

<a id="sym-1008226"></a>

## UK2Node_GeneratedBoundEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 57 · prototype

```
void UK2Node_GeneratedBoundEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011225)

<a id="sym-1008227"></a>

## UK2Node_GeneratedBoundEvent::IsUsedByAuthorityOnlyDelegate

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 61 · prototype

```
bool UK2Node_GeneratedBoundEvent::IsUsedByAuthorityOnlyDelegate() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011226)

Комментарий исходника

```
~ Begin K2Node_Event Interface
```

<a id="sym-1008228"></a>

## UK2Node_GeneratedBoundEvent::GetTargetDelegateProperty

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 65 · prototype

```
FMulticastDelegateProperty * UK2Node_GeneratedBoundEvent::GetTargetDelegateProperty() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011227)

Комментарий исходника

```
Return the delegate property that this event is bound to
```

<a id="sym-1008229"></a>

## UK2Node_GeneratedBoundEvent::GetTargetDelegateDisplayName

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 68 · prototype

```
FText UK2Node_GeneratedBoundEvent::GetTargetDelegateDisplayName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011228)

Комментарий исходника

```
Gets the proper display name for the property
```

<a id="sym-1008230"></a>

## UK2Node_GeneratedBoundEvent::InitializeGeneratedBoundEventParams

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 71 · prototype

```
void UK2Node_GeneratedBoundEvent::InitializeGeneratedBoundEventParams(const FMulticastDelegateProperty * InDelegateProperty)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011222)

Комментарий исходника

```
Initialize this node with the provided delegate
```

<a id="sym-1008231"></a>

## UK2Node_GeneratedBoundEvent::IsDelegateValid

Source/Editor/BlueprintGraph/Classes/K2Node_GeneratedBoundEvent.h, строка 76 · prototype

```
bool UK2Node_GeneratedBoundEvent::IsDelegateValid() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011229)

Комментарий исходника

```
Returns true if there is a delegate on this blueprint with a name that matches ComponentPropertyName
```

<a id="sym-1008232"></a>

## UK2Node_GenericCreateObject::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GenericCreateObject.h, строка 25 · prototype

```
UE_API void UK2Node_GenericCreateObject::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011232)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008233"></a>

## UK2Node_GenericCreateObject::EarlyValidation

Source/Editor/BlueprintGraph/Classes/K2Node_GenericCreateObject.h, строка 26 · prototype

```
UE_API void UK2Node_GenericCreateObject::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011233)

<a id="sym-1008234"></a>

## UK2Node_GenericCreateObject::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_GenericCreateObject.h, строка 27 · prototype

```
UE_API bool UK2Node_GenericCreateObject::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011234)

<a id="sym-1008235"></a>

## UK2Node_GenericCreateObject::UseWorldContext

Source/Editor/BlueprintGraph/Classes/K2Node_GenericCreateObject.h, строка 30 · function

```
bool UK2Node_GenericCreateObject::UseWorldContext() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1008236"></a>

## UK2Node_GenericCreateObject::UseOuter

Source/Editor/BlueprintGraph/Classes/K2Node_GenericCreateObject.h, строка 31 · function

```
bool UK2Node_GenericCreateObject::UseOuter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1008237"></a>

## UK2Node_GenericCreateObject::ExpandDefaultToSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_GenericCreateObject.h, строка 42 · prototype

```
UE_API bool UK2Node_GenericCreateObject::ExpandDefaultToSelfPin(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UK2Node_CallFunction * CallCreateNode)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011235)

Комментарий исходника

```
attaches a self node to the self pin of 'this' if the CallCreateNode function has DefaultToSelf in it's metadata

@param	CompilerContext		the context to expand in - likely passed from ExpandNode
@param	SourceGraph			the graph to expand in - likely passed from ExpandNode
@param	CallCreateNode		the CallFunction node that 'this' is imitating

@return	true on success.
```

<a id="sym-1008238"></a>

## UK2Node_GenericToText::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 17 · prototype

```
void UK2Node_GenericToText::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011238)

Комментарий исходника

```
~ Begin UK2Node Interface.
```

<a id="sym-1008239"></a>

## UK2Node_GenericToText::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 18 · prototype

```
void UK2Node_GenericToText::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011241)

<a id="sym-1008240"></a>

## UK2Node_GenericToText::PinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 19 · prototype

```
void UK2Node_GenericToText::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011242)

<a id="sym-1008241"></a>

## UK2Node_GenericToText::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 20 · prototype

```
void UK2Node_GenericToText::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011243)

<a id="sym-1008242"></a>

## UK2Node_GenericToText::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 21 · prototype

```
bool UK2Node_GenericToText::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011248)

<a id="sym-1008243"></a>

## UK2Node_GenericToText::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 22 · prototype

```
void UK2Node_GenericToText::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011245)

<a id="sym-1008244"></a>

## UK2Node_GenericToText::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 23 · prototype

```
void UK2Node_GenericToText::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011246)

<a id="sym-1008245"></a>

## UK2Node_GenericToText::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 24 · function

```
bool UK2Node_GenericToText::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-1008246"></a>

## UK2Node_GenericToText::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 28 · function

```
bool UK2Node_GenericToText::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-1008247"></a>

## UK2Node_GenericToText::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 33 · prototype

```
FText UK2Node_GenericToText::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011244)

<a id="sym-1008248"></a>

## UK2Node_GenericToText::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 34 · prototype

```
FText UK2Node_GenericToText::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011240)

<a id="sym-1008249"></a>

## UK2Node_GenericToText::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 35 · prototype

```
void UK2Node_GenericToText::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011249)

<a id="sym-1008250"></a>

## UK2Node_GenericToText::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 36 · prototype

```
FText UK2Node_GenericToText::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011250)

<a id="sym-1008251"></a>

## UK2Node_GenericToText::SynchronizeArgumentPinType

Source/Editor/BlueprintGraph/Classes/K2Node_GenericToText.h, строка 41 · prototype

```
void UK2Node_GenericToText::SynchronizeArgumentPinType()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011239)

Комментарий исходника

```
Synchronize the type of the given argument pin with the type its connected to, or reset it to a wildcard pin if there's no connection
```

<a id="sym-1008252"></a>

## UK2Node_GetArrayItem::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 38 · function

```
bool UK2Node_GetArrayItem::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1008253"></a>

## UK2Node_GetArrayItem::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 39 · prototype

```
void UK2Node_GetArrayItem::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011258)

<a id="sym-1008254"></a>

## UK2Node_GetArrayItem::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 40 · prototype

```
void UK2Node_GetArrayItem::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011259)

<a id="sym-1008255"></a>

## UK2Node_GetArrayItem::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 41 · prototype

```
FText UK2Node_GetArrayItem::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011260)

<a id="sym-1008256"></a>

## UK2Node_GetArrayItem::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 42 · prototype

```
FText UK2Node_GetArrayItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011261)

<a id="sym-1008257"></a>

## UK2Node_GetArrayItem::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 43 · prototype

```
class:FNodeHandlingFunctor * UK2Node_GetArrayItem::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011262)

<a id="sym-1008258"></a>

## UK2Node_GetArrayItem::CreateNodeImage

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 44 · prototype

```
TSharedPtr<SWidget> UK2Node_GetArrayItem::CreateNodeImage() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011263)

<a id="sym-1008259"></a>

## UK2Node_GetArrayItem::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 45 · prototype

```
void UK2Node_GetArrayItem::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011264)

<a id="sym-1008260"></a>

## UK2Node_GetArrayItem::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 46 · function

```
bool UK2Node_GetArrayItem::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1008261"></a>

## UK2Node_GetArrayItem::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 47 · prototype

```
FSlateIcon UK2Node_GetArrayItem::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011266)

<a id="sym-1008262"></a>

## UK2Node_GetArrayItem::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 51 · function

```
bool UK2Node_GetArrayItem::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1008263"></a>

## UK2Node_GetArrayItem::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 52 · prototype

```
void UK2Node_GetArrayItem::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011271)

<a id="sym-1008264"></a>

## UK2Node_GetArrayItem::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 53 · prototype

```
void UK2Node_GetArrayItem::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011267)

<a id="sym-1008265"></a>

## UK2Node_GetArrayItem::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 54 · prototype

```
FBlueprintNodeSignature UK2Node_GetArrayItem::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011269)

<a id="sym-1008266"></a>

## UK2Node_GetArrayItem::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 55 · function

```
int32 UK2Node_GetArrayItem::GetNodeRefreshPriority() const
```

AST · строки 55–55

```
55 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008267"></a>

## UK2Node_GetArrayItem::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 56 · prototype

```
FText UK2Node_GetArrayItem::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011270)

<a id="sym-1008268"></a>

## UK2Node_GetArrayItem::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 57 · prototype

```
void UK2Node_GetArrayItem::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011272)

<a id="sym-1008269"></a>

## UK2Node_GetArrayItem::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 58 · prototype

```
bool UK2Node_GetArrayItem::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011273)

<a id="sym-1008270"></a>

## UK2Node_GetArrayItem::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 59 · prototype

```
bool UK2Node_GetArrayItem::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011274)

<a id="sym-1008271"></a>

## UK2Node_GetArrayItem::GetTargetArrayPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 63 · function

```
UEdGraphPin * UK2Node_GetArrayItem::GetTargetArrayPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 63–63

```
63 Возвращает Pins[0]
```

<a id="sym-1008272"></a>

## UK2Node_GetArrayItem::GetIndexPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 66 · function

```
UEdGraphPin * UK2Node_GetArrayItem::GetIndexPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 66–66

```
66 Возвращает Pins[1]
```

<a id="sym-1008273"></a>

## UK2Node_GetArrayItem::GetResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 69 · function

```
UEdGraphPin * UK2Node_GetArrayItem::GetResultPin() const
```

Возвращает результат индексирования Pins значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 69–69

```
69 Возвращает Pins[2]
```

<a id="sym-1008274"></a>

## UK2Node_GetArrayItem::SetDesiredReturnType

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 72 · prototype

```
void UK2Node_GetArrayItem::SetDesiredReturnType(bool bAsReference)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011275)

Комментарий исходника

```
Sets weather we want the array item returned as a reference or by value (as a copy)
```

<a id="sym-1008275"></a>

## UK2Node_GetArrayItem::ToggleReturnPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 76 · prototype

```
void UK2Node_GetArrayItem::ToggleReturnPin()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011276)

Комментарий исходника

```
Flips the node's desired 'ReturnByRef' setting & refreshes the node if necessary
```

<a id="sym-1008276"></a>

## UK2Node_GetArrayItem::PropagatePinType

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 78 · prototype

```
void UK2Node_GetArrayItem::PropagatePinType(FEdGraphPinType & InType)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011277)

Комментарий исходника

```
Propagates pin type to the Array pin and the Result pin
```

<a id="sym-1008277"></a>

## UK2Node_GetArrayItem::IsSetToReturnRef

Source/Editor/BlueprintGraph/Classes/K2Node_GetArrayItem.h, строка 80 · prototype

```
bool UK2Node_GetArrayItem::IsSetToReturnRef() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011278)

Комментарий исходника

```
Determines if this node wants to return by ref, and if it is able to do so
```

<a id="sym-1008278"></a>

## UK2Node_GetClassDefaults::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 33 · prototype

```
void UK2Node_GetClassDefaults::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011288)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008279"></a>

## UK2Node_GetClassDefaults::PreEditChange

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 34 · prototype

```
void UK2Node_GetClassDefaults::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011287)

<a id="sym-1008280"></a>

## UK2Node_GetClassDefaults::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 35 · prototype

```
void UK2Node_GetClassDefaults::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011286)

<a id="sym-1008281"></a>

## UK2Node_GetClassDefaults::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 39 · prototype

```
FText UK2Node_GetClassDefaults::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011289)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008282"></a>

## UK2Node_GetClassDefaults::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 40 · prototype

```
void UK2Node_GetClassDefaults::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011290)

<a id="sym-1008283"></a>

## UK2Node_GetClassDefaults::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 41 · prototype

```
void UK2Node_GetClassDefaults::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011291)

<a id="sym-1008284"></a>

## UK2Node_GetClassDefaults::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 42 · prototype

```
void UK2Node_GetClassDefaults::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011293)

<a id="sym-1008285"></a>

## UK2Node_GetClassDefaults::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 43 · prototype

```
void UK2Node_GetClassDefaults::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011292)

<a id="sym-1008286"></a>

## UK2Node_GetClassDefaults::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 44 · prototype

```
void UK2Node_GetClassDefaults::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011294)

<a id="sym-1008287"></a>

## UK2Node_GetClassDefaults::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 45 · prototype

```
bool UK2Node_GetClassDefaults::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011295)

<a id="sym-1008288"></a>

## UK2Node_GetClassDefaults::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 49 · function

```
bool UK2Node_GetClassDefaults::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1008289"></a>

## UK2Node_GetClassDefaults::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 50 · function

```
bool UK2Node_GetClassDefaults::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1008290"></a>

## UK2Node_GetClassDefaults::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 51 · prototype

```
void UK2Node_GetClassDefaults::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011296)

<a id="sym-1008291"></a>

## UK2Node_GetClassDefaults::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 52 · prototype

```
class:FNodeHandlingFunctor * UK2Node_GetClassDefaults::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011297)

<a id="sym-1008292"></a>

## UK2Node_GetClassDefaults::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 53 · prototype

```
void UK2Node_GetClassDefaults::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011298)

<a id="sym-1008293"></a>

## UK2Node_GetClassDefaults::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 54 · prototype

```
void UK2Node_GetClassDefaults::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011299)

<a id="sym-1008294"></a>

## UK2Node_GetClassDefaults::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 55 · prototype

```
FText UK2Node_GetClassDefaults::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011300)

<a id="sym-1008295"></a>

## UK2Node_GetClassDefaults::FindClassPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 60 · function

```
UEdGraphPin * UK2Node_GetClassDefaults::FindClassPin() const
```

Возвращает результат FindClassPin с аргументами Pins. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FindClassPin(Pins)
```

<a id="sym-1008296"></a>

## UK2Node_GetClassDefaults::GetInputClass

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 66 · function

```
UClass * UK2Node_GetClassDefaults::GetInputClass() const
```

AST · строки 66–69

```
68 Возвращает GetInputClass(FindClassPin())
```

<a id="sym-1008297"></a>

## UK2Node_GetClassDefaults::OnBlueprintClassModified

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 71 · prototype

```
void UK2Node_GetClassDefaults::OnBlueprintClassModified(UBlueprint * TargetBlueprint)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011304)

<a id="sym-1008298"></a>

## UK2Node_GetClassDefaults::FindClassPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 79 · prototype

```
UEdGraphPin * UK2Node_GetClassDefaults::FindClassPin(const TArray<UEdGraphPin * > & FromPins) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011301)

Комментарий исходника

```
Finds and returns the class input pin.

@param FromPins	A list of pins to search.
```

<a id="sym-1008299"></a>

## UK2Node_GetClassDefaults::GetInputClass

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 86 · prototype

```
UClass * UK2Node_GetClassDefaults::GetInputClass(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011303)

Комментарий исходника

```
Determines the input class type from the given pin.

@param FromPin	Input class pin.
```

<a id="sym-1008300"></a>

## UK2Node_GetClassDefaults::CreateOutputPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 93 · prototype

```
void UK2Node_GetClassDefaults::CreateOutputPins(UClass * InClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011305)

Комментарий исходника

```
Creates the full set of output pins (properties) from the given input class.

@param InClass	Input class type.
```

<a id="sym-1008301"></a>

## UK2Node_GetClassDefaults::OnClassPinChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetClassDefaults.h, строка 96 · prototype

```
void UK2Node_GetClassDefaults::OnClassPinChanged()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011306)

Комментарий исходника

```
Will be called whenever the class pin selector changes its value.
```

<a id="sym-1008302"></a>

## UK2Node_GetDataTableRow::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 36 · prototype

```
UE_API void UK2Node_GetDataTableRow::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011308)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008303"></a>

## UK2Node_GetDataTableRow::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 37 · prototype

```
UE_API FText UK2Node_GetDataTableRow::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011326)

<a id="sym-1008304"></a>

## UK2Node_GetDataTableRow::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 38 · prototype

```
UE_API void UK2Node_GetDataTableRow::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011320)

<a id="sym-1008305"></a>

## UK2Node_GetDataTableRow::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 39 · prototype

```
UE_API FText UK2Node_GetDataTableRow::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011321)

<a id="sym-1008306"></a>

## UK2Node_GetDataTableRow::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 40 · prototype

```
UE_API void UK2Node_GetDataTableRow::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011327)

<a id="sym-1008307"></a>

## UK2Node_GetDataTableRow::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 41 · prototype

```
UE_API FSlateIcon UK2Node_GetDataTableRow::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011328)

<a id="sym-1008308"></a>

## UK2Node_GetDataTableRow::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 42 · prototype

```
UE_API void UK2Node_GetDataTableRow::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011329)

<a id="sym-1008309"></a>

## UK2Node_GetDataTableRow::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 46 · function

```
bool UK2Node_GetDataTableRow::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1008310"></a>

## UK2Node_GetDataTableRow::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 47 · prototype

```
UE_API void UK2Node_GetDataTableRow::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011316)

<a id="sym-1008311"></a>

## UK2Node_GetDataTableRow::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 48 · prototype

```
UE_API void UK2Node_GetDataTableRow::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011317)

<a id="sym-1008312"></a>

## UK2Node_GetDataTableRow::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 49 · prototype

```
UE_API FText UK2Node_GetDataTableRow::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011318)

<a id="sym-1008313"></a>

## UK2Node_GetDataTableRow::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 50 · prototype

```
UE_API bool UK2Node_GetDataTableRow::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011319)

<a id="sym-1008314"></a>

## UK2Node_GetDataTableRow::EarlyValidation

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 51 · prototype

```
UE_API void UK2Node_GetDataTableRow::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011330)

<a id="sym-1008315"></a>

## UK2Node_GetDataTableRow::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 52 · prototype

```
UE_API void UK2Node_GetDataTableRow::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011331)

<a id="sym-1008316"></a>

## UK2Node_GetDataTableRow::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 53 · prototype

```
UE_API void UK2Node_GetDataTableRow::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011332)

<a id="sym-1008317"></a>

## UK2Node_GetDataTableRow::GetReturnTypeForStruct

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 57 · prototype

```
UE_API UScriptStruct * UK2Node_GetDataTableRow::GetReturnTypeForStruct()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011313)

Комментарий исходника

```
Get the return type of our struct
```

<a id="sym-1008318"></a>

## UK2Node_GetDataTableRow::GetDataTablePin

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 60 · prototype

```
UE_API UEdGraphPin * UK2Node_GetDataTableRow::GetDataTablePin(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011322)

Комментарий исходника

```
Get the Data Table input pin
```

<a id="sym-1008319"></a>

## UK2Node_GetDataTableRow::GetRowNamePin

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 62 · prototype

```
UE_API UEdGraphPin * UK2Node_GetDataTableRow::GetRowNamePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011323)

Комментарий исходника

```
Get the spawn transform input pin
```

<a id="sym-1008320"></a>

## UK2Node_GetDataTableRow::GetRowNotFoundPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 64 · prototype

```
UE_API UEdGraphPin * UK2Node_GetDataTableRow::GetRowNotFoundPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011324)

Комментарий исходника

```
Get the exec output pin for when the row was not found
```

<a id="sym-1008321"></a>

## UK2Node_GetDataTableRow::GetResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 66 · prototype

```
UE_API UEdGraphPin * UK2Node_GetDataTableRow::GetResultPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011325)

Комментарий исходника

```
Get the result output pin
```

<a id="sym-1008322"></a>

## UK2Node_GetDataTableRow::GetDataTableRowStructType

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 69 · prototype

```
UE_API UScriptStruct * UK2Node_GetDataTableRow::GetDataTableRowStructType() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011314)

Комментарий исходника

```
Get the type of the TableRow to return
```

<a id="sym-1008323"></a>

## UK2Node_GetDataTableRow::OnDataTableRowListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 71 · prototype

```
UE_API void UK2Node_GetDataTableRow::OnDataTableRowListChanged(const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011315)

<a id="sym-1008324"></a>

## UK2Node_GetDataTableRow::SetPinToolTip

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 80 · prototype

```
UE_API void UK2Node_GetDataTableRow::SetPinToolTip(UEdGraphPin & MutatablePin,const FText & PinDescription) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011309)

Комментарий исходника

```
Takes the specified "MutatablePin" and sets its 'PinToolTip' field (according
to the specified description)

@param   MutatablePin	The pin you want to set tool-tip text on
@param   PinDescription	A string describing the pin's purpose
```

<a id="sym-1008325"></a>

## UK2Node_GetDataTableRow::SetReturnTypeForStruct

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 83 · prototype

```
UE_API void UK2Node_GetDataTableRow::SetReturnTypeForStruct(UScriptStruct * InClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011312)

Комментарий исходника

```
Set the return type of our struct
```

<a id="sym-1008326"></a>

## UK2Node_GetDataTableRow::RefreshOutputPinType

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 85 · prototype

```
UE_API void UK2Node_GetDataTableRow::RefreshOutputPinType()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011310)

Комментарий исходника

```
Queries for the authoritative return type, then modifies the return pin to match
```

<a id="sym-1008327"></a>

## UK2Node_GetDataTableRow::RefreshRowNameOptions

Source/Editor/BlueprintGraph/Classes/K2Node_GetDataTableRow.h, строка 87 · prototype

```
UE_API void UK2Node_GetDataTableRow::RefreshRowNameOptions()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011311)

Комментарий исходника

```
Triggers a refresh which will update the node's widget; aimed at updating the dropdown menu for the RowName input
```

<a id="sym-1008328"></a>

## UK2Node_GetEnumeratorName::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 32 · prototype

```
void UK2Node_GetEnumeratorName::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011334)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008329"></a>

## UK2Node_GetEnumeratorName::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 33 · prototype

```
FText UK2Node_GetEnumeratorName::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011335)

<a id="sym-1008330"></a>

## UK2Node_GetEnumeratorName::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 34 · prototype

```
FText UK2Node_GetEnumeratorName::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011336)

<a id="sym-1008331"></a>

## UK2Node_GetEnumeratorName::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 35 · prototype

```
void UK2Node_GetEnumeratorName::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011339)

<a id="sym-1008332"></a>

## UK2Node_GetEnumeratorName::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 36 · prototype

```
FSlateIcon UK2Node_GetEnumeratorName::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011340)

<a id="sym-1008333"></a>

## UK2Node_GetEnumeratorName::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 40 · prototype

```
FText UK2Node_GetEnumeratorName::GetCompactNodeTitle() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011337)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008334"></a>

## UK2Node_GetEnumeratorName::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 41 · function

```
bool UK2Node_GetEnumeratorName::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1008335"></a>

## UK2Node_GetEnumeratorName::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 42 · function

```
bool UK2Node_GetEnumeratorName::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1008336"></a>

## UK2Node_GetEnumeratorName::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 43 · prototype

```
void UK2Node_GetEnumeratorName::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011346)

<a id="sym-1008337"></a>

## UK2Node_GetEnumeratorName::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 44 · prototype

```
bool UK2Node_GetEnumeratorName::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011342)

<a id="sym-1008338"></a>

## UK2Node_GetEnumeratorName::EarlyValidation

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 45 · prototype

```
void UK2Node_GetEnumeratorName::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011341)

<a id="sym-1008339"></a>

## UK2Node_GetEnumeratorName::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 46 · prototype

```
void UK2Node_GetEnumeratorName::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011344)

<a id="sym-1008340"></a>

## UK2Node_GetEnumeratorName::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 47 · prototype

```
void UK2Node_GetEnumeratorName::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011345)

<a id="sym-1008341"></a>

## UK2Node_GetEnumeratorName::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 48 · prototype

```
void UK2Node_GetEnumeratorName::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011347)

<a id="sym-1008342"></a>

## UK2Node_GetEnumeratorName::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 49 · prototype

```
FText UK2Node_GetEnumeratorName::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011348)

<a id="sym-1008343"></a>

## UK2Node_GetEnumeratorName::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 50 · function

```
int32 UK2Node_GetEnumeratorName::GetNodeRefreshPriority() const
```

AST · строки 50–50

```
50 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008344"></a>

## UK2Node_GetEnumeratorName::GetConnectedEnum

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 59 · prototype

```
UEnum * UK2Node_GetEnumeratorName::GetConnectedEnum() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011338)

<a id="sym-1008345"></a>

## UK2Node_GetEnumeratorName::GetFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorName.h, строка 60 · prototype

```
FName UK2Node_GetEnumeratorName::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011343)

<a id="sym-1008346"></a>

## UK2Node_GetEnumeratorNameAsString::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 28 · prototype

```
void UK2Node_GetEnumeratorNameAsString::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011350)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008347"></a>

## UK2Node_GetEnumeratorNameAsString::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 29 · prototype

```
FText UK2Node_GetEnumeratorNameAsString::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011351)

<a id="sym-1008348"></a>

## UK2Node_GetEnumeratorNameAsString::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 30 · prototype

```
FText UK2Node_GetEnumeratorNameAsString::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011352)

<a id="sym-1008349"></a>

## UK2Node_GetEnumeratorNameAsString::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 31 · prototype

```
FSlateIcon UK2Node_GetEnumeratorNameAsString::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011353)

<a id="sym-1008350"></a>

## UK2Node_GetEnumeratorNameAsString::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 35 · prototype

```
void UK2Node_GetEnumeratorNameAsString::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011354)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008351"></a>

## UK2Node_GetEnumeratorNameAsString::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 36 · prototype

```
FText UK2Node_GetEnumeratorNameAsString::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011356)

<a id="sym-1008352"></a>

## UK2Node_GetEnumeratorNameAsString::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 37 · function

```
bool UK2Node_GetEnumeratorNameAsString::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1008353"></a>

## UK2Node_GetEnumeratorNameAsString::GetFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_GetEnumeratorNameAsString.h, строка 42 · prototype

```
FName UK2Node_GetEnumeratorNameAsString::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011355)

<a id="sym-1008354"></a>

## UK2Node_GetInputAxisKeyValue::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 44 · prototype

```
void UK2Node_GetInputAxisKeyValue::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011358)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1008355"></a>

## UK2Node_GetInputAxisKeyValue::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 45 · prototype

```
FText UK2Node_GetInputAxisKeyValue::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011360)

<a id="sym-1008356"></a>

## UK2Node_GetInputAxisKeyValue::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 46 · prototype

```
FText UK2Node_GetInputAxisKeyValue::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011361)

<a id="sym-1008357"></a>

## UK2Node_GetInputAxisKeyValue::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 47 · prototype

```
FSlateIcon UK2Node_GetInputAxisKeyValue::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011366)

<a id="sym-1008358"></a>

## UK2Node_GetInputAxisKeyValue::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 48 · prototype

```
bool UK2Node_GetInputAxisKeyValue::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011362)

<a id="sym-1008359"></a>

## UK2Node_GetInputAxisKeyValue::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 52 · prototype

```
void UK2Node_GetInputAxisKeyValue::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011363)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008360"></a>

## UK2Node_GetInputAxisKeyValue::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 53 · function

```
bool UK2Node_GetInputAxisKeyValue::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1008361"></a>

## UK2Node_GetInputAxisKeyValue::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 54 · prototype

```
UClass * UK2Node_GetInputAxisKeyValue::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011364)

<a id="sym-1008362"></a>

## UK2Node_GetInputAxisKeyValue::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 55 · prototype

```
void UK2Node_GetInputAxisKeyValue::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011365)

<a id="sym-1008363"></a>

## UK2Node_GetInputAxisKeyValue::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 56 · prototype

```
void UK2Node_GetInputAxisKeyValue::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011367)

<a id="sym-1008364"></a>

## UK2Node_GetInputAxisKeyValue::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 57 · prototype

```
FText UK2Node_GetInputAxisKeyValue::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011369)

<a id="sym-1008365"></a>

## UK2Node_GetInputAxisKeyValue::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 58 · prototype

```
FBlueprintNodeSignature UK2Node_GetInputAxisKeyValue::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011370)

<a id="sym-1008366"></a>

## UK2Node_GetInputAxisKeyValue::Initialize

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisKeyValue.h, строка 61 · prototype

```
void UK2Node_GetInputAxisKeyValue::Initialize(const FKey AxisKey)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011359)

<a id="sym-1008367"></a>

## UK2Node_GetInputAxisValue::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 42 · prototype

```
void UK2Node_GetInputAxisValue::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011372)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1008368"></a>

## UK2Node_GetInputAxisValue::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 43 · prototype

```
FText UK2Node_GetInputAxisValue::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011374)

<a id="sym-1008369"></a>

## UK2Node_GetInputAxisValue::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 44 · prototype

```
FText UK2Node_GetInputAxisValue::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011375)

<a id="sym-1008370"></a>

## UK2Node_GetInputAxisValue::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 45 · prototype

```
bool UK2Node_GetInputAxisValue::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011376)

<a id="sym-1008371"></a>

## UK2Node_GetInputAxisValue::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 49 · prototype

```
void UK2Node_GetInputAxisValue::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011377)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008372"></a>

## UK2Node_GetInputAxisValue::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 50 · function

```
bool UK2Node_GetInputAxisValue::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1008373"></a>

## UK2Node_GetInputAxisValue::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 51 · prototype

```
UClass * UK2Node_GetInputAxisValue::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011378)

<a id="sym-1008374"></a>

## UK2Node_GetInputAxisValue::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 52 · prototype

```
void UK2Node_GetInputAxisValue::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011379)

<a id="sym-1008375"></a>

## UK2Node_GetInputAxisValue::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 53 · prototype

```
void UK2Node_GetInputAxisValue::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011380)

<a id="sym-1008376"></a>

## UK2Node_GetInputAxisValue::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 54 · prototype

```
FText UK2Node_GetInputAxisValue::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011383)

<a id="sym-1008377"></a>

## UK2Node_GetInputAxisValue::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 55 · prototype

```
FBlueprintNodeSignature UK2Node_GetInputAxisValue::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011384)

<a id="sym-1008378"></a>

## UK2Node_GetInputAxisValue::Initialize

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputAxisValue.h, строка 58 · prototype

```
void UK2Node_GetInputAxisValue::Initialize(const FName AxisName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011373)

<a id="sym-1008379"></a>

## UK2Node_GetInputVectorAxisValue::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 25 · prototype

```
FText UK2Node_GetInputVectorAxisValue::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011387)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1008380"></a>

## UK2Node_GetInputVectorAxisValue::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 29 · prototype

```
void UK2Node_GetInputVectorAxisValue::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011388)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008381"></a>

## UK2Node_GetInputVectorAxisValue::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 30 · function

```
bool UK2Node_GetInputVectorAxisValue::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1008382"></a>

## UK2Node_GetInputVectorAxisValue::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 31 · prototype

```
UClass * UK2Node_GetInputVectorAxisValue::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011389)

<a id="sym-1008383"></a>

## UK2Node_GetInputVectorAxisValue::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 32 · prototype

```
void UK2Node_GetInputVectorAxisValue::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011390)

<a id="sym-1008384"></a>

## UK2Node_GetInputVectorAxisValue::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 33 · prototype

```
void UK2Node_GetInputVectorAxisValue::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011391)

<a id="sym-1008385"></a>

## UK2Node_GetInputVectorAxisValue::Initialize

Source/Editor/BlueprintGraph/Classes/K2Node_GetInputVectorAxisValue.h, строка 36 · prototype

```
void UK2Node_GetInputVectorAxisValue::Initialize(const FKey AxisKey)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011386)

<a id="sym-1008386"></a>

## UK2Node_GetNumEnumEntries::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 33 · prototype

```
void UK2Node_GetNumEnumEntries::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011394)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008387"></a>

## UK2Node_GetNumEnumEntries::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 34 · prototype

```
FText UK2Node_GetNumEnumEntries::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011395)

<a id="sym-1008388"></a>

## UK2Node_GetNumEnumEntries::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 35 · prototype

```
FText UK2Node_GetNumEnumEntries::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011396)

<a id="sym-1008389"></a>

## UK2Node_GetNumEnumEntries::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 36 · prototype

```
FSlateIcon UK2Node_GetNumEnumEntries::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011397)

<a id="sym-1008390"></a>

## UK2Node_GetNumEnumEntries::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 40 · function

```
bool UK2Node_GetNumEnumEntries::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1008391"></a>

## UK2Node_GetNumEnumEntries::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 41 · prototype

```
void UK2Node_GetNumEnumEntries::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011398)

<a id="sym-1008392"></a>

## UK2Node_GetNumEnumEntries::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 42 · prototype

```
void UK2Node_GetNumEnumEntries::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011399)

<a id="sym-1008393"></a>

## UK2Node_GetNumEnumEntries::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 43 · prototype

```
FText UK2Node_GetNumEnumEntries::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011402)

<a id="sym-1008394"></a>

## UK2Node_GetNumEnumEntries::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 47 · function

```
class:UEnum * UK2Node_GetNumEnumEntries::GetEnum() const
```

AST · строки 47–47

```
47 Возвращает Enum
```

<a id="sym-1008395"></a>

## UK2Node_GetNumEnumEntries::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 48 · prototype

```
void UK2Node_GetNumEnumEntries::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011403)

<a id="sym-1008396"></a>

## UK2Node_GetNumEnumEntries::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_GetNumEnumEntries.h, строка 49 · function

```
bool UK2Node_GetNumEnumEntries::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1008397"></a>

## UK2Node_GetSubsystem::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 38 · prototype

```
UE_API void UK2Node_GetSubsystem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011404)

<a id="sym-1008398"></a>

## UK2Node_GetSubsystem::Initialize

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 40 · prototype

```
UE_API void UK2Node_GetSubsystem::Initialize(UClass * NodeClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011405)

<a id="sym-1008399"></a>

## UK2Node_GetSubsystem::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 42 · prototype

```
UE_API void UK2Node_GetSubsystem::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011406)

Комментарий исходника

```
~Begin UEdGraphNode interface.
```

<a id="sym-1008400"></a>

## UK2Node_GetSubsystem::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 43 · prototype

```
UE_API FString UK2Node_GetSubsystem::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011407)

<a id="sym-1008401"></a>

## UK2Node_GetSubsystem::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 44 · prototype

```
UE_API bool UK2Node_GetSubsystem::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011408)

<a id="sym-1008402"></a>

## UK2Node_GetSubsystem::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 45 · prototype

```
UE_API FSlateIcon UK2Node_GetSubsystem::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011409)

<a id="sym-1008403"></a>

## UK2Node_GetSubsystem::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 46 · prototype

```
UE_API FLinearColor UK2Node_GetSubsystem::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011410)

<a id="sym-1008404"></a>

## UK2Node_GetSubsystem::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 47 · prototype

```
UE_API FText UK2Node_GetSubsystem::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011411)

<a id="sym-1008405"></a>

## UK2Node_GetSubsystem::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 48 · prototype

```
UE_API void UK2Node_GetSubsystem::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011413)

<a id="sym-1008406"></a>

## UK2Node_GetSubsystem::CanJumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 49 · prototype

```
UE_API bool UK2Node_GetSubsystem::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011442)

<a id="sym-1008407"></a>

## UK2Node_GetSubsystem::JumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 50 · prototype

```
UE_API void UK2Node_GetSubsystem::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011443)

<a id="sym-1008408"></a>

## UK2Node_GetSubsystem::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 51 · prototype

```
UE_API FText UK2Node_GetSubsystem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011419)

<a id="sym-1008409"></a>

## UK2Node_GetSubsystem::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 54 · function

```
bool UK2Node_GetSubsystem::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1008410"></a>

## UK2Node_GetSubsystem::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 55 · function

```
bool UK2Node_GetSubsystem::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1008411"></a>

## UK2Node_GetSubsystem::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 56 · prototype

```
UE_API void UK2Node_GetSubsystem::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011414)

<a id="sym-1008412"></a>

## UK2Node_GetSubsystem::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 57 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_GetSubsystem::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011415)

<a id="sym-1008413"></a>

## UK2Node_GetSubsystem::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 58 · prototype

```
UE_API void UK2Node_GetSubsystem::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011416)

<a id="sym-1008414"></a>

## UK2Node_GetSubsystem::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 59 · prototype

```
UE_API void UK2Node_GetSubsystem::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011412)

<a id="sym-1008415"></a>

## UK2Node_GetSubsystem::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 60 · prototype

```
UE_API FText UK2Node_GetSubsystem::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011418)

<a id="sym-1008416"></a>

## UK2Node_GetSubsystem::GetClassPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 63 · prototype

```
UE_API UEdGraphPin * UK2Node_GetSubsystem::GetClassPin(const TArray<UEdGraphPin * > * InPinsToSearch=nullptr) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011422)

Комментарий исходника

```
Get the blueprint input pin
```

<a id="sym-1008417"></a>

## UK2Node_GetSubsystem::GetWorldContextPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 65 · prototype

```
UE_API UEdGraphPin * UK2Node_GetSubsystem::GetWorldContextPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011420)

Комментарий исходника

```
Get the world context input pin, can return NULL
```

<a id="sym-1008418"></a>

## UK2Node_GetSubsystem::GetResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 67 · prototype

```
UE_API UEdGraphPin * UK2Node_GetSubsystem::GetResultPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011421)

Комментарий исходника

```
Get the result output pin
```

<a id="sym-1008419"></a>

## UK2Node_GetSubsystem::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 69 · function

```
bool UK2Node_GetSubsystem::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-1008420"></a>

## UK2Node_GetSubsystemFromPC::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 83 · prototype

```
void UK2Node_GetSubsystemFromPC::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011423)

Комментарий исходника

```
~Begin UEdGraphNode interface.
```

<a id="sym-1008421"></a>

## UK2Node_GetSubsystemFromPC::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 84 · prototype

```
void UK2Node_GetSubsystemFromPC::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011424)

<a id="sym-1008422"></a>

## UK2Node_GetSubsystemFromPC::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 85 · prototype

```
FText UK2Node_GetSubsystemFromPC::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011428)

<a id="sym-1008423"></a>

## UK2Node_GetSubsystemFromPC::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 88 · prototype

```
void UK2Node_GetSubsystemFromPC::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011425)

<a id="sym-1008424"></a>

## UK2Node_GetSubsystemFromPC::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 89 · prototype

```
FText UK2Node_GetSubsystemFromPC::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011427)

<a id="sym-1008425"></a>

## UK2Node_GetSubsystemFromPC::GetPlayerControllerPin

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 92 · prototype

```
UEdGraphPin * UK2Node_GetSubsystemFromPC::GetPlayerControllerPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011429)

Комментарий исходника

```
Get the world context input pin, can return NULL
```

<a id="sym-1008426"></a>

## UK2Node_GetEngineSubsystem::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 103 · prototype

```
void UK2Node_GetEngineSubsystem::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011430)

Комментарий исходника

```
~Begin UEdGraphNode interface.
```

<a id="sym-1008427"></a>

## UK2Node_GetEngineSubsystem::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 104 · prototype

```
void UK2Node_GetEngineSubsystem::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011431)

<a id="sym-1008428"></a>

## UK2Node_GetEngineSubsystem::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 105 · prototype

```
FText UK2Node_GetEngineSubsystem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011435)

<a id="sym-1008429"></a>

## UK2Node_GetEngineSubsystem::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 108 · prototype

```
void UK2Node_GetEngineSubsystem::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011432)

<a id="sym-1008430"></a>

## UK2Node_GetEngineSubsystem::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 109 · prototype

```
FText UK2Node_GetEngineSubsystem::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011434)

<a id="sym-1008431"></a>

## UK2Node_GetEditorSubsystem::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 120 · prototype

```
void UK2Node_GetEditorSubsystem::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011436)

Комментарий исходника

```
~Begin UEdGraphNode interface.
```

<a id="sym-1008432"></a>

## UK2Node_GetEditorSubsystem::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 121 · prototype

```
void UK2Node_GetEditorSubsystem::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011437)

<a id="sym-1008433"></a>

## UK2Node_GetEditorSubsystem::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 122 · prototype

```
FText UK2Node_GetEditorSubsystem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011441)

<a id="sym-1008434"></a>

## UK2Node_GetEditorSubsystem::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 123 · prototype

```
void UK2Node_GetEditorSubsystem::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011445)

<a id="sym-1008435"></a>

## UK2Node_GetEditorSubsystem::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 126 · prototype

```
bool UK2Node_GetEditorSubsystem::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011444)

<a id="sym-1008436"></a>

## UK2Node_GetEditorSubsystem::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 128 · prototype

```
void UK2Node_GetEditorSubsystem::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011438)

<a id="sym-1008437"></a>

## UK2Node_GetEditorSubsystem::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_GetSubsystem.h, строка 129 · prototype

```
FText UK2Node_GetEditorSubsystem::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011440)

<a id="sym-1008438"></a>

## UK2Node_IfThenElse::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 28 · prototype

```
void UK2Node_IfThenElse::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011449)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008439"></a>

## UK2Node_IfThenElse::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 29 · prototype

```
FLinearColor UK2Node_IfThenElse::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011451)

<a id="sym-1008440"></a>

## UK2Node_IfThenElse::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 30 · prototype

```
FText UK2Node_IfThenElse::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011453)

<a id="sym-1008441"></a>

## UK2Node_IfThenElse::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 31 · prototype

```
FText UK2Node_IfThenElse::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011450)

<a id="sym-1008442"></a>

## UK2Node_IfThenElse::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 32 · prototype

```
FSlateIcon UK2Node_IfThenElse::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011452)

<a id="sym-1008443"></a>

## UK2Node_IfThenElse::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 36 · prototype

```
class:FNodeHandlingFunctor * UK2Node_IfThenElse::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011456)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-1008444"></a>

## UK2Node_IfThenElse::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 37 · prototype

```
void UK2Node_IfThenElse::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011457)

<a id="sym-1008445"></a>

## UK2Node_IfThenElse::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 38 · prototype

```
FText UK2Node_IfThenElse::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011458)

<a id="sym-1008446"></a>

## UK2Node_IfThenElse::GetElsePin

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 42 · prototype

```
UEdGraphPin * UK2Node_IfThenElse::GetElsePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011454)

Комментарий исходника

```
Get the return value pin
```

<a id="sym-1008447"></a>

## UK2Node_IfThenElse::GetConditionPin

Source/Editor/BlueprintGraph/Classes/K2Node_IfThenElse.h, строка 44 · prototype

```
UEdGraphPin * UK2Node_IfThenElse::GetConditionPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011455)

Комментарий исходника

```
Get the condition pin
```

<a id="sym-1008448"></a>

## UK2Node_InputAction::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 54 · prototype

```
UE_API void UK2Node_InputAction::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011460)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008449"></a>

## UK2Node_InputAction::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 58 · prototype

```
UE_API void UK2Node_InputAction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011461)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008450"></a>

## UK2Node_InputAction::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 59 · prototype

```
UE_API FLinearColor UK2Node_InputAction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011462)

<a id="sym-1008451"></a>

## UK2Node_InputAction::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 60 · prototype

```
UE_API FText UK2Node_InputAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011463)

<a id="sym-1008452"></a>

## UK2Node_InputAction::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 61 · prototype

```
UE_API FText UK2Node_InputAction::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011464)

<a id="sym-1008453"></a>

## UK2Node_InputAction::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 62 · prototype

```
UE_API FSlateIcon UK2Node_InputAction::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011465)

<a id="sym-1008454"></a>

## UK2Node_InputAction::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 63 · prototype

```
UE_API bool UK2Node_InputAction::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011466)

<a id="sym-1008455"></a>

## UK2Node_InputAction::IsDeprecated

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 64 · prototype

```
UE_API bool UK2Node_InputAction::IsDeprecated() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011467)

<a id="sym-1008456"></a>

## UK2Node_InputAction::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 65 · prototype

```
UE_API bool UK2Node_InputAction::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011468)

<a id="sym-1008457"></a>

## UK2Node_InputAction::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 66 · prototype

```
UE_API FEdGraphNodeDeprecationResponse UK2Node_InputAction::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011469)

<a id="sym-1008458"></a>

## UK2Node_InputAction::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 70 · prototype

```
UE_API void UK2Node_InputAction::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011472)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008459"></a>

## UK2Node_InputAction::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 71 · function

```
bool UK2Node_InputAction::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1008460"></a>

## UK2Node_InputAction::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 72 · prototype

```
UE_API void UK2Node_InputAction::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011473)

<a id="sym-1008461"></a>

## UK2Node_InputAction::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 73 · prototype

```
UE_API void UK2Node_InputAction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011475)

<a id="sym-1008462"></a>

## UK2Node_InputAction::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 74 · prototype

```
UE_API FText UK2Node_InputAction::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011478)

<a id="sym-1008463"></a>

## UK2Node_InputAction::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 75 · prototype

```
UE_API FBlueprintNodeSignature UK2Node_InputAction::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011479)

<a id="sym-1008464"></a>

## UK2Node_InputAction::GetEventNodeAction

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 79 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> UK2Node_InputAction::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011480)

Комментарий исходника

```
~ Begin IK2Node_EventNodeInterface Interface.
```

<a id="sym-1008465"></a>

## UK2Node_InputAction::GetPressedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 83 · prototype

```
UE_API UEdGraphPin * UK2Node_InputAction::GetPressedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011470)

Комментарий исходника

```
Get the 'pressed' input pin
```

<a id="sym-1008466"></a>

## UK2Node_InputAction::GetReleasedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputAction.h, строка 86 · prototype

```
UE_API UEdGraphPin * UK2Node_InputAction::GetReleasedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011471)

Комментарий исходника

```
Get the 'released' input pin
```

<a id="sym-1008467"></a>

## UK2Node_InputActionEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_InputActionEvent.h, строка 44 · prototype

```
UE_API UClass * UK2Node_InputActionEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011482)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008468"></a>

## UK2Node_InputActionEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_InputActionEvent.h, строка 45 · prototype

```
UE_API void UK2Node_InputActionEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011483)

<a id="sym-1008469"></a>

## UK2Node_InputAxisEvent::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 48 · prototype

```
UE_API void UK2Node_InputAxisEvent::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011486)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008470"></a>

## UK2Node_InputAxisEvent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 49 · prototype

```
UE_API void UK2Node_InputAxisEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011485)

<a id="sym-1008471"></a>

## UK2Node_InputAxisEvent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 53 · prototype

```
UE_API FText UK2Node_InputAxisEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011488)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1008472"></a>

## UK2Node_InputAxisEvent::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 54 · prototype

```
UE_API FText UK2Node_InputAxisEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011489)

<a id="sym-1008473"></a>

## UK2Node_InputAxisEvent::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 55 · prototype

```
UE_API bool UK2Node_InputAxisEvent::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011493)

<a id="sym-1008474"></a>

## UK2Node_InputAxisEvent::IsDeprecated

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 56 · prototype

```
UE_API bool UK2Node_InputAxisEvent::IsDeprecated() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011494)

<a id="sym-1008475"></a>

## UK2Node_InputAxisEvent::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 57 · prototype

```
UE_API bool UK2Node_InputAxisEvent::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011495)

<a id="sym-1008476"></a>

## UK2Node_InputAxisEvent::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 58 · prototype

```
UE_API FEdGraphNodeDeprecationResponse UK2Node_InputAxisEvent::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011496)

<a id="sym-1008477"></a>

## UK2Node_InputAxisEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 62 · prototype

```
UE_API void UK2Node_InputAxisEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011490)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008478"></a>

## UK2Node_InputAxisEvent::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 63 · function

```
bool UK2Node_InputAxisEvent::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1008479"></a>

## UK2Node_InputAxisEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 64 · prototype

```
UE_API UClass * UK2Node_InputAxisEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011491)

<a id="sym-1008480"></a>

## UK2Node_InputAxisEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 65 · prototype

```
UE_API void UK2Node_InputAxisEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011492)

<a id="sym-1008481"></a>

## UK2Node_InputAxisEvent::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 66 · prototype

```
UE_API void UK2Node_InputAxisEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011497)

<a id="sym-1008482"></a>

## UK2Node_InputAxisEvent::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 67 · prototype

```
UE_API FText UK2Node_InputAxisEvent::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011500)

<a id="sym-1008483"></a>

## UK2Node_InputAxisEvent::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 68 · prototype

```
UE_API FBlueprintNodeSignature UK2Node_InputAxisEvent::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011501)

<a id="sym-1008484"></a>

## UK2Node_InputAxisEvent::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 69 · prototype

```
UE_API void UK2Node_InputAxisEvent::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011502)

<a id="sym-1008485"></a>

## UK2Node_InputAxisEvent::Initialize

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisEvent.h, строка 72 · prototype

```
UE_API void UK2Node_InputAxisEvent::Initialize(const FName AxisName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011487)

<a id="sym-1008486"></a>

## UK2Node_InputAxisKeyEvent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 50 · prototype

```
UE_API void UK2Node_InputAxisKeyEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011504)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008487"></a>

## UK2Node_InputAxisKeyEvent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 54 · prototype

```
UE_API FText UK2Node_InputAxisKeyEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011506)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1008488"></a>

## UK2Node_InputAxisKeyEvent::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 55 · prototype

```
UE_API FText UK2Node_InputAxisKeyEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011507)

<a id="sym-1008489"></a>

## UK2Node_InputAxisKeyEvent::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 56 · prototype

```
UE_API FSlateIcon UK2Node_InputAxisKeyEvent::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011510)

<a id="sym-1008490"></a>

## UK2Node_InputAxisKeyEvent::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 57 · prototype

```
UE_API bool UK2Node_InputAxisKeyEvent::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011512)

<a id="sym-1008491"></a>

## UK2Node_InputAxisKeyEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 61 · prototype

```
UE_API void UK2Node_InputAxisKeyEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011508)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008492"></a>

## UK2Node_InputAxisKeyEvent::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 62 · function

```
bool UK2Node_InputAxisKeyEvent::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1008493"></a>

## UK2Node_InputAxisKeyEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 63 · prototype

```
UE_API UClass * UK2Node_InputAxisKeyEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011509)

<a id="sym-1008494"></a>

## UK2Node_InputAxisKeyEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 64 · prototype

```
UE_API void UK2Node_InputAxisKeyEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011511)

<a id="sym-1008495"></a>

## UK2Node_InputAxisKeyEvent::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 65 · prototype

```
UE_API void UK2Node_InputAxisKeyEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011513)

<a id="sym-1008496"></a>

## UK2Node_InputAxisKeyEvent::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 66 · prototype

```
UE_API FText UK2Node_InputAxisKeyEvent::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011515)

<a id="sym-1008497"></a>

## UK2Node_InputAxisKeyEvent::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 67 · prototype

```
UE_API FBlueprintNodeSignature UK2Node_InputAxisKeyEvent::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011516)

<a id="sym-1008498"></a>

## UK2Node_InputAxisKeyEvent::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 68 · prototype

```
UE_API void UK2Node_InputAxisKeyEvent::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011517)

<a id="sym-1008499"></a>

## UK2Node_InputAxisKeyEvent::Initialize

Source/Editor/BlueprintGraph/Classes/K2Node_InputAxisKeyEvent.h, строка 71 · prototype

```
UE_API void UK2Node_InputAxisKeyEvent::Initialize(const FKey AxisKey)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011505)

<a id="sym-1008500"></a>

## UK2Node_InputKey::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 72 · prototype

```
UE_API void UK2Node_InputKey::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011519)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008501"></a>

## UK2Node_InputKey::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 73 · prototype

```
UE_API void UK2Node_InputKey::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011520)

<a id="sym-1008502"></a>

## UK2Node_InputKey::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 77 · function

```
bool UK2Node_InputKey::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1008503"></a>

## UK2Node_InputKey::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 78 · prototype

```
UE_API void UK2Node_InputKey::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011532)

<a id="sym-1008504"></a>

## UK2Node_InputKey::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 79 · prototype

```
UE_API void UK2Node_InputKey::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011533)

<a id="sym-1008505"></a>

## UK2Node_InputKey::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 80 · prototype

```
UE_API void UK2Node_InputKey::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011535)

<a id="sym-1008506"></a>

## UK2Node_InputKey::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 81 · prototype

```
UE_API FText UK2Node_InputKey::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011538)

<a id="sym-1008507"></a>

## UK2Node_InputKey::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 82 · prototype

```
UE_API FBlueprintNodeSignature UK2Node_InputKey::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011539)

<a id="sym-1008508"></a>

## UK2Node_InputKey::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 86 · prototype

```
UE_API void UK2Node_InputKey::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011521)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008509"></a>

## UK2Node_InputKey::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 87 · prototype

```
UE_API FLinearColor UK2Node_InputKey::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011522)

<a id="sym-1008510"></a>

## UK2Node_InputKey::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 88 · prototype

```
UE_API FText UK2Node_InputKey::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011526)

<a id="sym-1008511"></a>

## UK2Node_InputKey::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 89 · prototype

```
UE_API FText UK2Node_InputKey::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011527)

<a id="sym-1008512"></a>

## UK2Node_InputKey::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 90 · prototype

```
UE_API FSlateIcon UK2Node_InputKey::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011528)

<a id="sym-1008513"></a>

## UK2Node_InputKey::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 91 · prototype

```
UE_API bool UK2Node_InputKey::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011529)

<a id="sym-1008514"></a>

## UK2Node_InputKey::GetEventNodeAction

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 95 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> UK2Node_InputKey::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011540)

Комментарий исходника

```
~ Begin IK2Node_EventNodeInterface Interface.
```

<a id="sym-1008515"></a>

## UK2Node_InputKey::GetModifierText

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 99 · prototype

```
UE_API FText UK2Node_InputKey::GetModifierText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011524)

<a id="sym-1008516"></a>

## UK2Node_InputKey::GetModifierName

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 101 · prototype

```
UE_API FName UK2Node_InputKey::GetModifierName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011523)

<a id="sym-1008517"></a>

## UK2Node_InputKey::GetKeyText

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 103 · prototype

```
UE_API FText UK2Node_InputKey::GetKeyText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011525)

<a id="sym-1008518"></a>

## UK2Node_InputKey::GetPressedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 106 · prototype

```
UE_API UEdGraphPin * UK2Node_InputKey::GetPressedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011530)

Комментарий исходника

```
Get the 'pressed' input pin
```

<a id="sym-1008519"></a>

## UK2Node_InputKey::GetReleasedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputKey.h, строка 109 · prototype

```
UE_API UEdGraphPin * UK2Node_InputKey::GetReleasedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011531)

Комментарий исходника

```
Get the 'released' input pin
```

<a id="sym-1008520"></a>

## UK2Node_InputKeyEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_InputKeyEvent.h, строка 44 · prototype

```
UE_API UClass * UK2Node_InputKeyEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011542)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008521"></a>

## UK2Node_InputKeyEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_InputKeyEvent.h, строка 45 · prototype

```
UE_API void UK2Node_InputKeyEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011543)

<a id="sym-1008522"></a>

## UK2Node_InputTouch::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 46 · prototype

```
void UK2Node_InputTouch::PostLoad()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011545)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008523"></a>

## UK2Node_InputTouch::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 50 · function

```
bool UK2Node_InputTouch::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1008524"></a>

## UK2Node_InputTouch::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 51 · prototype

```
void UK2Node_InputTouch::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011561)

<a id="sym-1008525"></a>

## UK2Node_InputTouch::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 55 · prototype

```
void UK2Node_InputTouch::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011547)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008526"></a>

## UK2Node_InputTouch::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 56 · prototype

```
FLinearColor UK2Node_InputTouch::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011548)

<a id="sym-1008527"></a>

## UK2Node_InputTouch::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 57 · prototype

```
FText UK2Node_InputTouch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011549)

<a id="sym-1008528"></a>

## UK2Node_InputTouch::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 58 · prototype

```
FText UK2Node_InputTouch::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011550)

<a id="sym-1008529"></a>

## UK2Node_InputTouch::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 59 · prototype

```
FSlateIcon UK2Node_InputTouch::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011551)

<a id="sym-1008530"></a>

## UK2Node_InputTouch::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 60 · prototype

```
void UK2Node_InputTouch::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011552)

<a id="sym-1008531"></a>

## UK2Node_InputTouch::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 61 · prototype

```
FText UK2Node_InputTouch::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011553)

<a id="sym-1008532"></a>

## UK2Node_InputTouch::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 62 · prototype

```
bool UK2Node_InputTouch::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011555)

<a id="sym-1008533"></a>

## UK2Node_InputTouch::GetEventNodeAction

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 66 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UK2Node_InputTouch::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011554)

Комментарий исходника

```
~ Begin IK2Node_EventNodeInterface Interface.
```

<a id="sym-1008534"></a>

## UK2Node_InputTouch::GetTouchIndexEnum

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 69 · prototype

```
UEnum * UK2Node_InputTouch::GetTouchIndexEnum()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011546)

<a id="sym-1008535"></a>

## UK2Node_InputTouch::GetPressedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 72 · prototype

```
UEdGraphPin * UK2Node_InputTouch::GetPressedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011556)

Комментарий исходника

```
Get the 'pressed' input pin
```

<a id="sym-1008536"></a>

## UK2Node_InputTouch::GetReleasedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 75 · prototype

```
UEdGraphPin * UK2Node_InputTouch::GetReleasedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011557)

Комментарий исходника

```
Get the 'released' input pin
```

<a id="sym-1008537"></a>

## UK2Node_InputTouch::GetMovedPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 78 · prototype

```
UEdGraphPin * UK2Node_InputTouch::GetMovedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011558)

Комментарий исходника

```
Get the 'moved' input pin
```

<a id="sym-1008538"></a>

## UK2Node_InputTouch::GetLocationPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 80 · prototype

```
UEdGraphPin * UK2Node_InputTouch::GetLocationPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011559)

<a id="sym-1008539"></a>

## UK2Node_InputTouch::GetFingerIndexPin

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouch.h, строка 81 · prototype

```
UEdGraphPin * UK2Node_InputTouch::GetFingerIndexPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011560)

<a id="sym-1008540"></a>

## UK2Node_InputTouchEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouchEvent.h, строка 38 · prototype

```
UClass * UK2Node_InputTouchEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011564)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008541"></a>

## UK2Node_InputTouchEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_InputTouchEvent.h, строка 39 · prototype

```
void UK2Node_InputTouchEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011565)

<a id="sym-1008542"></a>

## UK2Node_InputVectorAxisEvent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_InputVectorAxisEvent.h, строка 24 · prototype

```
void UK2Node_InputVectorAxisEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011567)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008543"></a>

## UK2Node_InputVectorAxisEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_InputVectorAxisEvent.h, строка 28 · prototype

```
void UK2Node_InputVectorAxisEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011568)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008544"></a>

## UK2Node_InputVectorAxisEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_InputVectorAxisEvent.h, строка 29 · prototype

```
UClass * UK2Node_InputVectorAxisEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011569)

<a id="sym-1008545"></a>

## UK2Node_InputVectorAxisEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_InputVectorAxisEvent.h, строка 30 · prototype

```
void UK2Node_InputVectorAxisEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011570)

<a id="sym-1008546"></a>

## UK2Node_InputVectorAxisEvent::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InputVectorAxisEvent.h, строка 31 · prototype

```
void UK2Node_InputVectorAxisEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011571)

<a id="sym-1008547"></a>

## UK2Node_InstancedStruct::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_InstancedStruct.h, строка 21 · prototype

```
void UK2Node_InstancedStruct::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011573)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008548"></a>

## UK2Node_InstancedStruct::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_InstancedStruct.h, строка 25 · prototype

```
bool UK2Node_InstancedStruct::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011575)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-1008549"></a>

## UK2Node_InstancedStruct::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_InstancedStruct.h, строка 30 · function

```
bool UK2Node_InstancedStruct::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1008550"></a>

## UK2Node_Knot::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 31 · prototype

```
void UK2Node_Knot::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011577)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008551"></a>

## UK2Node_Knot::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 32 · prototype

```
FText UK2Node_Knot::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011578)

<a id="sym-1008552"></a>

## UK2Node_Knot::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 33 · prototype

```
FText UK2Node_Knot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011579)

<a id="sym-1008553"></a>

## UK2Node_Knot::ShouldOverridePinNames

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 34 · prototype

```
bool UK2Node_Knot::ShouldOverridePinNames() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011589)

<a id="sym-1008554"></a>

## UK2Node_Knot::GetPinNameOverride

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 35 · prototype

```
FText UK2Node_Knot::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011590)

<a id="sym-1008555"></a>

## UK2Node_Knot::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 36 · prototype

```
void UK2Node_Knot::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011591)

<a id="sym-1008556"></a>

## UK2Node_Knot::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 37 · prototype

```
TSharedPtr<class INameValidatorInterface> UK2Node_Knot::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011592)

<a id="sym-1008557"></a>

## UK2Node_Knot::CanSplitPin

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 38 · prototype

```
bool UK2Node_Knot::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011582)

<a id="sym-1008558"></a>

## UK2Node_Knot::IsCompilerRelevant

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 39 · function

```
bool UK2Node_Knot::IsCompilerRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1008559"></a>

## UK2Node_Knot::GetPassThroughPin

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 40 · prototype

```
UEdGraphPin * UK2Node_Knot::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011593)

<a id="sym-1008560"></a>

## UK2Node_Knot::ShouldDrawNodeAsControlPointOnly

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 41 · function

```
bool UK2Node_Knot::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 41–41

```
41 Записывает в OutInputPinIndex значение 0
41 Записывает в OutOutputPinIndex значение 1
41 Возвращает true
```

<a id="sym-1008561"></a>

## UK2Node_Knot::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 45 · prototype

```
bool UK2Node_Knot::IsNodeSafeToIgnore() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011581)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008562"></a>

## UK2Node_Knot::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 46 · prototype

```
void UK2Node_Knot::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011580)

<a id="sym-1008563"></a>

## UK2Node_Knot::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 47 · prototype

```
void UK2Node_Knot::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011583)

<a id="sym-1008564"></a>

## UK2Node_Knot::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 48 · prototype

```
void UK2Node_Knot::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011584)

<a id="sym-1008565"></a>

## UK2Node_Knot::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 49 · function

```
int32 UK2Node_Knot::GetNodeRefreshPriority() const
```

AST · строки 49–49

```
49 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008566"></a>

## UK2Node_Knot::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 50 · prototype

```
void UK2Node_Knot::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011587)

<a id="sym-1008567"></a>

## UK2Node_Knot::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 51 · function

```
bool UK2Node_Knot::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1008568"></a>

## UK2Node_Knot::GetInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 54 · function

```
UEdGraphPin * UK2Node_Knot::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 54–57

```
56 Возвращает Pins[0]
```

<a id="sym-1008569"></a>

## UK2Node_Knot::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 59 · function

```
UEdGraphPin * UK2Node_Knot::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 59–62

```
61 Возвращает Pins[1]
```

<a id="sym-1008570"></a>

## UK2Node_Knot::PropagatePinType

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 64 · prototype

```
void UK2Node_Knot::PropagatePinType()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011585)

<a id="sym-1008571"></a>

## UK2Node_Knot::GetExecTerminal

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 66 · prototype

```
UEdGraphNode * UK2Node_Knot::GetExecTerminal() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011588)

<a id="sym-1008572"></a>

## UK2Node_Knot::PropagatePinTypeFromDirection

Source/Editor/BlueprintGraph/Classes/K2Node_Knot.h, строка 69 · prototype

```
void UK2Node_Knot::PropagatePinTypeFromDirection(bool bFromInput)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011586)

<a id="sym-1008573"></a>

## UK2Node_Literal::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 38 · prototype

```
void UK2Node_Literal::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011597)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008574"></a>

## UK2Node_Literal::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 39 · prototype

```
FText UK2Node_Literal::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011599)

<a id="sym-1008575"></a>

## UK2Node_Literal::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 40 · prototype

```
FLinearColor UK2Node_Literal::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011601)

<a id="sym-1008576"></a>

## UK2Node_Literal::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 41 · prototype

```
FText UK2Node_Literal::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011600)

<a id="sym-1008577"></a>

## UK2Node_Literal::ShouldOverridePinNames

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 42 · function

```
bool UK2Node_Literal::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1008578"></a>

## UK2Node_Literal::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 43 · prototype

```
FSlateIcon UK2Node_Literal::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011611)

<a id="sym-1008579"></a>

## UK2Node_Literal::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 47 · function

```
bool UK2Node_Literal::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1008580"></a>

## UK2Node_Literal::GetReferencedLevelActor

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 48 · prototype

```
AActor * UK2Node_Literal::GetReferencedLevelActor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011607)

<a id="sym-1008581"></a>

## UK2Node_Literal::DrawNodeAsVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 49 · function

```
bool UK2Node_Literal::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1008582"></a>

## UK2Node_Literal::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 50 · prototype

```
ERedirectType UK2Node_Literal::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011606)

<a id="sym-1008583"></a>

## UK2Node_Literal::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 51 · function

```
bool UK2Node_Literal::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1008584"></a>

## UK2Node_Literal::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 52 · prototype

```
void UK2Node_Literal::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011598)

<a id="sym-1008585"></a>

## UK2Node_Literal::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 53 · prototype

```
class:FNodeHandlingFunctor * UK2Node_Literal::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011610)

<a id="sym-1008586"></a>

## UK2Node_Literal::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 54 · prototype

```
void UK2Node_Literal::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011602)

<a id="sym-1008587"></a>

## UK2Node_Literal::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 58 · prototype

```
UEdGraphPin * UK2Node_Literal::GetValuePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011608)

Комментарий исходника

```
Accessor for the value pin of the node
```

<a id="sym-1008588"></a>

## UK2Node_Literal::SetObjectRef

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 61 · prototype

```
void UK2Node_Literal::SetObjectRef(UObject * NewValue)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011609)

Комментарий исходника

```
Sets the LiteralValue for the pin, and changes the pin type, if necessary
```

<a id="sym-1008589"></a>

## UK2Node_Literal::GetObjectRef

Source/Editor/BlueprintGraph/Classes/K2Node_Literal.h, строка 64 · function

```
UObject * UK2Node_Literal::GetObjectRef() const
```

AST · строки 64–64

```
64 Возвращает ObjectRef
```

<a id="sym-1008590"></a>

## UK2Node_LoadAsset::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 30 · prototype

```
UE_API void UK2Node_LoadAsset::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011612)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008591"></a>

## UK2Node_LoadAsset::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 31 · prototype

```
UE_API FText UK2Node_LoadAsset::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011615)

<a id="sym-1008592"></a>

## UK2Node_LoadAsset::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 32 · prototype

```
UE_API FText UK2Node_LoadAsset::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011616)

<a id="sym-1008593"></a>

## UK2Node_LoadAsset::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 33 · prototype

```
UE_API bool UK2Node_LoadAsset::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011617)

<a id="sym-1008594"></a>

## UK2Node_LoadAsset::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 37 · function

```
bool UK2Node_LoadAsset::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1008595"></a>

## UK2Node_LoadAsset::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 38 · prototype

```
UE_API void UK2Node_LoadAsset::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011614)

<a id="sym-1008596"></a>

## UK2Node_LoadAsset::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 39 · prototype

```
UE_API FName UK2Node_LoadAsset::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011618)

<a id="sym-1008597"></a>

## UK2Node_LoadAsset::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 40 · prototype

```
UE_API void UK2Node_LoadAsset::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011619)

<a id="sym-1008598"></a>

## UK2Node_LoadAsset::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 41 · prototype

```
UE_API FText UK2Node_LoadAsset::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011620)

<a id="sym-1008599"></a>

## UK2Node_LoadAsset::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 42 · function

```
bool UK2Node_LoadAsset::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1008600"></a>

## UK2Node_LoadAsset::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 43 · prototype

```
UE_API void UK2Node_LoadAsset::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011613)

<a id="sym-1008601"></a>

## UK2Node_LoadAsset::GetInputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 46 · prototype

```
UE_API const FName & UK2Node_LoadAsset::GetInputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011623)

<a id="sym-1008602"></a>

## UK2Node_LoadAsset::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 47 · prototype

```
UE_API const FName & UK2Node_LoadAsset::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011624)

<a id="sym-1008603"></a>

## UK2Node_LoadAsset::NativeFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 50 · prototype

```
UE_API FName UK2Node_LoadAsset::NativeFunctionName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011625)

<a id="sym-1008604"></a>

## UK2Node_LoadAsset::GetInputCategory

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 52 · prototype

```
UE_API const FName & UK2Node_LoadAsset::GetInputCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011621)

<a id="sym-1008605"></a>

## UK2Node_LoadAsset::GetOutputCategory

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 53 · prototype

```
UE_API const FName & UK2Node_LoadAsset::GetOutputCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011622)

<a id="sym-1008606"></a>

## UK2Node_LoadAssetClass::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 62 · prototype

```
FText UK2Node_LoadAssetClass::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011627)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008607"></a>

## UK2Node_LoadAssetClass::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 63 · prototype

```
FText UK2Node_LoadAssetClass::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011628)

<a id="sym-1008608"></a>

## UK2Node_LoadAssetClass::NativeFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 67 · prototype

```
FName UK2Node_LoadAssetClass::NativeFunctionName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011626)

<a id="sym-1008609"></a>

## UK2Node_LoadAssetClass::GetInputCategory

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 69 · prototype

```
const FName & UK2Node_LoadAssetClass::GetInputCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011629)

<a id="sym-1008610"></a>

## UK2Node_LoadAssetClass::GetOutputCategory

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 70 · prototype

```
const FName & UK2Node_LoadAssetClass::GetOutputCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011630)

<a id="sym-1008611"></a>

## UK2Node_LoadAssetClass::GetInputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 72 · prototype

```
const FName & UK2Node_LoadAssetClass::GetInputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011631)

<a id="sym-1008612"></a>

## UK2Node_LoadAssetClass::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 73 · prototype

```
const FName & UK2Node_LoadAssetClass::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011632)

<a id="sym-1008613"></a>

## UK2Node_LoadAssets::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 82 · prototype

```
void UK2Node_LoadAssets::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011633)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008614"></a>

## UK2Node_LoadAssets::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 83 · prototype

```
FText UK2Node_LoadAssets::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011634)

<a id="sym-1008615"></a>

## UK2Node_LoadAssets::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 84 · prototype

```
FText UK2Node_LoadAssets::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011635)

<a id="sym-1008616"></a>

## UK2Node_LoadAssets::NativeFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 88 · prototype

```
FName UK2Node_LoadAssets::NativeFunctionName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011636)

<a id="sym-1008617"></a>

## UK2Node_LoadAssets::GetInputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 90 · prototype

```
const FName & UK2Node_LoadAssets::GetInputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011637)

<a id="sym-1008618"></a>

## UK2Node_LoadAssets::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_LoadAsset.h, строка 91 · prototype

```
const FName & UK2Node_LoadAssets::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011638)

<a id="sym-1008619"></a>

## UDEPRECATED_K2Node_LocalVariable::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 37 · prototype

```
FText UDEPRECATED_K2Node_LocalVariable::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011640)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008620"></a>

## UDEPRECATED_K2Node_LocalVariable::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 38 · prototype

```
FText UDEPRECATED_K2Node_LocalVariable::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011641)

<a id="sym-1008621"></a>

## UDEPRECATED_K2Node_LocalVariable::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 39 · prototype

```
void UDEPRECATED_K2Node_LocalVariable::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011642)

<a id="sym-1008622"></a>

## UDEPRECATED_K2Node_LocalVariable::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 40 · prototype

```
TSharedPtr<class INameValidatorInterface> UDEPRECATED_K2Node_LocalVariable::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011643)

<a id="sym-1008623"></a>

## UDEPRECATED_K2Node_LocalVariable::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 41 · prototype

```
void UDEPRECATED_K2Node_LocalVariable::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011645)

<a id="sym-1008624"></a>

## UDEPRECATED_K2Node_LocalVariable::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 42 · prototype

```
void UDEPRECATED_K2Node_LocalVariable::PostPasteNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011646)

<a id="sym-1008625"></a>

## UDEPRECATED_K2Node_LocalVariable::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 43 · prototype

```
bool UDEPRECATED_K2Node_LocalVariable::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011647)

<a id="sym-1008626"></a>

## UDEPRECATED_K2Node_LocalVariable::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 44 · prototype

```
void UDEPRECATED_K2Node_LocalVariable::ReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011648)

<a id="sym-1008627"></a>

## UDEPRECATED_K2Node_LocalVariable::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 48 · function

```
bool UDEPRECATED_K2Node_LocalVariable::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-1008628"></a>

## UDEPRECATED_K2Node_LocalVariable::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 49 · function

```
bool UDEPRECATED_K2Node_LocalVariable::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1008629"></a>

## UDEPRECATED_K2Node_LocalVariable::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 50 · function

```
void UDEPRECATED_K2Node_LocalVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1008630"></a>

## UDEPRECATED_K2Node_LocalVariable::ChangeVariableType

Source/Editor/BlueprintGraph/Classes/K2Node_LocalVariable.h, строка 58 · prototype

```
void UDEPRECATED_K2Node_LocalVariable::ChangeVariableType(const FEdGraphPinType & InVariableType)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011644)

Комментарий исходника

```
Assigns the local variable a type

@param InVariableType		The type to assign this local variable to
```

<a id="sym-1008631"></a>

## UK2Node_MacroInstance::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 58 · prototype

```
void UK2Node_MacroInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011685)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008632"></a>

## UK2Node_MacroInstance::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 62 · prototype

```
void UK2Node_MacroInstance::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011688)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008633"></a>

## UK2Node_MacroInstance::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 63 · prototype

```
void UK2Node_MacroInstance::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011689)

<a id="sym-1008634"></a>

## UK2Node_MacroInstance::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 64 · prototype

```
FText UK2Node_MacroInstance::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011690)

<a id="sym-1008635"></a>

## UK2Node_MacroInstance::GetKeywords

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 65 · prototype

```
FText UK2Node_MacroInstance::GetKeywords() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011691)

<a id="sym-1008636"></a>

## UK2Node_MacroInstance::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 66 · prototype

```
void UK2Node_MacroInstance::PostPasteNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011687)

<a id="sym-1008637"></a>

## UK2Node_MacroInstance::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 67 · prototype

```
FLinearColor UK2Node_MacroInstance::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011693)

<a id="sym-1008638"></a>

## UK2Node_MacroInstance::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 68 · prototype

```
FText UK2Node_MacroInstance::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011692)

<a id="sym-1008639"></a>

## UK2Node_MacroInstance::CanUserDeleteNode

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 69 · function

```
bool UK2Node_MacroInstance::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-1008640"></a>

## UK2Node_MacroInstance::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 70 · prototype

```
void UK2Node_MacroInstance::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011694)

<a id="sym-1008641"></a>

## UK2Node_MacroInstance::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 71 · prototype

```
void UK2Node_MacroInstance::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011698)

<a id="sym-1008642"></a>

## UK2Node_MacroInstance::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 72 · prototype

```
FString UK2Node_MacroInstance::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011699)

<a id="sym-1008643"></a>

## UK2Node_MacroInstance::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 73 · prototype

```
FString UK2Node_MacroInstance::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011700)

<a id="sym-1008644"></a>

## UK2Node_MacroInstance::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 74 · prototype

```
FSlateIcon UK2Node_MacroInstance::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011704)

<a id="sym-1008645"></a>

## UK2Node_MacroInstance::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 75 · prototype

```
bool UK2Node_MacroInstance::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011707)

<a id="sym-1008646"></a>

## UK2Node_MacroInstance::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 76 · function

```
UObject * UK2Node_MacroInstance::GetJumpTargetForDoubleClick() const
```

Возвращает результат GetMacroGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает GetMacroGraph()
```

<a id="sym-1008647"></a>

## UK2Node_MacroInstance::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 77 · prototype

```
bool UK2Node_MacroInstance::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011710)

<a id="sym-1008648"></a>

## UK2Node_MacroInstance::DrawNodeAsExit

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 81 · function

```
bool UK2Node_MacroInstance::DrawNodeAsExit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1008649"></a>

## UK2Node_MacroInstance::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 82 · function

```
bool UK2Node_MacroInstance::DrawNodeAsEntry() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1008650"></a>

## UK2Node_MacroInstance::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 83 · prototype

```
void UK2Node_MacroInstance::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011697)

<a id="sym-1008651"></a>

## UK2Node_MacroInstance::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 84 · prototype

```
void UK2Node_MacroInstance::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011701)

<a id="sym-1008652"></a>

## UK2Node_MacroInstance::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 85 · prototype

```
void UK2Node_MacroInstance::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011711)

<a id="sym-1008653"></a>

## UK2Node_MacroInstance::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 86 · prototype

```
FText UK2Node_MacroInstance::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011712)

<a id="sym-1008654"></a>

## UK2Node_MacroInstance::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 87 · function

```
int32 UK2Node_MacroInstance::GetNodeRefreshPriority() const
```

AST · строки 87–87

```
87 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008655"></a>

## UK2Node_MacroInstance::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 88 · prototype

```
FBlueprintNodeSignature UK2Node_MacroInstance::GetSignature() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011713)

<a id="sym-1008656"></a>

## UK2Node_MacroInstance::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 89 · prototype

```
bool UK2Node_MacroInstance::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011686)

<a id="sym-1008657"></a>

## UK2Node_MacroInstance::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 90 · prototype

```
FText UK2Node_MacroInstance::GetCompactNodeTitle() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011705)

<a id="sym-1008658"></a>

## UK2Node_MacroInstance::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 91 · prototype

```
bool UK2Node_MacroInstance::ShouldDrawCompact() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011706)

<a id="sym-1008659"></a>

## UK2Node_MacroInstance::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 92 · prototype

```
FName UK2Node_MacroInstance::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011703)

<a id="sym-1008660"></a>

## UK2Node_MacroInstance::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 96 · function

```
bool UK2Node_MacroInstance::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1008661"></a>

## UK2Node_MacroInstance::PostFixupAllWildcardPins

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 100 · prototype

```
void UK2Node_MacroInstance::PostFixupAllWildcardPins(bool bInAllWildcardPinsUnlinked)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011708)

Комментарий исходника

```
Begin UK2Node_Tunnel interface
```

<a id="sym-1008662"></a>

## UK2Node_MacroInstance::SetMacroGraph

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 103 · function

```
void UK2Node_MacroInstance::SetMacroGraph(UEdGraph * Graph)
```

Передаёт управление MacroGraphReference.SetGraph с аргументами Graph. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает MacroGraphReference.SetGraph(Graph)
```

<a id="sym-1008663"></a>

## UK2Node_MacroInstance::GetMacroGraph

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 104 · function

```
UEdGraph * UK2Node_MacroInstance::GetMacroGraph() const
```

Возвращает результат MacroGraphReference.GetGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает MacroGraphReference.GetGraph()
```

<a id="sym-1008664"></a>

## UK2Node_MacroInstance::GetSourceBlueprint

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 105 · function

```
UBlueprint * UK2Node_MacroInstance::GetSourceBlueprint() const
```

Возвращает результат MacroGraphReference.GetBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает MacroGraphReference.GetBlueprint()
```

<a id="sym-1008665"></a>

## UK2Node_MacroInstance::InferWildcards

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 109 · prototype

```
void UK2Node_MacroInstance::InferWildcards(const TArray<UEdGraphNode * > & InNodes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011709)

Комментарий исходника

```
Public function for inferring wildcards after macro expansion. Intended
for use only by the blueprint compiler. Inference is typically performed
automatically when a pin connection is made.
```

<a id="sym-1008666"></a>

## UK2Node_MacroInstance::GetAssociatedGraphMetadata

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 112 · prototype

```
FKismetUserDeclaredFunctionMetadata * UK2Node_MacroInstance::GetAssociatedGraphMetadata(const UEdGraph * AssociatedMacroGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011695)

Комментарий исходника

```
Finds the associated metadata for the macro instance if there is any; this function is not particularly fast.
```

<a id="sym-1008667"></a>

## UK2Node_MacroInstance::FindInContentBrowser

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 113 · prototype

```
void UK2Node_MacroInstance::FindInContentBrowser(TWeakObjectPtr<UK2Node_MacroInstance> MacroInstance)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011696)

<a id="sym-1008668"></a>

## UK2Node_MacroInstance::InferWildcards

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 120 · prototype

```
void UK2Node_MacroInstance::InferWildcards()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011714)

Комментарий исходника

```
Helpers and implementation of 'smart' wildcard inference - which doesn't
just grab the first user type and overwrite every wildcard pin with it.
Instead it intelligently propagates types from the macro inputs throughout
the graph, and then back to any input pins:
```

<a id="sym-1008669"></a>

## UK2Node_MacroInstance::GetAllWildcardPins

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 121 · prototype

```
TArray<UEdGraphPin * > UK2Node_MacroInstance::GetAllWildcardPins() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011715)

<a id="sym-1008670"></a>

## UK2Node_MacroInstance::SmartInferWildcardsImpl

Source/Editor/BlueprintGraph/Classes/K2Node_MacroInstance.h, строка 122 · prototype

```
void UK2Node_MacroInstance::SmartInferWildcardsImpl(const TArray<UEdGraphNode * > & InNodes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011717)

<a id="sym-1008671"></a>

## UK2Node_MakeArray::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 28 · prototype

```
FText UK2Node_MakeArray::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011724)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008672"></a>

## UK2Node_MakeArray::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 29 · prototype

```
FText UK2Node_MakeArray::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011726)

<a id="sym-1008673"></a>

## UK2Node_MakeArray::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 30 · prototype

```
FSlateIcon UK2Node_MakeArray::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011727)

<a id="sym-1008674"></a>

## UK2Node_MakeArray::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 31 · prototype

```
void UK2Node_MakeArray::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011729)

<a id="sym-1008675"></a>

## UK2Node_MakeArray::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 35 · prototype

```
void UK2Node_MakeArray::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011728)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008676"></a>

## UK2Node_MakeArray::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 36 · function

```
bool UK2Node_MakeArray::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1008677"></a>

## UK2Node_MakeArray::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 37 · prototype

```
class:FNodeHandlingFunctor * UK2Node_MakeArray::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011723)

<a id="sym-1008678"></a>

## UK2Node_MakeArray::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 38 · prototype

```
FText UK2Node_MakeArray::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011730)

<a id="sym-1008679"></a>

## UK2Node_MakeArray::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_MakeArray.h, строка 42 · prototype

```
FName UK2Node_MakeArray::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011725)

Комментарий исходника

```
UK2Node_MakeContainer interface
```

<a id="sym-1008680"></a>

## FKCHandler_MakeContainer::FKCHandler_MakeContainer

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 35 · function

```
FKCHandler_MakeContainer::FKCHandler_MakeContainer(FKismetCompilerContext & InCompilerContext)
```

AST · строки 35–38

```
36 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
37 Пустое тело функции.
```

<a id="sym-1008681"></a>

## FKCHandler_MakeContainer::RegisterNets

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 40 · prototype

```
void FKCHandler_MakeContainer::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011731)

<a id="sym-1008682"></a>

## FKCHandler_MakeContainer::Compile

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 41 · prototype

```
void FKCHandler_MakeContainer::Compile(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011732)

<a id="sym-1008683"></a>

## UK2Node_MakeContainer::RemoveInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 58 · prototype

```
UE_API void UK2Node_MakeContainer::RemoveInputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011750)

<a id="sym-1008684"></a>

## UK2Node_MakeContainer::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 60 · prototype

```
UE_API UEdGraphPin * UK2Node_MakeContainer::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011734)

<a id="sym-1008685"></a>

## UK2Node_MakeContainer::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 63 · prototype

```
FName UK2Node_MakeContainer::GetOutputPinName() const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1008686"></a>

## UK2Node_MakeContainer::GetPinName

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 64 · prototype

```
UE_API FName UK2Node_MakeContainer::GetPinName(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011748)

<a id="sym-1008687"></a>

## UK2Node_MakeContainer::GetKeyAndValuePins

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 65 · prototype

```
UE_API void UK2Node_MakeContainer::GetKeyAndValuePins(TArray<UEdGraphPin * > & KeyPins,TArray<UEdGraphPin * > & ValuePins) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011737)

<a id="sym-1008688"></a>

## UK2Node_MakeContainer::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 69 · prototype

```
UE_API void UK2Node_MakeContainer::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011736)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008689"></a>

## UK2Node_MakeContainer::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 70 · prototype

```
UE_API void UK2Node_MakeContainer::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011745)

<a id="sym-1008690"></a>

## UK2Node_MakeContainer::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 74 · function

```
bool UK2Node_MakeContainer::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1008691"></a>

## UK2Node_MakeContainer::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 75 · prototype

```
UE_API void UK2Node_MakeContainer::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011740)

<a id="sym-1008692"></a>

## UK2Node_MakeContainer::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 76 · prototype

```
class:FNodeHandlingFunctor * UK2Node_MakeContainer::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1008693"></a>

## UK2Node_MakeContainer::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 77 · prototype

```
UE_API void UK2Node_MakeContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011752)

<a id="sym-1008694"></a>

## UK2Node_MakeContainer::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 78 · function

```
int32 UK2Node_MakeContainer::GetNodeRefreshPriority() const
```

AST · строки 78–78

```
78 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008695"></a>

## UK2Node_MakeContainer::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 79 · prototype

```
UE_API void UK2Node_MakeContainer::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011735)

<a id="sym-1008696"></a>

## UK2Node_MakeContainer::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 80 · prototype

```
UE_API bool UK2Node_MakeContainer::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011753)

<a id="sym-1008697"></a>

## UK2Node_MakeContainer::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 84 · prototype

```
UE_API void UK2Node_MakeContainer::AddInputPin()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011747)

Комментарий исходника

```
IK2Node_AddPinInterface interface
```

<a id="sym-1008698"></a>

## UK2Node_MakeContainer::ClearPinTypeToWildcard

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 91 · prototype

```
UE_API void UK2Node_MakeContainer::ClearPinTypeToWildcard()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011739)

Комментарий исходника

```
If needed, will clear all pins to be wildcards
```

<a id="sym-1008699"></a>

## UK2Node_MakeContainer::CanResetToWildcard

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 93 · prototype

```
UE_API bool UK2Node_MakeContainer::CanResetToWildcard() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011738)

<a id="sym-1008700"></a>

## UK2Node_MakeContainer::InteractiveAddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 96 · prototype

```
UE_API void UK2Node_MakeContainer::InteractiveAddInputPin()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011746)

Комментарий исходника

```
Helper function for context menu add pin to ensure transaction is set up correctly.
```

<a id="sym-1008701"></a>

## UK2Node_MakeContainer::PropagatePinType

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 99 · prototype

```
UE_API void UK2Node_MakeContainer::PropagatePinType()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011743)

Комментарий исходника

```
Propagates the pin type from the output (set) pin to the inputs, to make sure types are consistent
```

<a id="sym-1008702"></a>

## UK2Node_MakeContainer::SyncPinNames

Source/Editor/BlueprintGraph/Classes/K2Node_MakeContainer.h, строка 101 · prototype

```
UE_API void UK2Node_MakeContainer::SyncPinNames()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011749)

<a id="sym-1008703"></a>

## UK2Node_MakeMap::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 31 · prototype

```
UE_API void UK2Node_MakeMap::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011757)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008704"></a>

## UK2Node_MakeMap::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 32 · prototype

```
UE_API FText UK2Node_MakeMap::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011760)

<a id="sym-1008705"></a>

## UK2Node_MakeMap::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 33 · prototype

```
UE_API FText UK2Node_MakeMap::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011763)

<a id="sym-1008706"></a>

## UK2Node_MakeMap::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 34 · prototype

```
UE_API FSlateIcon UK2Node_MakeMap::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011764)

<a id="sym-1008707"></a>

## UK2Node_MakeMap::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 35 · prototype

```
UE_API void UK2Node_MakeMap::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011766)

<a id="sym-1008708"></a>

## UK2Node_MakeMap::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 39 · prototype

```
UE_API void UK2Node_MakeMap::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011765)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008709"></a>

## UK2Node_MakeMap::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 40 · function

```
bool UK2Node_MakeMap::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1008710"></a>

## UK2Node_MakeMap::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 41 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_MakeMap::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011756)

<a id="sym-1008711"></a>

## UK2Node_MakeMap::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 42 · prototype

```
UE_API FText UK2Node_MakeMap::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011767)

<a id="sym-1008712"></a>

## UK2Node_MakeMap::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 46 · prototype

```
UE_API FName UK2Node_MakeMap::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011762)

Комментарий исходника

```
UK2Node_MakeContainer interface
```

<a id="sym-1008713"></a>

## UK2Node_MakeMap::GetPinName

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 47 · prototype

```
UE_API FName UK2Node_MakeMap::GetPinName(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011761)

<a id="sym-1008714"></a>

## UK2Node_MakeMap::GetKeyAndValuePins

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 48 · prototype

```
UE_API void UK2Node_MakeMap::GetKeyAndValuePins(TArray<UEdGraphPin * > & KeyPins,TArray<UEdGraphPin * > & ValuePins) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011758)

<a id="sym-1008715"></a>

## UK2Node_MakeMap::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_MakeMap.h, строка 52 · prototype

```
UE_API void UK2Node_MakeMap::AddInputPin()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011759)

Комментарий исходника

```
IK2Node_AddPinInterface interface
```

<a id="sym-1008716"></a>

## UK2Node_MakeSet::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 28 · prototype

```
FText UK2Node_MakeSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011771)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008717"></a>

## UK2Node_MakeSet::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 29 · prototype

```
FText UK2Node_MakeSet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011773)

<a id="sym-1008718"></a>

## UK2Node_MakeSet::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 30 · prototype

```
FSlateIcon UK2Node_MakeSet::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011774)

<a id="sym-1008719"></a>

## UK2Node_MakeSet::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 31 · prototype

```
void UK2Node_MakeSet::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011776)

<a id="sym-1008720"></a>

## UK2Node_MakeSet::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 35 · prototype

```
void UK2Node_MakeSet::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011775)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008721"></a>

## UK2Node_MakeSet::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 36 · function

```
bool UK2Node_MakeSet::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1008722"></a>

## UK2Node_MakeSet::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 37 · prototype

```
class:FNodeHandlingFunctor * UK2Node_MakeSet::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011770)

<a id="sym-1008723"></a>

## UK2Node_MakeSet::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 38 · prototype

```
FText UK2Node_MakeSet::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011777)

<a id="sym-1008724"></a>

## UK2Node_MakeSet::GetOutputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_MakeSet.h, строка 42 · prototype

```
FName UK2Node_MakeSet::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011772)

Комментарий исходника

```
UK2Node_MakeContainer interface
```

<a id="sym-1008725"></a>

## UK2Node_MakeStruct::CanBeMade

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 50 · prototype

```
bool UK2Node_MakeStruct::CanBeMade(const UScriptStruct * Struct,bool bForInternalUse=false)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011791)

Комментарий исходника

```
Returns false if:
  1. The Struct has a 'native make' method
Returns true if:
  1. The Struct is tagged as BlueprintType
  and
  2. The Struct has any property that is tagged as CPF_BlueprintVisible and is not CPF_BlueprintReadOnly
```

<a id="sym-1008726"></a>

## UK2Node_MakeStruct::CanBeSplit

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 53 · prototype

```
bool UK2Node_MakeStruct::CanBeSplit(const UScriptStruct * Struct,UBlueprint * InBP)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011792)

Комментарий исходника

```
Can this struct be used as a split pin
```

<a id="sym-1008727"></a>

## UK2Node_MakeStruct::PreSave

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 56 · prototype

```
void UK2Node_MakeStruct::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011797)

Комментарий исходника

```
UObject interface
```

<a id="sym-1008728"></a>

## UK2Node_MakeStruct::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 57 · prototype

```
void UK2Node_MakeStruct::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011799)

<a id="sym-1008729"></a>

## UK2Node_MakeStruct::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 61 · prototype

```
void UK2Node_MakeStruct::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011784)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008730"></a>

## UK2Node_MakeStruct::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 62 · prototype

```
void UK2Node_MakeStruct::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011785)

<a id="sym-1008731"></a>

## UK2Node_MakeStruct::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 63 · prototype

```
FText UK2Node_MakeStruct::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011787)

<a id="sym-1008732"></a>

## UK2Node_MakeStruct::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 64 · prototype

```
FLinearColor UK2Node_MakeStruct::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011790)

<a id="sym-1008733"></a>

## UK2Node_MakeStruct::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 65 · prototype

```
FText UK2Node_MakeStruct::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011788)

<a id="sym-1008734"></a>

## UK2Node_MakeStruct::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 66 · prototype

```
void UK2Node_MakeStruct::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011786)

<a id="sym-1008735"></a>

## UK2Node_MakeStruct::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 67 · prototype

```
FSlateIcon UK2Node_MakeStruct::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011789)

<a id="sym-1008736"></a>

## UK2Node_MakeStruct::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 68 · prototype

```
void UK2Node_MakeStruct::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011798)

<a id="sym-1008737"></a>

## UK2Node_MakeStruct::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 72 · function

```
bool UK2Node_MakeStruct::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-1008738"></a>

## UK2Node_MakeStruct::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 73 · function

```
bool UK2Node_MakeStruct::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-1008739"></a>

## UK2Node_MakeStruct::DrawNodeAsVariable

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 74 · function

```
bool UK2Node_MakeStruct::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-1008740"></a>

## UK2Node_MakeStruct::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 75 · prototype

```
class:FNodeHandlingFunctor * UK2Node_MakeStruct::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011793)

<a id="sym-1008741"></a>

## UK2Node_MakeStruct::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 76 · prototype

```
ERedirectType UK2Node_MakeStruct::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011794)

<a id="sym-1008742"></a>

## UK2Node_MakeStruct::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 77 · prototype

```
void UK2Node_MakeStruct::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011795)

<a id="sym-1008743"></a>

## UK2Node_MakeStruct::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 78 · prototype

```
FText UK2Node_MakeStruct::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011796)

<a id="sym-1008744"></a>

## UK2Node_MakeStruct::ConvertDeprecatedNode

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 79 · prototype

```
void UK2Node_MakeStruct::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011800)

<a id="sym-1008745"></a>

## UK2Node_MakeStruct::FMakeStructPinManager::FMakeStructPinManager

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 88 · prototype

```
UK2Node_MakeStruct::FMakeStructPinManager::FMakeStructPinManager(const uint8 * InSampleStructMemory,UBlueprint * InOwningBP)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011778)

<a id="sym-1008746"></a>

## UK2Node_MakeStruct::FMakeStructPinManager::HasAdvancedPins

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 90 · function

```
bool UK2Node_MakeStruct::FMakeStructPinManager::HasAdvancedPins() const
```

AST · строки 90–90

```
90 Возвращает bHasAdvancedPins
```

<a id="sym-1008747"></a>

## UK2Node_MakeStruct::FMakeStructPinManager::GetRecordDefaults

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 92 · prototype

```
void UK2Node_MakeStruct::FMakeStructPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011779)

<a id="sym-1008748"></a>

## UK2Node_MakeStruct::FMakeStructPinManager::CustomizePinData

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 93 · prototype

```
void UK2Node_MakeStruct::FMakeStructPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011780)

<a id="sym-1008749"></a>

## UK2Node_MakeStruct::FMakeStructPinManager::CanTreatPropertyAsOptional

Source/Editor/BlueprintGraph/Classes/K2Node_MakeStruct.h, строка 94 · prototype

```
bool UK2Node_MakeStruct::FMakeStructPinManager::CanTreatPropertyAsOptional(FProperty * TestProperty) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011782)

<a id="sym-1008750"></a>

## UK2Node_MakeVariable::SetupVariable

Source/Editor/BlueprintGraph/Classes/K2Node_MakeVariable.h, строка 32 · prototype

```
void UK2Node_MakeVariable::SetupVariable(const FBPVariableDescription & InVariableType,UEdGraphPin * TargetInputPin,FKismetCompilerContext & CompilerContext,UFunction * Scope,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011805)

<a id="sym-1008751"></a>

## UK2Node_MakeVariable::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_MakeVariable.h, строка 35 · function

```
bool UK2Node_MakeVariable::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1008752"></a>

## UK2Node_MakeVariable::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MakeVariable.h, строка 36 · prototype

```
class:FNodeHandlingFunctor * UK2Node_MakeVariable::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011806)

<a id="sym-1008753"></a>

## UK2Node_MakeVariable::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_MakeVariable.h, строка 39 · prototype

```
UEdGraphPin * UK2Node_MakeVariable::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011807)

<a id="sym-1008754"></a>

## UK2Node_MakeVariable::GetVariableType

Source/Editor/BlueprintGraph/Classes/K2Node_MakeVariable.h, строка 40 · function

```
const FBPVariableDescription & UK2Node_MakeVariable::GetVariableType() const
```

Границы Ctags · строки 40–40

```
40 Возвращает VariableType
```

<a id="sym-1008755"></a>

## UK2Node_MapForEach::UK2Node_MapForEach

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 17 · prototype

```
UK2Node_MapForEach::UK2Node_MapForEach()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011808)

<a id="sym-1008756"></a>

## UK2Node_MapForEach::GetMapPin

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 20 · prototype

```
UEdGraphPin * UK2Node_MapForEach::GetMapPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011809)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008757"></a>

## UK2Node_MapForEach::GetBreakPin

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 21 · prototype

```
UEdGraphPin * UK2Node_MapForEach::GetBreakPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011810)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008758"></a>

## UK2Node_MapForEach::GetForEachPin

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 22 · prototype

```
UEdGraphPin * UK2Node_MapForEach::GetForEachPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011811)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008759"></a>

## UK2Node_MapForEach::GetKeyPin

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 23 · prototype

```
UEdGraphPin * UK2Node_MapForEach::GetKeyPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011812)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008760"></a>

## UK2Node_MapForEach::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 24 · prototype

```
UEdGraphPin * UK2Node_MapForEach::GetValuePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011813)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008761"></a>

## UK2Node_MapForEach::GetCompletedPin

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 25 · prototype

```
UEdGraphPin * UK2Node_MapForEach::GetCompletedPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011814)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008762"></a>

## UK2Node_MapForEach::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 28 · function

```
bool UK2Node_MapForEach::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1008763"></a>

## UK2Node_MapForEach::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 29 · prototype

```
void UK2Node_MapForEach::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011815)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008764"></a>

## UK2Node_MapForEach::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 30 · prototype

```
FText UK2Node_MapForEach::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011816)

<a id="sym-1008765"></a>

## UK2Node_MapForEach::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 31 · prototype

```
void UK2Node_MapForEach::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011817)

<a id="sym-1008766"></a>

## UK2Node_MapForEach::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 35 · prototype

```
void UK2Node_MapForEach::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011818)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008767"></a>

## UK2Node_MapForEach::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 36 · prototype

```
void UK2Node_MapForEach::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011819)

<a id="sym-1008768"></a>

## UK2Node_MapForEach::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 37 · prototype

```
FText UK2Node_MapForEach::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011820)

<a id="sym-1008769"></a>

## UK2Node_MapForEach::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 38 · prototype

```
FText UK2Node_MapForEach::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011821)

<a id="sym-1008770"></a>

## UK2Node_MapForEach::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 39 · prototype

```
FSlateIcon UK2Node_MapForEach::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011822)

<a id="sym-1008771"></a>

## UK2Node_MapForEach::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 40 · prototype

```
void UK2Node_MapForEach::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011823)

<a id="sym-1008772"></a>

## UK2Node_MapForEach::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 41 · function

```
bool UK2Node_MapForEach::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1008773"></a>

## UK2Node_MapForEach::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 45 · prototype

```
void UK2Node_MapForEach::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011824)

Комментарий исходника

```
UObject interface
```

<a id="sym-1008774"></a>

## UK2Node_MapForEach::CheckForErrors

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 58 · prototype

```
bool UK2Node_MapForEach::CheckForErrors(const FKismetCompilerContext & CompilerContext)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011825)

Комментарий исходника

```
Determine if there is any configuration options that shouldn't be allowed
```

<a id="sym-1008775"></a>

## UK2Node_MapForEach::RefreshWildcardPins

Source/Editor/BlueprintGraph/Classes/K2Node_MapForEach.h, строка 61 · prototype

```
void UK2Node_MapForEach::RefreshWildcardPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011826)

Комментарий исходника

```
Updates the wildcard pins based on current links
```

<a id="sym-1008776"></a>

## UK2Node_MathExpression::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 50 · prototype

```
UE_API void UK2Node_MathExpression::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011938)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1008777"></a>

## UK2Node_MathExpression::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 51 · prototype

```
UE_API void UK2Node_MathExpression::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011940)

<a id="sym-1008778"></a>

## UK2Node_MathExpression::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 55 · prototype

```
UE_API TSharedPtr<class INameValidatorInterface> UK2Node_MathExpression::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011944)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008779"></a>

## UK2Node_MathExpression::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 56 · prototype

```
UE_API void UK2Node_MathExpression::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011945)

<a id="sym-1008780"></a>

## UK2Node_MathExpression::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 57 · prototype

```
UE_API FText UK2Node_MathExpression::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011949)

<a id="sym-1008781"></a>

## UK2Node_MathExpression::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 58 · prototype

```
UE_API void UK2Node_MathExpression::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011950)

<a id="sym-1008782"></a>

## UK2Node_MathExpression::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 59 · prototype

```
UE_API void UK2Node_MathExpression::ReconstructNode()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011951)

<a id="sym-1008783"></a>

## UK2Node_MathExpression::FindDiffs

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 60 · prototype

```
UE_API void UK2Node_MathExpression::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011954)

<a id="sym-1008784"></a>

## UK2Node_MathExpression::ShouldMergeChildGraphs

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 61 · function

```
bool UK2Node_MathExpression::ShouldMergeChildGraphs() const
```

Возвращает результат ShouldExpandInsteadCompile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает ShouldExpandInsteadCompile()
```

<a id="sym-1008785"></a>

## UK2Node_MathExpression::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 65 · prototype

```
UE_API void UK2Node_MathExpression::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011948)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008786"></a>

## UK2Node_MathExpression::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 66 · prototype

```
UE_API void UK2Node_MathExpression::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011941)

<a id="sym-1008787"></a>

## UK2Node_MathExpression::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 67 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_MathExpression::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011942)

<a id="sym-1008788"></a>

## UK2Node_MathExpression::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 68 · function

```
bool UK2Node_MathExpression::IsNodePure() const
```

AST · строки 68–68

```
68 Возвращает !ShouldExpandInsteadCompile()
```

<a id="sym-1008789"></a>

## UK2Node_MathExpression::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 72 · function

```
bool UK2Node_MathExpression::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-1008790"></a>

## UK2Node_MathExpression::ShouldExpandInsteadCompile

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 77 · prototype

```
UE_API bool UK2Node_MathExpression::ShouldExpandInsteadCompile() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011943)

Комментарий исходника

```
Returns true, when the node can/should not be optimized.
```

<a id="sym-1008791"></a>

## UK2Node_MathExpression::RebuildExpression

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 85 · prototype

```
UE_API void UK2Node_MathExpression::RebuildExpression(FString NewExpression)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011946)

Комментарий исходника

```
Clears this node's sub-graph, and then takes the supplied string and
parses, and converts it into a series of new graph nodes.

@param  NewExpression	The new string we wish to replace the current "Expression".
```

<a id="sym-1008792"></a>

## UK2Node_MathExpression::ClearExpression

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 92 · prototype

```
UE_API void UK2Node_MathExpression::ClearExpression()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011947)

Комментарий исходника

```
Clears the cached expression string, deletes all generated node, clears
input pins, and resets the parser and graph generator (priming this node
for a new expression).
```

<a id="sym-1008793"></a>

## UK2Node_MathExpression::SanitizeDisplayExpression

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 95 · prototype

```
UE_API FString UK2Node_MathExpression::SanitizeDisplayExpression(FString InExpression) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011952)

Комментарий исходника

```
Sanitizes an expression for display, removing outermost parentheses
```

<a id="sym-1008794"></a>

## UK2Node_MathExpression::GetFullTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MathExpression.h, строка 98 · prototype

```
UE_API FText UK2Node_MathExpression::GetFullTitle(FText InExpression) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011953)

Комментарий исходника

```
Helper function to build the node's full title
```

<a id="sym-1008795"></a>

## UK2Node_Message::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 29 · prototype

```
FText UK2Node_Message::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011956)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008796"></a>

## UK2Node_Message::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 30 · prototype

```
FText UK2Node_Message::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011957)

<a id="sym-1008797"></a>

## UK2Node_Message::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 34 · function

```
bool UK2Node_Message::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1008798"></a>

## UK2Node_Message::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 35 · prototype

```
class:FNodeHandlingFunctor * UK2Node_Message::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011961)

<a id="sym-1008799"></a>

## UK2Node_Message::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 36 · prototype

```
void UK2Node_Message::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011964)

<a id="sym-1008800"></a>

## UK2Node_Message::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 37 · prototype

```
FName UK2Node_Message::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011960)

<a id="sym-1008801"></a>

## UK2Node_Message::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 38 · function

```
bool UK2Node_Message::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1008802"></a>

## UK2Node_Message::CreateSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 42 · prototype

```
UEdGraphPin * UK2Node_Message::CreateSelfPin(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011958)

Комментарий исходника

```
~ Begin K2Node_CallFunction Interface.
```

<a id="sym-1008803"></a>

## UK2Node_Message::FixupSelfMemberContext

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 45 · prototype

```
void UK2Node_Message::FixupSelfMemberContext()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011959)

<a id="sym-1008804"></a>

## UK2Node_Message::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 47 · function

```
bool UK2Node_Message::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1008805"></a>

## UK2Node_Message::ExpandLevelStreamingHandlers

Source/Editor/BlueprintGraph/Classes/K2Node_Message.h, строка 60 · prototype

```
void UK2Node_Message::ExpandLevelStreamingHandlers(class FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph,class UEdGraphPin * InStartingExecPin,class UEdGraphPin * InMessageSelfPin,class UK2Node_DynamicCast * InCastToInterfaceNode)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011962)

Комментарий исходника

```
Helper function for expand node to expand the message to handle the case that a ULevelStreaming may be passed which needs to have its LevelScriptActor pulled out

@param InCompilerContext			CompilerContext from ExpandNode
@param InSourceGraph				Graph that the node are expanding from
@param InStartingExecPin			Exec pin that connects to the message node, to correctly be mapped into the exec pins of the expanded nodes
@param InMessageSelfPin			The message node's self pin, to correctly be mapped into the object pins of the expanded nodes
@param InCastToInterfaceNode		Previously generated node to cast to the message's interface, to be wired into the expanded nodes
```

<a id="sym-1008806"></a>

## UK2Node_MultiGate::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 35 · prototype

```
void UK2Node_MultiGate::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011974)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008807"></a>

## UK2Node_MultiGate::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 36 · prototype

```
FText UK2Node_MultiGate::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011970)

<a id="sym-1008808"></a>

## UK2Node_MultiGate::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 37 · prototype

```
FLinearColor UK2Node_MultiGate::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011971)

<a id="sym-1008809"></a>

## UK2Node_MultiGate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 38 · prototype

```
FText UK2Node_MultiGate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011972)

<a id="sym-1008810"></a>

## UK2Node_MultiGate::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 42 · prototype

```
void UK2Node_MultiGate::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011975)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008811"></a>

## UK2Node_MultiGate::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 43 · prototype

```
class:FNodeHandlingFunctor * UK2Node_MultiGate::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011991)

<a id="sym-1008812"></a>

## UK2Node_MultiGate::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 44 · prototype

```
void UK2Node_MultiGate::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011992)

<a id="sym-1008813"></a>

## UK2Node_MultiGate::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 45 · prototype

```
void UK2Node_MultiGate::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011993)

<a id="sym-1008814"></a>

## UK2Node_MultiGate::CanAddPin

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 49 · prototype

```
bool UK2Node_MultiGate::CanAddPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011973)

Комментарий исходника

```
~ IK2Node_AddPinInterface interface
```

<a id="sym-1008815"></a>

## UK2Node_MultiGate::GetResetPin

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 53 · prototype

```
UEdGraphPin * UK2Node_MultiGate::GetResetPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011976)

Комментарий исходника

```
Getting pin access
```

<a id="sym-1008816"></a>

## UK2Node_MultiGate::GetIsRandomPin

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 54 · prototype

```
UEdGraphPin * UK2Node_MultiGate::GetIsRandomPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011977)

<a id="sym-1008817"></a>

## UK2Node_MultiGate::GetLoopPin

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 55 · prototype

```
UEdGraphPin * UK2Node_MultiGate::GetLoopPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011978)

<a id="sym-1008818"></a>

## UK2Node_MultiGate::GetStartIndexPin

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 56 · prototype

```
UEdGraphPin * UK2Node_MultiGate::GetStartIndexPin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011979)

<a id="sym-1008819"></a>

## UK2Node_MultiGate::GetOutPins

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 57 · prototype

```
void UK2Node_MultiGate::GetOutPins(TArray<UEdGraphPin * > & OutPins) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011980)

<a id="sym-1008820"></a>

## UK2Node_MultiGate::GetNumOutPins

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 58 · prototype

```
int32 UK2Node_MultiGate::GetNumOutPins() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011981)

<a id="sym-1008821"></a>

## UK2Node_MultiGate::GetMarkBitFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 61 · prototype

```
void UK2Node_MultiGate::GetMarkBitFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011982)

Комментарий исходника

```
Gets the name and class of the MarkBit function from the KismetNodeHelperLibrary
```

<a id="sym-1008822"></a>

## UK2Node_MultiGate::GetHasUnmarkedBitFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 63 · prototype

```
void UK2Node_MultiGate::GetHasUnmarkedBitFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011983)

Комментарий исходника

```
Gets the name and class of the HasUnmarkedBit function from the KismetNodeHelperLibrary
```

<a id="sym-1008823"></a>

## UK2Node_MultiGate::GetUnmarkedBitFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 65 · prototype

```
void UK2Node_MultiGate::GetUnmarkedBitFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011984)

Комментарий исходника

```
Gets the name and class of the MarkFirstUnmarkedBit function from the KismetNodeHelperLibrary
```

<a id="sym-1008824"></a>

## UK2Node_MultiGate::GetConditionalFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 67 · prototype

```
void UK2Node_MultiGate::GetConditionalFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011985)

Комментарий исходника

```
Gets the name and class of the Greater_IntInt function from the KismetMathLibrary
```

<a id="sym-1008825"></a>

## UK2Node_MultiGate::GetEqualityFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 69 · prototype

```
void UK2Node_MultiGate::GetEqualityFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011986)

Комментарий исходника

```
Gets the name and class of the EqualEqual_IntInt function from the KismetMathLibrary
```

<a id="sym-1008826"></a>

## UK2Node_MultiGate::GetBoolNotEqualFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 71 · prototype

```
void UK2Node_MultiGate::GetBoolNotEqualFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011987)

Комментарий исходника

```
Gets the name and class of the NotEqual_BoolBool function from the KismetMathLibrary
```

<a id="sym-1008827"></a>

## UK2Node_MultiGate::GetPrintStringFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 73 · prototype

```
void UK2Node_MultiGate::GetPrintStringFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011988)

Комментарий исходника

```
Gets the name and class of the PrintString function
```

<a id="sym-1008828"></a>

## UK2Node_MultiGate::GetClearAllBitsFunction

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 75 · prototype

```
void UK2Node_MultiGate::GetClearAllBitsFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011989)

Комментарий исходника

```
Gets the name and class of the ClearAllBits function from the KismetNodeHelperLibrary
```

<a id="sym-1008829"></a>

## UK2Node_MultiGate::GetPinNameGivenIndex

Source/Editor/BlueprintGraph/Classes/K2Node_MultiGate.h, строка 79 · prototype

```
FName UK2Node_MultiGate::GetPinNameGivenIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011990)

Комментарий исходника

```
Returns the exec output pin name for a given 0-based index
```

<a id="sym-1008830"></a>

## UK2Node_PromotableOperator::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 36 · prototype

```
void UK2Node_PromotableOperator::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011996)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008831"></a>

## UK2Node_PromotableOperator::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 37 · prototype

```
void UK2Node_PromotableOperator::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011997)

<a id="sym-1008832"></a>

## UK2Node_PromotableOperator::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 38 · prototype

```
FText UK2Node_PromotableOperator::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012002)

<a id="sym-1008833"></a>

## UK2Node_PromotableOperator::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 39 · prototype

```
void UK2Node_PromotableOperator::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012003)

<a id="sym-1008834"></a>

## UK2Node_PromotableOperator::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 40 · prototype

```
void UK2Node_PromotableOperator::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012004)

<a id="sym-1008835"></a>

## UK2Node_PromotableOperator::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 41 · prototype

```
void UK2Node_PromotableOperator::PostPasteNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012005)

<a id="sym-1008836"></a>

## UK2Node_PromotableOperator::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 45 · prototype

```
void UK2Node_PromotableOperator::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012006)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008837"></a>

## UK2Node_PromotableOperator::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 46 · prototype

```
void UK2Node_PromotableOperator::NotifyPinConnectionListChanged(UEdGraphPin * ChangedPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012009)

<a id="sym-1008838"></a>

## UK2Node_PromotableOperator::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 47 · prototype

```
void UK2Node_PromotableOperator::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012010)

<a id="sym-1008839"></a>

## UK2Node_PromotableOperator::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 48 · prototype

```
bool UK2Node_PromotableOperator::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012011)

<a id="sym-1008840"></a>

## UK2Node_PromotableOperator::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 49 · prototype

```
void UK2Node_PromotableOperator::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012012)

<a id="sym-1008841"></a>

## UK2Node_PromotableOperator::AutowireNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 50 · prototype

```
void UK2Node_PromotableOperator::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012013)

<a id="sym-1008842"></a>

## UK2Node_PromotableOperator::GetPinHoverText

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 51 · prototype

```
void UK2Node_PromotableOperator::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012014)

<a id="sym-1008843"></a>

## UK2Node_PromotableOperator::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 55 · prototype

```
void UK2Node_PromotableOperator::AddInputPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012015)

Комментарий исходника

```
IK2Node_AddPinInterface interface
```

<a id="sym-1008844"></a>

## UK2Node_PromotableOperator::CanAddPin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 56 · prototype

```
bool UK2Node_PromotableOperator::CanAddPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012016)

<a id="sym-1008845"></a>

## UK2Node_PromotableOperator::CanRemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 57 · prototype

```
bool UK2Node_PromotableOperator::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012017)

<a id="sym-1008846"></a>

## UK2Node_PromotableOperator::RemoveInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 58 · prototype

```
void UK2Node_PromotableOperator::RemoveInputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012018)

<a id="sym-1008847"></a>

## UK2Node_PromotableOperator::GetAdditionalPin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 62 · prototype

```
UEdGraphPin * UK2Node_PromotableOperator::GetAdditionalPin(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012019)

Комментарий исходника

```
Gets the additional pin that was created at this index
```

<a id="sym-1008848"></a>

## UK2Node_PromotableOperator::FindTolerancePin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 65 · prototype

```
UEdGraphPin * UK2Node_PromotableOperator::FindTolerancePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012020)

Комментарий исходника

```
Attempts to find the error tolerance pin on this node. Can return nullptr.
```

<a id="sym-1008849"></a>

## UK2Node_PromotableOperator::SetFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 68 · prototype

```
void UK2Node_PromotableOperator::SetFromFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012021)

Комментарий исходника

```
UK2Node_CallFunction interface
```

<a id="sym-1008850"></a>

## UK2Node_PromotableOperator::ResetNodeToWildcard

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 72 · prototype

```
void UK2Node_PromotableOperator::ResetNodeToWildcard()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012031)

Комментарий исходника

```
Recombines all split pins and sets the node to have default values (all wildcard pins)
```

<a id="sym-1008851"></a>

## UK2Node_PromotableOperator::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 76 · function

```
bool UK2Node_PromotableOperator::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1008852"></a>

## UK2Node_PromotableOperator::AddInputPinImpl

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 85 · prototype

```
UEdGraphPin * UK2Node_PromotableOperator::AddInputPinImpl(int32 PinIndex)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012023)

Комментарий исходника

```
Add an additional pin to this node based on it's index. Will create a new wildcard pin
with the appropriate name and notify that this pin has changed
```

<a id="sym-1008853"></a>

## UK2Node_PromotableOperator::IsAdditionalPin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 88 · prototype

```
bool UK2Node_PromotableOperator::IsAdditionalPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012024)

Комментарий исходника

```
Returns true if this pin was added via the IK2Node_AddPinInterface interface
```

<a id="sym-1008854"></a>

## UK2Node_PromotableOperator::IsTolerancePin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 91 · prototype

```
bool UK2Node_PromotableOperator::IsTolerancePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012022)

Комментарий исходника

```
Returns true if the given pin is a tolerance pin for a comparison operator
```

<a id="sym-1008855"></a>

## UK2Node_PromotableOperator::RecombineAllSplitPins

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 94 · prototype

```
void UK2Node_PromotableOperator::RecombineAllSplitPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012032)

Комментарий исходника

```
Helper function to recombine all split pins that this node may have
```

<a id="sym-1008856"></a>

## UK2Node_PromotableOperator::UpdateFromBestMatchingFunction

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 97 · prototype

```
void UK2Node_PromotableOperator::UpdateFromBestMatchingFunction()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012033)

Комментарий исходника

```
Update the pins on this node with the function that is the best match given the current connections
```

<a id="sym-1008857"></a>

## UK2Node_PromotableOperator::HasAnyConnectionsOrDefaults

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 103 · prototype

```
bool UK2Node_PromotableOperator::HasAnyConnectionsOrDefaults() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012025)

Комментарий исходника

```
@return	True if this node has any connections attached to it, 
		or the default values have been modified by the user
```

<a id="sym-1008858"></a>

## UK2Node_PromotableOperator::HasDeterminingComparisonTypes

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 111 · prototype

```
bool UK2Node_PromotableOperator::HasDeterminingComparisonTypes() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012026)

Комментарий исходника

```
@return	True if this is a comparison operator node and there are 
		no connections/default values on input pins. The output pins
		is not considered in this check, because it will always be a bool
		so it does not determine the types.
```

<a id="sym-1008859"></a>

## UK2Node_PromotableOperator::CreateIntermediateCast

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 118 · prototype

```
bool UK2Node_PromotableOperator::CreateIntermediateCast(UK2Node_CallFunction * SourceNode,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * InputPin,UEdGraphPin * OutputPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012030)

Комментарий исходника

```
Attempts to create a cast node and connect it to a call function node

@return	True if the intermediate connection was made successfully
```

<a id="sym-1008860"></a>

## UK2Node_PromotableOperator::CreateIntermediateNode

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 126 · prototype

```
UK2Node_CallFunction * UK2Node_PromotableOperator::CreateIntermediateNode(UK2Node_CallFunction * PreviousNode,const UFunction * const OpFunction,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012029)

Комментарий исходника

```
Spawn a new intermediate call function node with the given operator function 
and allocate its default pins. Place it next to the given Previous node 

@return	An intermediate call function node placed next to the "PreviousNode"
```

<a id="sym-1008861"></a>

## UK2Node_PromotableOperator::EvaluatePinsFromChange

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 135 · prototype

```
void UK2Node_PromotableOperator::EvaluatePinsFromChange(UEdGraphPin * ChangedPin,const bool bFromConversion=false)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012027)

Комментарий исходника

```
Re-evaluates the in types on this node based on all the current connections
and the given pin that has changed. 

@param ChangedPin			The pin that has been change
@param bFromConversion	True if the pin modification is coming from a conversion.
```

<a id="sym-1008862"></a>

## UK2Node_PromotableOperator::UpdateOpName

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 138 · prototype

```
bool UK2Node_PromotableOperator::UpdateOpName()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012028)

Комментарий исходника

```
Helper to make sure we have the most up to date operation name. Returns true upon success
```

<a id="sym-1008863"></a>

## UK2Node_PromotableOperator::UpdatePinsFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 144 · prototype

```
void UK2Node_PromotableOperator::UpdatePinsFromFunction(const UFunction * Function,UEdGraphPin * ChangedPin=nullptr,bool bIsFromConversion=false)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012036)

Комментарий исходника

```
Update the pins on this node based on the given function. This modifies pins, meant 
for use by PinConnectionListChanged, not during node construction.
```

<a id="sym-1008864"></a>

## UK2Node_PromotableOperator::GetInputPins

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 151 · prototype

```
TArray<UEdGraphPin * > UK2Node_PromotableOperator::GetInputPins(bool bIncludeLinks=false) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012034)

Комментарий исходника

```
Returns all pins that have the EGPD_Input direction
@param bIncludeLinks	If true, than this will also include all the pins that are linked to the inputs.
					This is useful for gathering what the highest type may be
```

<a id="sym-1008865"></a>

## UK2Node_PromotableOperator::GetPinsToConsider

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 159 · prototype

```
void UK2Node_PromotableOperator::GetPinsToConsider(TArray<UEdGraphPin * > & OutArray) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012035)

Комментарий исходника

```
Get all pins on this node that can be considered when determining what function
is the best match

@param OutArray	Array to populate with the considered pins
```

<a id="sym-1008866"></a>

## UK2Node_PromotableOperator::CreateConversionMenu

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 169 · prototype

```
void UK2Node_PromotableOperator::CreateConversionMenu(struct FToolMenuSection & ConversionSection,UEdGraphPin * ContextPin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011998)

Комментарий исходника

```
Build the context menu to convert the given pin to a different type. 
If the pin is a wildcard, offer any possible types. Otherwise, offer 
to reset the node to wildcard.

@param Menu			The parent context menu
@param ContextPin		The pin to convert
```

<a id="sym-1008867"></a>

## UK2Node_PromotableOperator::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 185 · prototype

```
UEdGraphPin * UK2Node_PromotableOperator::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012038)

Комментарий исходника

```
Returns the first pin with the EGPD_Output direction
```

<a id="sym-1008868"></a>

## UK2Node_PromotableOperator::GetOperationName

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 187 · function

```
const FName UK2Node_PromotableOperator::GetOperationName() const
```

AST · строки 187–187

```
187 Возвращает OperationName
```

<a id="sym-1008869"></a>

## UK2Node_PromotableOperator::ConvertPinType

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 197 · prototype

```
void UK2Node_PromotableOperator::ConvertPinType(UEdGraphPin * PinToChange,const FEdGraphPinType NewPinType)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012039)

Комментарий исходника

```
Convert the given pin to the new pin type. If the new type is wildcard then break 
all connections and reset the node. Invalidates tooltips upon completion. 
This function is to be used by the context menu and includes a transaction. 

@param PinToChange		The Pin to convert
@param NewPinType			The pin's new type
```

<a id="sym-1008870"></a>

## UK2Node_PromotableOperator::CanConvertPinType

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 206 · prototype

```
bool UK2Node_PromotableOperator::CanConvertPinType(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011999)

Комментарий исходника

```
Returns true if the given pin can be converted via the context menu to another type

@param Pin		The pin to consider

@return bool		True if a conversion is possible
```

<a id="sym-1008871"></a>

## UK2Node_PromotableOperator::CanConvertComparisonOperatorNodeType

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 212 · prototype

```
bool UK2Node_PromotableOperator::CanConvertComparisonOperatorNodeType(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1012.md#sym-1012000)

Комментарий исходника

```
Returns true if we can convert this node to another comparison operator type.
This will only be true if the current operator is a comparison operator such as ==, !=, <, etc.
```

<a id="sym-1008872"></a>

## UK2Node_PromotableOperator::ConvertComparisonOperatorNode

Source/Editor/BlueprintGraph/Classes/K2Node_PromotableOperator.h, строка 217 · prototype

```
void UK2Node_PromotableOperator::ConvertComparisonOperatorNode(UEdGraphNode * Node,const FName NewOpName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012001)

Комментарий исходника

```
Converts the given node to use the new operator name
```

<a id="sym-1008873"></a>

## UK2Node_PureAssignmentStatement::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 31 · prototype

```
void UK2Node_PureAssignmentStatement::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012044)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008874"></a>

## UK2Node_PureAssignmentStatement::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 35 · function

```
bool UK2Node_PureAssignmentStatement::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1008875"></a>

## UK2Node_PureAssignmentStatement::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 36 · prototype

```
void UK2Node_PureAssignmentStatement::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012045)

<a id="sym-1008876"></a>

## UK2Node_PureAssignmentStatement::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 37 · prototype

```
class:FNodeHandlingFunctor * UK2Node_PureAssignmentStatement::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012049)

<a id="sym-1008877"></a>

## UK2Node_PureAssignmentStatement::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 38 · function

```
int32 UK2Node_PureAssignmentStatement::GetNodeRefreshPriority() const
```

AST · строки 38–38

```
38 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008878"></a>

## UK2Node_PureAssignmentStatement::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 42 · prototype

```
UEdGraphPin * UK2Node_PureAssignmentStatement::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012046)

Комментарий исходника

```
Get the Then output pin
```

<a id="sym-1008879"></a>

## UK2Node_PureAssignmentStatement::GetVariablePin

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 44 · prototype

```
UEdGraphPin * UK2Node_PureAssignmentStatement::GetVariablePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012047)

Комментарий исходника

```
Get the Variable input pin
```

<a id="sym-1008880"></a>

## UK2Node_PureAssignmentStatement::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_PureAssignmentStatement.h, строка 46 · prototype

```
UEdGraphPin * UK2Node_PureAssignmentStatement::GetValuePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012048)

Комментарий исходника

```
Get the Value input pin
```

<a id="sym-1008881"></a>

## UK2Node_RemoveDelegate::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_RemoveDelegate.h, строка 16 · prototype

```
void UK2Node_RemoveDelegate::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011674)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008882"></a>

## UK2Node_RemoveDelegate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_RemoveDelegate.h, строка 17 · prototype

```
FText UK2Node_RemoveDelegate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011675)

<a id="sym-1008883"></a>

## UK2Node_RemoveDelegate::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_RemoveDelegate.h, строка 21 · prototype

```
class:FNodeHandlingFunctor * UK2Node_RemoveDelegate::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011676)

Комментарий исходника

```
~ Begin of UK2Node Interface
```

<a id="sym-1008884"></a>

## UK2Node_Select::OnPinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 67 · prototype

```
void UK2Node_Select::OnPinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012078)

Комментарий исходника

```
Respond to a change to the PinType for a selected pin
@param Pin	The pin that is changing type
```

<a id="sym-1008885"></a>

## UK2Node_Select::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 72 · prototype

```
void UK2Node_Select::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012054)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008886"></a>

## UK2Node_Select::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 73 · prototype

```
FText UK2Node_Select::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012056)

<a id="sym-1008887"></a>

## UK2Node_Select::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 74 · prototype

```
FText UK2Node_Select::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012057)

<a id="sym-1008888"></a>

## UK2Node_Select::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 75 · prototype

```
void UK2Node_Select::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012072)

<a id="sym-1008889"></a>

## UK2Node_Select::PinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 76 · prototype

```
void UK2Node_Select::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012077)

<a id="sym-1008890"></a>

## UK2Node_Select::AutowireNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 77 · prototype

```
void UK2Node_Select::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012055)

<a id="sym-1008891"></a>

## UK2Node_Select::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 78 · prototype

```
void UK2Node_Select::PostPasteNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012079)

<a id="sym-1008892"></a>

## UK2Node_Select::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 79 · prototype

```
FSlateIcon UK2Node_Select::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012080)

<a id="sym-1008893"></a>

## UK2Node_Select::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 83 · prototype

```
ERedirectType UK2Node_Select::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012058)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1008894"></a>

## UK2Node_Select::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 84 · prototype

```
void UK2Node_Select::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012059)

<a id="sym-1008895"></a>

## UK2Node_Select::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 85 · prototype

```
void UK2Node_Select::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012060)

<a id="sym-1008896"></a>

## UK2Node_Select::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 86 · function

```
bool UK2Node_Select::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1008897"></a>

## UK2Node_Select::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 87 · function

```
bool UK2Node_Select::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-1008898"></a>

## UK2Node_Select::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 88 · prototype

```
void UK2Node_Select::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012061)

<a id="sym-1008899"></a>

## UK2Node_Select::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 89 · prototype

```
class:FNodeHandlingFunctor * UK2Node_Select::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012082)

<a id="sym-1008900"></a>

## UK2Node_Select::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 90 · prototype

```
bool UK2Node_Select::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012081)

<a id="sym-1008901"></a>

## UK2Node_Select::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 91 · prototype

```
void UK2Node_Select::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012083)

<a id="sym-1008902"></a>

## UK2Node_Select::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 92 · prototype

```
FText UK2Node_Select::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012084)

<a id="sym-1008903"></a>

## UK2Node_Select::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 93 · function

```
int32 UK2Node_Select::GetNodeRefreshPriority() const
```

AST · строки 93–93

```
93 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1008904"></a>

## UK2Node_Select::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 94 · prototype

```
void UK2Node_Select::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012085)

<a id="sym-1008905"></a>

## UK2Node_Select::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 98 · function

```
class:UEnum * UK2Node_Select::GetEnum() const
```

AST · строки 98–98

```
98 Возвращает Enum
```

<a id="sym-1008906"></a>

## UK2Node_Select::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 99 · prototype

```
void UK2Node_Select::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012086)

<a id="sym-1008907"></a>

## UK2Node_Select::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 100 · function

```
bool UK2Node_Select::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1008908"></a>

## UK2Node_Select::CanAddPin

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 104 · prototype

```
bool UK2Node_Select::CanAddPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012073)

Комментарий исходника

```
~ IK2Node_AddPinInterface
```

<a id="sym-1008909"></a>

## UK2Node_Select::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 105 · prototype

```
void UK2Node_Select::AddInputPin()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012069)

<a id="sym-1008910"></a>

## UK2Node_Select::GetReturnValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 109 · prototype

```
UEdGraphPin * UK2Node_Select::GetReturnValuePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012063)

Комментарий исходника

```
Get the return value pin
```

<a id="sym-1008911"></a>

## UK2Node_Select::GetIndexPin

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 111 · prototype

```
UEdGraphPin * UK2Node_Select::GetIndexPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012064)

Комментарий исходника

```
Get the condition pin
```

<a id="sym-1008912"></a>

## UK2Node_Select::GetOptionPins

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 113 · prototype

```
void UK2Node_Select::GetOptionPins(TArray<UEdGraphPin * > & OptionPins) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012066)

Комментарий исходника

```
Returns a list of pins that represent the selectable options
```

<a id="sym-1008913"></a>

## UK2Node_Select::GetConditionalFunction

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 116 · prototype

```
void UK2Node_Select::GetConditionalFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012067)

Комментарий исходника

```
Gets the name and class of the EqualEqual_IntInt function
```

<a id="sym-1008914"></a>

## UK2Node_Select::GetPrintStringFunction

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 118 · prototype

```
void UK2Node_Select::GetPrintStringFunction(FName & FunctionName,UClass ** FunctionClass)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012068)

Комментарий исходника

```
Gets the name and class of the PrintString function
```

<a id="sym-1008915"></a>

## UK2Node_Select::RemoveOptionPinToNode

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 121 · prototype

```
void UK2Node_Select::RemoveOptionPinToNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012070)

Комментарий исходника

```
Removes the last option pin from the node
```

<a id="sym-1008916"></a>

## UK2Node_Select::CanRemoveOptionPinToNode

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 123 · prototype

```
bool UK2Node_Select::CanRemoveOptionPinToNode() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012074)

Комментарий исходника

```
Return whether an option pin can be removed to the node
```

<a id="sym-1008917"></a>

## UK2Node_Select::ChangePinType

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 130 · prototype

```
void UK2Node_Select::ChangePinType(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012075)

Комментарий исходника

```
Notification from the editor that the user wants to change the PinType on a selected pin

@param Pin	The pin the user wants to change the type for
```

<a id="sym-1008918"></a>

## UK2Node_Select::CanChangePinType

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 136 · prototype

```
bool UK2Node_Select::CanChangePinType(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012076)

Комментарий исходника

```
Whether the user can change the pintype on a selected pin

@param Pin	The pin in question
```

<a id="sym-1008919"></a>

## UK2Node_Select::SetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 139 · prototype

```
void UK2Node_Select::SetEnum(UEnum * InEnum,bool bForceRegenerate=false)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012071)

Комментарий исходника

```
Bind the options to a named enum
```

<a id="sym-1008920"></a>

## UK2Node_Select::GetIndexPinUnchecked

Source/Editor/BlueprintGraph/Classes/K2Node_Select.h, строка 142 · prototype

```
UEdGraphPin * UK2Node_Select::GetIndexPinUnchecked() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012065)

<a id="sym-1008921"></a>

## UK2Node_Self::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 25 · prototype

```
FText UK2Node_Self::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012093)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008922"></a>

## UK2Node_Self::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 26 · prototype

```
FText UK2Node_Self::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012091)

<a id="sym-1008923"></a>

## UK2Node_Self::GetKeywords

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 27 · prototype

```
FText UK2Node_Self::GetKeywords() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012092)

<a id="sym-1008924"></a>

## UK2Node_Self::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 28 · prototype

```
void UK2Node_Self::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012090)

<a id="sym-1008925"></a>

## UK2Node_Self::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 29 · prototype

```
void UK2Node_Self::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012095)

<a id="sym-1008926"></a>

## UK2Node_Self::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 33 · function

```
bool UK2Node_Self::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1008927"></a>

## UK2Node_Self::DrawNodeAsVariable

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 34 · function

```
bool UK2Node_Self::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1008928"></a>

## UK2Node_Self::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 35 · prototype

```
class:FNodeHandlingFunctor * UK2Node_Self::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012094)

<a id="sym-1008929"></a>

## UK2Node_Self::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 36 · prototype

```
void UK2Node_Self::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012096)

<a id="sym-1008930"></a>

## UK2Node_Self::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_Self.h, строка 37 · prototype

```
FText UK2Node_Self::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012097)

<a id="sym-1008931"></a>

## UK2Node_SetFieldsInStruct::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 34 · prototype

```
void UK2Node_SetFieldsInStruct::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012106)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008932"></a>

## UK2Node_SetFieldsInStruct::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 35 · prototype

```
FText UK2Node_SetFieldsInStruct::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012107)

<a id="sym-1008933"></a>

## UK2Node_SetFieldsInStruct::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 36 · prototype

```
FText UK2Node_SetFieldsInStruct::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012108)

<a id="sym-1008934"></a>

## UK2Node_SetFieldsInStruct::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 37 · prototype

```
FSlateIcon UK2Node_SetFieldsInStruct::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012109)

<a id="sym-1008935"></a>

## UK2Node_SetFieldsInStruct::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 38 · prototype

```
void UK2Node_SetFieldsInStruct::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012110)

<a id="sym-1008936"></a>

## UK2Node_SetFieldsInStruct::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 39 · prototype

```
bool UK2Node_SetFieldsInStruct::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012119)

<a id="sym-1008937"></a>

## UK2Node_SetFieldsInStruct::CanSplitPin

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 40 · prototype

```
bool UK2Node_SetFieldsInStruct::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012120)

<a id="sym-1008938"></a>

## UK2Node_SetFieldsInStruct::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 41 · prototype

```
void UK2Node_SetFieldsInStruct::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012121)

<a id="sym-1008939"></a>

## UK2Node_SetFieldsInStruct::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 45 · function

```
bool UK2Node_SetFieldsInStruct::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1008940"></a>

## UK2Node_SetFieldsInStruct::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 46 · prototype

```
class:FNodeHandlingFunctor * UK2Node_SetFieldsInStruct::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012113)

<a id="sym-1008941"></a>

## UK2Node_SetFieldsInStruct::ConvertDeprecatedNode

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 47 · function

```
void UK2Node_SetFieldsInStruct::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1008942"></a>

## UK2Node_SetFieldsInStruct::ShowCustomPinActions

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 50 · prototype

```
bool UK2Node_SetFieldsInStruct::ShowCustomPinActions(const UEdGraphPin * InGraphPin,bool bIgnorePinsNum)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012114)

<a id="sym-1008943"></a>

## UK2Node_SetFieldsInStruct::RemoveFieldPins

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 58 · prototype

```
void UK2Node_SetFieldsInStruct::RemoveFieldPins(UEdGraphPin * InGraphPin,EPinsToRemove Selection)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012115)

<a id="sym-1008944"></a>

## UK2Node_SetFieldsInStruct::AllPinsAreShown

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 59 · prototype

```
bool UK2Node_SetFieldsInStruct::AllPinsAreShown() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012116)

<a id="sym-1008945"></a>

## UK2Node_SetFieldsInStruct::RestoreAllPins

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 60 · prototype

```
void UK2Node_SetFieldsInStruct::RestoreAllPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012117)

<a id="sym-1008946"></a>

## UK2Node_SetFieldsInStruct::BackTracePinPath

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 63 · prototype

```
void UK2Node_SetFieldsInStruct::BackTracePinPath(UEdGraphPin * OutputPin,TFunctionRef<void (UEdGraphPin *)> Predicate) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012112)

<a id="sym-1008947"></a>

## UK2Node_SetFieldsInStruct::FSetFieldsInStructPinManager::FSetFieldsInStructPinManager

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 68 · function

```
UK2Node_SetFieldsInStruct::FSetFieldsInStructPinManager::FSetFieldsInStructPinManager(const uint8 * InSampleStructMemory,UBlueprint * BP)
```

AST · строки 68–69

```
68 Инициализирует — : FMakeStructPinManager(InSampleStructMemory, BP)
69 Пустое тело функции.
```

<a id="sym-1008948"></a>

## UK2Node_SetFieldsInStruct::FSetFieldsInStructPinManager::GetRecordDefaults

Source/Editor/BlueprintGraph/Classes/K2Node_SetFieldsInStruct.h, строка 71 · prototype

```
void UK2Node_SetFieldsInStruct::FSetFieldsInStructPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012118)

<a id="sym-1008949"></a>

## UK2Node_SetForEach::UK2Node_SetForEach

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 17 · prototype

```
UK2Node_SetForEach::UK2Node_SetForEach()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012122)

<a id="sym-1008950"></a>

## UK2Node_SetForEach::GetSetPin

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 20 · prototype

```
UEdGraphPin * UK2Node_SetForEach::GetSetPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012123)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008951"></a>

## UK2Node_SetForEach::GetBreakPin

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 21 · prototype

```
UEdGraphPin * UK2Node_SetForEach::GetBreakPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012124)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008952"></a>

## UK2Node_SetForEach::GetForEachPin

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 22 · prototype

```
UEdGraphPin * UK2Node_SetForEach::GetForEachPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012125)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008953"></a>

## UK2Node_SetForEach::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 23 · prototype

```
UEdGraphPin * UK2Node_SetForEach::GetValuePin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012126)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008954"></a>

## UK2Node_SetForEach::GetCompletedPin

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 24 · prototype

```
UEdGraphPin * UK2Node_SetForEach::GetCompletedPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012127)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1008955"></a>

## UK2Node_SetForEach::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 27 · function

```
bool UK2Node_SetForEach::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1008956"></a>

## UK2Node_SetForEach::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 28 · prototype

```
void UK2Node_SetForEach::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012128)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1008957"></a>

## UK2Node_SetForEach::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 29 · prototype

```
FText UK2Node_SetForEach::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012129)

<a id="sym-1008958"></a>

## UK2Node_SetForEach::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 30 · prototype

```
void UK2Node_SetForEach::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012130)

<a id="sym-1008959"></a>

## UK2Node_SetForEach::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 34 · prototype

```
void UK2Node_SetForEach::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012131)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1008960"></a>

## UK2Node_SetForEach::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 35 · prototype

```
void UK2Node_SetForEach::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012132)

<a id="sym-1008961"></a>

## UK2Node_SetForEach::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 36 · prototype

```
FText UK2Node_SetForEach::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012133)

<a id="sym-1008962"></a>

## UK2Node_SetForEach::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 37 · prototype

```
FText UK2Node_SetForEach::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012134)

<a id="sym-1008963"></a>

## UK2Node_SetForEach::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 38 · prototype

```
FSlateIcon UK2Node_SetForEach::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012135)

<a id="sym-1008964"></a>

## UK2Node_SetForEach::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 39 · prototype

```
void UK2Node_SetForEach::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012136)

<a id="sym-1008965"></a>

## UK2Node_SetForEach::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 40 · function

```
bool UK2Node_SetForEach::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1008966"></a>

## UK2Node_SetForEach::PostEditChangeProperty

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 44 · prototype

```
void UK2Node_SetForEach::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012137)

Комментарий исходника

```
UObject interface
```

<a id="sym-1008967"></a>

## UK2Node_SetForEach::CheckForErrors

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 56 · prototype

```
bool UK2Node_SetForEach::CheckForErrors(const FKismetCompilerContext & CompilerContext)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012138)

Комментарий исходника

```
Determine if there is any configuration options that shouldn't be allowed
```

<a id="sym-1008968"></a>

## UK2Node_SetForEach::RefreshWildcardPins

Source/Editor/BlueprintGraph/Classes/K2Node_SetForEach.h, строка 59 · prototype

```
void UK2Node_SetForEach::RefreshWildcardPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012139)

Комментарий исходника

```
Updates the wildcard pins based on current links
```

<a id="sym-1008969"></a>

## UK2Node_SetVariableOnPersistentFrame::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_SetVariableOnPersistentFrame.h, строка 27 · prototype

```
void UK2Node_SetVariableOnPersistentFrame::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012143)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1008970"></a>

## UK2Node_SetVariableOnPersistentFrame::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_SetVariableOnPersistentFrame.h, строка 31 · function

```
bool UK2Node_SetVariableOnPersistentFrame::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1008971"></a>

## UK2Node_SetVariableOnPersistentFrame::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_SetVariableOnPersistentFrame.h, строка 32 · prototype

```
class:FNodeHandlingFunctor * UK2Node_SetVariableOnPersistentFrame::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012144)

<a id="sym-1008972"></a>

## UK2Node_SpawnActor::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 34 · prototype

```
void UK2Node_SpawnActor::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012146)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008973"></a>

## UK2Node_SpawnActor::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 35 · prototype

```
FLinearColor UK2Node_SpawnActor::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012158)

<a id="sym-1008974"></a>

## UK2Node_SpawnActor::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 36 · prototype

```
FText UK2Node_SpawnActor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012159)

<a id="sym-1008975"></a>

## UK2Node_SpawnActor::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 37 · prototype

```
void UK2Node_SpawnActor::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012151)

<a id="sym-1008976"></a>

## UK2Node_SpawnActor::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 38 · prototype

```
FText UK2Node_SpawnActor::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012152)

<a id="sym-1008977"></a>

## UK2Node_SpawnActor::IsDeprecated

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 39 · prototype

```
bool UK2Node_SpawnActor::IsDeprecated() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012165)

<a id="sym-1008978"></a>

## UK2Node_SpawnActor::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 40 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_SpawnActor::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012166)

<a id="sym-1008979"></a>

## UK2Node_SpawnActor::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 41 · prototype

```
FSlateIcon UK2Node_SpawnActor::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012167)

<a id="sym-1008980"></a>

## UK2Node_SpawnActor::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 42 · prototype

```
bool UK2Node_SpawnActor::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012160)

<a id="sym-1008981"></a>

## UK2Node_SpawnActor::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 43 · prototype

```
bool UK2Node_SpawnActor::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012163)

<a id="sym-1008982"></a>

## UK2Node_SpawnActor::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 47 · function

```
bool UK2Node_SpawnActor::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1008983"></a>

## UK2Node_SpawnActor::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 48 · prototype

```
void UK2Node_SpawnActor::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012149)

<a id="sym-1008984"></a>

## UK2Node_SpawnActor::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 49 · prototype

```
class:FNodeHandlingFunctor * UK2Node_SpawnActor::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012161)

<a id="sym-1008985"></a>

## UK2Node_SpawnActor::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 50 · prototype

```
void UK2Node_SpawnActor::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012162)

<a id="sym-1008986"></a>

## UK2Node_SpawnActor::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 51 · prototype

```
void UK2Node_SpawnActor::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012164)

<a id="sym-1008987"></a>

## UK2Node_SpawnActor::CreatePinsForClass

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 56 · prototype

```
void UK2Node_SpawnActor::CreatePinsForClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012147)

Комментарий исходника

```
Create new pins to show properties on archetype
```

<a id="sym-1008988"></a>

## UK2Node_SpawnActor::IsSpawnVarPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 58 · prototype

```
bool UK2Node_SpawnActor::IsSpawnVarPin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012150)

Комментарий исходника

```
See if this is a spawn variable pin, or a 'default' pin
```

<a id="sym-1008989"></a>

## UK2Node_SpawnActor::GetBlueprintPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 61 · prototype

```
UEdGraphPin * UK2Node_SpawnActor::GetBlueprintPin(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012153)

Комментарий исходника

```
Get the blueprint input pin
```

<a id="sym-1008990"></a>

## UK2Node_SpawnActor::GetWorldContextPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 63 · prototype

```
UEdGraphPin * UK2Node_SpawnActor::GetWorldContextPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012156)

Комментарий исходника

```
Get the world context input pin, can return NULL
```

<a id="sym-1008991"></a>

## UK2Node_SpawnActor::GetSpawnTransformPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 65 · prototype

```
UEdGraphPin * UK2Node_SpawnActor::GetSpawnTransformPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012154)

Комментарий исходника

```
Get the spawn transform input pin
```

<a id="sym-1008992"></a>

## UK2Node_SpawnActor::GetNoCollisionFailPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 67 · prototype

```
UEdGraphPin * UK2Node_SpawnActor::GetNoCollisionFailPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012155)

Комментарий исходника

```
Get the no collision fail input pin
```

<a id="sym-1008993"></a>

## UK2Node_SpawnActor::GetResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 69 · prototype

```
UEdGraphPin * UK2Node_SpawnActor::GetResultPin() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012157)

Комментарий исходника

```
Get the result output pin
```

<a id="sym-1008994"></a>

## UK2Node_SpawnActor::GetClassToSpawn

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActor.h, строка 73 · prototype

```
UClass * UK2Node_SpawnActor::GetClassToSpawn(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012148)

Комментарий исходника

```
Get the class that we are going to spawn
```

<a id="sym-1008995"></a>

## UK2Node_SpawnActorFromClass::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 38 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012170)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1008996"></a>

## UK2Node_SpawnActorFromClass::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 39 · prototype

```
UE_API FText UK2Node_SpawnActorFromClass::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012183)

<a id="sym-1008997"></a>

## UK2Node_SpawnActorFromClass::GetPinHoverText

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 40 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012176)

<a id="sym-1008998"></a>

## UK2Node_SpawnActorFromClass::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 41 · prototype

```
UE_API void UK2Node_SpawnActorFromClass::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012191)

<a id="sym-1008999"></a>

## UK2Node_SpawnActorFromClass::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 42 · prototype

```
UE_API FSlateIcon UK2Node_SpawnActorFromClass::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012177)

<a id="sym-1009000"></a>

## UK2Node_SpawnActorFromClass::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_SpawnActorFromClass.h, строка 43 · prototype

```
UE_API bool UK2Node_SpawnActorFromClass::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012184)

