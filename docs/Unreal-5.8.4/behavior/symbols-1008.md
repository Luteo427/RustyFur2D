# Записи 1007001–1008000

[По модулям](README.md) · [Предыдущий том](symbols-1007.md) · [Следующий том](symbols-1009.md)

<a id="sym-1007001"></a>

## UEdGraphSchema_K2::DuplicateGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 602 · prototype

```
UE_API UEdGraph * UEdGraphSchema_K2::DuplicateGraph(UEdGraph * GraphToDuplicate) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010204)

<a id="sym-1007002"></a>

## UEdGraphSchema_K2::CreateSubstituteNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 603 · prototype

```
UE_API UEdGraphNode * UEdGraphSchema_K2::CreateSubstituteNode(UEdGraphNode * Node,const UEdGraph * Graph,FObjectInstancingGraph * InstanceGraph,TSet<FName> & InOutExtraNames) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010200)

<a id="sym-1007003"></a>

## UEdGraphSchema_K2::GetNodeSelectionCount

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 604 · prototype

```
UE_API int32 UEdGraphSchema_K2::GetNodeSelectionCount(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010201)

<a id="sym-1007004"></a>

## UEdGraphSchema_K2::GetCreateCommentAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 605 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> UEdGraphSchema_K2::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010202)

<a id="sym-1007005"></a>

## UEdGraphSchema_K2::FadeNodeWhenDraggingOffPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 606 · prototype

```
UE_API bool UEdGraphSchema_K2::FadeNodeWhenDraggingOffPin(const UEdGraphNode * Node,const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010189)

<a id="sym-1007006"></a>

## UEdGraphSchema_K2::BackwardCompatibilityNodeConversion

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 607 · prototype

```
UE_API void UEdGraphSchema_K2::BackwardCompatibilityNodeConversion(UEdGraph * Graph,bool bOnlySafeChanges) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010199)

<a id="sym-1007007"></a>

## UEdGraphSchema_K2::ShouldAlwaysPurgeOnModification

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 608 · function

```
bool UEdGraphSchema_K2::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 608–608

```
608 Возвращает false
```

<a id="sym-1007008"></a>

## UEdGraphSchema_K2::SplitPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 609 · prototype

```
UE_API void UEdGraphSchema_K2::SplitPin(UEdGraphPin * Pin,bool bNotify=true) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010211)

<a id="sym-1007009"></a>

## UEdGraphSchema_K2::RecombinePin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 610 · prototype

```
UE_API void UEdGraphSchema_K2::RecombinePin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010212)

<a id="sym-1007010"></a>

## UEdGraphSchema_K2::OnPinConnectionDoubleCicked

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 611 · prototype

```
UE_API void UEdGraphSchema_K2::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010213)

<a id="sym-1007011"></a>

## UEdGraphSchema_K2::DropPinOnNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 612 · prototype

```
UE_API UEdGraphPin * UEdGraphSchema_K2::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010219)

<a id="sym-1007012"></a>

## UEdGraphSchema_K2::SupportsDropPinOnNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 613 · prototype

```
UE_API bool UEdGraphSchema_K2::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010221)

<a id="sym-1007013"></a>

## UEdGraphSchema_K2::IsCacheVisualizationOutOfDate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 614 · prototype

```
UE_API bool UEdGraphSchema_K2::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010222)

<a id="sym-1007014"></a>

## UEdGraphSchema_K2::GetCurrentVisualizationCacheID

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 615 · prototype

```
UE_API int32 UEdGraphSchema_K2::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010223)

<a id="sym-1007015"></a>

## UEdGraphSchema_K2::ForceVisualizationCacheClear

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 616 · prototype

```
UE_API void UEdGraphSchema_K2::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010224)

<a id="sym-1007016"></a>

## UEdGraphSchema_K2::SafeDeleteNodeFromGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 617 · prototype

```
UE_API bool UEdGraphSchema_K2::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * NodeToDelete) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010225)

<a id="sym-1007017"></a>

## UEdGraphSchema_K2::CanVariableBeDropped

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 618 · function

```
bool UEdGraphSchema_K2::CanVariableBeDropped(UEdGraph * InGraph,FProperty * InVariableToDrop) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 618–618

```
618 Возвращает true
```

<a id="sym-1007018"></a>

## UEdGraphSchema_K2::CanShowDataTooltipForPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 619 · prototype

```
UE_API bool UEdGraphSchema_K2::CanShowDataTooltipForPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010177)

<a id="sym-1007019"></a>

## UEdGraphSchema_K2::GetActionFilteredWeight

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 622 · prototype

```
UE_API float UEdGraphSchema_K2::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010229)

<a id="sym-1007020"></a>

## UEdGraphSchema_K2::GetActionFilteredWeight

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 625 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API float UEdGraphSchema_K2::GetActionFilteredWeight(const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010231)

<a id="sym-1007021"></a>

## UEdGraphSchema_K2::GetSearchWeightModifiers

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 627 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS FGraphSchemaSearchWeightModifiers UEdGraphSchema_K2::GetSearchWeightModifiers() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010227)

<a id="sym-1007022"></a>

## UEdGraphSchema_K2::DoesSupportCollapsedNodes

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 637 · function

```
bool UEdGraphSchema_K2::DoesSupportCollapsedNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 637–637

```
637 Возвращает true
```

<a id="sym-1007023"></a>

## UEdGraphSchema_K2::DoesSupportEventDispatcher

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 645 · function

```
bool UEdGraphSchema_K2::DoesSupportEventDispatcher() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 645–645

```
645 Возвращает true
```

<a id="sym-1007024"></a>

## UEdGraphSchema_K2::ConfigureVarNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 655 · prototype

```
UE_API void UEdGraphSchema_K2::ConfigureVarNode(class UK2Node_Variable * InVarNode,FName InVariableName,UStruct * InVariableSource,UBlueprint * InTargetBlueprint)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010214)

Комментарий исходника

```
Configure the supplied variable node based on the supplied info

@param	InVarNode			The variable node to be configured
@param	InVariableName		The name of the current variable
@param	InVaraiableSource	The source of the variable
@param	InTargetBlueprint	The blueprint this node will be used on
```

<a id="sym-1007025"></a>

## UEdGraphSchema_K2::SpawnVariableGetNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 666 · prototype

```
UE_API class UK2Node_VariableGet * UEdGraphSchema_K2::SpawnVariableGetNode(const FVector2D GraphPosition,class UEdGraph * ParentGraph,FName VariableName,UStruct * Source) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010215)

Комментарий исходника

```
Creates a new variable getter node and adds it to ParentGraph

@param	GraphPosition		The location of the new node inside the graph
@param	ParentGraph			The graph to spawn the new node in
@param	VariableName		The name of the variable
@param	Source				The source of the variable
@return	A pointer to the newly spawned node
```

<a id="sym-1007026"></a>

## UEdGraphSchema_K2::SpawnVariableSetNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 677 · prototype

```
UE_API class UK2Node_VariableSet * UEdGraphSchema_K2::SpawnVariableSetNode(const FVector2D GraphPosition,class UEdGraph * ParentGraph,FName VariableName,UStruct * Source) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010217)

Комментарий исходника

```
Creates a new variable setter node and adds it to ParentGraph

@param	GraphPosition		The location of the new node inside the graph
@param	ParentGraph			The graph to spawn the new node in
@param	VariableName		The name of the variable
@param	Source				The source of the variable
@return	A pointer to the newly spawned node
```

<a id="sym-1007027"></a>

## UEdGraphSchema_K2::PinHasSplittableStructType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 680 · prototype

```
UE_API bool UEdGraphSchema_K2::PinHasSplittableStructType(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010040)

Комментарий исходника

```
Returns whether the supplied Pin is a splittable struct
```

<a id="sym-1007028"></a>

## UEdGraphSchema_K2::PinDefaultValueIsEditable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 683 · prototype

```
UE_API bool UEdGraphSchema_K2::PinDefaultValueIsEditable(const UEdGraphPin & InGraphPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010041)

Комментарий исходника

```
Returns true if the pin has a value field that can be edited inline
```

<a id="sym-1007029"></a>

## UEdGraphSchema_K2::PinHasCustomDefaultFormat

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 686 · prototype

```
UE_API bool UEdGraphSchema_K2::PinHasCustomDefaultFormat(const UEdGraphPin & InGraphPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010042)

Комментарий исходника

```
Returns true if the pin has a custom default string format and it is not safe to use ExportText
```

<a id="sym-1007030"></a>

## UEdGraphSchema_K2::FCreateSplitPinNodeParams::FCreateSplitPinNodeParams

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 690 · function

```
UEdGraphSchema_K2::FCreateSplitPinNodeParams::FCreateSplitPinNodeParams(const bool bInTransient)
```

AST · строки 690–694

```
691 Инициализирует — : CompilerContext(nullptr) , SourceGraph(nullptr) , bTransient(bInTransient)
694 Пустое тело функции.
```

<a id="sym-1007031"></a>

## UEdGraphSchema_K2::FCreateSplitPinNodeParams::FCreateSplitPinNodeParams

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 696 · function

```
UEdGraphSchema_K2::FCreateSplitPinNodeParams::FCreateSplitPinNodeParams(class FKismetCompilerContext * InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 696–700

```
697 Инициализирует — : CompilerContext(InCompilerContext) , SourceGraph(InSourceGraph) , bTransient(false)
700 Пустое тело функции.
```

<a id="sym-1007032"></a>

## UEdGraphSchema_K2::CreateSplitPinNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 709 · prototype

```
UE_API UK2Node * UEdGraphSchema_K2::CreateSplitPinNode(UEdGraphPin * Pin,const FCreateSplitPinNodeParams & Params) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010210)

Комментарий исходника

```
Helper function to create the expansion node.  
If the CompilerContext is specified this will be created as an intermediate node
```

<a id="sym-1007033"></a>

## UEdGraphSchema_K2::GetPinDefaultValuesFromString

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 712 · prototype

```
UE_API void UEdGraphSchema_K2::GetPinDefaultValuesFromString(const FEdGraphPinType & PinType,UObject * OwningObject,const FString & NewValue,FString & UseDefaultValue,TObjectPtr<UObject> & UseDefaultObject,FText & UseDefaultText,bool bPreserveTextIdentity=true) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010130)

Комментарий исходника

```
Reads in a FString and gets the values of the pin defaults for that type. This can be passed to DefaultValueSimpleValidation to validate. OwningObject can be null
```

<a id="sym-1007034"></a>

## UEdGraphSchema_K2::DefaultValueSimpleValidation

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 715 · prototype

```
UE_API bool UEdGraphSchema_K2::DefaultValueSimpleValidation(const FEdGraphPinType & PinType,const FName PinName,const FString & NewDefaultValue,TObjectPtr<UObject> NewDefaultObject,const FText & InText,FString * OutMsg=nullptr) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010118)

Комментарий исходника

```
Do validation, that doesn't require a knowledge about actual pin
```

<a id="sym-1007035"></a>

## UEdGraphSchema_K2::IsAutoCreateRefTerm

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 718 · prototype

```
UE_API bool UEdGraphSchema_K2::IsAutoCreateRefTerm(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010135)

Комментарий исходника

```
Returns true if the owning node is a function with AutoCreateRefTerm meta data
```

<a id="sym-1007036"></a>

## UEdGraphSchema_K2::ClassHasBlueprintAccessibleMembers

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 721 · prototype

```
UE_API bool UEdGraphSchema_K2::ClassHasBlueprintAccessibleMembers(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010031)

Комментарий исходника

```
See if a class has any members that are accessible by a blueprint
```

<a id="sym-1007037"></a>

## UEdGraphSchema_K2::IsConstructionScript

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 729 · prototype

```
UE_API bool UEdGraphSchema_K2::IsConstructionScript(const UEdGraph * TestEdGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010180)

Комментарий исходника

```
Checks to see if the specified graph is a construction script

@param	TestEdGraph		Graph to test
@return	true if this is a construction script
```

<a id="sym-1007038"></a>

## UEdGraphSchema_K2::IsCompositeGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 737 · prototype

```
UE_API bool UEdGraphSchema_K2::IsCompositeGraph(const UEdGraph * TestEdGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010181)

Комментарий исходника

```
Checks to see if the specified graph is a composite graph

@param	TestEdGraph		Graph to test
@return	true if this is a composite graph
```

<a id="sym-1007039"></a>

## UEdGraphSchema_K2::IsConstFunctionGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 746 · prototype

```
UE_API bool UEdGraphSchema_K2::IsConstFunctionGraph(const UEdGraph * TestEdGraph,bool * bOutIsEnforcingConstCorrectness=nullptr) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010182)

Комментарий исходника

```
Checks to see if the specified graph is a const function graph

@param	TestEdGraph		Graph to test
@param	bOutIsEnforcingConstCorrectness (Optional) Whether or not this graph is enforcing const correctness during compilation
@return	true if this is a const function graph
```

<a id="sym-1007040"></a>

## UEdGraphSchema_K2::IsStaticFunctionGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 754 · prototype

```
UE_API bool UEdGraphSchema_K2::IsStaticFunctionGraph(const UEdGraph * TestEdGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010183)

Комментарий исходника

```
Checks to see if the specified graph is a static function graph

@param	TestEdGraph		Graph to test
@return	true if this is a const function graph
```

<a id="sym-1007041"></a>

## UEdGraphSchema_K2::IsExecPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 762 · function

```
bool UEdGraphSchema_K2::IsExecPin(const UEdGraphPin & Pin)
```

Результат определяет оператор == для левого операнда Pin.PinType.PinCategory и правого операнда PC_Exec.

AST · строки 762–765

```
764 Возвращает Pin.PinType.PinCategory == PC_Exec
```

<a id="sym-1007042"></a>

## UEdGraphSchema_K2::IsSelfPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 773 · prototype

```
UE_API bool UEdGraphSchema_K2::IsSelfPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010176)

Комментарий исходника

```
Checks to see if a pin is a Self pin (indicating the calling context for the node)

@param	Pin	The pin to check.
@return	true if it is a Self pin.
```

<a id="sym-1007043"></a>

## UEdGraphSchema_K2::IsMetaPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 781 · function

```
bool UEdGraphSchema_K2::IsMetaPin(const UEdGraphPin & Pin) const
```

AST · строки 781–784

```
783 Возвращает IsExecPin(Pin) || IsSelfPin(Pin)
```

<a id="sym-1007044"></a>

## UEdGraphSchema_K2::IsDelegateCategory

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 787 · prototype

```
UE_API bool UEdGraphSchema_K2::IsDelegateCategory(const FName Category) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010178)

Комментарий исходника

```
Is given string a delegate category name ?
```

<a id="sym-1007045"></a>

## UEdGraphSchema_K2::IsIndexWildcardCompatible

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 790 · function

```
bool UEdGraphSchema_K2::IsIndexWildcardCompatible(const FEdGraphPinType & PinType) const
```

AST · строки 790–799

```
792 Возвращает (!PinType.IsContainer()) && ( PinType.PinCategory == PC_Boolean || PinType.PinCategory == PC_Int || PinType.PinCategory == PC_Byte || (PinType.PinCategory == PC_Wildcard && PinType.PinSubCategory == PSC_Index) )
```

<a id="sym-1007046"></a>

## UEdGraphSchema_K2::FindExecutionPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 809 · function

```
UEdGraphPin * UEdGraphSchema_K2::FindExecutionPin(const UEdGraphNode & Node,EEdGraphPinDirection PinDirection) const
```

AST · строки 809–822

```
811 Цикл — for (int32 PinIndex = 0; PinIndex < Node.Pins.Num(); ++PinIndex)
813   Объявляет — UEdGraphPin* Pin = Node.Pins[PinIndex];
815   Если ((Pin->Direction == PinDirection) && IsExecPin(*Pin))
817     Возвращает Pin
821 Возвращает NULL
```

<a id="sym-1007047"></a>

## UEdGraphSchema_K2::FindSelfPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 832 · function

```
UEdGraphPin * UEdGraphSchema_K2::FindSelfPin(const UEdGraphNode & Node,EEdGraphPinDirection PinDirection) const
```

AST · строки 832–845

```
834 Цикл — for (int32 PinIndex = 0; PinIndex < Node.Pins.Num(); ++PinIndex)
836   Объявляет — UEdGraphPin* Pin = Node.Pins[PinIndex];
838   Если ((Pin->Direction == PinDirection) && IsSelfPin(*Pin))
840     Возвращает Pin
844 Возвращает NULL
```

<a id="sym-1007048"></a>

## UEdGraphSchema_K2::CanPromotePinToVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 848 · prototype

```
UE_API bool UEdGraphSchema_K2::CanPromotePinToVariable(const UEdGraphPin & Pin,bool bInToMemberVariable) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010172)

Комментарий исходника

```
Can Pin be promoted to a variable?
```

<a id="sym-1007049"></a>

## UEdGraphSchema_K2::CanSplitStructPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 851 · prototype

```
UE_API bool UEdGraphSchema_K2::CanSplitStructPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010173)

Комментарий исходника

```
Can Pin be split in to its component elements
```

<a id="sym-1007050"></a>

## UEdGraphSchema_K2::CanRecombineStructPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 854 · prototype

```
UE_API bool UEdGraphSchema_K2::CanRecombineStructPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010174)

Комментарий исходника

```
Can Pin be recombined back to its original form
```

<a id="sym-1007051"></a>

## UEdGraphSchema_K2::GetPropertyCategoryInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 861 · prototype

```
UE_API bool UEdGraphSchema_K2::GetPropertyCategoryInfo(const FProperty * TestProperty,FName & OutCategory,FName & OutSubCategory,UObject * & OutSubCategoryObject,bool & bOutIsWeakPointer)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010101)

Комментарий исходника

```
Helper function for filling out Category, SubCategory, and SubCategoryObject based on a FProperty 

@return	true on success, false if the property is unsupported or invalid.
```

<a id="sym-1007052"></a>

## UEdGraphSchema_K2::ConvertPropertyToPinType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 871 · prototype

```
UE_API bool UEdGraphSchema_K2::ConvertPropertyToPinType(const FProperty * Property,FEdGraphPinType & TypeOut) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010102)

Комментарий исходника

```
Convert the type of a FProperty to the corresponding pin type.

@param		Property	The property to convert.
@param [out]	TypeOut		The resulting pin type.

@return	true on success, false if the property is unsupported or invalid.
```

<a id="sym-1007053"></a>

## UEdGraphSchema_K2::HasWildcardParams

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 874 · prototype

```
UE_API bool UEdGraphSchema_K2::HasWildcardParams(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010103)

Комментарий исходника

```
Returns true if the function has wildcard parameters, e.g. uses runtime type information that may require safe failure handling
```

<a id="sym-1007054"></a>

## UEdGraphSchema_K2::IsWildcardProperty

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 877 · prototype

```
UE_API bool UEdGraphSchema_K2::IsWildcardProperty(const FProperty * ParamProperty)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010104)

Комментарий исходника

```
Determines if the specified param property is intended to be used as a wildcard (for custom thunk functions, like in our array library, etc.)
```

<a id="sym-1007055"></a>

## UEdGraphSchema_K2::GetCallableParentFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 894 · prototype

```
UE_API UFunction * UEdGraphSchema_K2::GetCallableParentFunction(UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010016)

Комментарий исходника

```
Finds the parent function for the specified function, if any

@param	Function			The function to find a parent function for
@return	The UFunction parentfunction, if any.
```

<a id="sym-1007056"></a>

## UEdGraphSchema_K2::IsActorValidForLevelScriptRefs

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 897 · prototype

```
UE_API bool UEdGraphSchema_K2::IsActorValidForLevelScriptRefs(const AActor * TestActor,const UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010027)

Комментарий исходника

```
Whether or not the specified actor is a valid target for bound events and literal references (in the right level, not a builder brush, etc
```

<a id="sym-1007057"></a>

## UEdGraphSchema_K2::AddSelectedReplaceableNodes

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 905 · prototype

```
UE_API void UEdGraphSchema_K2::AddSelectedReplaceableNodes(FToolMenuSection & Section,UBlueprint * Blueprint,const UEdGraphNode * InGraphNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010029)

Комментарий исходника

```
Generate a list of replaceable nodes for context menu based on the editor's current selection 

@param	Reference to graph node
@param	Reference to context menu builder
```

<a id="sym-1007058"></a>

## UEdGraphSchema_K2::ReplaceSelectedNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 913 · prototype

```
UE_API void UEdGraphSchema_K2::ReplaceSelectedNode(UEdGraphNode * SourceNode,AActor * TargetActor)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010028)

Комментарий исходника

```
Function to replace current graph node reference object with a new object

@param Reference to graph node
@param Reference to new reference object
```

<a id="sym-1007059"></a>

## UEdGraphSchema_K2::FunctionCanBePlacedAsEvent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 916 · prototype

```
UE_API bool UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010020)

Комментарий исходника

```
Returns whether a function is marked 'override' and doesn't have any out parameters
```

<a id="sym-1007060"></a>

## UEdGraphSchema_K2::FunctionCanBeUsedInDelegate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 919 · prototype

```
UE_API bool UEdGraphSchema_K2::FunctionCanBeUsedInDelegate(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010021)

Комментарий исходника

```
Can this function be called by kismet delegate
```

<a id="sym-1007061"></a>

## UEdGraphSchema_K2::CanUserKismetCallFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 922 · prototype

```
UE_API bool UEdGraphSchema_K2::CanUserKismetCallFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010017)

Комментарий исходника

```
Can this function be called by kismet code
```

<a id="sym-1007062"></a>

## UEdGraphSchema_K2::HasFunctionAnyOutputParameter

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 925 · prototype

```
UE_API bool UEdGraphSchema_K2::HasFunctionAnyOutputParameter(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010019)

Комментарий исходника

```
Returns if function has output parameter(s)
```

<a id="sym-1007063"></a>

## UEdGraphSchema_K2::CanUserKismetAccessVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 935 · prototype

```
UE_API bool UEdGraphSchema_K2::CanUserKismetAccessVariable(const FProperty * Property,const UClass * InClass,EDelegateFilterMode FilterMode)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010030)

Комментарий исходника

```
Can this variable be accessed by kismet code
```

<a id="sym-1007064"></a>

## UEdGraphSchema_K2::CanKismetOverrideFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 938 · prototype

```
UE_API bool UEdGraphSchema_K2::CanKismetOverrideFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010018)

Комментарий исходника

```
Can this function be overridden by kismet (either placed as event or new function graph created)
```

<a id="sym-1007065"></a>

## UEdGraphSchema_K2::GetFriendlySignatureName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 941 · prototype

```
UE_API FText UEdGraphSchema_K2::GetFriendlySignatureName(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010022)

Комментарий исходника

```
returns friendly signature name if possible or Removes any mangling to get the unmangled signature name of the function
```

<a id="sym-1007066"></a>

## UEdGraphSchema_K2::IsAllowableBlueprintVariableType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 944 · prototype

```
UE_API bool UEdGraphSchema_K2::IsAllowableBlueprintVariableType(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010032)

Комментарий исходника

```
Returns true if this enum is safe to be used as a variable in blueprints
```

<a id="sym-1007067"></a>

## UEdGraphSchema_K2::IsAllowableBlueprintVariableType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 951 · prototype

```
UE_API bool UEdGraphSchema_K2::IsAllowableBlueprintVariableType(const UClass * InClass,bool bAssumeBlueprintType=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010033)

Комментарий исходника

```
Returns true if this class is safe to be used as a variable in blueprints

@param	bImpliedBlueprintType	If true, the class is implied to be a blueprint type and will be allowed unless it is specifically forbidden
```

<a id="sym-1007068"></a>

## UEdGraphSchema_K2::IsAllowableBlueprintVariableType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 958 · prototype

```
UE_API bool UEdGraphSchema_K2::IsAllowableBlueprintVariableType(const UScriptStruct * InStruct,bool bForInternalUse=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010034)

Комментарий исходника

```
Returns true if this struct is safe to to be used as a variable in blueprints

@param	bForInternalUse			If true, the struct is for internal usage so BlueprintInternalUseOnly is allowed
```

<a id="sym-1007069"></a>

## UEdGraphSchema_K2::IsPropertyExposedOnSpawn

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 960 · prototype

```
UE_API bool UEdGraphSchema_K2::IsPropertyExposedOnSpawn(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010037)

<a id="sym-1007070"></a>

## UEdGraphSchema_K2::IsPropertyDeprecated

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 963 · prototype

```
UE_API bool UEdGraphSchema_K2::IsPropertyDeprecated(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010038)

Комментарий исходника

```
returns whether the property is deprecated.
```

<a id="sym-1007071"></a>

## UEdGraphSchema_K2::GetAutoEmitTermParameters

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 971 · prototype

```
UE_API void UEdGraphSchema_K2::GetAutoEmitTermParameters(const UFunction * Function,TArray<FString> & AutoEmitParameterNames)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010023)

Комментарий исходника

```
Returns a list of parameters for the function that are specified as automatically emitting terms for unconnected ref parameters in the compiler (MD_AutoCreateRefTerm)

@param	Function				The function to check for auto-emitted ref terms on
@param	AutoEmitParameterNames	(out) Returns an array of param names that should be auto-emitted if nothing is connected
```

<a id="sym-1007072"></a>

## UEdGraphSchema_K2::FunctionHasParamOfType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 983 · prototype

```
UE_API bool UEdGraphSchema_K2::FunctionHasParamOfType(const UFunction * InFunction,UEdGraph const * InGraph,const FEdGraphPinType & DesiredPinType,bool bWantOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010024)

Комментарий исходника

```
Determine if a function has a parameter of a specific type.

@param	InFunction	  	The function to search.
@param	InGraph			The graph that you're looking to call the function from (some functions hide different pins depending on the graph they're in)
@param	DesiredPinType	The type that at least one function parameter needs to be.
@param	bWantOutput   	The direction that the parameter needs to be.

@return	true if at least one parameter is of the correct type and direction.
```

<a id="sym-1007073"></a>

## UEdGraphSchema_K2::AddExtraFunctionFlags

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 991 · prototype

```
UE_API void UEdGraphSchema_K2::AddExtraFunctionFlags(const UEdGraph * CurrentGraph,int32 ExtraFlags) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010025)

Комментарий исходника

```
Add the specified flags to the function entry node of the graph, to make sure they get compiled in to the generated function

@param	CurrentGraph	The graph of the function to modify the flags for
@param	ExtraFlags		The flags to add to the function entry node
```

<a id="sym-1007074"></a>

## UEdGraphSchema_K2::MarkFunctionEntryAsEditable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 999 · prototype

```
UE_API void UEdGraphSchema_K2::MarkFunctionEntryAsEditable(const UEdGraph * CurrentGraph,bool bNewEditable) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010026)

Комментарий исходника

```
Marks the function entry of a graph as editable via function editor or not-editable

@param	CurrentGraph	The graph of the function to modify the entry node for
@param	bNewEditable	Whether or not the function entry for the graph should be editable via the function editor
```

<a id="sym-1007075"></a>

## UEdGraphSchema_K2::CreateMacroGraphTerminators

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1007 · prototype

```
UE_API void UEdGraphSchema_K2::CreateMacroGraphTerminators(UEdGraph & Graph,UClass * Class) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010097)

Комментарий исходника

```
Populate new macro graph with entry and possibly return node

@param	Graph			Graph to add the function terminators to
@param	ContextClass	If specified, the graph terminators will use this class to search for context for signatures (i.e. interface functions)
```

<a id="sym-1007076"></a>

## UEdGraphSchema_K2::CreateFunctionGraphTerminators

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1015 · prototype

```
UE_API void UEdGraphSchema_K2::CreateFunctionGraphTerminators(UEdGraph & Graph,UClass * Class) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010099)

Комментарий исходника

```
Populate new function graph with entry and possibly return node

@param	Graph			Graph to add the function terminators to
@param	ContextClass	If specified, the graph terminators will use this class to search for context for signatures (i.e. interface functions)
```

<a id="sym-1007077"></a>

## UEdGraphSchema_K2::CreateFunctionGraphTerminators

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1023 · prototype

```
UE_API void UEdGraphSchema_K2::CreateFunctionGraphTerminators(UEdGraph & Graph,const UFunction * FunctionSignature) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010100)

Комментарий исходника

```
Populate new function graph with entry and possibly return node

@param	Graph			Graph to add the function terminators to
@param	FunctionSignature	The function signature to mimic when creating the inputs and outputs for the function.
```

<a id="sym-1007078"></a>

## UEdGraphSchema_K2::TypeToText

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1032 · prototype

```
UE_API FText UEdGraphSchema_K2::TypeToText(const FProperty * const Property)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010105)

Комментарий исходника

```
Converts the type of a property into a fully qualified string (e.g., object'ObjectName').

@param	Property	The property to convert into a string.

@return	The converted type string.
```

<a id="sym-1007079"></a>

## UEdGraphSchema_K2::TerminalTypeToText

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1045 · prototype

```
UE_API FText UEdGraphSchema_K2::TerminalTypeToText(const FName Category,const FName SubCategory,UObject * SubCategoryObject,bool bIsWeakPtr)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010108)

Комментарий исходника

```
Converts a terminal type into a fully qualified FText (e.g., object'ObjectName').
Primarily used as a helper when converting containers to TypeToText.

@param	Category					The category to convert into a FText.
@param	SubCategory					The subcategory to convert into FText
@param	SubCategoryObject			The SubcategoryObject to convert into FText
@param	bIsWeakPtr					Whether the type is a WeakPtr

@return	The converted type text.
```

<a id="sym-1007080"></a>

## UEdGraphSchema_K2::TypeToText

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1054 · prototype

```
UE_API FText UEdGraphSchema_K2::TypeToText(const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010109)

Комментарий исходника

```
Converts a pin type into a fully qualified FText (e.g., object'ObjectName').

@param	Type	The type to convert into a FText.

@return	The converted type text.
```

<a id="sym-1007081"></a>

## UEdGraphSchema_K2::GetCategoryText

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1064 · prototype

```
UE_API FText UEdGraphSchema_K2::GetCategoryText(const FName Category,const bool bForMenu=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010106)

Комментарий исходника

```
Returns the FText to use for a given schema category

@param	Category	The category to convert into a FText.
@param	bForMenu	Indicates if this is for display in tooltips or menu

@return	The text to display for the category.
```

<a id="sym-1007082"></a>

## UEdGraphSchema_K2::GetCategoryText

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1075 · prototype

```
UE_API FText UEdGraphSchema_K2::GetCategoryText(FName Category,FName SubCategory,bool bForMenu=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010107)

Комментарий исходника

```
Returns the FText to use for a given schema category and subcategory

@param	Category	The category to convert into a FText.
@param	SubCategory	The subcategory to convert into a FText.
@param	bForMenu	Indicates if this is for display in tooltips or menu

@return	The text to display for the category.
```

<a id="sym-1007083"></a>

## UEdGraphSchema_K2::GetVariableTypeTree

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1083 · prototype

```
UE_API void UEdGraphSchema_K2::GetVariableTypeTree(TArray<TSharedPtr<FPinTypeTreeInfo>> & TypeTree,ETypeTreeFilter TypeTreeFilter=ETypeTreeFilter::None) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010110)

Комментарий исходника

```
Get the type tree for all of the property types valid for this schema

@param	TypeTree		The array that will contain the type tree hierarchy for this schema upon returning
@param	TypeTreeFilter	ETypeTreeFilter flags that determine how the TypeTree is populated.
```

<a id="sym-1007084"></a>

## UEdGraphSchema_K2::DoesTypeHaveSubtypes

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1090 · prototype

```
UE_API bool UEdGraphSchema_K2::DoesTypeHaveSubtypes(const FName Category) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010111)

Комментарий исходника

```
Returns whether or not the specified type has valid subtypes available

@param	Type	The type to check for subtypes
```

<a id="sym-1007085"></a>

## UEdGraphSchema_K2::ArePinsCompatible

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1103 · prototype

```
UE_API bool UEdGraphSchema_K2::ArePinsCompatible(const UEdGraphPin * PinA,const UEdGraphPin * PinB,const UClass * CallingContext=NULL,bool bIgnoreArray=false) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010113)

Комментарий исходника

```
Returns true if the types and directions of two pins are schema compatible. Handles
outputting a more derived type to an input pin expecting a less derived type.

@param	PinA		  	The pin a.
@param	PinB		  	The pin b.
@param	CallingContext	(optional) The calling context (required to properly evaluate pins of type Self)
@param	bIgnoreArray	(optional) Whether or not to ignore differences between array and non-array types

@return	true if the pin types and directions are compatible.
```

<a id="sym-1007086"></a>

## UEdGraphSchema_K2::DetermineConnectionResponseOfCompatibleTypedPins

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1116 · prototype

```
UE_API const FPinConnectionResponse UEdGraphSchema_K2::DetermineConnectionResponseOfCompatibleTypedPins(const UEdGraphPin * PinA,const UEdGraphPin * PinB,const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010056)

Комментарий исходника

```
Returns the connection response for connecting PinA to PinB, which have already been determined to be compatible
types with a compatible direction.  InputPin and OutputPin are PinA and PinB or vis versa, indicating their direction.

@param	PinA		  	The pin a.
@param	PinB		  	The pin b.
@param	InputPin	  	Either PinA or PinB, depending on which one is the input.
@param	OutputPin	  	Either PinA or PinB, depending on which one is the output.

@return	The message and action to take on trying to make this connection.
```

<a id="sym-1007087"></a>

## UEdGraphSchema_K2::ArePinTypesCompatible

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1129 · prototype

```
UE_API bool UEdGraphSchema_K2::ArePinTypesCompatible(const FEdGraphPinType & Output,const FEdGraphPinType & Input,const UClass * CallingContext=NULL,bool bIgnoreArray=false) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010119)

Комментарий исходника

```
Returns true if the two pin types are schema compatible.  Handles outputting a more derived
type to an input pin expecting a less derived type.

@param	Output		  	The output type.
@param	Input		  	The input type.
@param	CallingContext	(optional) The calling context (required to properly evaluate pins of type Self)
@param	bIgnoreArray	(optional) Whether or not to ignore differences between array and non-array types

@return	true if the pin types are compatible.
```

<a id="sym-1007088"></a>

## UEdGraphSchema_K2::ArePinTypesEquivalent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1139 · prototype

```
UE_API bool UEdGraphSchema_K2::ArePinTypesEquivalent(const FEdGraphPinType & PinA,const FEdGraphPinType & PinB) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010121)

Комментарий исходника

```
Returns true if the types are schema Equivalent. 

@param	PinA		  	The type of Pin A.
@param	PinB		  	The type of Pin B.

@return	true if the pin types and directions are compatible.
```

<a id="sym-1007089"></a>

## UEdGraphSchema_K2::SetPinAutogeneratedDefaultValue

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1142 · prototype

```
UE_API void UEdGraphSchema_K2::SetPinAutogeneratedDefaultValue(UEdGraphPin * Pin,const FString & NewValue) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010139)

Комментарий исходника

```
Sets the autogenerated default value for a pin, optionally using the passed in function and parameter. This will also reset the current default value to the autogenerated one
```

<a id="sym-1007090"></a>

## UEdGraphSchema_K2::SetPinAutogeneratedDefaultValueBasedOnType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1145 · prototype

```
UE_API void UEdGraphSchema_K2::SetPinAutogeneratedDefaultValueBasedOnType(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010140)

Комментарий исходника

```
Sets the autogenerated default value for a pin using the default for that type. This will also reset the current default value to the autogenerated one
```

<a id="sym-1007091"></a>

## UEdGraphSchema_K2::SetPinDefaultValueAtConstruction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1148 · prototype

```
UE_API void UEdGraphSchema_K2::SetPinDefaultValueAtConstruction(UEdGraphPin * Pin,const FString & DefaultValueString) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010143)

Комментарий исходника

```
Sets the pin defaults, but not autogenerated defaults, at pin construction time. This is like TrySetDefaultValue but does not do validation or callbacks
```

<a id="sym-1007092"></a>

## UEdGraphSchema_K2::HandleParameterDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1151 · prototype

```
UE_API void UEdGraphSchema_K2::HandleParameterDefaultValueChanged(UK2Node * TargetNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010220)

Комментарий исходника

```
Call to let blueprint and UI know that parameters have changed for a function/macro/etc
```

<a id="sym-1007093"></a>

## UEdGraphSchema_K2::FindFunctionParameterDefaultValue

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1154 · prototype

```
UE_API bool UEdGraphSchema_K2::FindFunctionParameterDefaultValue(const UFunction * Function,const FProperty * Param,FString & OutString)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010138)

Комментарий исходника

```
Given a function and property, return the default value
```

<a id="sym-1007094"></a>

## UEdGraphSchema_K2::ValidateExistingConnections

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1157 · prototype

```
UE_API void UEdGraphSchema_K2::ValidateExistingConnections(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010144)

Комментарий исходника

```
Utility that makes sure existing connections are valid, breaking any that are now illegal.
```

<a id="sym-1007095"></a>

## UEdGraphSchema_K2::FindSetVariableByNameFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1160 · prototype

```
UE_API UFunction * UEdGraphSchema_K2::FindSetVariableByNameFunction(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010170)

Комментарий исходника

```
Find a 'set value by name' function for the specified pin, if it exists
```

<a id="sym-1007096"></a>

## UEdGraphSchema_K2::SearchForAutocastFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1168 · prototype

```
UE_API TOptional<FSearchForAutocastFunctionResults> UEdGraphSchema_K2::SearchForAutocastFunction(const FEdGraphPinType & OutputPinType,const FEdGraphPinType & InputPinType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1007097"></a>

## UEdGraphSchema_K2::FindSpecializedConversionNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1175 · prototype

```
UE_API TOptional<FFindSpecializedConversionNodeResults> UEdGraphSchema_K2::FindSpecializedConversionNode(const FEdGraphPinType & OutputPinType,const UEdGraphPin & InputPin,bool bCreateNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1007098"></a>

## UEdGraphSchema_K2::GetNonExistentVariableMenu

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1178 · prototype

```
UE_API void UEdGraphSchema_K2::GetNonExistentVariableMenu(FToolMenuSection & Section,const UEdGraphNode * InGraphNode,UBlueprint * OwnerBlueprint) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010054)

Комментарий исходника

```
Create menu for variable get/set nodes which refer to a variable which does not exist.
```

<a id="sym-1007099"></a>

## UEdGraphSchema_K2::GetReplaceVariableMenu

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1188 · prototype

```
UE_API void UEdGraphSchema_K2::GetReplaceVariableMenu(FToolMenuSection & Section,const UEdGraphNode * InGraphNode,UBlueprint * InOwnerBlueprint,bool bInReplaceExistingVariable=false) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010055)

Комментарий исходника

```
Create menu for variable get/set nodes which allows for the replacement of variables

@param InGraphNode					Variable node to replace
@param InOwnerBlueprint				The owning Blueprint of the variable
@param InMenuBuilder					MenuBuilder to place the menu items into
@param bInReplaceExistingVariable	TRUE if replacing an existing variable, will keep the variable from appearing on the list
```

<a id="sym-1007100"></a>

## UEdGraphSchema_K2::CalculateAveragePositionBetweenNodes

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1191 · prototype

```
UE_API FVector2D UEdGraphSchema_K2::CalculateAveragePositionBetweenNodes(UEdGraphPin * InputPin,UEdGraphPin * OutputPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010179)

Комментарий исходника

```
Calculates an average position between the nodes owning the two specified pins
```

<a id="sym-1007101"></a>

## UEdGraphSchema_K2::AutowireConversionNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1194 · prototype

```
UE_API void UEdGraphSchema_K2::AutowireConversionNode(UEdGraphPin * InputPin,UEdGraphPin * OutputPin,UEdGraphNode * ConversionNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010084)

Комментарий исходника

```
Tries to connect any pins with matching types and directions from the conversion node to the specified input and output pins
```

<a id="sym-1007102"></a>

## UEdGraphSchema_K2::EstimateNodeHeight

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1197 · prototype

```
UE_API float UEdGraphSchema_K2::EstimateNodeHeight(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010205)

Комментарий исходника

```
Calculates an estimated height for the specified node
```

<a id="sym-1007103"></a>

## UEdGraphSchema_K2::EstimateNodeWidth

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1200 · prototype

```
UE_API float UEdGraphSchema_K2::EstimateNodeWidth(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010206)

Комментарий исходника

```
Calculates an estimated width for the specified node
```

<a id="sym-1007104"></a>

## UEdGraphSchema_K2::DoesGraphSupportImpureFunctions

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1209 · prototype

```
UE_API bool UEdGraphSchema_K2::DoesGraphSupportImpureFunctions(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010035)

Комментарий исходника

```
Checks if the graph supports impure functions

@param InGraph		Graph to check

@return				True if the graph supports impure functions
```

<a id="sym-1007105"></a>

## UEdGraphSchema_K2::IsGraphMarkedThreadSafe

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1216 · prototype

```
UE_API bool UEdGraphSchema_K2::IsGraphMarkedThreadSafe(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010036)

Комментарий исходника

```
Checks if the graph is marked as thread safe
@param InGraph		Graph to check
@return			True if the graph is marked theead safe
```

<a id="sym-1007106"></a>

## UEdGraphSchema_K2::CanFunctionBeUsedInGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1228 · prototype

```
UE_API bool UEdGraphSchema_K2::CanFunctionBeUsedInGraph(const UClass * InClass,const UFunction * InFunction,const UEdGraph * InDestGraph,uint32 InFunctionTypes,bool bInCalledForEach,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010015)

Комментарий исходника

```
Checks to see if the passed in function is valid in the graph for the current class

@param	InClass  			Class being checked to see if the function is valid for
@param	InFunction			Function being checked
@param	InDestGraph			Graph we will be using action for (may be NULL)
@param	InFunctionTypes		Combination of EFunctionType to indicate types of functions accepted
@param	bInCalledForEach	Call for each element in an array (a node accepts array)
@param	OutReason			Allows callers to receive a localized string containing more detail when the function is determined to be invalid (optional)
```

<a id="sym-1007107"></a>

## UEdGraphSchema_K2::CollapseGatewayNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1241 · prototype

```
UE_API bool UEdGraphSchema_K2::CollapseGatewayNode(UK2Node * InNode,UEdGraphNode * InEntryNode,UEdGraphNode * InResultNode,class FKismetCompilerContext * CompilerContext=nullptr,TSet<UEdGraphNode * > * OutExpandedNodes=nullptr) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010207)

Комментарий исходника

```
Makes connections into/or out of the gateway node, connect directly to the associated networks on the opposite side of the tunnel
When done, none of the pins on the gateway node will be connected to anything.
Requires both this gateway node and it's associated node to be in the same graph already (post-merging)

@param InGatewayNode			The function or tunnel node
@param InEntryNode			The entry node in the inner graph
@param InResultNode			The result node in the inner graph

@return						Returns TRUE if successful
```

<a id="sym-1007108"></a>

## UEdGraphSchema_K2::CombineTwoPinNetsAndRemoveOldPins

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1248 · prototype

```
UE_API void UEdGraphSchema_K2::CombineTwoPinNetsAndRemoveOldPins(UEdGraphPin * InPinA,UEdGraphPin * InPinB) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010209)

Комментарий исходника

```
Connects all of the linked pins from PinA to all of the linked pins from PinB, removing
both PinA and PinB from being linked to anything else
Requires the nodes that own the pins to be in the same graph already (post-merging)
```

<a id="sym-1007109"></a>

## UEdGraphSchema_K2::LinkDataPinFromOutputToInput

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1253 · prototype

```
UE_API void UEdGraphSchema_K2::LinkDataPinFromOutputToInput(UEdGraphNode * InOutputNode,UEdGraphNode * InInputNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010098)

Комментарий исходника

```
Make links from all data pins from InOutputNode output to InInputNode input.
```

<a id="sym-1007110"></a>

## UEdGraphSchema_K2::ReplaceOldNodeWithNew

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1256 · prototype

```
UE_API bool UEdGraphSchema_K2::ReplaceOldNodeWithNew(UEdGraphNode * OldNode,UEdGraphNode * NewNode,const TMap<FName,FName> & OldPinToNewPinMap) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010197)

Комментарий исходника

```
Moves all connections from the old node to the new one. Returns true and destroys OldNode on success. Fails if it cannot find a mapping from an old pin.
```

<a id="sym-1007111"></a>

## UEdGraphSchema_K2::ConvertDeprecatedNodeToFunctionCall

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1259 · prototype

```
UE_API UK2Node * UEdGraphSchema_K2::ConvertDeprecatedNodeToFunctionCall(UK2Node * OldNode,UFunction * NewFunction,TMap<FName,FName> & OldPinToNewPinMap,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010198)

Комментарий исходника

```
Convert a deprecated node into a function call node, called from per-node ConvertDeprecatedNode
```

<a id="sym-1007112"></a>

## UEdGraphSchema_K2::DoesSupportAnimNotifyActions

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1262 · function

```
bool UEdGraphSchema_K2::DoesSupportAnimNotifyActions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1262–1262

```
1262 Возвращает true
```

<a id="sym-1007113"></a>

## UEdGraphSchema_K2::OnCreateNonExistentVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1268 · prototype

```
UE_API void UEdGraphSchema_K2::OnCreateNonExistentVariable(class UK2Node_Variable * Variable,UBlueprint * OwnerBlueprint)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010050)

Комментарий исходника

```
Create the variable that the broken node refers to
```

<a id="sym-1007114"></a>

## UEdGraphSchema_K2::OnCreateNonExistentLocalVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1271 · prototype

```
UE_API void UEdGraphSchema_K2::OnCreateNonExistentLocalVariable(class UK2Node_Variable * Variable,UBlueprint * OwnerBlueprint)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010051)

Комментарий исходника

```
Create the local variable that the broken node refers to
```

<a id="sym-1007115"></a>

## UEdGraphSchema_K2::OnReplaceVariableForVariableNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1274 · prototype

```
UE_API void UEdGraphSchema_K2::OnReplaceVariableForVariableNode(class UK2Node_Variable * Variable,UBlueprint * OwnerBlueprint,FName VariableName,bool bIsSelfMember)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010052)

Комментарий исходника

```
Replace the variable that a variable node refers to when the variable it refers to does not exist
```

<a id="sym-1007116"></a>

## UEdGraphSchema_K2::GetReplaceVariableMenu

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1277 · prototype

```
UE_API void UEdGraphSchema_K2::GetReplaceVariableMenu(UToolMenu * Menu,class UK2Node_Variable * Variable,UBlueprint * OwnerBlueprint,bool bReplaceExistingVariable=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010053)

Комментарий исходника

```
Create sub menu that shows all possible variables that can be used to replace the existing variable reference
```

<a id="sym-1007117"></a>

## UEdGraphSchema_K2::Shutdown

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1280 · prototype

```
UE_API void UEdGraphSchema_K2::Shutdown()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010080)

Комментарий исходника

```
Function called when the owning module is shut down
```

<a id="sym-1007118"></a>

## UEdGraphSchema_K2::MakeAssetReferenceFilter

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1283 · prototype

```
TSharedPtr<IAssetReferenceFilter> UEdGraphSchema_K2::MakeAssetReferenceFilter(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010226)

<a id="sym-1007119"></a>

## UEdGraphSchema_K2::DoesFunctionHaveOutParameters

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1290 · prototype

```
UE_API bool UEdGraphSchema_K2::DoesFunctionHaveOutParameters(const UFunction * Function) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010013)

Комментарий исходника

```
Returns true if the specified function has any out parameters
@param [in] Function	The function to check for out parameters
@return true if there are out parameters, else false
```

<a id="sym-1007120"></a>

## UEdGraphSchema_K2::ShouldShowPanelContextMenuForIncompatibleConnectionsImpl

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 1292 · prototype

```
UE_API bool UEdGraphSchema_K2::ShouldShowPanelContextMenuForIncompatibleConnectionsImpl() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010014)

<a id="sym-1007121"></a>

## FEdGraphSchemaAction_K2NewNode::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 62 · function

```
FEdGraphSchemaAction_K2NewNode::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 62–65

```
65 Объявляет — static FName Type("FEdGraphSchemaAction_K2NewNode");
65 Возвращает Type
```

<a id="sym-1007122"></a>

## FEdGraphSchemaAction_K2NewNode::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 66 · function

```
FName FEdGraphSchemaAction_K2NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает StaticGetTypeId()
```

<a id="sym-1007123"></a>

## FEdGraphSchemaAction_K2NewNode::FEdGraphSchemaAction_K2NewNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 75 · function

```
FEdGraphSchemaAction_K2NewNode::FEdGraphSchemaAction_K2NewNode()
```

AST · строки 75–79

```
76 Инициализирует — : FEdGraphSchemaAction() , NodeTemplate(nullptr) , bGotoNode(false)
79 Пустое тело функции.
```

<a id="sym-1007124"></a>

## FEdGraphSchemaAction_K2NewNode::FEdGraphSchemaAction_K2NewNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 81 · function

```
FEdGraphSchemaAction_K2NewNode::FEdGraphSchemaAction_K2NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords=FText ())
```

AST · строки 81–85

```
82 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords)) , NodeTemplate(nullptr) , bGotoNode(false)
85 Пустое тело функции.
```

<a id="sym-1007125"></a>

## FEdGraphSchemaAction_K2NewNode::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 89 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010248)

<a id="sym-1007126"></a>

## FEdGraphSchemaAction_K2NewNode::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 90 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2NewNode::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010249)

<a id="sym-1007127"></a>

## FEdGraphSchemaAction_K2NewNode::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 91 · prototype

```
UE_API void FEdGraphSchemaAction_K2NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010250)

<a id="sym-1007128"></a>

## FEdGraphSchemaAction_K2NewNode::SpawnNodeFromTemplate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 95 · function

```
NodeType * FEdGraphSchemaAction_K2NewNode::SpawnNodeFromTemplate(class UEdGraph * ParentGraph,NodeType * InTemplateNode,const FVector2D Location,bool bSelectNewNode=true)
```

AST · строки 95–103

```
97 Объявляет — EK2NewNodeFlags Options = EK2NewNodeFlags::None;
98 Если (bSelectNewNode)
100   Обновляет Options операцией |= с EK2NewNodeFlags::SelectNewNode
102 Возвращает Cast<NodeType>(CreateNode(ParentGraph, TArrayView<UEdGraphPin*>(), Location, InTemplateNode, Options))
```

<a id="sym-1007129"></a>

## FEdGraphSchemaAction_K2NewNode::SpawnNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 106 · function

```
NodeType * FEdGraphSchemaAction_K2NewNode::SpawnNode(class UEdGraph * ParentGraph,const FVector2D Location,EK2NewNodeFlags Options,TFunctionRef<void (NodeType *)> InitializerFn)
```

AST · строки 106–122

```
108 Объявляет — UClass* NodeClass = NodeType::StaticClass();
109 Возвращает Cast<NodeType>(CreateNode( ParentGraph, TArrayView<UEdGraphPin*>(), Location, [NodeClass](UEdGraph* InParentGraph)->UK2Node* { return NewObject<UK2Node>(InParentGraph, NodeClass); }, [InitializerFn](UK2Node* NewNode) { InitializerFn(CastChecked<NodeType>(NewNode)); }, Options))
```

<a id="sym-1007130"></a>

## FEdGraphSchemaAction_K2NewNode::SpawnNode::__anon3d39425c0102

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 114 · function

```
UK2Node * FEdGraphSchemaAction_K2NewNode::SpawnNode::__anon3d39425c0102(UEdGraph* InParentGraph)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [NodeClass]
115 Возвращает NewObject<UK2Node>(InParentGraph, NodeClass)
```

<a id="sym-1007131"></a>

## FEdGraphSchemaAction_K2NewNode::SpawnNode::__anon3d39425c0202

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 118 · function

```
FEdGraphSchemaAction_K2NewNode::SpawnNode::__anon3d39425c0202(UK2Node* NewNode)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [InitializerFn]
119 Вызывает InitializerFn(CastChecked<NodeType>(NewNode))
```

<a id="sym-1007132"></a>

## FEdGraphSchemaAction_K2NewNode::SpawnNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 125 · function

```
NodeType * FEdGraphSchemaAction_K2NewNode::SpawnNode(class UEdGraph * ParentGraph,const FVector2D Location,EK2NewNodeFlags Options)
```

AST · строки 125–128

```
127 Возвращает SpawnNode<NodeType>(ParentGraph, Location, Options, [](NodeType*){})
```

<a id="sym-1007133"></a>

## FEdGraphSchemaAction_K2NewNode::SpawnNode::__anon3d39425c0302

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 127 · function

```
FEdGraphSchemaAction_K2NewNode::SpawnNode::__anon3d39425c0302(NodeType*)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Пустое тело функции.
```

<a id="sym-1007134"></a>

## FEdGraphSchemaAction_K2NewNode::CreateNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 130 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2NewNode::CreateNode(UEdGraph * ParentGraph,TArrayView<UEdGraphPin * > FromPins,const FVector2D Location,UK2Node * NodeTemplate,EK2NewNodeFlags Options)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010244)

<a id="sym-1007135"></a>

## FEdGraphSchemaAction_K2NewNode::CreateNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 131 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2NewNode::CreateNode(UEdGraph * ParentGraph,TArrayView<UEdGraphPin * > FromPins,const FVector2D Location,TFunctionRef<UK2Node * (UEdGraph *)> ConstructionFn,TFunctionRef<void (UK2Node *)> InitializerFn,EK2NewNodeFlags Options)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010247)

<a id="sym-1007136"></a>

## FEdGraphSchemaAction_K2ViewNode::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 142 · function

```
FEdGraphSchemaAction_K2ViewNode::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 142–145

```
145 Объявляет — static FName Type("FEdGraphSchemaAction_K2ViewNode");
145 Возвращает Type
```

<a id="sym-1007137"></a>

## FEdGraphSchemaAction_K2ViewNode::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 146 · function

```
FName FEdGraphSchemaAction_K2ViewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает StaticGetTypeId()
```

<a id="sym-1007138"></a>

## FEdGraphSchemaAction_K2ViewNode::FEdGraphSchemaAction_K2ViewNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 152 · function

```
FEdGraphSchemaAction_K2ViewNode::FEdGraphSchemaAction_K2ViewNode()
```

AST · строки 152–155

```
153 Инициализирует — : FEdGraphSchemaAction() , NodePtr(nullptr)
155 Пустое тело функции.
```

<a id="sym-1007139"></a>

## FEdGraphSchemaAction_K2ViewNode::FEdGraphSchemaAction_K2ViewNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 157 · function

```
FEdGraphSchemaAction_K2ViewNode::FEdGraphSchemaAction_K2ViewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 157–160

```
158 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NodePtr(nullptr)
160 Пустое тело функции.
```

<a id="sym-1007140"></a>

## FEdGraphSchemaAction_K2ViewNode::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 163 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2ViewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010251)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007141"></a>

## FEdGraphSchemaAction_K2ViewNode::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 164 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2ViewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010252)

<a id="sym-1007142"></a>

## FEdGraphSchemaAction_K2AssignDelegate::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 177 · function

```
FEdGraphSchemaAction_K2AssignDelegate::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 177–179

```
179 Объявляет — static FName Type("FEdGraphSchemaAction_K2AssignDelegate");
179 Возвращает Type
```

<a id="sym-1007143"></a>

## FEdGraphSchemaAction_K2AssignDelegate::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 180 · function

```
FName FEdGraphSchemaAction_K2AssignDelegate::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает StaticGetTypeId()
```

<a id="sym-1007144"></a>

## FEdGraphSchemaAction_K2AssignDelegate::FEdGraphSchemaAction_K2AssignDelegate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 182 · function

```
FEdGraphSchemaAction_K2AssignDelegate::FEdGraphSchemaAction_K2AssignDelegate()
```

AST · строки 182–184

```
183 Инициализирует — :FEdGraphSchemaAction_K2NewNode()
184 Пустое тело функции.
```

<a id="sym-1007145"></a>

## FEdGraphSchemaAction_K2AssignDelegate::FEdGraphSchemaAction_K2AssignDelegate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 186 · function

```
FEdGraphSchemaAction_K2AssignDelegate::FEdGraphSchemaAction_K2AssignDelegate(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 186–188

```
187 Инициализирует — : FEdGraphSchemaAction_K2NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
188 Пустое тело функции.
```

<a id="sym-1007146"></a>

## FEdGraphSchemaAction_K2AssignDelegate::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 191 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2AssignDelegate::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010254)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007147"></a>

## FEdGraphSchemaAction_K2AssignDelegate::AssignDelegate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 194 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2AssignDelegate::AssignDelegate(class UK2Node * NodeTemplate,class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2D Location,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010253)

<a id="sym-1007148"></a>

## FEdGraphSchemaAction_EventFromFunction::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 205 · function

```
FEdGraphSchemaAction_EventFromFunction::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 205–207

```
207 Объявляет — static FName Type("FEdGraphSchemaAction_EventFromFunction");
207 Возвращает Type
```

<a id="sym-1007149"></a>

## FEdGraphSchemaAction_EventFromFunction::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 208 · function

```
FName FEdGraphSchemaAction_EventFromFunction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает StaticGetTypeId()
```

<a id="sym-1007150"></a>

## FEdGraphSchemaAction_EventFromFunction::FEdGraphSchemaAction_EventFromFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 213 · function

```
FEdGraphSchemaAction_EventFromFunction::FEdGraphSchemaAction_EventFromFunction()
```

AST · строки 213–216

```
214 Инициализирует — :FEdGraphSchemaAction() , SignatureFunction(nullptr)
216 Пустое тело функции.
```

<a id="sym-1007151"></a>

## FEdGraphSchemaAction_EventFromFunction::FEdGraphSchemaAction_EventFromFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 218 · function

```
FEdGraphSchemaAction_EventFromFunction::FEdGraphSchemaAction_EventFromFunction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 218–221

```
219 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , SignatureFunction(nullptr)
221 Пустое тело функции.
```

<a id="sym-1007152"></a>

## FEdGraphSchemaAction_EventFromFunction::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 224 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_EventFromFunction::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010255)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007153"></a>

## FEdGraphSchemaAction_EventFromFunction::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 225 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_EventFromFunction::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010256)

<a id="sym-1007154"></a>

## FEdGraphSchemaAction_EventFromFunction::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 226 · prototype

```
UE_API void FEdGraphSchemaAction_EventFromFunction::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010257)

<a id="sym-1007155"></a>

## FEdGraphSchemaAction_K2AddComponent::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 238 · function

```
FEdGraphSchemaAction_K2AddComponent::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 238–241

```
241 Объявляет — static FName Type("FEdGraphSchemaAction_K2AddComponent");
241 Возвращает Type
```

<a id="sym-1007156"></a>

## FEdGraphSchemaAction_K2AddComponent::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 242 · function

```
FName FEdGraphSchemaAction_K2AddComponent::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает StaticGetTypeId()
```

<a id="sym-1007157"></a>

## FEdGraphSchemaAction_K2AddComponent::FEdGraphSchemaAction_K2AddComponent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 252 · function

```
FEdGraphSchemaAction_K2AddComponent::FEdGraphSchemaAction_K2AddComponent()
```

AST · строки 252–256

```
253 Инициализирует — : FEdGraphSchemaAction_K2NewNode() , ComponentClass(NULL) , ComponentAsset(NULL)
256 Пустое тело функции.
```

<a id="sym-1007158"></a>

## FEdGraphSchemaAction_K2AddComponent::FEdGraphSchemaAction_K2AddComponent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 258 · function

```
FEdGraphSchemaAction_K2AddComponent::FEdGraphSchemaAction_K2AddComponent(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 258–262

```
259 Инициализирует — : FEdGraphSchemaAction_K2NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , ComponentClass(NULL) , ComponentAsset(NULL)
262 Пустое тело функции.
```

<a id="sym-1007159"></a>

## FEdGraphSchemaAction_K2AddComponent::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 265 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_K2AddComponent::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010258)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007160"></a>

## FEdGraphSchemaAction_K2AddComponent::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 266 · prototype

```
void FEdGraphSchemaAction_K2AddComponent::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010259)

<a id="sym-1007161"></a>

## FEdGraphSchemaAction_K2AddEvent::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 278 · function

```
FEdGraphSchemaAction_K2AddEvent::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 278–281

```
281 Объявляет — static FName Type("FEdGraphSchemaAction_K2AddEvent");
281 Возвращает Type
```

<a id="sym-1007162"></a>

## FEdGraphSchemaAction_K2AddEvent::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 282 · function

```
FName FEdGraphSchemaAction_K2AddEvent::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает StaticGetTypeId()
```

<a id="sym-1007163"></a>

## FEdGraphSchemaAction_K2AddEvent::FEdGraphSchemaAction_K2AddEvent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 284 · function

```
FEdGraphSchemaAction_K2AddEvent::FEdGraphSchemaAction_K2AddEvent()
```

AST · строки 284–286

```
285 Инициализирует — : FEdGraphSchemaAction_K2NewNode()
286 Пустое тело функции.
```

<a id="sym-1007164"></a>

## FEdGraphSchemaAction_K2AddEvent::FEdGraphSchemaAction_K2AddEvent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 288 · function

```
FEdGraphSchemaAction_K2AddEvent::FEdGraphSchemaAction_K2AddEvent(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 288–290

```
289 Инициализирует — : FEdGraphSchemaAction_K2NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
290 Пустое тело функции.
```

<a id="sym-1007165"></a>

## FEdGraphSchemaAction_K2AddEvent::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 293 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_K2AddEvent::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010260)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007166"></a>

## FEdGraphSchemaAction_K2AddEvent::EventHasAlreadyBeenPlaced

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 297 · prototype

```
bool FEdGraphSchemaAction_K2AddEvent::EventHasAlreadyBeenPlaced(UBlueprint const * Blueprint,class UK2Node_Event const ** FoundEventOut=NULL) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010261)

<a id="sym-1007167"></a>

## FEdGraphSchemaAction_K2AddCustomEvent::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 308 · function

```
FEdGraphSchemaAction_K2AddCustomEvent::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 308–311

```
311 Объявляет — static FName Type("FEdGraphSchemaAction_K2AddCustomEvent");
311 Возвращает Type
```

<a id="sym-1007168"></a>

## FEdGraphSchemaAction_K2AddCustomEvent::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 312 · function

```
FName FEdGraphSchemaAction_K2AddCustomEvent::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает StaticGetTypeId()
```

<a id="sym-1007169"></a>

## FEdGraphSchemaAction_K2AddCustomEvent::FEdGraphSchemaAction_K2AddCustomEvent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 314 · function

```
FEdGraphSchemaAction_K2AddCustomEvent::FEdGraphSchemaAction_K2AddCustomEvent()
```

AST · строки 314–316

```
315 Инициализирует — : FEdGraphSchemaAction_K2NewNode()
316 Пустое тело функции.
```

<a id="sym-1007170"></a>

## FEdGraphSchemaAction_K2AddCustomEvent::FEdGraphSchemaAction_K2AddCustomEvent

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 318 · function

```
FEdGraphSchemaAction_K2AddCustomEvent::FEdGraphSchemaAction_K2AddCustomEvent(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 318–320

```
319 Инициализирует — : FEdGraphSchemaAction_K2NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
320 Пустое тело функции.
```

<a id="sym-1007171"></a>

## FEdGraphSchemaAction_K2AddCustomEvent::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 323 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_K2AddCustomEvent::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010262)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007172"></a>

## FEdGraphSchemaAction_K2AddCallOnActor::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 335 · function

```
FEdGraphSchemaAction_K2AddCallOnActor::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 335–338

```
338 Объявляет — static FName Type("FEdGraphSchemaAction_K2AddCallOnActor");
338 Возвращает Type
```

<a id="sym-1007173"></a>

## FEdGraphSchemaAction_K2AddCallOnActor::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 339 · function

```
FName FEdGraphSchemaAction_K2AddCallOnActor::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает StaticGetTypeId()
```

<a id="sym-1007174"></a>

## FEdGraphSchemaAction_K2AddCallOnActor::FEdGraphSchemaAction_K2AddCallOnActor

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 345 · function

```
FEdGraphSchemaAction_K2AddCallOnActor::FEdGraphSchemaAction_K2AddCallOnActor()
```

AST · строки 345–347

```
346 Инициализирует — : FEdGraphSchemaAction_K2NewNode()
347 Пустое тело функции.
```

<a id="sym-1007175"></a>

## FEdGraphSchemaAction_K2AddCallOnActor::FEdGraphSchemaAction_K2AddCallOnActor

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 349 · function

```
FEdGraphSchemaAction_K2AddCallOnActor::FEdGraphSchemaAction_K2AddCallOnActor(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 349–351

```
350 Инициализирует — : FEdGraphSchemaAction_K2NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
351 Пустое тело функции.
```

<a id="sym-1007176"></a>

## FEdGraphSchemaAction_K2AddCallOnActor::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 354 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_K2AddCallOnActor::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010263)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007177"></a>

## FEdGraphSchemaAction_K2AddCallOnActor::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 355 · prototype

```
void FEdGraphSchemaAction_K2AddCallOnActor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010264)

<a id="sym-1007178"></a>

## FEdGraphSchemaAction_K2AddComment::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 367 · function

```
FEdGraphSchemaAction_K2AddComment::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 367–370

```
370 Объявляет — static FName Type("FEdGraphSchemaAction_K2AddComment");
370 Возвращает Type
```

<a id="sym-1007179"></a>

## FEdGraphSchemaAction_K2AddComment::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 371 · function

```
FName FEdGraphSchemaAction_K2AddComment::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает StaticGetTypeId()
```

<a id="sym-1007180"></a>

## FEdGraphSchemaAction_K2AddComment::FEdGraphSchemaAction_K2AddComment

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 373 · function

```
FEdGraphSchemaAction_K2AddComment::FEdGraphSchemaAction_K2AddComment()
```

AST · строки 373–376

```
374 Инициализирует — : FEdGraphSchemaAction(FText(), NSLOCTEXT("K2AddComment", "AddComment", "Add Comment..."), NSLOCTEXT("K2AddComment", "AddComment_Tooltip", "Create a resizable comment box."), 0)
375 Пустое тело функции.
```

<a id="sym-1007181"></a>

## FEdGraphSchemaAction_K2AddComment::FEdGraphSchemaAction_K2AddComment

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 378 · function

```
FEdGraphSchemaAction_K2AddComment::FEdGraphSchemaAction_K2AddComment(FText InDescription,FText InToolTip)
```

AST · строки 378–381

```
379 Инициализирует — : FEdGraphSchemaAction(FText(), MoveTemp(InDescription), MoveTemp(InToolTip), 0)
380 Пустое тело функции.
```

<a id="sym-1007182"></a>

## FEdGraphSchemaAction_K2AddComment::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 385 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_K2AddComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010265)

<a id="sym-1007183"></a>

## FEdGraphSchemaAction_K2TargetNode::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 397 · function

```
FEdGraphSchemaAction_K2TargetNode::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 397–401

```
401 Объявляет — static FName Type("FEdGraphSchemaAction_K2TargetNode");
401 Возвращает Type
```

<a id="sym-1007184"></a>

## FEdGraphSchemaAction_K2TargetNode::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 402 · function

```
FName FEdGraphSchemaAction_K2TargetNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает StaticGetTypeId()
```

<a id="sym-1007185"></a>

## FEdGraphSchemaAction_K2TargetNode::FEdGraphSchemaAction_K2TargetNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 404 · function

```
FEdGraphSchemaAction_K2TargetNode::FEdGraphSchemaAction_K2TargetNode()
```

AST · строки 404–406

```
405 Инициализирует — : FEdGraphSchemaAction_K2NewNode()
406 Пустое тело функции.
```

<a id="sym-1007186"></a>

## FEdGraphSchemaAction_K2TargetNode::FEdGraphSchemaAction_K2TargetNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 408 · function

```
FEdGraphSchemaAction_K2TargetNode::FEdGraphSchemaAction_K2TargetNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 408–410

```
409 Инициализирует — : FEdGraphSchemaAction_K2NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
410 Пустое тело функции.
```

<a id="sym-1007187"></a>

## FEdGraphSchemaAction_K2TargetNode::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 414 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2TargetNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010266)

<a id="sym-1007188"></a>

## FEdGraphSchemaAction_K2PasteHere::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 426 · function

```
FEdGraphSchemaAction_K2PasteHere::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 426–429

```
429 Объявляет — static FName Type("FEdGraphSchemaAction_K2PasteHere");
429 Возвращает Type
```

<a id="sym-1007189"></a>

## FEdGraphSchemaAction_K2PasteHere::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 430 · function

```
FName FEdGraphSchemaAction_K2PasteHere::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает StaticGetTypeId()
```

<a id="sym-1007190"></a>

## FEdGraphSchemaAction_K2PasteHere::FEdGraphSchemaAction_K2PasteHere

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 432 · function

```
FEdGraphSchemaAction_K2PasteHere::FEdGraphSchemaAction_K2PasteHere()
```

AST · строки 432–434

```
433 Инициализирует — : FEdGraphSchemaAction()
434 Пустое тело функции.
```

<a id="sym-1007191"></a>

## FEdGraphSchemaAction_K2PasteHere::FEdGraphSchemaAction_K2PasteHere

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 436 · function

```
FEdGraphSchemaAction_K2PasteHere::FEdGraphSchemaAction_K2PasteHere(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 436–438

```
437 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
438 Пустое тело функции.
```

<a id="sym-1007192"></a>

## FEdGraphSchemaAction_K2PasteHere::PerformAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 442 · prototype

```
UE_API UEdGraphNode * FEdGraphSchemaAction_K2PasteHere::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010267)

<a id="sym-1007193"></a>

## FEdGraphSchemaAction_K2Enum::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 454 · function

```
FEdGraphSchemaAction_K2Enum::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 454–457

```
457 Объявляет — static FName Type("FEdGraphSchemaAction_K2Enum");
457 Возвращает Type
```

<a id="sym-1007194"></a>

## FEdGraphSchemaAction_K2Enum::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 458 · function

```
FName FEdGraphSchemaAction_K2Enum::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–458

```
458 Возвращает StaticGetTypeId()
```

<a id="sym-1007195"></a>

## FEdGraphSchemaAction_K2Enum::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 462 · function

```
void FEdGraphSchemaAction_K2Enum::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 462–468

```
464 Если ( Enum )
466   Вызывает Collector.AddReferencedObject(Enum)
```

<a id="sym-1007196"></a>

## FEdGraphSchemaAction_K2Enum::GetPathName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 470 · function

```
FName FEdGraphSchemaAction_K2Enum::GetPathName() const
```

AST · строки 470–473

```
472 Возвращает Enum ? FName(*Enum->GetPathName()) : NAME_None
```

<a id="sym-1007197"></a>

## FEdGraphSchemaAction_K2Enum::FEdGraphSchemaAction_K2Enum

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 475 · function

```
FEdGraphSchemaAction_K2Enum::FEdGraphSchemaAction_K2Enum()
```

AST · строки 475–478

```
476 Инициализирует — : FEdGraphSchemaAction() , Enum(nullptr)
478 Пустое тело функции.
```

<a id="sym-1007198"></a>

## FEdGraphSchemaAction_K2Enum::FEdGraphSchemaAction_K2Enum

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 480 · function

```
FEdGraphSchemaAction_K2Enum::FEdGraphSchemaAction_K2Enum(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 480–483

```
481 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , Enum(nullptr)
483 Пустое тело функции.
```

<a id="sym-1007199"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::SetVariableInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 507 · function

```
void FEdGraphSchemaAction_BlueprintVariableBase::SetVariableInfo(const FName & InVarName,const UObject * InOwningScope,bool bInIsVarBool)
```

AST · строки 507–514

```
509 Записывает в VarName значение InVarName
510 Записывает в bIsVarBool значение bInIsVarBool
512 Вызывает check(InOwningScope)
513 Записывает в VariableSource значение MakeWeakObjectPtr(const_cast<UObject*>(InOwningScope))
```

<a id="sym-1007200"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 517 · function

```
FName FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()
```

AST · строки 517–517

```
517 Объявляет — static FName Type("FEdGraphSchemaAction_BlueprintVariableBase");
517 Возвращает Type
```

<a id="sym-1007201"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 518 · function

```
FName FEdGraphSchemaAction_BlueprintVariableBase::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает StaticGetTypeId()
```

<a id="sym-1007202"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::FEdGraphSchemaAction_BlueprintVariableBase

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 520 · function

```
FEdGraphSchemaAction_BlueprintVariableBase::FEdGraphSchemaAction_BlueprintVariableBase()
```

AST · строки 520–522

```
521 Инициализирует — : FEdGraphSchemaAction()
522 Пустое тело функции.
```

<a id="sym-1007203"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::FEdGraphSchemaAction_BlueprintVariableBase

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 524 · function

```
FEdGraphSchemaAction_BlueprintVariableBase::FEdGraphSchemaAction_BlueprintVariableBase(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const int32 InSectionID)
```

AST · строки 524–526

```
525 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, FText(), InSectionID)
526 Пустое тело функции.
```

<a id="sym-1007204"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetVariableName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 528 · function

```
FName FEdGraphSchemaAction_BlueprintVariableBase::GetVariableName() const
```

AST · строки 528–531

```
530 Возвращает VarName
```

<a id="sym-1007205"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetFriendlyVariableName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 533 · function

```
FString FEdGraphSchemaAction_BlueprintVariableBase::GetFriendlyVariableName() const
```

AST · строки 533–536

```
535 Возвращает FName::NameToDisplayString( VarName.ToString(), bIsVarBool )
```

<a id="sym-1007206"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetVariableClass

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 538 · function

```
UClass * FEdGraphSchemaAction_BlueprintVariableBase::GetVariableClass() const
```

AST · строки 538–541

```
540 Возвращает Cast<UClass>(GetVariableScope())
```

<a id="sym-1007207"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetVariableScope

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 543 · function

```
UObject * FEdGraphSchemaAction_BlueprintVariableBase::GetVariableScope() const
```

Возвращает результат VariableSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает VariableSource.Get()
```

<a id="sym-1007208"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetProperty

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 548 · function

```
FProperty * FEdGraphSchemaAction_BlueprintVariableBase::GetProperty() const
```

AST · строки 548–555

```
550 Если (UStruct* Scope = Cast<UStruct>(GetVariableScope()))
552   Возвращает FindFProperty<FProperty>(Scope, VarName)
554 Возвращает nullptr
```

<a id="sym-1007209"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetPinType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 557 · function

```
FEdGraphPinType FEdGraphSchemaAction_BlueprintVariableBase::GetPinType() const
```

Возвращает результат FEdGraphPinType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает FEdGraphPinType()
```

<a id="sym-1007210"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::ChangeVariableType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 559 · function

```
void FEdGraphSchemaAction_BlueprintVariableBase::ChangeVariableType(const FEdGraphPinType & NewPinType)
```

AST · строки 559–559

```
559 Пустое тело функции.
```

<a id="sym-1007211"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::RenameVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 561 · function

```
void FEdGraphSchemaAction_BlueprintVariableBase::RenameVariable(const FName & NewName)
```

Выполняет присваивание VarName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–561

```
561 Записывает в VarName значение NewName
```

<a id="sym-1007212"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::IsValidName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 563 · function

```
bool FEdGraphSchemaAction_BlueprintVariableBase::IsValidName(const FName & NewName,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 563–563

```
563 Возвращает true
```

<a id="sym-1007213"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::DeleteVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 565 · function

```
void FEdGraphSchemaAction_BlueprintVariableBase::DeleteVariable()
```

AST · строки 565–565

```
565 Пустое тело функции.
```

<a id="sym-1007214"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::IsVariableUsed

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 567 · function

```
bool FEdGraphSchemaAction_BlueprintVariableBase::IsVariableUsed()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 567–567

```
567 Возвращает false
```

<a id="sym-1007215"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::MovePersistentItemToCategory

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 570 · prototype

```
UE_API void FEdGraphSchemaAction_BlueprintVariableBase::MovePersistentItemToCategory(const FText & NewCategoryName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010232)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1007216"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetReorderIndexInContainer

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 571 · prototype

```
UE_API int32 FEdGraphSchemaAction_BlueprintVariableBase::GetReorderIndexInContainer() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010233)

<a id="sym-1007217"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::ReorderToBeforeAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 572 · prototype

```
UE_API bool FEdGraphSchemaAction_BlueprintVariableBase::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010234)

<a id="sym-1007218"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetPersistentItemDefiningObject

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 573 · prototype

```
UE_API FEdGraphSchemaActionDefiningObject FEdGraphSchemaAction_BlueprintVariableBase::GetPersistentItemDefiningObject() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010235)

<a id="sym-1007219"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::IsAVariable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 574 · function

```
bool FEdGraphSchemaAction_BlueprintVariableBase::IsAVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 574–574

```
574 Возвращает true
```

<a id="sym-1007220"></a>

## FEdGraphSchemaAction_BlueprintVariableBase::GetSourceBlueprint

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 577 · prototype

```
UE_API UBlueprint * FEdGraphSchemaAction_BlueprintVariableBase::GetSourceBlueprint() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010236)

<a id="sym-1007221"></a>

## FEdGraphSchemaAction_K2Var::StaticGetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 593 · function

```
FName FEdGraphSchemaAction_K2Var::StaticGetTypeId()
```

AST · строки 593–593

```
593 Объявляет — static FName Type("FEdGraphSchemaAction_K2Var");
593 Возвращает Type
```

<a id="sym-1007222"></a>

## FEdGraphSchemaAction_K2Var::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 594 · function

```
FName FEdGraphSchemaAction_K2Var::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–594

```
594 Возвращает StaticGetTypeId()
```

<a id="sym-1007223"></a>

## FEdGraphSchemaAction_K2Var::FEdGraphSchemaAction_K2Var

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 596 · function

```
FEdGraphSchemaAction_K2Var::FEdGraphSchemaAction_K2Var()
```

AST · строки 596–598

```
597 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase()
598 Пустое тело функции.
```

<a id="sym-1007224"></a>

## FEdGraphSchemaAction_K2Var::FEdGraphSchemaAction_K2Var

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 600 · function

```
FEdGraphSchemaAction_K2Var::FEdGraphSchemaAction_K2Var(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const int32 InSectionID)
```

AST · строки 600–602

```
601 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, InSectionID)
602 Пустое тело функции.
```

<a id="sym-1007225"></a>

## FEdGraphSchemaAction_K2Var::IsA

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 604 · function

```
bool FEdGraphSchemaAction_K2Var::IsA(const FName & InType) const
```

AST · строки 604–607

```
606 Возвращает InType == GetTypeId() || InType == FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()
```

<a id="sym-1007226"></a>

## FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 622 · function

```
FName FEdGraphSchemaAction_K2LocalVar::StaticGetTypeId()
```

AST · строки 622–622

```
622 Объявляет — static FName Type("FEdGraphSchemaAction_K2LocalVar");
622 Возвращает Type
```

<a id="sym-1007227"></a>

## FEdGraphSchemaAction_K2LocalVar::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 623 · function

```
FName FEdGraphSchemaAction_K2LocalVar::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–623

```
623 Возвращает StaticGetTypeId()
```

<a id="sym-1007228"></a>

## FEdGraphSchemaAction_K2LocalVar::GetReorderIndexInContainer

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 624 · prototype

```
UE_API int32 FEdGraphSchemaAction_K2LocalVar::GetReorderIndexInContainer() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010237)

<a id="sym-1007229"></a>

## FEdGraphSchemaAction_K2LocalVar::FEdGraphSchemaAction_K2LocalVar

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 626 · function

```
FEdGraphSchemaAction_K2LocalVar::FEdGraphSchemaAction_K2LocalVar()
```

AST · строки 626–628

```
627 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase()
628 Пустое тело функции.
```

<a id="sym-1007230"></a>

## FEdGraphSchemaAction_K2LocalVar::FEdGraphSchemaAction_K2LocalVar

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 630 · function

```
FEdGraphSchemaAction_K2LocalVar::FEdGraphSchemaAction_K2LocalVar(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const int32 InSectionID)
```

AST · строки 630–632

```
631 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, InSectionID)
632 Пустое тело функции.
```

<a id="sym-1007231"></a>

## FEdGraphSchemaAction_K2LocalVar::IsA

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 634 · function

```
bool FEdGraphSchemaAction_K2LocalVar::IsA(const FName & InType) const
```

AST · строки 634–637

```
636 Возвращает InType == GetTypeId() || InType == FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()
```

<a id="sym-1007232"></a>

## FEdGraphSchemaAction_K2LocalVar::GetVariableClass

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 639 · function

```
UClass * FEdGraphSchemaAction_K2LocalVar::GetVariableClass() const
```

AST · строки 639–643

```
641 Объявляет — UObject* VariableScope = GetVariableScope();
642 Возвращает VariableScope ? VariableScope->GetTypedOuter<UClass>() : nullptr
```

<a id="sym-1007233"></a>

## FEdGraphSchemaAction_K2Graph::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 669 · function

```
FEdGraphSchemaAction_K2Graph::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 669–672

```
672 Объявляет — static FName Type("FEdGraphSchemaAction_K2Graph");
672 Возвращает Type
```

<a id="sym-1007234"></a>

## FEdGraphSchemaAction_K2Graph::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 673 · function

```
FName FEdGraphSchemaAction_K2Graph::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–673

```
673 Возвращает StaticGetTypeId()
```

<a id="sym-1007235"></a>

## FEdGraphSchemaAction_K2Graph::FEdGraphSchemaAction_K2Graph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 684 · function

```
FEdGraphSchemaAction_K2Graph::FEdGraphSchemaAction_K2Graph()
```

AST · строки 684–686

```
685 Инициализирует — : FEdGraphSchemaAction()
686 Пустое тело функции.
```

<a id="sym-1007236"></a>

## FEdGraphSchemaAction_K2Graph::FEdGraphSchemaAction_K2Graph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 688 · function

```
FEdGraphSchemaAction_K2Graph::FEdGraphSchemaAction_K2Graph(EEdGraphSchemaAction_K2Graph::Type InType,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const int32 InSectionID=0)
```

AST · строки 688–692

```
689 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, FText(), InSectionID) , GraphType(InType) , EdGraph(nullptr)
692 Пустое тело функции.
```

<a id="sym-1007237"></a>

## FEdGraphSchemaAction_K2Graph::IsParentable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 695 · function

```
bool FEdGraphSchemaAction_K2Graph::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 695–695

```
695 Возвращает true
```

<a id="sym-1007238"></a>

## FEdGraphSchemaAction_K2Graph::MovePersistentItemToCategory

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 696 · prototype

```
UE_API void FEdGraphSchemaAction_K2Graph::MovePersistentItemToCategory(const FText & NewCategoryName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010238)

<a id="sym-1007239"></a>

## FEdGraphSchemaAction_K2Graph::GetReorderIndexInContainer

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 697 · prototype

```
UE_API int32 FEdGraphSchemaAction_K2Graph::GetReorderIndexInContainer() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010239)

<a id="sym-1007240"></a>

## FEdGraphSchemaAction_K2Graph::ReorderToBeforeAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 698 · prototype

```
UE_API bool FEdGraphSchemaAction_K2Graph::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010240)

<a id="sym-1007241"></a>

## FEdGraphSchemaAction_K2Graph::GetPersistentItemDefiningObject

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 699 · prototype

```
UE_API FEdGraphSchemaActionDefiningObject FEdGraphSchemaAction_K2Graph::GetPersistentItemDefiningObject() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010241)

<a id="sym-1007242"></a>

## FEdGraphSchemaAction_K2Graph::GetFunction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 702 · prototype

```
UE_API UFunction * FEdGraphSchemaAction_K2Graph::GetFunction() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010243)

<a id="sym-1007243"></a>

## FEdGraphSchemaAction_K2Graph::GetSourceBlueprint

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 703 · prototype

```
UE_API UBlueprint * FEdGraphSchemaAction_K2Graph::GetSourceBlueprint() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010242)

<a id="sym-1007244"></a>

## FEdGraphSchemaAction_K2Event::FEdGraphSchemaAction_K2Event

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 723 · function

```
GENERATED_USTRUCT_BODY () FEdGraphSchemaAction_K2Event::FEdGraphSchemaAction_K2Event()
```

AST · строки 723–725

```
724 Инициализирует — : FEdGraphSchemaAction_K2TargetNode()
725 Пустое тело функции.
```

<a id="sym-1007245"></a>

## FEdGraphSchemaAction_K2Event::FEdGraphSchemaAction_K2Event

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 735 · function

```
FEdGraphSchemaAction_K2Event::FEdGraphSchemaAction_K2Event(FText Category,FText MenuDescription,FText Tooltip,int32 const Grouping)
```

AST · строки 735–737

```
736 Инициализирует — : FEdGraphSchemaAction_K2TargetNode(MoveTemp(Category), MoveTemp(MenuDescription), MoveTemp(Tooltip), Grouping)
737 Пустое тело функции.
```

<a id="sym-1007246"></a>

## FEdGraphSchemaAction_K2Event::StaticGetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 744 · function

```
FName FEdGraphSchemaAction_K2Event::StaticGetTypeId()
```

AST · строки 744–748

```
746 Объявляет — static FName Type("FEdGraphSchemaAction_K2Event");
747 Возвращает Type
```

<a id="sym-1007247"></a>

## FEdGraphSchemaAction_K2Event::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 751 · function

```
FName FEdGraphSchemaAction_K2Event::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–751

```
751 Возвращает StaticGetTypeId()
```

<a id="sym-1007248"></a>

## FEdGraphSchemaAction_K2Event::IsParentable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 752 · function

```
bool FEdGraphSchemaAction_K2Event::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 752–752

```
752 Возвращает true
```

<a id="sym-1007249"></a>

## FEdGraphSchemaAction_K2InputAction::FEdGraphSchemaAction_K2InputAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 773 · function

```
GENERATED_USTRUCT_BODY () FEdGraphSchemaAction_K2InputAction::FEdGraphSchemaAction_K2InputAction()
```

AST · строки 773–775

```
774 Инициализирует — : FEdGraphSchemaAction_K2TargetNode()
775 Пустое тело функции.
```

<a id="sym-1007250"></a>

## FEdGraphSchemaAction_K2InputAction::FEdGraphSchemaAction_K2InputAction

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 785 · function

```
FEdGraphSchemaAction_K2InputAction::FEdGraphSchemaAction_K2InputAction(FText Category,FText MenuDescription,FText Tooltip,int32 const Grouping)
```

AST · строки 785–787

```
786 Инициализирует — : FEdGraphSchemaAction_K2TargetNode(MoveTemp(Category), MoveTemp(MenuDescription), MoveTemp(Tooltip), Grouping)
787 Пустое тело функции.
```

<a id="sym-1007251"></a>

## FEdGraphSchemaAction_K2InputAction::StaticGetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 794 · function

```
FName FEdGraphSchemaAction_K2InputAction::StaticGetTypeId()
```

AST · строки 794–798

```
796 Объявляет — static FName Type("FEdGraphSchemaAction_K2InputAction");
797 Возвращает Type
```

<a id="sym-1007252"></a>

## FEdGraphSchemaAction_K2InputAction::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 801 · function

```
FName FEdGraphSchemaAction_K2InputAction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–801

```
801 Возвращает StaticGetTypeId()
```

<a id="sym-1007253"></a>

## FEdGraphSchemaAction_K2InputAction::IsParentable

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 802 · function

```
bool FEdGraphSchemaAction_K2InputAction::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 802–802

```
802 Возвращает true
```

<a id="sym-1007254"></a>

## FEdGraphSchemaAction_K2Delegate::StaticGetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 818 · function

```
FName FEdGraphSchemaAction_K2Delegate::StaticGetTypeId()
```

AST · строки 818–818

```
818 Объявляет — static FName Type("FEdGraphSchemaAction_K2Delegate");
818 Возвращает Type
```

<a id="sym-1007255"></a>

## FEdGraphSchemaAction_K2Delegate::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 819 · function

```
FName FEdGraphSchemaAction_K2Delegate::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–819

```
819 Возвращает StaticGetTypeId()
```

<a id="sym-1007256"></a>

## FEdGraphSchemaAction_K2Delegate::FEdGraphSchemaAction_K2Delegate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 824 · function

```
FEdGraphSchemaAction_K2Delegate::FEdGraphSchemaAction_K2Delegate()
```

AST · строки 824–827

```
825 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase() , EdGraph(nullptr)
827 Пустое тело функции.
```

<a id="sym-1007257"></a>

## FEdGraphSchemaAction_K2Delegate::FEdGraphSchemaAction_K2Delegate

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 829 · function

```
FEdGraphSchemaAction_K2Delegate::FEdGraphSchemaAction_K2Delegate(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const int32 InSectionID)
```

AST · строки 829–832

```
830 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, InSectionID) , EdGraph(nullptr)
832 Пустое тело функции.
```

<a id="sym-1007258"></a>

## FEdGraphSchemaAction_K2Delegate::GetDelegateName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 834 · function

```
FName FEdGraphSchemaAction_K2Delegate::GetDelegateName() const
```

Возвращает результат GetVariableName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает GetVariableName()
```

<a id="sym-1007259"></a>

## FEdGraphSchemaAction_K2Delegate::GetDelegateClass

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 839 · function

```
UClass * FEdGraphSchemaAction_K2Delegate::GetDelegateClass() const
```

Возвращает результат GetVariableClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает GetVariableClass()
```

<a id="sym-1007260"></a>

## FEdGraphSchemaAction_K2Delegate::GetDelegateProperty

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 844 · function

```
FMulticastDelegateProperty * FEdGraphSchemaAction_K2Delegate::GetDelegateProperty() const
```

AST · строки 844–847

```
846 Возвращает FindFProperty<FMulticastDelegateProperty>(GetVariableClass(), GetVariableName())
```

<a id="sym-1007261"></a>

## FEdGraphSchemaAction_K2Delegate::IsA

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2_Actions.h, строка 849 · function

```
bool FEdGraphSchemaAction_K2Delegate::IsA(const FName & InType) const
```

AST · строки 849–852

```
851 Возвращает InType == GetTypeId() || InType == FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()
```

<a id="sym-1007262"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 49 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnUserDefinedPinRenamed,UK2Node *,FName,FName)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserDefinedPinRenamed,UK2Node *,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1007263"></a>

## FOldOptionalPinSettings::FOldOptionalPinSettings

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 63 · function

```
FOldOptionalPinSettings::FOldOptionalPinSettings(bool bInOldVisibility,bool bInIsOldOverrideEnabled,bool bInIsOldSetValuePinVisible,bool bInIsOldOverridePinVisible)
```

AST · строки 63–68

```
64 Инициализирует — : bOldVisibility(bInOldVisibility) , bIsOldOverrideEnabled(bInIsOldOverrideEnabled) , bIsOldSetValuePinVisible(bInIsOldSetValuePinVisible) , bIsOldOverridePinVisible(bInIsOldOverridePinVisible)
68 Пустое тело функции.
```

<a id="sym-1007264"></a>

## FOptionalPinFromProperty::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 74 · prototype

```
FOptionalPinFromProperty::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1007265"></a>

## FOptionalPinFromProperty::FOptionalPinFromProperty

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 115 · function

```
FOptionalPinFromProperty::FOptionalPinFromProperty()
```

AST · строки 115–125

```
116 Инициализирует — : bShowPin(false) , bCanToggleVisibility(false) , bPropertyIsCustomized(false) , bHasOverridePin(false) , bIsMarkedForAdvancedDisplay(false) , bIsOverrideEnabled(true) , bIsSetValuePinVisible(true) , bIsOverridePinVisible(true)
124 Пустое тело функции.
```

<a id="sym-1007266"></a>

## FOptionalPinFromProperty::FOptionalPinFromProperty

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 127 · function

```
FOptionalPinFromProperty::FOptionalPinFromProperty(FName InPropertyName,bool bInShowPin,bool bInCanToggleVisibility,const FString & InFriendlyName,const FText & InTooltip,bool bInPropertyIsCustomized,FName InCategoryName,bool bInHasOverridePin)
```

AST · строки 127–143

```
128 Инициализирует — : PropertyName(InPropertyName) , PropertyFriendlyName(InFriendlyName) #if WITH_EDITORONLY_DATA , PropertyTooltip(InTooltip) #endif , CategoryName(InCategoryName) , bShowPin(bInShowPin) , bCanToggleVisibility(bInCanToggleVisibility) , bPropertyIsCustomized(bInPropertyIsCustomized) , bHasOverridePin(bInHasOverridePin) , bIsMarkedForAdvancedDisplay(false) , bIsOverrideEnabled(true) , bIsSetValuePinVisible(true) , bIsOverridePinVisible(true)
142 Пустое тело функции.
```

<a id="sym-1007267"></a>

## FOptionalPinManager::~FOptionalPinManager

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 150 · prototype

```
FOptionalPinManager::~FOptionalPinManager()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1007268"></a>

## FOptionalPinManager::GetRecordDefaults

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 153 · prototype

```
UE_API void FOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010328)

Комментарий исходника

```
Should the specified property be displayed by default
```

<a id="sym-1007269"></a>

## FOptionalPinManager::CanTreatPropertyAsOptional

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 156 · prototype

```
UE_API bool FOptionalPinManager::CanTreatPropertyAsOptional(FProperty * TestProperty) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010329)

Комментарий исходника

```
Can this property be managed as an optional pin (with the ability to be shown or hidden)
```

<a id="sym-1007270"></a>

## FOptionalPinManager::RebuildPropertyList

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 164 · prototype

```
UE_API void FOptionalPinManager::RebuildPropertyList(TArray<FOptionalPinFromProperty> & Properties,UStruct * SourceStruct)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010330)

Комментарий исходника

```
Reconstructs the specified property array using the SourceStruct
@param [in,out] Properties	The property array
@param SourceStruct			The source structure to update the properties array from
@param bDefaultVisibility
```

<a id="sym-1007271"></a>

## FOptionalPinManager::CreateVisiblePins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 175 · prototype

```
UE_API void FOptionalPinManager::CreateVisiblePins(TArray<FOptionalPinFromProperty> & Properties,UStruct * SourceStruct,EEdGraphPinDirection Direction,class UK2Node * TargetNode,uint8 * StructBasePtr=nullptr,uint8 * DefaultsPtr=nullptr)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010332)

Комментарий исходника

```
Creates a pin for each visible property on the specified node
@param Properties	The property array
@param SourceStruct	The source structure to update the properties array from
@param Direction		Direction of pins to create
@param TargetNode	Node to generate pins for
@param StructBasePtr	Struct that is iterated over, to represent the current version of the data
@param DefaultsPtr	Struct that is iterated over, to represent the default version of the data, used for delta serialization
```

<a id="sym-1007272"></a>

## FOptionalPinManager::CustomizePinData

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 178 · function

```
void FOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property=NULL) const
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1007273"></a>

## FOptionalPinManager::CacheShownPins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 181 · prototype

```
UE_API void FOptionalPinManager::CacheShownPins(const TArray<FOptionalPinFromProperty> & OptionalPins,TArray<FName> & OldShownPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010333)

Комментарий исходника

```
Helper function to make consistent behavior between nodes that use optional pins
```

<a id="sym-1007274"></a>

## FOptionalPinManager::EvaluateOldShownPins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 184 · prototype

```
UE_API void FOptionalPinManager::EvaluateOldShownPins(const TArray<FOptionalPinFromProperty> & OptionalPins,TArray<FName> & OldShownPins,UK2Node * Node)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010334)

Комментарий исходника

```
Helper function to make consistent behavior between nodes that use optional pins
```

<a id="sym-1007275"></a>

## FOptionalPinManager::PostInitNewPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 188 · function

```
void FOptionalPinManager::PostInitNewPin(UEdGraphPin * Pin,FOptionalPinFromProperty & Record,int32 ArrayIndex,FProperty * Property,uint8 * PropertyAddress,uint8 * DefaultPropertyAddress) const
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1007276"></a>

## FOptionalPinManager::PostRemovedOldPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 189 · function

```
void FOptionalPinManager::PostRemovedOldPin(FOptionalPinFromProperty & Record,int32 ArrayIndex,FProperty * Property,uint8 * PropertyAddress,uint8 * DefaultPropertyAddress) const
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1007277"></a>

## FOptionalPinManager::RebuildProperty

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 190 · prototype

```
UE_API void FOptionalPinManager::RebuildProperty(FProperty * TestProperty,FName CategoryName,TArray<FOptionalPinFromProperty> & Properties,UStruct * SourceStruct,TMap<FName,FOldOptionalPinSettings> & OldSettings)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010331)

<a id="sym-1007278"></a>

## UK2Node::PreEditChange

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 210 · prototype

```
void UK2Node::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010272)

Комментарий исходника

```
UObject interface
```

<a id="sym-1007279"></a>

## UK2Node::PostLoad

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 211 · prototype

```
void UK2Node::PostLoad()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010273)

<a id="sym-1007280"></a>

## UK2Node::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 212 · prototype

```
void UK2Node::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010274)

<a id="sym-1007281"></a>

## UK2Node::HasNonEditorOnlyReferences

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 213 · prototype

```
bool UK2Node::HasNonEditorOnlyReferences() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010275)

<a id="sym-1007282"></a>

## UK2Node::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 217 · prototype

```
void UK2Node::ReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010291)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007283"></a>

## UK2Node::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 218 · prototype

```
FLinearColor UK2Node::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010323)

<a id="sym-1007284"></a>

## UK2Node::AutowireNewNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 219 · prototype

```
void UK2Node::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010280)

<a id="sym-1007285"></a>

## UK2Node::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 220 · prototype

```
void UK2Node::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010283)

<a id="sym-1007286"></a>

## UK2Node::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 221 · prototype

```
UObject * UK2Node::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010285)

<a id="sym-1007287"></a>

## UK2Node::CanJumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 222 · prototype

```
bool UK2Node::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010286)

<a id="sym-1007288"></a>

## UK2Node::JumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 223 · prototype

```
void UK2Node::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010287)

<a id="sym-1007289"></a>

## UK2Node::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 224 · prototype

```
FString UK2Node::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010340)

<a id="sym-1007290"></a>

## UK2Node::GetPinHoverText

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 225 · prototype

```
void UK2Node::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010341)

<a id="sym-1007291"></a>

## UK2Node::ShowPaletteIconOnNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 226 · function

```
bool UK2Node::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–226

```
226 Возвращает true
```

<a id="sym-1007292"></a>

## UK2Node::CanSplitPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 227 · prototype

```
bool UK2Node::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010316)

<a id="sym-1007293"></a>

## UK2Node::GetPassThroughPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 228 · prototype

```
UEdGraphPin * UK2Node::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010337)

<a id="sym-1007294"></a>

## UK2Node::IsInDevelopmentMode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 229 · prototype

```
bool UK2Node::IsInDevelopmentMode() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010338)

<a id="sym-1007295"></a>

## UK2Node::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 230 · prototype

```
void UK2Node::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010309)

<a id="sym-1007296"></a>

## UK2Node::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 231 · prototype

```
FString UK2Node::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010310)

<a id="sym-1007297"></a>

## UK2Node::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 241 · prototype

```
void UK2Node::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010289)

Комментарий исходника

```
Reallocate pins during reconstruction; by default ignores the old pins and calls AllocateDefaultPins()
If you override this to create additional pins you likely need to call RestoreSplitPins to restore any
pins that have been split (e.g. a vector pin split into its components)
```

<a id="sym-1007298"></a>

## UK2Node::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 244 · function

```
bool UK2Node::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 244–244

```
244 Возвращает false
```

<a id="sym-1007299"></a>

## UK2Node::CanPlaceBreakpoints

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 247 · prototype

```
bool UK2Node::CanPlaceBreakpoints() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010288)

Комментарий исходника

```
Returns whether this node can have breakpoints placed on it in the debugger
```

<a id="sym-1007300"></a>

## UK2Node::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 250 · function

```
bool UK2Node::DrawNodeAsEntry() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–250

```
250 Возвращает false
```

<a id="sym-1007301"></a>

## UK2Node::DrawNodeAsExit

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 253 · function

```
bool UK2Node::DrawNodeAsExit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 253–253

```
253 Возвращает false
```

<a id="sym-1007302"></a>

## UK2Node::DrawNodeAsVariable

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 256 · function

```
bool UK2Node::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–256

```
256 Возвращает false
```

<a id="sym-1007303"></a>

## UK2Node::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 259 · function

```
bool UK2Node::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 259–259

```
259 Возвращает false
```

<a id="sym-1007304"></a>

## UK2Node::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 262 · function

```
FText UK2Node::GetCompactNodeTitle() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::FullTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает GetNodeTitle(ENodeTitleType::FullTitle)
```

<a id="sym-1007305"></a>

## UK2Node::GetToolTipHeading

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 265 · prototype

```
FText UK2Node::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010278)

<a id="sym-1007306"></a>

## UK2Node::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 270 · function

```
bool UK2Node::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 270–270

```
270 Возвращает false
```

<a id="sym-1007307"></a>

## UK2Node::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 273 · function

```
bool UK2Node::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–273

```
273 Возвращает false
```

<a id="sym-1007308"></a>

## UK2Node::CanEverInsertExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 276 · function

```
bool UK2Node::CanEverInsertExecutionPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 276–276

```
276 Возвращает false
```

<a id="sym-1007309"></a>

## UK2Node::CanEverRemoveExecutionPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 279 · function

```
bool UK2Node::CanEverRemoveExecutionPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–279

```
279 Возвращает false
```

<a id="sym-1007310"></a>

## UK2Node::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 282 · function

```
void UK2Node::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-1007311"></a>

## UK2Node::CreatePinsForFunctionEntryExit

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 292 · prototype

```
bool UK2Node::CreatePinsForFunctionEntryExit(const UFunction * Function,bool bForFunctionEntry)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010279)

Комментарий исходника

```
Creates the pins required for a function entry or exit node (only inputs as outputs or outputs as inputs respectively)

@param	Function	The function being implemented that the entry or exit nodes are for.
@param	bForFunctionEntry	True indicates a function entry node, false indicates an exit node.

@return	true on success.
```

<a id="sym-1007312"></a>

## UK2Node::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 295 · prototype

```
void UK2Node::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010318)

Комментарий исходника

```
Expands a node while compiling, which may add additional nodes or delete this node
```

<a id="sym-1007313"></a>

## UK2Node::ClearCachedBlueprintData

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 298 · function

```
void UK2Node::ClearCachedBlueprintData(UBlueprint * Blueprint)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1007314"></a>

## UK2Node::ConvertDeprecatedNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 301 · function

```
void UK2Node::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1007315"></a>

## UK2Node::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 303 · function

```
class:FNodeHandlingFunctor * UK2Node::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 303–303

```
303 Возвращает nullptr
```

<a id="sym-1007316"></a>

## UK2Node::ExpandSplitPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 305 · prototype

```
UK2Node * UK2Node::ExpandSplitPin(class FKismetCompilerContext * CompilerContext,UEdGraph * SourceGraph,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010317)

<a id="sym-1007317"></a>

## UK2Node::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 312 · function

```
bool UK2Node::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–312

```
312 Возвращает false
```

<a id="sym-1007318"></a>

## UK2Node::IsNodeRootSet

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 315 · function

```
bool UK2Node::IsNodeRootSet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–315

```
315 Возвращает false
```

<a id="sym-1007319"></a>

## UK2Node::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 318 · prototype

```
void UK2Node::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010290)

Комментарий исходника

```
Called at the end of ReconstructNode, allows node specific work to be performed
```

<a id="sym-1007320"></a>

## UK2Node::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 321 · function

```
bool UK2Node::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 321–321

```
321 Возвращает false
```

<a id="sym-1007321"></a>

## UK2Node::HasValidBlueprint

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 328 · prototype

```
bool UK2Node::HasValidBlueprint() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010320)

Комментарий исходника

```
Return true if this node has a valid blueprint outer, or false otherwise.
This is useful for checking validity of the node for UI list refreshes, 
which may operate on stale nodes for a frame until the list is refreshed.
```

<a id="sym-1007322"></a>

## UK2Node::GetBlueprint

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 331 · prototype

```
UBlueprint * UK2Node::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010321)

Комментарий исходника

```
Get the Blueprint object to which this node belongs. This will return null if HasValidBlueprint is false
```

<a id="sym-1007323"></a>

## UK2Node::GetBlueprintChecked

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 334 · prototype

```
TNotNull<UBlueprint * > UK2Node::GetBlueprintChecked() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010322)

Комментарий исходника

```
Get the Blueprint object to which this node belongs. This will assert if HasValidBlueprint is false
```

<a id="sym-1007324"></a>

## UK2Node::GetExecPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 337 · prototype

```
UEdGraphPin * UK2Node::GetExecPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010335)

Комментарий исходника

```
Get the input execution pin of this node (if one exists)
```

<a id="sym-1007325"></a>

## UK2Node::GetThenPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 340 · prototype

```
UEdGraphPin * UK2Node::GetThenPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010336)

Комментарий исходника

```
Get the output then pin of this node (if one exists)
```

<a id="sym-1007326"></a>

## UK2Node::GetReferencedLevelActor

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 347 · function

```
AActor * UK2Node::GetReferencedLevelActor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 347–347

```
347 Возвращает nullptr
```

<a id="sym-1007327"></a>

## UK2Node::CanCreateUnderSpecifiedSchema

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 350 · prototype

```
bool UK2Node::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010339)

Комментарий исходника

```
Can this node be created under the specified schema
```

<a id="sym-1007328"></a>

## UK2Node::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 353 · function

```
UClass * UK2Node::GetDynamicBindingClass() const
```

AST · строки 353–353

```
353 Возвращает NULL
```

<a id="sym-1007329"></a>

## UK2Node::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 356 · function

```
void UK2Node::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

Границы Ctags · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1007330"></a>

## UK2Node::RenameUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 359 · prototype

```
ERenamePinResult UK2Node::RenameUserDefinedPin(const FName OldName,const FName NewName,bool bTest=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010324)

Комментарий исходника

```
Renames a user defined pin and broadcasts the result to any OnUserDefinedPinRenamed listeners on success (if bTest is false)
```

<a id="sym-1007331"></a>

## UK2Node::OnUserDefinedPinRenamed

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 362 · prototype

```
FOnUserDefinedPinRenamed & UK2Node::OnUserDefinedPinRenamed()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010326)

Комментарий исходника

```
Retrieves a delegate that is called when a user-defined pin on this node is renamed
```

<a id="sym-1007332"></a>

## UK2Node::InsertNewNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 371 · prototype

```
void UK2Node::InsertNewNode(UEdGraphPin * FromPin,UEdGraphPin * NewLinkPin,TSet<UEdGraphNode * > & OutNodeList)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010281)

Комментарий исходника

```
Handles inserting the node between the FromPin and what the FromPin was original connected to

@param FromPin			The pin this node is being spawned from
@param NewLinkPin		The new pin the FromPin will connect to
@param OutNodeList		Any nodes that are modified will get added to this list for notification purposes
```

<a id="sym-1007333"></a>

## UK2Node::AllowMultipleSelfs

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 374 · function

```
bool UK2Node::AllowMultipleSelfs(bool bInputAsArray) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 374–374

```
374 Возвращает false
```

<a id="sym-1007334"></a>

## UK2Node::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 377 · function

```
FName UK2Node::GetCornerIcon() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает FName()
```

<a id="sym-1007335"></a>

## UK2Node::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 380 · function

```
bool UK2Node::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 380–380

```
380 Возвращает false
```

<a id="sym-1007336"></a>

## UK2Node::EarlyValidation

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 383 · prototype

```
void UK2Node::EarlyValidation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010308)

Комментарий исходника

```
This function if used for nodes that needs CDO for validation (Called before expansion)
```

<a id="sym-1007337"></a>

## UK2Node::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 386 · prototype

```
void UK2Node::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010282)

Комментарий исходника

```
This function returns an arbitrary number of attributes that describe this node for analytics events
```

<a id="sym-1007338"></a>

## UK2Node::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 389 · function

```
void UK2Node::PreloadRequiredAssets()
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-1007339"></a>

## UK2Node::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 399 · function

```
void UK2Node::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 399–399

```
399 Пустое тело функции.
```

<a id="sym-1007340"></a>

## UK2Node::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 407 · function

```
FText UK2Node::GetMenuCategory() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–407

```
407 Возвращает FText::GetEmpty()
```

<a id="sym-1007341"></a>

## UK2Node::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 420 · function

```
FBlueprintNodeSignature UK2Node::GetSignature() const
```

AST · строки 420–420

```
420 Возвращает FBlueprintNodeSignature(GetClass())
```

<a id="sym-1007342"></a>

## UK2Node::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 429 · function

```
int32 UK2Node::GetNodeRefreshPriority() const
```

AST · строки 429–429

```
429 Возвращает EBaseNodeRefreshPriority::Normal
```

<a id="sym-1007343"></a>

## UK2Node::DoesWildcardPinAcceptContainer

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 431 · prototype

```
bool UK2Node::DoesWildcardPinAcceptContainer(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010298)

<a id="sym-1007344"></a>

## UK2Node::DoesInputWildcardPinAcceptArray

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 432 · function

```
bool UK2Node::DoesInputWildcardPinAcceptArray(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 432–432

```
432 Возвращает true
```

<a id="sym-1007345"></a>

## UK2Node::DoesOutputWildcardPinAcceptContainer

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 433 · function

```
bool UK2Node::DoesOutputWildcardPinAcceptContainer(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 433–433

```
433 Возвращает true
```

<a id="sym-1007346"></a>

## UK2Node::HandleVariableRenamed

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 436 · function

```
void UK2Node::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 436–436

```
436 Пустое тело функции.
```

<a id="sym-1007347"></a>

## UK2Node::ReferencesVariable

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 439 · function

```
bool UK2Node::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 439–439

```
439 Возвращает false
```

<a id="sym-1007348"></a>

## UK2Node::HandleFunctionRenamed

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 442 · function

```
void UK2Node::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1007349"></a>

## UK2Node::ReferencesFunction

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 445 · function

```
bool UK2Node::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 445–445

```
445 Возвращает false
```

<a id="sym-1007350"></a>

## UK2Node::ReplaceReferences

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 454 · function

```
void UK2Node::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

AST · строки 454–454

```
454 Пустое тело функции.
```

<a id="sym-1007351"></a>

## UK2Node::ExpandSplitPins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 457 · prototype

```
void UK2Node::ExpandSplitPins(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010319)

Комментарий исходника

```
Helper function for ExpandNode(), allowing other contexts to call pin expansion alone
```

<a id="sym-1007352"></a>

## UK2Node::IsLatentForMacros

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 460 · function

```
bool UK2Node::IsLatentForMacros() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 460–460

```
460 Возвращает false
```

<a id="sym-1007353"></a>

## UK2Node::ReconstructSinglePin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 477 · prototype

```
void UK2Node::ReconstructSinglePin(UEdGraphPin * NewPin,UEdGraphPin * OldPin,ERedirectType RedirectType)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010299)

Комментарий исходника

```
Handles the actual reconstruction (copying data, links, name, etc...) from two pins that have already been matched together
```

<a id="sym-1007354"></a>

## UK2Node::RewireOldPinsToNewPins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 480 · prototype

```
void UK2Node::RewireOldPinsToNewPins(TArray<UEdGraphPin * > & InOldPins,TArray<UEdGraphPin * > & InNewPins,TMap<UEdGraphPin *,UEdGraphPin * > * NewPinToOldPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010311)

Комментарий исходника

```
Helper function to rewire old pins to new pins during node reconstruction (or other regeneration of pins)
```

<a id="sym-1007355"></a>

## UK2Node::DestroyPinList

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 483 · prototype

```
void UK2Node::DestroyPinList(TArray<UEdGraphPin * > & InPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010315)

Комментарий исходника

```
Helper function to properly destroy a set of pins
```

<a id="sym-1007356"></a>

## UK2Node::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 486 · prototype

```
ERedirectType UK2Node::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010296)

Комментарий исходника

```
Whether or not two pins match for purposes of reconnection after reconstruction.  This allows pins that may have had their names changed via reconstruction to be matched to their old values on a node-by-node basis, if needed
```

<a id="sym-1007357"></a>

## UK2Node::GetRedirectPinNames

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 489 · prototype

```
void UK2Node::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010293)

Комментарий исходника

```
Determines what the possible redirect pin names are *
```

<a id="sym-1007358"></a>

## UK2Node::RenameUserDefinedPinImpl

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 492 · prototype

```
ERenamePinResult UK2Node::RenameUserDefinedPinImpl(const FName OldName,const FName NewName,bool bTest)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010327)

Комментарий исходника

```
Implementation function that renames an existing pin on the node. Does not broadcast notifications.
```

<a id="sym-1007359"></a>

## UK2Node::BroadcastUserDefinedPinRenamed

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 495 · prototype

```
void UK2Node::BroadcastUserDefinedPinRenamed(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010325)

Комментарий исходника

```
Attempt to broadcast an event for a user-defined pin being renamed on this node
```

<a id="sym-1007360"></a>

## UK2Node::ShouldRedirectParam

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 502 · prototype

```
ERedirectType UK2Node::ShouldRedirectParam(const TArray<FString> & OldPinNames,FName & NewPinName,const UK2Node * NewPinNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010294)

Комментарий исходника

```
Searches ParamRedirect Map and find if there is matching new param

returns the redirect type
```

<a id="sym-1007361"></a>

## UK2Node::RestoreSplitPins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 505 · prototype

```
void UK2Node::RestoreSplitPins(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010295)

Комментарий исходника

```
Helper function to restore Split Pins after ReallocatePinsDuringReconstruction, call after recreating all pins to restore split pin state
```

<a id="sym-1007362"></a>

## UK2Node::Message_Note

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 512 · function

```
void UK2Node::Message_Note(const FString & Message,ArgTypes...Args) const
```

AST · строки 512–523

```
514 Объявляет — UBlueprint* OwningBP = GetBlueprint();
515 Если (OwningBP)
517   Вызывает OwningBP->Message_Note(Message, Forward<ArgTypes>(Args)...)
519 Иначе
521   Вызывает UE_LOGF(LogBlueprint, Log, "%ls", *Message)
```

<a id="sym-1007363"></a>

## UK2Node::Message_Warn

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 526 · function

```
void UK2Node::Message_Warn(const FString & Message,ArgTypes...Args) const
```

AST · строки 526–537

```
528 Объявляет — UBlueprint* OwningBP = GetBlueprint();
529 Если (OwningBP)
531   Вызывает OwningBP->Message_Warn(Message, Forward<ArgTypes>(Args)...)
533 Иначе
535   Вызывает UE_LOGF(LogBlueprint, Warning, "%ls", *Message)
```

<a id="sym-1007364"></a>

## UK2Node::Message_Error

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 540 · function

```
void UK2Node::Message_Error(const FString & Message,ArgTypes...Args) const
```

AST · строки 540–551

```
542 Объявляет — UBlueprint* OwningBP = GetBlueprint();
543 Если (OwningBP)
545   Вызывает OwningBP->Message_Error(Message, Forward<ArgTypes>(Args)...)
547 Иначе
549   Вызывает UE_LOGF(LogBlueprint, Error, "%ls", *Message)
```

<a id="sym-1007365"></a>

## UK2Node::PreloadObject

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 558 · function

```
void UK2Node::PreloadObject(UObject * ReferencedObject)
```

AST · строки 558–564

```
560 Если (ReferencedObject)
562   Вызывает ReferencedObject->ConditionalPreload()
```

<a id="sym-1007366"></a>

## UK2Node::FixupPinDefaultValues

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 567 · prototype

```
void UK2Node::FixupPinDefaultValues()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010276)

Комментарий исходника

```
Handle backwards compatible fixes on load
```

<a id="sym-1007367"></a>

## UK2Node::FixupPinStringDataReferences

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 570 · prototype

```
void UK2Node::FixupPinStringDataReferences(FArchive * SavingArchive)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010277)

Комментарий исходника

```
Fixes up structure/soft object ref pins, on both save and load
```

<a id="sym-1007368"></a>

## UK2Node::ValidateOrphanPins

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 578 · prototype

```
void UK2Node::ValidateOrphanPins(FCompilerResultsLog & MessageLog,bool bStore) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010301)

Комментарий исходника

```
Utility function to write messages about orphan nodes in to the compiler log.
bStore indicates whether to write immediately to the log, or to store as a potential message to be committed once node pruning has completed
```

<a id="sym-1007369"></a>

## UK2Node::ValidateOrphanPin

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 579 · prototype

```
void UK2Node::ValidateOrphanPin(UEdGraphPin * Pin,FCompilerResultsLog & MessageLog,bool bStore) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010302)

<a id="sym-1007370"></a>

## UK2Node::ValidateLinkedPinTypes

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 586 · prototype

```
void UK2Node::ValidateLinkedPinTypes(UEdGraphPin * OutputPin,FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010303)

Комментарий исходника

```
Checks that pins are type compatible with their links.
If there's a type mismatch (eg: due to a underlying type change), then we'll automatically
insert a conversion node into the graph if one exists between the two types.
```

<a id="sym-1007371"></a>

## UK2Node::TryInsertDefaultValueConversionNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 596 · prototype

```
bool UK2Node::TryInsertDefaultValueConversionNode(const UEdGraphPin & OldPin,UEdGraphPin & NewPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010304)

Комментарий исходника

```
If there's a type mismatch between old and new pins during rewiring *and* the old pin has a default value,
then we'll need a way to keep the old default value and convert it to the new type.
This function achieves that by inserting both a literal and a conversion node.
The literal node will use the original default value.

Returns true if the conversion was successful.
```

<a id="sym-1007372"></a>

## UK2Node::TryRewireOldPinsToNewPinsFast

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 599 · prototype

```
bool UK2Node::TryRewireOldPinsToNewPinsFast(TArray<UEdGraphPin * > & InOldPins,TArray<UEdGraphPin * > & InNewPins,TMap<UEdGraphPin *,UEdGraphPin * > * NewPinToOldPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010307)

Комментарий исходника

```
A fast pin rewiring function that does not handle split pins or orphaned pins, but safely aborts if any are found
```

<a id="sym-1007373"></a>

## UK2Node::GetBlueprintClassFromNode

Source/Editor/BlueprintGraph/Classes/K2Node.h, строка 603 · prototype

```
UClass * UK2Node::GetBlueprintClassFromNode() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010342)

Комментарий исходника

```
Util to get the generated class from a node.
```

<a id="sym-1007374"></a>

## UK2Node_ActorBoundEvent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 46 · prototype

```
void UK2Node_ActorBoundEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010361)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007375"></a>

## UK2Node_ActorBoundEvent::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 50 · prototype

```
void UK2Node_ActorBoundEvent::ReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010347)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007376"></a>

## UK2Node_ActorBoundEvent::DestroyNode

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 51 · prototype

```
void UK2Node_ActorBoundEvent::DestroyNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010348)

<a id="sym-1007377"></a>

## UK2Node_ActorBoundEvent::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 52 · prototype

```
bool UK2Node_ActorBoundEvent::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010349)

<a id="sym-1007378"></a>

## UK2Node_ActorBoundEvent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 53 · prototype

```
FText UK2Node_ActorBoundEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010350)

<a id="sym-1007379"></a>

## UK2Node_ActorBoundEvent::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 54 · prototype

```
FText UK2Node_ActorBoundEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010351)

<a id="sym-1007380"></a>

## UK2Node_ActorBoundEvent::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 55 · prototype

```
FString UK2Node_ActorBoundEvent::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010352)

<a id="sym-1007381"></a>

## UK2Node_ActorBoundEvent::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 56 · prototype

```
FString UK2Node_ActorBoundEvent::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010353)

<a id="sym-1007382"></a>

## UK2Node_ActorBoundEvent::GetReferencedLevelActor

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 60 · prototype

```
AActor * UK2Node_ActorBoundEvent::GetReferencedLevelActor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010354)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-1007383"></a>

## UK2Node_ActorBoundEvent::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 61 · function

```
bool UK2Node_ActorBoundEvent::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-1007384"></a>

## UK2Node_ActorBoundEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 62 · prototype

```
void UK2Node_ActorBoundEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010355)

<a id="sym-1007385"></a>

## UK2Node_ActorBoundEvent::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 63 · prototype

```
FNodeHandlingFunctor * UK2Node_ActorBoundEvent::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010346)

<a id="sym-1007386"></a>

## UK2Node_ActorBoundEvent::IsUsedByAuthorityOnlyDelegate

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 66 · prototype

```
bool UK2Node_ActorBoundEvent::IsUsedByAuthorityOnlyDelegate() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010360)

<a id="sym-1007387"></a>

## UK2Node_ActorBoundEvent::InitializeActorBoundEventParams

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 74 · prototype

```
void UK2Node_ActorBoundEvent::InitializeActorBoundEventParams(AActor * InEventOwner,const FMulticastDelegateProperty * InDelegateProperty)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010356)

Комментарий исходника

```
Initialized the members of the node, given the specified owner and delegate property.  This will fill out all the required members for the event, such as CustomFunctionName

@param InEventOwner			The target for this bound event
@param InDelegateProperty	The multicast delegate property associated with the event, which will have a delegate added to it in the level script actor, matching its signature
```

<a id="sym-1007388"></a>

## UK2Node_ActorBoundEvent::GetTargetDelegateProperty

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 77 · prototype

```
FMulticastDelegateProperty * UK2Node_ActorBoundEvent::GetTargetDelegateProperty() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010357)

Комментарий исходника

```
Return the delegate property that this event is bound to
```

<a id="sym-1007389"></a>

## UK2Node_ActorBoundEvent::GetTargetDelegatePropertyFromSkel

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 78 · prototype

```
FMulticastDelegateProperty * UK2Node_ActorBoundEvent::GetTargetDelegatePropertyFromSkel() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010358)

<a id="sym-1007390"></a>

## UK2Node_ActorBoundEvent::GetTargetDelegateDisplayName

Source/Editor/BlueprintGraph/Classes/K2Node_ActorBoundEvent.h, строка 81 · prototype

```
FText UK2Node_ActorBoundEvent::GetTargetDelegateDisplayName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010359)

Комментарий исходника

```
Gets the proper display name for the property
```

<a id="sym-1007391"></a>

## UK2Node_AddComponent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 48 · prototype

```
void UK2Node_AddComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010363)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007392"></a>

## UK2Node_AddComponent::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 52 · prototype

```
void UK2Node_AddComponent::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010364)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007393"></a>

## UK2Node_AddComponent::DestroyNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 53 · prototype

```
void UK2Node_AddComponent::DestroyNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010373)

<a id="sym-1007394"></a>

## UK2Node_AddComponent::PrepareForCopying

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 54 · prototype

```
void UK2Node_AddComponent::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010374)

<a id="sym-1007395"></a>

## UK2Node_AddComponent::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 55 · prototype

```
void UK2Node_AddComponent::PostPasteNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010375)

<a id="sym-1007396"></a>

## UK2Node_AddComponent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 56 · prototype

```
FText UK2Node_AddComponent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010376)

<a id="sym-1007397"></a>

## UK2Node_AddComponent::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 57 · prototype

```
FString UK2Node_AddComponent::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010377)

<a id="sym-1007398"></a>

## UK2Node_AddComponent::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 58 · prototype

```
FString UK2Node_AddComponent::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010378)

<a id="sym-1007399"></a>

## UK2Node_AddComponent::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 59 · prototype

```
bool UK2Node_AddComponent::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010379)

<a id="sym-1007400"></a>

## UK2Node_AddComponent::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 60 · prototype

```
void UK2Node_AddComponent::ReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010380)

<a id="sym-1007401"></a>

## UK2Node_AddComponent::FindDiffs

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 61 · prototype

```
void UK2Node_AddComponent::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010381)

<a id="sym-1007402"></a>

## UK2Node_AddComponent::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 65 · prototype

```
void UK2Node_AddComponent::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010370)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-1007403"></a>

## UK2Node_AddComponent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 66 · prototype

```
void UK2Node_AddComponent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010371)

<a id="sym-1007404"></a>

## UK2Node_AddComponent::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 67 · prototype

```
void UK2Node_AddComponent::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010369)

<a id="sym-1007405"></a>

## UK2Node_AddComponent::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 68 · prototype

```
void UK2Node_AddComponent::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010382)

<a id="sym-1007406"></a>

## UK2Node_AddComponent::AllocateDefaultPinsWithoutExposedVariables

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 71 · prototype

```
void UK2Node_AddComponent::AllocateDefaultPinsWithoutExposedVariables()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010368)

<a id="sym-1007407"></a>

## UK2Node_AddComponent::AllocatePinsForExposedVariables

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 72 · prototype

```
void UK2Node_AddComponent::AllocatePinsForExposedVariables()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010365)

<a id="sym-1007408"></a>

## UK2Node_AddComponent::GetTemplateNamePinChecked

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 74 · function

```
UEdGraphPin * UK2Node_AddComponent::GetTemplateNamePinChecked() const
```

AST · строки 74–79

```
76 Объявляет — UEdGraphPin* FoundPin = GetTemplateNamePin();
77 Вызывает check(FoundPin != NULL)
78 Возвращает FoundPin
```

<a id="sym-1007409"></a>

## UK2Node_AddComponent::GetRelativeTransformPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 81 · function

```
UEdGraphPin * UK2Node_AddComponent::GetRelativeTransformPin() const
```

Возвращает результат FindPinChecked с аргументами NAME_RelativeTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FindPinChecked(NAME_RelativeTransform)
```

<a id="sym-1007410"></a>

## UK2Node_AddComponent::GetManualAttachmentPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 86 · function

```
UEdGraphPin * UK2Node_AddComponent::GetManualAttachmentPin() const
```

Возвращает результат FindPinChecked с аргументами NAME_ManualAttachment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FindPinChecked(NAME_ManualAttachment)
```

<a id="sym-1007411"></a>

## UK2Node_AddComponent::GetTemplateFromNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 92 · prototype

```
UActorComponent * UK2Node_AddComponent::GetTemplateFromNode() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010372)

Комментарий исходника

```
Tries to get a template object from this node.
```

<a id="sym-1007412"></a>

## UK2Node_AddComponent::MakeNewComponentTemplateName

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 95 · prototype

```
FName UK2Node_AddComponent::MakeNewComponentTemplateName(UObject * InOuter,UClass * InComponentClass)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010383)

Комментарий исходника

```
Helper method used to generate a new, unique component template name.
```

<a id="sym-1007413"></a>

## UK2Node_AddComponent::MakeNewComponentTemplate

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 98 · prototype

```
void UK2Node_AddComponent::MakeNewComponentTemplate()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010384)

Комментарий исходника

```
Helper method used to instantiate a new component template after duplication.
```

<a id="sym-1007414"></a>

## UK2Node_AddComponent::GetAddComponentFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 101 · prototype

```
FName UK2Node_AddComponent::GetAddComponentFunctionName()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010366)

Комментарий исходника

```
Static name of function to call
```

<a id="sym-1007415"></a>

## UK2Node_AddComponent::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 105 · function

```
bool UK2Node_AddComponent::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1007416"></a>

## UK2Node_AddComponent::GetTemplateNamePin

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 109 · function

```
UEdGraphPin * UK2Node_AddComponent::GetTemplateNamePin() const
```

AST · строки 109–112

```
111 Возвращает FindPin(TEXT("TemplateName"))
```

<a id="sym-1007417"></a>

## UK2Node_AddComponent::GetSpawnedType

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponent.h, строка 114 · prototype

```
UClass * UK2Node_AddComponent::GetSpawnedType() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010367)

<a id="sym-1007418"></a>

## UK2Node_AddComponentByClass::UK2Node_AddComponentByClass

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 31 · prototype

```
UE_API UK2Node_AddComponentByClass::UK2Node_AddComponentByClass(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010385)

<a id="sym-1007419"></a>

## UK2Node_AddComponentByClass::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 34 · prototype

```
UE_API void UK2Node_AddComponentByClass::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010386)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1007420"></a>

## UK2Node_AddComponentByClass::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 35 · prototype

```
UE_API void UK2Node_AddComponentByClass::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010399)

<a id="sym-1007421"></a>

## UK2Node_AddComponentByClass::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 36 · prototype

```
UE_API void UK2Node_AddComponentByClass::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010393)

<a id="sym-1007422"></a>

## UK2Node_AddComponentByClass::CreatePinsForClass

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 40 · prototype

```
UE_API void UK2Node_AddComponentByClass::CreatePinsForClass(UClass * InClass,TArray<UEdGraphPin * > * OutClassPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010394)

Комментарий исходника

```
~ Begin UK2Node_ConstructObjectFromClass Interface
```

<a id="sym-1007423"></a>

## UK2Node_AddComponentByClass::GetBaseNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 43 · prototype

```
UE_API FText UK2Node_AddComponentByClass::GetBaseNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010388)

<a id="sym-1007424"></a>

## UK2Node_AddComponentByClass::GetDefaultNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 44 · prototype

```
UE_API FText UK2Node_AddComponentByClass::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010389)

<a id="sym-1007425"></a>

## UK2Node_AddComponentByClass::GetNodeTitleFormat

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 45 · prototype

```
UE_API FText UK2Node_AddComponentByClass::GetNodeTitleFormat() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010390)

<a id="sym-1007426"></a>

## UK2Node_AddComponentByClass::GetClassPinBaseClass

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 46 · prototype

```
UE_API UClass * UK2Node_AddComponentByClass::GetClassPinBaseClass() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010391)

<a id="sym-1007427"></a>

## UK2Node_AddComponentByClass::IsSpawnVarPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 47 · prototype

```
UE_API bool UK2Node_AddComponentByClass::IsSpawnVarPin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010398)

<a id="sym-1007428"></a>

## UK2Node_AddComponentByClass::GetRelativeTransformPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 50 · prototype

```
UE_API UEdGraphPin * UK2Node_AddComponentByClass::GetRelativeTransformPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010395)

<a id="sym-1007429"></a>

## UK2Node_AddComponentByClass::GetManualAttachmentPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 51 · prototype

```
UE_API UEdGraphPin * UK2Node_AddComponentByClass::GetManualAttachmentPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010396)

<a id="sym-1007430"></a>

## UK2Node_AddComponentByClass::IsSceneComponent

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 54 · prototype

```
UE_API bool UK2Node_AddComponentByClass::IsSceneComponent() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010397)

Комментарий исходника

```
Returns true if the currently selected or linked class is known to be a scene component
```

<a id="sym-1007431"></a>

## UK2Node_AddComponentByClass::SetSceneComponentPinsHidden

Source/Editor/BlueprintGraph/Classes/K2Node_AddComponentByClass.h, строка 57 · prototype

```
UE_API void UK2Node_AddComponentByClass::SetSceneComponentPinsHidden(bool bHidden)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010392)

Комментарий исходника

```
Utility function to set whether the scene component specific pins are hidden or not
```

<a id="sym-1007432"></a>

## UK2Node_AddDelegate::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_AddDelegate.h, строка 16 · prototype

```
void UK2Node_AddDelegate::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011666)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007433"></a>

## UK2Node_AddDelegate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_AddDelegate.h, строка 17 · prototype

```
FText UK2Node_AddDelegate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011667)

<a id="sym-1007434"></a>

## UK2Node_AddDelegate::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_AddDelegate.h, строка 21 · prototype

```
class:FNodeHandlingFunctor * UK2Node_AddDelegate::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011668)

Комментарий исходника

```
~ Begin of UK2Node Interface
```

<a id="sym-1007435"></a>

## UK2Node_AddDelegate::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_AddDelegate.h, строка 22 · prototype

```
void UK2Node_AddDelegate::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011669)

<a id="sym-1007436"></a>

## IK2Node_AddPinInterface::GetMaxInputPinsNum

Source/Editor/BlueprintGraph/Classes/K2Node_AddPinInterface.h, строка 47 · function

```
int32 IK2Node_AddPinInterface::GetMaxInputPinsNum()
```

AST · строки 47–50

```
49 Возвращает (TCHAR('Z') - TCHAR('A'))
```

<a id="sym-1007437"></a>

## IK2Node_AddPinInterface::GetNameForAdditionalPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddPinInterface.h, строка 59 · prototype

```
UE_API FName IK2Node_AddPinInterface::GetNameForAdditionalPin(int32 PinIndex)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010400)

Комментарий исходника

```
GetNameForAdditionalPin

@param PinIndex		The additional pin index to get the name of

@return FName			Name of this additional pin
```

<a id="sym-1007438"></a>

## IK2Node_AddPinInterface::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddPinInterface.h, строка 64 · prototype

```
void IK2Node_AddPinInterface::AddInputPin()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1007439"></a>

## IK2Node_AddPinInterface::CanAddPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddPinInterface.h, строка 72 · function

```
bool IK2Node_AddPinInterface::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1007440"></a>

## IK2Node_AddPinInterface::RemoveInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_AddPinInterface.h, строка 80 · function

```
void IK2Node_AddPinInterface::RemoveInputPin(UEdGraphPin * Pin)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1007441"></a>

## IK2Node_AddPinInterface::CanRemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_AddPinInterface.h, строка 89 · function

```
bool IK2Node_AddPinInterface::CanRemovePin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-1007442"></a>

## UK2Node_AssignDelegate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_AssignDelegate.h, строка 29 · prototype

```
FText UK2Node_AssignDelegate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010402)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007443"></a>

## UK2Node_AssignDelegate::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_AssignDelegate.h, строка 30 · prototype

```
FText UK2Node_AssignDelegate::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010403)

<a id="sym-1007444"></a>

## UK2Node_AssignDelegate::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_AssignDelegate.h, строка 31 · prototype

```
bool UK2Node_AssignDelegate::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010404)

<a id="sym-1007445"></a>

## UK2Node_AssignDelegate::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_AssignDelegate.h, строка 32 · prototype

```
void UK2Node_AssignDelegate::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010405)

<a id="sym-1007446"></a>

## UK2Node_AssignmentStatement::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 35 · prototype

```
void UK2Node_AssignmentStatement::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010411)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007447"></a>

## UK2Node_AssignmentStatement::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 36 · prototype

```
FText UK2Node_AssignmentStatement::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010412)

<a id="sym-1007448"></a>

## UK2Node_AssignmentStatement::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 37 · prototype

```
FText UK2Node_AssignmentStatement::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010413)

<a id="sym-1007449"></a>

## UK2Node_AssignmentStatement::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 38 · prototype

```
bool UK2Node_AssignmentStatement::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010414)

<a id="sym-1007450"></a>

## UK2Node_AssignmentStatement::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 39 · prototype

```
bool UK2Node_AssignmentStatement::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010415)

<a id="sym-1007451"></a>

## UK2Node_AssignmentStatement::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 43 · prototype

```
void UK2Node_AssignmentStatement::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010417)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007452"></a>

## UK2Node_AssignmentStatement::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 44 · prototype

```
void UK2Node_AssignmentStatement::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010416)

<a id="sym-1007453"></a>

## UK2Node_AssignmentStatement::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 45 · prototype

```
class:FNodeHandlingFunctor * UK2Node_AssignmentStatement::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010420)

<a id="sym-1007454"></a>

## UK2Node_AssignmentStatement::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 46 · prototype

```
void UK2Node_AssignmentStatement::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010421)

<a id="sym-1007455"></a>

## UK2Node_AssignmentStatement::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 47 · prototype

```
FText UK2Node_AssignmentStatement::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010422)

<a id="sym-1007456"></a>

## UK2Node_AssignmentStatement::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 48 · function

```
int32 UK2Node_AssignmentStatement::GetNodeRefreshPriority() const
```

AST · строки 48–48

```
48 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1007457"></a>

## UK2Node_AssignmentStatement::GetVariablePin

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 52 · prototype

```
UEdGraphPin * UK2Node_AssignmentStatement::GetVariablePin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010418)

Комментарий исходника

```
Get the Variable input pin
```

<a id="sym-1007458"></a>

## UK2Node_AssignmentStatement::GetValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_AssignmentStatement.h, строка 54 · prototype

```
UEdGraphPin * UK2Node_AssignmentStatement::GetValuePin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010419)

Комментарий исходника

```
Get the Value input pin
```

<a id="sym-1007459"></a>

## UK2Node_AsyncAction::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_AsyncAction.h, строка 25 · prototype

```
UE_API void UK2Node_AsyncAction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010424)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007460"></a>

## UK2Node_AsyncAction::InitializeProxyFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_AsyncAction.h, строка 29 · prototype

```
UE_API void UK2Node_AsyncAction::InitializeProxyFromFunction(const UFunction * ProxyFunction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010427)

Комментарий исходника

```
Initialize the async task from a known function *
```

<a id="sym-1007461"></a>

## UK2Node_BaseAsyncTask::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 60 · prototype

```
UE_API void UK2Node_BaseAsyncTask::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010432)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007462"></a>

## UK2Node_BaseAsyncTask::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 61 · prototype

```
UE_API FText UK2Node_BaseAsyncTask::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010429)

<a id="sym-1007463"></a>

## UK2Node_BaseAsyncTask::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 62 · prototype

```
UE_API FText UK2Node_BaseAsyncTask::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010430)

<a id="sym-1007464"></a>

## UK2Node_BaseAsyncTask::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 63 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010431)

<a id="sym-1007465"></a>

## UK2Node_BaseAsyncTask::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 64 · prototype

```
UE_API void UK2Node_BaseAsyncTask::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010449)

<a id="sym-1007466"></a>

## UK2Node_BaseAsyncTask::GetPinHoverText

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 65 · prototype

```
UE_API void UK2Node_BaseAsyncTask::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010452)

<a id="sym-1007467"></a>

## UK2Node_BaseAsyncTask::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 66 · prototype

```
UE_API FString UK2Node_BaseAsyncTask::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010453)

<a id="sym-1007468"></a>

## UK2Node_BaseAsyncTask::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 67 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010441)

<a id="sym-1007469"></a>

## UK2Node_BaseAsyncTask::IsLatentForMacros

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 68 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::IsLatentForMacros() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010442)

<a id="sym-1007470"></a>

## UK2Node_BaseAsyncTask::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 72 · prototype

```
UE_API void UK2Node_BaseAsyncTask::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010439)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007471"></a>

## UK2Node_BaseAsyncTask::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 73 · prototype

```
UE_API FName UK2Node_BaseAsyncTask::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010443)

<a id="sym-1007472"></a>

## UK2Node_BaseAsyncTask::GetToolTipHeading

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 74 · prototype

```
UE_API FText UK2Node_BaseAsyncTask::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010444)

<a id="sym-1007473"></a>

## UK2Node_BaseAsyncTask::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 75 · prototype

```
UE_API void UK2Node_BaseAsyncTask::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010446)

<a id="sym-1007474"></a>

## UK2Node_BaseAsyncTask::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 76 · prototype

```
UE_API FText UK2Node_BaseAsyncTask::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010445)

<a id="sym-1007475"></a>

## UK2Node_BaseAsyncTask::GetRedirectPinNames

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 77 · prototype

```
UE_API void UK2Node_BaseAsyncTask::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010448)

<a id="sym-1007476"></a>

## UK2Node_BaseAsyncTask::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 78 · prototype

```
UE_API ERedirectType UK2Node_BaseAsyncTask::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010450)

<a id="sym-1007477"></a>

## UK2Node_BaseAsyncTask::GetFactoryFunction

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 82 · prototype

```
UE_API UFunction * UK2Node_BaseAsyncTask::GetFactoryFunction() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010447)

Комментарий исходника

```
Returns the primary function that this node will call
```

<a id="sym-1007478"></a>

## UK2Node_BaseAsyncTask::ExpandDefaultToSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 96 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::ExpandDefaultToSelfPin(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UK2Node_CallFunction * IntermediateProxyNode)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010438)

Комментарий исходника

```
If a the DefaultToSelf pin exists then it needs an actual connection to get properly casted
during compilation.

@param CompilerContext			The current compiler context used during expansion
@param SourceGraph				The graph to place the expanded self node on
@param IntermediateProxyNode		The spawned intermediate proxy node that has a DefaultToSelfPin

@return	True if a successful connection was made to an intermediate node
		or if one was not necessary. False if a connection was failed.
```

<a id="sym-1007479"></a>

## UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::FOutputPinAndLocalVariable::FOutputPinAndLocalVariable

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 121 · function

```
UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::FOutputPinAndLocalVariable::FOutputPinAndLocalVariable(UEdGraphPin * Pin,UK2Node_TemporaryVariable * Var)
```

AST · строки 121–121

```
121 Инициализирует — : OutputPin(Pin), TempVar(Var)
121 Пустое тело функции.
```

<a id="sym-1007480"></a>

## UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::ValidDataPin

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 124 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::ValidDataPin(const UEdGraphPin * Pin,EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010434)

<a id="sym-1007481"></a>

## UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::CreateDelegateForNewFunction

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 125 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::CreateDelegateForNewFunction(UEdGraphPin * DelegateInputPin,FName FunctionName,UK2Node * CurrentNode,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010435)

<a id="sym-1007482"></a>

## UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::CopyEventSignature

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 126 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::CopyEventSignature(UK2Node_CustomEvent * CENode,UFunction * Function,const UEdGraphSchema_K2 * Schema)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010436)

<a id="sym-1007483"></a>

## UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::HandleDelegateImplementation

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 127 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::HandleDelegateImplementation(FMulticastDelegateProperty * CurrentProperty,const TArray<FBaseAsyncTaskHelper::FOutputPinAndLocalVariable> & VariableOutputs,UEdGraphPin * ProxyObjectPin,UEdGraphPin * & InOutLastThenPin,UEdGraphPin * & OutLastActivatedThenPin,UK2Node * CurrentNode,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010437)

<a id="sym-1007484"></a>

## UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::GetAsyncTaskProxyName

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 132 · prototype

```
UE_API const FName UK2Node_BaseAsyncTask::FBaseAsyncTaskHelper::GetAsyncTaskProxyName()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010433)

<a id="sym-1007485"></a>

## UK2Node_BaseAsyncTask::HandleDelegates

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 140 · prototype

```
UE_API bool UK2Node_BaseAsyncTask::HandleDelegates(const TArray<FBaseAsyncTaskHelper::FOutputPinAndLocalVariable> & VariableOutputs,UEdGraphPin * ProxyObjectPin,UEdGraphPin * & InOutLastThenPin,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010440)

Комментарий исходника

```
Expand out the logic to handle the delegate output pins
```

<a id="sym-1007486"></a>

## UK2Node_BaseAsyncTask::InvalidatePinTooltips

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 146 · function

```
void UK2Node_BaseAsyncTask::InvalidatePinTooltips()
```

Выполняет присваивание bPinTooltipsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в bPinTooltipsValid значение false
```

<a id="sym-1007487"></a>

## UK2Node_BaseAsyncTask::GeneratePinTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_BaseAsyncTask.h, строка 153 · prototype

```
UE_API void UK2Node_BaseAsyncTask::GeneratePinTooltip(UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010451)

Комментарий исходника

```
Creates hover text for the specified pin.

@param   Pin				The pin you want hover text for (should belong to this node)
```

<a id="sym-1007488"></a>

## UK2Node_BaseMCDelegate::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 27 · function

```
bool UK2Node_BaseMCDelegate::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1007489"></a>

## UK2Node_BaseMCDelegate::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 28 · prototype

```
ERedirectType UK2Node_BaseMCDelegate::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011652)

<a id="sym-1007490"></a>

## UK2Node_BaseMCDelegate::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 29 · prototype

```
FString UK2Node_BaseMCDelegate::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011656)

<a id="sym-1007491"></a>

## UK2Node_BaseMCDelegate::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 30 · prototype

```
FString UK2Node_BaseMCDelegate::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011657)

<a id="sym-1007492"></a>

## UK2Node_BaseMCDelegate::AllowMultipleSelfs

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 31 · function

```
bool UK2Node_BaseMCDelegate::AllowMultipleSelfs(bool bInputAsArray) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1007493"></a>

## UK2Node_BaseMCDelegate::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 32 · prototype

```
void UK2Node_BaseMCDelegate::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011658)

<a id="sym-1007494"></a>

## UK2Node_BaseMCDelegate::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 33 · prototype

```
void UK2Node_BaseMCDelegate::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011661)

<a id="sym-1007495"></a>

## UK2Node_BaseMCDelegate::AutowireNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 34 · prototype

```
void UK2Node_BaseMCDelegate::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011662)

<a id="sym-1007496"></a>

## UK2Node_BaseMCDelegate::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 35 · prototype

```
bool UK2Node_BaseMCDelegate::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011663)

<a id="sym-1007497"></a>

## UK2Node_BaseMCDelegate::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 36 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_BaseMCDelegate::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011664)

<a id="sym-1007498"></a>

## UK2Node_BaseMCDelegate::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 40 · prototype

```
void UK2Node_BaseMCDelegate::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011653)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007499"></a>

## UK2Node_BaseMCDelegate::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 41 · prototype

```
void UK2Node_BaseMCDelegate::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011650)

<a id="sym-1007500"></a>

## UK2Node_BaseMCDelegate::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 42 · prototype

```
bool UK2Node_BaseMCDelegate::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011651)

<a id="sym-1007501"></a>

## UK2Node_BaseMCDelegate::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 43 · prototype

```
bool UK2Node_BaseMCDelegate::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011660)

<a id="sym-1007502"></a>

## UK2Node_BaseMCDelegate::SetFromProperty

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 46 · function

```
void UK2Node_BaseMCDelegate::SetFromProperty(const FProperty * Property,bool bSelfContext,UClass * OwnerClass)
```

AST · строки 46–49

```
48 Вызывает DelegateReference.SetFromField<FProperty>(Property, bSelfContext, OwnerClass)
```

<a id="sym-1007503"></a>

## UK2Node_BaseMCDelegate::GetProperty

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 51 · function

```
FProperty * UK2Node_BaseMCDelegate::GetProperty() const
```

AST · строки 51–54

```
53 Возвращает DelegateReference.ResolveMember<FMulticastDelegateProperty>(GetBlueprintClassFromNode())
```

<a id="sym-1007504"></a>

## UK2Node_BaseMCDelegate::GetPropertyName

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 56 · function

```
FName UK2Node_BaseMCDelegate::GetPropertyName() const
```

Возвращает результат DelegateReference.GetMemberName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает DelegateReference.GetMemberName()
```

<a id="sym-1007505"></a>

## UK2Node_BaseMCDelegate::GetPropertyDisplayName

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 61 · function

```
FText UK2Node_BaseMCDelegate::GetPropertyDisplayName() const
```

AST · строки 61–65

```
63 Объявляет — FProperty* Prop = GetProperty();
64 Возвращает (Prop ? Prop->GetDisplayNameText() : FText::FromName(GetPropertyName()))
```

<a id="sym-1007506"></a>

## UK2Node_BaseMCDelegate::GetDelegateSignature

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 67 · prototype

```
UFunction * UK2Node_BaseMCDelegate::GetDelegateSignature(bool bForceNotFromSkelClass=false) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011654)

<a id="sym-1007507"></a>

## UK2Node_BaseMCDelegate::GetDelegatePin

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 69 · prototype

```
UEdGraphPin * UK2Node_BaseMCDelegate::GetDelegatePin() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011655)

<a id="sym-1007508"></a>

## UK2Node_BaseMCDelegate::IsAuthorityOnly

Source/Editor/BlueprintGraph/Classes/K2Node_BaseMCDelegate.h, строка 72 · prototype

```
bool UK2Node_BaseMCDelegate::IsAuthorityOnly() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011659)

Комментарий исходника

```
Is the delegate BlueprintAuthorityOnly
```

<a id="sym-1007509"></a>

## UK2Node_BitmaskLiteral::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 32 · prototype

```
void UK2Node_BitmaskLiteral::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010457)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007510"></a>

## UK2Node_BitmaskLiteral::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 36 · prototype

```
void UK2Node_BitmaskLiteral::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010458)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007511"></a>

## UK2Node_BitmaskLiteral::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 37 · prototype

```
void UK2Node_BitmaskLiteral::ReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010459)

<a id="sym-1007512"></a>

## UK2Node_BitmaskLiteral::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 38 · prototype

```
FText UK2Node_BitmaskLiteral::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010461)

<a id="sym-1007513"></a>

## UK2Node_BitmaskLiteral::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 42 · function

```
bool UK2Node_BitmaskLiteral::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1007514"></a>

## UK2Node_BitmaskLiteral::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 43 · function

```
bool UK2Node_BitmaskLiteral::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1007515"></a>

## UK2Node_BitmaskLiteral::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 44 · prototype

```
void UK2Node_BitmaskLiteral::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010460)

<a id="sym-1007516"></a>

## UK2Node_BitmaskLiteral::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 45 · prototype

```
void UK2Node_BitmaskLiteral::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010462)

<a id="sym-1007517"></a>

## UK2Node_BitmaskLiteral::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 46 · prototype

```
FText UK2Node_BitmaskLiteral::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010463)

<a id="sym-1007518"></a>

## UK2Node_BitmaskLiteral::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 50 · function

```
class:UEnum * UK2Node_BitmaskLiteral::GetEnum() const
```

AST · строки 50–50

```
50 Возвращает BitflagsEnum
```

<a id="sym-1007519"></a>

## UK2Node_BitmaskLiteral::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 51 · prototype

```
void UK2Node_BitmaskLiteral::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010464)

<a id="sym-1007520"></a>

## UK2Node_BitmaskLiteral::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 52 · function

```
bool UK2Node_BitmaskLiteral::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1007521"></a>

## UK2Node_BitmaskLiteral::GetBitmaskInputPinName

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 55 · prototype

```
const FName & UK2Node_BitmaskLiteral::GetBitmaskInputPinName()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010454)

<a id="sym-1007522"></a>

## UK2Node_BitmaskLiteral::ValidateBitflagsEnumType

Source/Editor/BlueprintGraph/Classes/K2Node_BitmaskLiteral.h, строка 59 · prototype

```
void UK2Node_BitmaskLiteral::ValidateBitflagsEnumType()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010456)

Комментарий исходника

```
Internal helper method used to validate the current enum type
```

<a id="sym-1007523"></a>

## UK2Node_BreakStruct::CanBeBroken

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 45 · prototype

```
bool UK2Node_BreakStruct::CanBeBroken(const UScriptStruct * Struct,bool bForInternalUse=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010471)

Комментарий исходника

```
Returns false if:
  1. The Struct has a 'native break' method
Returns true if:
  1. The Struct is tagged as BlueprintType
  and
  2. The Struct has any property that is tagged as CPF_BlueprintVisible
```

<a id="sym-1007524"></a>

## UK2Node_BreakStruct::CanBeSplit

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 48 · function

```
bool UK2Node_BreakStruct::CanBeSplit(const UScriptStruct * Struct)
```

Возвращает результат CanBeBroken с аргументами Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает CanBeBroken(Struct)
```

<a id="sym-1007525"></a>

## UK2Node_BreakStruct::PreSave

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 51 · prototype

```
void UK2Node_BreakStruct::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010484)

Комментарий исходника

```
UObject interface
```

<a id="sym-1007526"></a>

## UK2Node_BreakStruct::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 52 · prototype

```
void UK2Node_BreakStruct::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010486)

<a id="sym-1007527"></a>

## UK2Node_BreakStruct::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 56 · prototype

```
void UK2Node_BreakStruct::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010472)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007528"></a>

## UK2Node_BreakStruct::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 57 · prototype

```
void UK2Node_BreakStruct::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010474)

<a id="sym-1007529"></a>

## UK2Node_BreakStruct::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 58 · prototype

```
FText UK2Node_BreakStruct::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010475)

<a id="sym-1007530"></a>

## UK2Node_BreakStruct::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 59 · prototype

```
FLinearColor UK2Node_BreakStruct::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010479)

<a id="sym-1007531"></a>

## UK2Node_BreakStruct::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 60 · prototype

```
FText UK2Node_BreakStruct::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010476)

<a id="sym-1007532"></a>

## UK2Node_BreakStruct::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 61 · prototype

```
void UK2Node_BreakStruct::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010477)

<a id="sym-1007533"></a>

## UK2Node_BreakStruct::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 62 · prototype

```
FSlateIcon UK2Node_BreakStruct::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010478)

<a id="sym-1007534"></a>

## UK2Node_BreakStruct::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 63 · prototype

```
void UK2Node_BreakStruct::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010485)

<a id="sym-1007535"></a>

## UK2Node_BreakStruct::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 67 · function

```
bool UK2Node_BreakStruct::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1007536"></a>

## UK2Node_BreakStruct::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 68 · function

```
bool UK2Node_BreakStruct::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1007537"></a>

## UK2Node_BreakStruct::DrawNodeAsVariable

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 69 · function

```
bool UK2Node_BreakStruct::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1007538"></a>

## UK2Node_BreakStruct::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 70 · prototype

```
ERedirectType UK2Node_BreakStruct::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010480)

<a id="sym-1007539"></a>

## UK2Node_BreakStruct::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 71 · prototype

```
class:FNodeHandlingFunctor * UK2Node_BreakStruct::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010481)

<a id="sym-1007540"></a>

## UK2Node_BreakStruct::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 72 · prototype

```
void UK2Node_BreakStruct::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010482)

<a id="sym-1007541"></a>

## UK2Node_BreakStruct::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 73 · prototype

```
FText UK2Node_BreakStruct::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010483)

<a id="sym-1007542"></a>

## UK2Node_BreakStruct::ConvertDeprecatedNode

Source/Editor/BlueprintGraph/Classes/K2Node_BreakStruct.h, строка 74 · prototype

```
void UK2Node_BreakStruct::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010487)

<a id="sym-1007543"></a>

## FArrayPropertyPinCombo::FArrayPropertyPinCombo

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 26 · function

```
FArrayPropertyPinCombo::FArrayPropertyPinCombo()
```

AST · строки 26–29

```
27 Инициализирует — : ArrayPin(NULL) , ArrayPropPin(NULL)
29 Пустое тело функции.
```

<a id="sym-1007544"></a>

## UK2Node_CallArrayFunction::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 38 · prototype

```
void UK2Node_CallArrayFunction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010489)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007545"></a>

## UK2Node_CallArrayFunction::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 39 · prototype

```
void UK2Node_CallArrayFunction::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010490)

<a id="sym-1007546"></a>

## UK2Node_CallArrayFunction::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 43 · prototype

```
void UK2Node_CallArrayFunction::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010491)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007547"></a>

## UK2Node_CallArrayFunction::DoesInputWildcardPinAcceptArray

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 44 · function

```
bool UK2Node_CallArrayFunction::DoesInputWildcardPinAcceptArray(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1007548"></a>

## UK2Node_CallArrayFunction::DoesOutputWildcardPinAcceptContainer

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 45 · function

```
bool UK2Node_CallArrayFunction::DoesOutputWildcardPinAcceptContainer(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1007549"></a>

## UK2Node_CallArrayFunction::ConvertDeprecatedNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 46 · prototype

```
void UK2Node_CallArrayFunction::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010492)

<a id="sym-1007550"></a>

## UK2Node_CallArrayFunction::GetTargetArrayPin

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 50 · prototype

```
UEdGraphPin * UK2Node_CallArrayFunction::GetTargetArrayPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010494)

Комментарий исходника

```
Retrieves the target pin for the function
```

<a id="sym-1007551"></a>

## UK2Node_CallArrayFunction::GetArrayPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 57 · prototype

```
void UK2Node_CallArrayFunction::GetArrayPins(TArray<FArrayPropertyPinCombo> & OutArrayPinInfo) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010495)

Комментарий исходника

```
Retrieves the array pins and their property pins as a combo-struct

@param OutArrayPinInfo		The pins and their property pins will be added to this array
```

<a id="sym-1007552"></a>

## UK2Node_CallArrayFunction::IsWildcardProperty

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 67 · prototype

```
bool UK2Node_CallArrayFunction::IsWildcardProperty(UFunction * InArrayFunction,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010496)

Комментарий исходника

```
Checks if the passed in property is a wildcard property

@param InArrayFunction		The array function to check
@param InProperty			Property to examine to see if it is marked in metadata as a wildcard

@return						TRUE if the property is a wildcard.
```

<a id="sym-1007553"></a>

## UK2Node_CallArrayFunction::GetArrayTypeDependentPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 75 · prototype

```
void UK2Node_CallArrayFunction::GetArrayTypeDependentPins(TArray<UEdGraphPin * > & OutPins) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010497)

Комментарий исходника

```
Gather all pins on this node that are dependent on the array type, including the Array target pin. 

@param OutPins		Array of pins to populate
```

<a id="sym-1007554"></a>

## UK2Node_CallArrayFunction::PropagateArrayTypeInfo

Source/Editor/BlueprintGraph/Classes/K2Node_CallArrayFunction.h, строка 77 · prototype

```
void UK2Node_CallArrayFunction::PropagateArrayTypeInfo(const UEdGraphPin * SourcePin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010499)

<a id="sym-1007555"></a>

## UK2Node_CallDataTableFunction::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CallDataTableFunction.h, строка 21 · prototype

```
void UK2Node_CallDataTableFunction::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010501)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1007556"></a>

## UK2Node_CallDataTableFunction::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CallDataTableFunction.h, строка 22 · prototype

```
void UK2Node_CallDataTableFunction::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010502)

<a id="sym-1007557"></a>

## UK2Node_CallDataTableFunction::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_CallDataTableFunction.h, строка 26 · function

```
bool UK2Node_CallDataTableFunction::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1007558"></a>

## UK2Node_CallDelegate::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallDelegate.h, строка 17 · prototype

```
void UK2Node_CallDelegate::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1012.md#sym-1011679)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007559"></a>

## UK2Node_CallDelegate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CallDelegate.h, строка 18 · prototype

```
FText UK2Node_CallDelegate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011680)

<a id="sym-1007560"></a>

## UK2Node_CallDelegate::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_CallDelegate.h, строка 22 · prototype

```
class:FNodeHandlingFunctor * UK2Node_CallDelegate::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011682)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007561"></a>

## UK2Node_CallDelegate::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_CallDelegate.h, строка 23 · prototype

```
FName UK2Node_CallDelegate::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011683)

<a id="sym-1007562"></a>

## UK2Node_CallDelegate::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_CallDelegate.h, строка 26 · prototype

```
void UK2Node_CallDelegate::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011681)

<a id="sym-1007563"></a>

## UK2Node_CallDelegate::CreatePinsForFunctionInputs

Source/Editor/BlueprintGraph/Classes/K2Node_CallDelegate.h, строка 27 · prototype

```
bool UK2Node_CallDelegate::CreatePinsForFunctionInputs(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1012.md#sym-1011678)

<a id="sym-1007564"></a>

## UK2Node_CallFunction::PostDuplicate

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 95 · prototype

```
UE_API void UK2Node_CallFunction::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010589)

Комментарий исходника

```
UObject interface
```

<a id="sym-1007565"></a>

## UK2Node_CallFunction::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 96 · prototype

```
UE_API void UK2Node_CallFunction::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010591)

<a id="sym-1007566"></a>

## UK2Node_CallFunction::GetPinHoverText

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 100 · prototype

```
UE_API void UK2Node_CallFunction::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010537)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007567"></a>

## UK2Node_CallFunction::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 101 · prototype

```
UE_API void UK2Node_CallFunction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010538)

<a id="sym-1007568"></a>

## UK2Node_CallFunction::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 102 · prototype

```
UE_API FLinearColor UK2Node_CallFunction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010563)

<a id="sym-1007569"></a>

## UK2Node_CallFunction::GetFindReferenceSearchString_Impl

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 103 · prototype

```
UE_API FString UK2Node_CallFunction::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010564)

<a id="sym-1007570"></a>

## UK2Node_CallFunction::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 104 · prototype

```
UE_API FText UK2Node_CallFunction::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010565)

<a id="sym-1007571"></a>

## UK2Node_CallFunction::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 105 · prototype

```
UE_API FText UK2Node_CallFunction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010536)

<a id="sym-1007572"></a>

## UK2Node_CallFunction::GetDescriptiveCompiledName

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 106 · prototype

```
UE_API FString UK2Node_CallFunction::GetDescriptiveCompiledName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010574)

<a id="sym-1007573"></a>

## UK2Node_CallFunction::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 107 · prototype

```
UE_API bool UK2Node_CallFunction::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010533)

<a id="sym-1007574"></a>

## UK2Node_CallFunction::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 108 · prototype

```
UE_API FEdGraphNodeDeprecationResponse UK2Node_CallFunction::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010534)

<a id="sym-1007575"></a>

## UK2Node_CallFunction::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 109 · prototype

```
UE_API void UK2Node_CallFunction::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010592)

<a id="sym-1007576"></a>

## UK2Node_CallFunction::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 110 · prototype

```
UE_API FString UK2Node_CallFunction::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010572)

<a id="sym-1007577"></a>

## UK2Node_CallFunction::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 111 · prototype

```
UE_API FString UK2Node_CallFunction::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010573)

<a id="sym-1007578"></a>

## UK2Node_CallFunction::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 112 · prototype

```
UE_API FSlateIcon UK2Node_CallFunction::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010601)

<a id="sym-1007579"></a>

## UK2Node_CallFunction::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 113 · prototype

```
UE_API bool UK2Node_CallFunction::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010559)

<a id="sym-1007580"></a>

## UK2Node_CallFunction::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 114 · prototype

```
UE_API void UK2Node_CallFunction::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010551)

<a id="sym-1007581"></a>

## UK2Node_CallFunction::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 115 · prototype

```
UE_API void UK2Node_CallFunction::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010622)

<a id="sym-1007582"></a>

## UK2Node_CallFunction::AddPinSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 116 · prototype

```
UE_API void UK2Node_CallFunction::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010623)

<a id="sym-1007583"></a>

## UK2Node_CallFunction::CreateNodeImage

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 117 · prototype

```
UE_API TSharedPtr<SWidget> UK2Node_CallFunction::CreateNodeImage() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010624)

<a id="sym-1007584"></a>

## UK2Node_CallFunction::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 118 · prototype

```
UE_API UObject * UK2Node_CallFunction::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010625)

<a id="sym-1007585"></a>

## UK2Node_CallFunction::CanJumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 119 · prototype

```
UE_API bool UK2Node_CallFunction::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010626)

<a id="sym-1007586"></a>

## UK2Node_CallFunction::JumpToDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 120 · prototype

```
UE_API void UK2Node_CallFunction::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010627)

<a id="sym-1007587"></a>

## UK2Node_CallFunction::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 121 · prototype

```
UE_API void UK2Node_CallFunction::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010629)

<a id="sym-1007588"></a>

## UK2Node_CallFunction::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 122 · prototype

```
UE_API FString UK2Node_CallFunction::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010630)

<a id="sym-1007589"></a>

## UK2Node_CallFunction::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 123 · prototype

```
UE_API bool UK2Node_CallFunction::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010617)

<a id="sym-1007590"></a>

## UK2Node_CallFunction::IsLatentForMacros

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 124 · prototype

```
UE_API bool UK2Node_CallFunction::IsLatentForMacros() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010618)

<a id="sym-1007591"></a>

## UK2Node_CallFunction::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 128 · prototype

```
UE_API void UK2Node_CallFunction::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010540)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007592"></a>

## UK2Node_CallFunction::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 129 · prototype

```
UE_API bool UK2Node_CallFunction::IsNodePure() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010541)

<a id="sym-1007593"></a>

## UK2Node_CallFunction::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 130 · prototype

```
UE_API void UK2Node_CallFunction::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010549)

<a id="sym-1007594"></a>

## UK2Node_CallFunction::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 131 · prototype

```
UE_API bool UK2Node_CallFunction::ShouldDrawCompact() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010576)

<a id="sym-1007595"></a>

## UK2Node_CallFunction::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 132 · prototype

```
UE_API FText UK2Node_CallFunction::GetCompactNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010579)

<a id="sym-1007596"></a>

## UK2Node_CallFunction::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 133 · prototype

```
UE_API void UK2Node_CallFunction::PostPasteNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010587)

<a id="sym-1007597"></a>

## UK2Node_CallFunction::CanSplitPin

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 134 · prototype

```
UE_API bool UK2Node_CallFunction::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010588)

<a id="sym-1007598"></a>

## UK2Node_CallFunction::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 135 · prototype

```
UE_API void UK2Node_CallFunction::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010590)

<a id="sym-1007599"></a>

## UK2Node_CallFunction::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 136 · prototype

```
UE_API bool UK2Node_CallFunction::ShouldShowNodeProperties() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010577)

<a id="sym-1007600"></a>

## UK2Node_CallFunction::GetRedirectPinNames

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 137 · prototype

```
UE_API void UK2Node_CallFunction::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010580)

<a id="sym-1007601"></a>

## UK2Node_CallFunction::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 138 · prototype

```
UE_API void UK2Node_CallFunction::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010550)

<a id="sym-1007602"></a>

## UK2Node_CallFunction::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 139 · prototype

```
UE_API class FNodeHandlingFunctor * UK2Node_CallFunction::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010593)

<a id="sym-1007603"></a>

## UK2Node_CallFunction::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 140 · prototype

```
UE_API void UK2Node_CallFunction::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010594)

<a id="sym-1007604"></a>

## UK2Node_CallFunction::GetCornerIcon

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 141 · prototype

```
UE_API FName UK2Node_CallFunction::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010600)

<a id="sym-1007605"></a>

## UK2Node_CallFunction::GetToolTipHeading

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 142 · prototype

```
UE_API FText UK2Node_CallFunction::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010612)

<a id="sym-1007606"></a>

## UK2Node_CallFunction::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 143 · prototype

```
UE_API void UK2Node_CallFunction::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010615)

<a id="sym-1007607"></a>

## UK2Node_CallFunction::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 144 · prototype

```
UE_API FText UK2Node_CallFunction::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010616)

<a id="sym-1007608"></a>

## UK2Node_CallFunction::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 145 · prototype

```
UE_API bool UK2Node_CallFunction::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010560)

<a id="sym-1007609"></a>

## UK2Node_CallFunction::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 146 · prototype

```
UE_API bool UK2Node_CallFunction::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010631)

<a id="sym-1007610"></a>

## UK2Node_CallFunction::GetTargetFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 150 · prototype

```
UE_API UFunction * UK2Node_CallFunction::GetTargetFunction() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010552)

Комментарий исходника

```
Returns the UFunction that this class is pointing to
```

<a id="sym-1007611"></a>

## UK2Node_CallFunction::GetReturnValuePin

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 153 · prototype

```
UE_API UEdGraphPin * UK2Node_CallFunction::GetReturnValuePin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010554)

Комментарий исходника

```
Get the return value pin
```

<a id="sym-1007612"></a>

## UK2Node_CallFunction::IsLatentFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 156 · prototype

```
UE_API bool UK2Node_CallFunction::IsLatentFunction() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010555)

Комментарий исходника

```
@return	true if the function is a latent operation
```

<a id="sym-1007613"></a>

## UK2Node_CallFunction::AllowMultipleSelfs

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 159 · prototype

```
UE_API bool UK2Node_CallFunction::AllowMultipleSelfs(bool bInputAsArray) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010556)

Комментарий исходника

```
@return true if this function can be called on multiple contexts at once
```

<a id="sym-1007614"></a>

## UK2Node_CallFunction::CreateSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 168 · prototype

```
UE_API UEdGraphPin * UK2Node_CallFunction::CreateSelfPin(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010542)

Комментарий исходника

```
Creates a self pin for the graph, taking into account the scope of the function call

@param	Function	The function to be called by the Node.

@return	Pointer to the pin that was created
```

<a id="sym-1007615"></a>

## UK2Node_CallFunction::CreatePinsForFunctionCall

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 177 · prototype

```
UE_API bool UK2Node_CallFunction::CreatePinsForFunctionCall(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010548)

Комментарий исходника

```
Creates all of the pins required to call a particular UFunction.

@param	Function	The function to be called by the Node.

@return	true on success.
```

<a id="sym-1007616"></a>

## UK2Node_CallFunction::CreateExecPinsForFunctionCall

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 180 · prototype

```
UE_API void UK2Node_CallFunction::CreateExecPinsForFunctionCall(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010543)

Комментарий исходника

```
Create exec pins for this function. May be multiple is using 'expand enum as execs'
```

<a id="sym-1007617"></a>

## UK2Node_CallFunction::GetFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 183 · prototype

```
UE_API FName UK2Node_CallFunction::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010544)

Комментарий исходника

```
Gets the name of the referenced function
```

<a id="sym-1007618"></a>

## UK2Node_CallFunction::PostParameterPinCreated

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 185 · function

```
void UK2Node_CallFunction::PostParameterPinCreated(UEdGraphPin * Pin)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1007619"></a>

## UK2Node_CallFunction::GetUserFacingFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 188 · prototype

```
UE_API FText UK2Node_CallFunction::GetUserFacingFunctionName(const UFunction * Function,ENodeTitleType::Type NodeTitleType=ENodeTitleType::EditableTitle)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010567)

<a id="sym-1007620"></a>

## UK2Node_CallFunction::GeneratePinTooltipFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 191 · prototype

```
UE_API void UK2Node_CallFunction::GeneratePinTooltipFromFunction(UEdGraphPin & Pin,const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010566)

Комментарий исходника

```
Set up a pins tooltip from a function's tooltip
```

<a id="sym-1007621"></a>

## UK2Node_CallFunction::GetDefaultTooltipForFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 194 · prototype

```
UE_API FString UK2Node_CallFunction::GetDefaultTooltipForFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010568)

<a id="sym-1007622"></a>

## UK2Node_CallFunction::GetDefaultCategoryForFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 197 · prototype

```
UE_API FText UK2Node_CallFunction::GetDefaultCategoryForFunction(const UFunction * Function,const FText & BaseCategory)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010569)

Комментарий исходника

```
Get default category for this function in action menu
```

<a id="sym-1007623"></a>

## UK2Node_CallFunction::GetKeywordsForFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 199 · prototype

```
UE_API FText UK2Node_CallFunction::GetKeywordsForFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010570)

Комментарий исходника

```
Get keywords for this function in the action menu
```

<a id="sym-1007624"></a>

## UK2Node_CallFunction::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 201 · prototype

```
UE_API bool UK2Node_CallFunction::ShouldDrawCompact(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010575)

Комментарий исходника

```
Should be drawn compact for this function
```

<a id="sym-1007625"></a>

## UK2Node_CallFunction::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 203 · prototype

```
UE_API FString UK2Node_CallFunction::GetCompactNodeTitle(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010578)

Комментарий исходника

```
Get the compact name for this function
```

<a id="sym-1007626"></a>

## UK2Node_CallFunction::GetFunctionContextString

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 206 · prototype

```
UE_API FText UK2Node_CallFunction::GetFunctionContextString() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010535)

Комментарий исходника

```
Get the text to use to explain the context for this function (used on node title)
```

<a id="sym-1007627"></a>

## UK2Node_CallFunction::SetFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 209 · prototype

```
UE_API void UK2Node_CallFunction::SetFromFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010571)

Комментарий исходника

```
Set properties of this node from a supplied function (does not save ref to function)
```

<a id="sym-1007628"></a>

## UK2Node_CallFunction::CallForEachElementInArrayExpansion

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 211 · prototype

```
UE_API void UK2Node_CallFunction::CallForEachElementInArrayExpansion(UK2Node * Node,UEdGraphPin * MultiSelf,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010599)

<a id="sym-1007629"></a>

## UK2Node_CallFunction::InnerHandleAutoCreateRef

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 213 · prototype

```
UE_API UEdGraphPin * UK2Node_CallFunction::InnerHandleAutoCreateRef(UK2Node * Node,UEdGraphPin * Pin,FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,bool bForceAssignment)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010598)

<a id="sym-1007630"></a>

## UK2Node_CallFunction::GetFunctionGraph

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 220 · prototype

```
UE_API UEdGraph * UK2Node_CallFunction::GetFunctionGraph(const UEdGraphNode * & OutGraphNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010619)

Комментарий исходника

```
Returns the graph for this function, if available. In cases of calling an event, it will be the ubergraph for the event

@param OutGraphNode		If this function calls an event, this param is the event node, otherwise it is NULL
```

<a id="sym-1007631"></a>

## UK2Node_CallFunction::IsStructureWildcardProperty

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 223 · prototype

```
UE_API bool UK2Node_CallFunction::IsStructureWildcardProperty(const UFunction * InFunction,const FName PropertyName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010620)

Комментарий исходника

```
Checks if the property is marked as "CustomStructureParam"
```

<a id="sym-1007632"></a>

## UK2Node_CallFunction::IsWildcardProperty

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 226 · prototype

```
UE_API bool UK2Node_CallFunction::IsWildcardProperty(const UFunction * InFunction,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010621)

Комментарий исходника

```
returns true if InProperty should be treated as a wildcard (e.g. due to SetParam markup)
```

<a id="sym-1007633"></a>

## UK2Node_CallFunction::CanFunctionSupportMultipleTargets

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 229 · prototype

```
UE_API bool UK2Node_CallFunction::CanFunctionSupportMultipleTargets(UFunction const * InFunction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010557)

Комментарий исходника

```
Used to determine the result of AllowMultipleSelfs() (without having a node instance)
```

<a id="sym-1007634"></a>

## UK2Node_CallFunction::CanEditorOnlyFunctionBeCalled

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 232 · prototype

```
UE_API bool UK2Node_CallFunction::CanEditorOnlyFunctionBeCalled(const UFunction * InFunction,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010558)

Комментарий исходника

```
Checks if the input function can be called in the input object with respect to editor-only/runtime mismatch
```

<a id="sym-1007635"></a>

## UK2Node_CallFunction::GetPaletteIconForFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 235 · prototype

```
UE_API FSlateIcon UK2Node_CallFunction::GetPaletteIconForFunction(UFunction const * Function,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010562)

<a id="sym-1007636"></a>

## UK2Node_CallFunction::GetExpandEnumPinNames

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 237 · prototype

```
UE_API void UK2Node_CallFunction::GetExpandEnumPinNames(const UFunction * Function,TArray<FName> & EnumNamesToCheck)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010546)

<a id="sym-1007637"></a>

## UK2Node_CallFunction::DetermineWantsEnumToExecExpansion

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 241 · prototype

```
UE_API void UK2Node_CallFunction::DetermineWantsEnumToExecExpansion(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010545)

Комментарий исходника

```
Looks at function metadata and properties to determine if this node should be using enum to exec expansion
```

<a id="sym-1007638"></a>

## UK2Node_CallFunction::GeneratePinTooltip

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 248 · prototype

```
UE_API void UK2Node_CallFunction::GeneratePinTooltip(UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010547)

Комментарий исходника

```
Creates hover text for the specified pin.

@param   Pin				The pin you want hover text for (should belong to this node)
```

<a id="sym-1007639"></a>

## UK2Node_CallFunction::ReconnectPureExecPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 253 · prototype

```
UE_API bool UK2Node_CallFunction::ReconnectPureExecPins(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010602)

Комментарий исходника

```
Connect Execute and Then pins for functions, which became pure.
```

<a id="sym-1007640"></a>

## UK2Node_CallFunction::ConformContainerPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 256 · prototype

```
UE_API void UK2Node_CallFunction::ConformContainerPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010604)

Комментарий исходника

```
Conforms container pins
```

<a id="sym-1007641"></a>

## UK2Node_CallFunction::AreExecPinsVisible

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 261 · prototype

```
UE_API bool UK2Node_CallFunction::AreExecPinsVisible() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010609)

<a id="sym-1007642"></a>

## UK2Node_CallFunction::FunctionHasOutputs

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 262 · prototype

```
UE_API bool UK2Node_CallFunction::FunctionHasOutputs() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010610)

<a id="sym-1007643"></a>

## UK2Node_CallFunction::ToggleNodePurityOverride

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 263 · prototype

```
UE_API void UK2Node_CallFunction::ToggleNodePurityOverride()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010611)

<a id="sym-1007644"></a>

## UK2Node_CallFunction::InvalidatePinTooltips

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 268 · prototype

```
UE_API void UK2Node_CallFunction::InvalidatePinTooltips()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010603)

Комментарий исходника

```
Invalidates current pin tool tips, so that they will be refreshed before being displayed:
```

<a id="sym-1007645"></a>

## UK2Node_CallFunction::FixupSelfMemberContext

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 271 · prototype

```
UE_API void UK2Node_CallFunction::FixupSelfMemberContext()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010581)

Комментарий исходника

```
Helper function to ensure function is called in our context
```

<a id="sym-1007646"></a>

## UK2Node_CallFunction::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 274 · prototype

```
UE_API bool UK2Node_CallFunction::CanToggleNodePurity() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010583)

Комментарий исходника

```
By default, pure nodes can be toggled. Return false if you don't want your node to support toggling.
```

<a id="sym-1007647"></a>

## UK2Node_CallFunction::SuppressDeprecationWarning

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 277 · prototype

```
UE_API void UK2Node_CallFunction::SuppressDeprecationWarning() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010584)

Комментарий исходника

```
Adds this function to the suppressed deprecation warnings list for this project
```

<a id="sym-1007648"></a>

## UK2Node_CallFunction::GetRequiredParamNames

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 280 · prototype

```
UE_API TSet<FName> UK2Node_CallFunction::GetRequiredParamNames(const UFunction * ForFunction)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010585)

Комментарий исходника

```
Helper function for searching a UFunction for the names of requires pins/params:
```

<a id="sym-1007649"></a>

## UK2Node_CallFunction::ValidateRequiredPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 283 · prototype

```
UE_API void UK2Node_CallFunction::ValidateRequiredPins(const UFunction * Function,class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010586)

Комментарий исходника

```
Routine for validating that all UPARAM(Required) parmas have a connection:
```

<a id="sym-1007650"></a>

## UK2Node_CallFunction::GetTargetFunctionFromSkeletonClass

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunction.h, строка 286 · prototype

```
UE_API UFunction * UK2Node_CallFunction::GetTargetFunctionFromSkeletonClass() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010553)

Комментарий исходника

```
Helper function to find UFunction entries from the skeleton class, use with caution..
```

<a id="sym-1007651"></a>

## UK2Node_CallFunctionOnMember::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunctionOnMember.h, строка 30 · prototype

```
bool UK2Node_CallFunctionOnMember::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010637)

<a id="sym-1007652"></a>

## UK2Node_CallFunctionOnMember::CreateSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunctionOnMember.h, строка 33 · prototype

```
UEdGraphPin * UK2Node_CallFunctionOnMember::CreateSelfPin(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010633)

Комментарий исходника

```
~ Begin UK2Node_CallFunction Interface
```

<a id="sym-1007653"></a>

## UK2Node_CallFunctionOnMember::GetFunctionContextString

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunctionOnMember.h, строка 34 · prototype

```
FText UK2Node_CallFunctionOnMember::GetFunctionContextString() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010634)

<a id="sym-1007654"></a>

## UK2Node_CallFunctionOnMember::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunctionOnMember.h, строка 35 · prototype

```
class:FNodeHandlingFunctor * UK2Node_CallFunctionOnMember::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010635)

<a id="sym-1007655"></a>

## UK2Node_CallFunctionOnMember::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunctionOnMember.h, строка 36 · prototype

```
void UK2Node_CallFunctionOnMember::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010636)

<a id="sym-1007656"></a>

## UK2Node_CallFunctionOnMember::CanToggleNodePurity

Source/Editor/BlueprintGraph/Classes/K2Node_CallFunctionOnMember.h, строка 39 · function

```
bool UK2Node_CallFunctionOnMember::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1007657"></a>

## UK2Node_CallMaterialParameterCollectionFunction::PreloadRequiredAssets

Source/Editor/BlueprintGraph/Classes/K2Node_CallMaterialParameterCollectionFunction.h, строка 21 · prototype

```
void UK2Node_CallMaterialParameterCollectionFunction::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010640)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1007658"></a>

## UK2Node_CallMaterialParameterCollectionFunction::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CallMaterialParameterCollectionFunction.h, строка 22 · prototype

```
void UK2Node_CallMaterialParameterCollectionFunction::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010639)

<a id="sym-1007659"></a>

## UK2Node_CallMaterialParameterCollectionFunction::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_CallMaterialParameterCollectionFunction.h, строка 23 · prototype

```
void UK2Node_CallMaterialParameterCollectionFunction::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010641)

<a id="sym-1007660"></a>

## UK2Node_CallParentFunction::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 25 · prototype

```
FText UK2Node_CallParentFunction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010643)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1007661"></a>

## UK2Node_CallParentFunction::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 26 · prototype

```
void UK2Node_CallParentFunction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010645)

<a id="sym-1007662"></a>

## UK2Node_CallParentFunction::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 27 · prototype

```
FLinearColor UK2Node_CallParentFunction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010644)

<a id="sym-1007663"></a>

## UK2Node_CallParentFunction::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 28 · prototype

```
void UK2Node_CallParentFunction::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010648)

<a id="sym-1007664"></a>

## UK2Node_CallParentFunction::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 29 · prototype

```
void UK2Node_CallParentFunction::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010649)

<a id="sym-1007665"></a>

## UK2Node_CallParentFunction::SetFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 32 · prototype

```
void UK2Node_CallParentFunction::SetFromFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010646)

<a id="sym-1007666"></a>

## UK2Node_CallParentFunction::FixupSelfMemberContext

Source/Editor/BlueprintGraph/Classes/K2Node_CallParentFunction.h, строка 37 · prototype

```
void UK2Node_CallParentFunction::FixupSelfMemberContext()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010647)

Комментарий исходника

```
~ Begin K2Node_CallFunction Interface
```

<a id="sym-1007667"></a>

## UK2Node_CastByteToEnum::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 45 · prototype

```
void UK2Node_CastByteToEnum::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010652)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007668"></a>

## UK2Node_CastByteToEnum::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 46 · prototype

```
FText UK2Node_CastByteToEnum::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010653)

<a id="sym-1007669"></a>

## UK2Node_CastByteToEnum::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 47 · prototype

```
FText UK2Node_CastByteToEnum::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010654)

<a id="sym-1007670"></a>

## UK2Node_CastByteToEnum::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 48 · prototype

```
FSlateIcon UK2Node_CastByteToEnum::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010655)

<a id="sym-1007671"></a>

## UK2Node_CastByteToEnum::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 49 · prototype

```
void UK2Node_CastByteToEnum::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010651)

<a id="sym-1007672"></a>

## UK2Node_CastByteToEnum::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 53 · prototype

```
FText UK2Node_CastByteToEnum::GetCompactNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010656)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007673"></a>

## UK2Node_CastByteToEnum::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 54 · function

```
bool UK2Node_CastByteToEnum::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1007674"></a>

## UK2Node_CastByteToEnum::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 55 · function

```
bool UK2Node_CastByteToEnum::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1007675"></a>

## UK2Node_CastByteToEnum::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 56 · prototype

```
FNodeHandlingFunctor * UK2Node_CastByteToEnum::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010661)

<a id="sym-1007676"></a>

## UK2Node_CastByteToEnum::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 57 · prototype

```
void UK2Node_CastByteToEnum::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010658)

<a id="sym-1007677"></a>

## UK2Node_CastByteToEnum::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 58 · prototype

```
bool UK2Node_CastByteToEnum::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010662)

<a id="sym-1007678"></a>

## UK2Node_CastByteToEnum::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 59 · prototype

```
void UK2Node_CastByteToEnum::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010663)

<a id="sym-1007679"></a>

## UK2Node_CastByteToEnum::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 60 · prototype

```
FText UK2Node_CastByteToEnum::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010666)

<a id="sym-1007680"></a>

## UK2Node_CastByteToEnum::GetEnum

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 64 · function

```
class:UEnum * UK2Node_CastByteToEnum::GetEnum() const
```

AST · строки 64–64

```
64 Возвращает Enum
```

<a id="sym-1007681"></a>

## UK2Node_CastByteToEnum::ReloadEnum

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 65 · prototype

```
void UK2Node_CastByteToEnum::ReloadEnum(class UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010667)

<a id="sym-1007682"></a>

## UK2Node_CastByteToEnum::ShouldBeReconstructedAfterEnumChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 66 · function

```
bool UK2Node_CastByteToEnum::ShouldBeReconstructedAfterEnumChanged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1007683"></a>

## UK2Node_CastByteToEnum::GetFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_CastByteToEnum.h, строка 69 · prototype

```
FName UK2Node_CastByteToEnum::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010657)

<a id="sym-1007684"></a>

## UK2Node_ClassDynamicCast::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 27 · prototype

```
void UK2Node_ClassDynamicCast::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010669)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007685"></a>

## UK2Node_ClassDynamicCast::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 28 · prototype

```
FLinearColor UK2Node_ClassDynamicCast::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010670)

<a id="sym-1007686"></a>

## UK2Node_ClassDynamicCast::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 29 · prototype

```
FText UK2Node_ClassDynamicCast::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010671)

<a id="sym-1007687"></a>

## UK2Node_ClassDynamicCast::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 30 · prototype

```
FText UK2Node_ClassDynamicCast::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010672)

<a id="sym-1007688"></a>

## UK2Node_ClassDynamicCast::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 34 · prototype

```
class:FNodeHandlingFunctor * UK2Node_ClassDynamicCast::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010675)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007689"></a>

## UK2Node_ClassDynamicCast::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 35 · function

```
bool UK2Node_ClassDynamicCast::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат UK2Node::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает UK2Node::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-1007690"></a>

## UK2Node_ClassDynamicCast::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 36 · function

```
void UK2Node_ClassDynamicCast::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

Передаёт управление UK2Node::NotifyPinConnectionListChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает UK2Node::NotifyPinConnectionListChanged(Pin)
```

<a id="sym-1007691"></a>

## UK2Node_ClassDynamicCast::GetCastSourcePin

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 40 · prototype

```
UEdGraphPin * UK2Node_ClassDynamicCast::GetCastSourcePin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010673)

Комментарий исходника

```
~ Begin UK2Node_DynamicCast Interface
```

<a id="sym-1007692"></a>

## UK2Node_ClassDynamicCast::GetBoolSuccessPin

Source/Editor/BlueprintGraph/Classes/K2Node_ClassDynamicCast.h, строка 41 · prototype

```
UEdGraphPin * UK2Node_ClassDynamicCast::GetBoolSuccessPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010674)

<a id="sym-1007693"></a>

## UK2Node_ClearDelegate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ClearDelegate.h, строка 16 · prototype

```
FText UK2Node_ClearDelegate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011671)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007694"></a>

## UK2Node_ClearDelegate::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_ClearDelegate.h, строка 20 · prototype

```
class:FNodeHandlingFunctor * UK2Node_ClearDelegate::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1012.md#sym-1011672)

Комментарий исходника

```
~ Begin of UK2Node Interface
```

<a id="sym-1007695"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::GetType

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 30 · prototype

```
FEdGraphPinType UK2Node_CommutativeAssociativeBinaryOperator::GetType() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010682)

<a id="sym-1007696"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::AddInputPinInner

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 32 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::AddInputPinInner(int32 AdditionalPinIndex)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010685)

<a id="sym-1007697"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::CanRemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 35 · prototype

```
bool UK2Node_CommutativeAssociativeBinaryOperator::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010680)

<a id="sym-1007698"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::FindOutPin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 38 · prototype

```
UEdGraphPin * UK2Node_CommutativeAssociativeBinaryOperator::FindOutPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010677)

<a id="sym-1007699"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::FindSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 39 · prototype

```
UEdGraphPin * UK2Node_CommutativeAssociativeBinaryOperator::FindSelfPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010678)

<a id="sym-1007700"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::GetInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 42 · prototype

```
UEdGraphPin * UK2Node_CommutativeAssociativeBinaryOperator::GetInputPin(int32 InputPinIndex)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010681)

Комментарий исходника

```
Get TRUE input type (self, etc.. are skipped)
```

<a id="sym-1007701"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::GetNumberOfAdditionalInputs

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 45 · function

```
int32 UK2Node_CommutativeAssociativeBinaryOperator::GetNumberOfAdditionalInputs() const
```

AST · строки 45–45

```
45 Возвращает NumAdditionalInputs
```

<a id="sym-1007702"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::RemoveInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 47 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::RemoveInputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010687)

<a id="sym-1007703"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 50 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010684)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007704"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 51 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010683)

<a id="sym-1007705"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 52 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010688)

<a id="sym-1007706"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 53 · function

```
bool UK2Node_CommutativeAssociativeBinaryOperator::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1007707"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 57 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010689)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007708"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 61 · prototype

```
void UK2Node_CommutativeAssociativeBinaryOperator::AddInputPin()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010686)

Комментарий исходника

```
IK2Node_AddPinInterface interface
```

<a id="sym-1007709"></a>

## UK2Node_CommutativeAssociativeBinaryOperator::CanAddPin

Source/Editor/BlueprintGraph/Classes/K2Node_CommutativeAssociativeBinaryOperator.h, строка 62 · prototype

```
bool UK2Node_CommutativeAssociativeBinaryOperator::CanAddPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010679)

<a id="sym-1007710"></a>

## UK2Node_ComponentBoundEvent::Modify

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 47 · prototype

```
bool UK2Node_ComponentBoundEvent::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010691)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007711"></a>

## UK2Node_ComponentBoundEvent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 48 · prototype

```
void UK2Node_ComponentBoundEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010709)

<a id="sym-1007712"></a>

## UK2Node_ComponentBoundEvent::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 52 · prototype

```
void UK2Node_ComponentBoundEvent::ReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010708)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007713"></a>

## UK2Node_ComponentBoundEvent::CanPasteHere

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 53 · prototype

```
bool UK2Node_ComponentBoundEvent::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010692)

<a id="sym-1007714"></a>

## UK2Node_ComponentBoundEvent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 54 · prototype

```
FText UK2Node_ComponentBoundEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010693)

<a id="sym-1007715"></a>

## UK2Node_ComponentBoundEvent::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 55 · prototype

```
FText UK2Node_ComponentBoundEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010705)

<a id="sym-1007716"></a>

## UK2Node_ComponentBoundEvent::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 56 · prototype

```
FString UK2Node_ComponentBoundEvent::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010706)

<a id="sym-1007717"></a>

## UK2Node_ComponentBoundEvent::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 57 · prototype

```
FString UK2Node_ComponentBoundEvent::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010707)

<a id="sym-1007718"></a>

## UK2Node_ComponentBoundEvent::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 58 · prototype

```
bool UK2Node_ComponentBoundEvent::HasDeprecatedReference() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010700)

<a id="sym-1007719"></a>

## UK2Node_ComponentBoundEvent::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 59 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_ComponentBoundEvent::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010701)

<a id="sym-1007720"></a>

## UK2Node_ComponentBoundEvent::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 63 · function

```
bool UK2Node_ComponentBoundEvent::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1007721"></a>

## UK2Node_ComponentBoundEvent::GetDynamicBindingClass

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 64 · prototype

```
UClass * UK2Node_ComponentBoundEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010695)

<a id="sym-1007722"></a>

## UK2Node_ComponentBoundEvent::RegisterDynamicBinding

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 65 · prototype

```
void UK2Node_ComponentBoundEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010696)

<a id="sym-1007723"></a>

## UK2Node_ComponentBoundEvent::HandleVariableRenamed

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 66 · prototype

```
void UK2Node_ComponentBoundEvent::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010697)

<a id="sym-1007724"></a>

## UK2Node_ComponentBoundEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 67 · prototype

```
void UK2Node_ComponentBoundEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010698)

<a id="sym-1007725"></a>

## UK2Node_ComponentBoundEvent::IsUsedByAuthorityOnlyDelegate

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 70 · prototype

```
bool UK2Node_ComponentBoundEvent::IsUsedByAuthorityOnlyDelegate() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010702)

<a id="sym-1007726"></a>

## UK2Node_ComponentBoundEvent::GetTargetDelegateProperty

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 73 · prototype

```
FMulticastDelegateProperty * UK2Node_ComponentBoundEvent::GetTargetDelegateProperty() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010703)

Комментарий исходника

```
Return the delegate property that this event is bound to
```

<a id="sym-1007727"></a>

## UK2Node_ComponentBoundEvent::GetTargetDelegateDisplayName

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 76 · prototype

```
FText UK2Node_ComponentBoundEvent::GetTargetDelegateDisplayName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010704)

Комментарий исходника

```
Gets the proper display name for the property
```

<a id="sym-1007728"></a>

## UK2Node_ComponentBoundEvent::InitializeComponentBoundEventParams

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 78 · prototype

```
void UK2Node_ComponentBoundEvent::InitializeComponentBoundEventParams(FObjectProperty const * InComponentProperty,const FMulticastDelegateProperty * InDelegateProperty)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010694)

<a id="sym-1007729"></a>

## UK2Node_ComponentBoundEvent::GetComponentPropertyName

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 82 · function

```
FName UK2Node_ComponentBoundEvent::GetComponentPropertyName() const
```

AST · строки 82–82

```
82 Возвращает ComponentPropertyName
```

<a id="sym-1007730"></a>

## UK2Node_ComponentBoundEvent::IsDelegateValid

Source/Editor/BlueprintGraph/Classes/K2Node_ComponentBoundEvent.h, строка 87 · prototype

```
bool UK2Node_ComponentBoundEvent::IsDelegateValid() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010699)

Комментарий исходника

```
Returns true if there is an FObjectProperty on this blueprint with a name that matches ComponentPropertyName
```

<a id="sym-1007731"></a>

## UK2Node_Composite::PostEditUndo

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 35 · prototype

```
UE_API void UK2Node_Composite::PostEditUndo()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010714)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007732"></a>

## UK2Node_Composite::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 39 · prototype

```
UE_API void UK2Node_Composite::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010711)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007733"></a>

## UK2Node_Composite::DestroyNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 40 · prototype

```
UE_API void UK2Node_Composite::DestroyNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010712)

<a id="sym-1007734"></a>

## UK2Node_Composite::PostPasteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 41 · prototype

```
UE_API void UK2Node_Composite::PostPasteNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010713)

<a id="sym-1007735"></a>

## UK2Node_Composite::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 42 · prototype

```
UE_API FText UK2Node_Composite::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010716)

<a id="sym-1007736"></a>

## UK2Node_Composite::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 43 · prototype

```
UE_API FLinearColor UK2Node_Composite::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010717)

<a id="sym-1007737"></a>

## UK2Node_Composite::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 44 · prototype

```
UE_API FText UK2Node_Composite::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010718)

<a id="sym-1007738"></a>

## UK2Node_Composite::CanUserDeleteNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 45 · prototype

```
UE_API bool UK2Node_Composite::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010719)

<a id="sym-1007739"></a>

## UK2Node_Composite::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 46 · prototype

```
UE_API UObject * UK2Node_Composite::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010722)

<a id="sym-1007740"></a>

## UK2Node_Composite::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 47 · prototype

```
UE_API void UK2Node_Composite::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010723)

<a id="sym-1007741"></a>

## UK2Node_Composite::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 48 · prototype

```
UE_API void UK2Node_Composite::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010726)

<a id="sym-1007742"></a>

## UK2Node_Composite::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 49 · prototype

```
UE_API TSharedPtr<class INameValidatorInterface> UK2Node_Composite::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010727)

<a id="sym-1007743"></a>

## UK2Node_Composite::GetSubGraphs

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 50 · function

```
TArray<UEdGraph * > UK2Node_Composite::GetSubGraphs() const
```

AST · строки 50–50

```
50 Возвращает TArray<UEdGraph*>( { BoundGraph } )
```

<a id="sym-1007744"></a>

## UK2Node_Composite::CanCreateUnderSpecifiedSchema

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 51 · prototype

```
UE_API bool UK2Node_Composite::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010728)

<a id="sym-1007745"></a>

## UK2Node_Composite::DrawNodeAsExit

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 55 · function

```
bool UK2Node_Composite::DrawNodeAsExit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1007746"></a>

## UK2Node_Composite::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 56 · function

```
bool UK2Node_Composite::DrawNodeAsEntry() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1007747"></a>

## UK2Node_Composite::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 57 · function

```
bool UK2Node_Composite::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1007748"></a>

## UK2Node_Composite::GetEntryNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 61 · prototype

```
UE_API UK2Node_Tunnel * UK2Node_Composite::GetEntryNode() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010724)

Комментарий исходника

```
Get the entry/exit nodes inside this collapsed graph
```

<a id="sym-1007749"></a>

## UK2Node_Composite::GetExitNode

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 62 · prototype

```
UE_API UK2Node_Tunnel * UK2Node_Composite::GetExitNode() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010725)

<a id="sym-1007750"></a>

## UK2Node_Composite::FixupInputAndOutputSink

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 66 · prototype

```
UE_API void UK2Node_Composite::FixupInputAndOutputSink()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010715)

Комментарий исходника

```
Fixes up the input and output sink when needed, useful after PostEditUndo which changes which graph these nodes point to
```

<a id="sym-1007751"></a>

## UK2Node_Composite::RenameBoundGraphCloseToName

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 73 · prototype

```
UE_API void UK2Node_Composite::RenameBoundGraphCloseToName(const FString & Name)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010720)

Комментарий исходника

```
Rename the BoundGraph to a unique name
- this is a special case rename: RenameGraphCloseToName() assumes that we are only concurrned with the immediate Outer() scope,
but in the case of the BoundGraph we must also look into the Outer of the composite node(a Graph), and make sure no graphs in its SubGraph
array are already using the name.
```

<a id="sym-1007752"></a>

## UK2Node_Composite::IsCompositeNameAvailable

Source/Editor/BlueprintGraph/Classes/K2Node_Composite.h, строка 76 · prototype

```
UE_API bool UK2Node_Composite::IsCompositeNameAvailable(const FString & NewName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010721)

Комментарий исходника

```
Determine if the name already used by another graph in composite nodes chain
```

<a id="sym-1007753"></a>

## UK2Node_ConstructObjectFromClass::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 34 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010736)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1007754"></a>

## UK2Node_ConstructObjectFromClass::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 35 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010758)

<a id="sym-1007755"></a>

## UK2Node_ConstructObjectFromClass::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 36 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010750)

<a id="sym-1007756"></a>

## UK2Node_ConstructObjectFromClass::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 37 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010751)

<a id="sym-1007757"></a>

## UK2Node_ConstructObjectFromClass::GetKeywords

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 38 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetKeywords() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010764)

<a id="sym-1007758"></a>

## UK2Node_ConstructObjectFromClass::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 39 · prototype

```
UE_API bool UK2Node_ConstructObjectFromClass::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010763)

<a id="sym-1007759"></a>

## UK2Node_ConstructObjectFromClass::IsCompatibleWithGraph

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 40 · prototype

```
UE_API bool UK2Node_ConstructObjectFromClass::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010759)

<a id="sym-1007760"></a>

## UK2Node_ConstructObjectFromClass::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 41 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010748)

<a id="sym-1007761"></a>

## UK2Node_ConstructObjectFromClass::GetPinHoverText

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 42 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010749)

<a id="sym-1007762"></a>

## UK2Node_ConstructObjectFromClass::PostPlacedNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 43 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010743)

<a id="sym-1007763"></a>

## UK2Node_ConstructObjectFromClass::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 44 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010745)

<a id="sym-1007764"></a>

## UK2Node_ConstructObjectFromClass::GetPinMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 45 · prototype

```
UE_API FString UK2Node_ConstructObjectFromClass::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010744)

<a id="sym-1007765"></a>

## UK2Node_ConstructObjectFromClass::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 49 · function

```
bool UK2Node_ConstructObjectFromClass::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1007766"></a>

## UK2Node_ConstructObjectFromClass::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 50 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010741)

<a id="sym-1007767"></a>

## UK2Node_ConstructObjectFromClass::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 51 · prototype

```
UE_API ERedirectType UK2Node_ConstructObjectFromClass::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010742)

<a id="sym-1007768"></a>

## UK2Node_ConstructObjectFromClass::GetNodeAttributes

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 52 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010760)

<a id="sym-1007769"></a>

## UK2Node_ConstructObjectFromClass::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 53 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010761)

<a id="sym-1007770"></a>

## UK2Node_ConstructObjectFromClass::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 54 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010762)

<a id="sym-1007771"></a>

## UK2Node_ConstructObjectFromClass::CreatePinsForClass

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 58 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::CreatePinsForClass(UClass * InClass,TArray<UEdGraphPin * > * OutClassPins=nullptr)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010739)

Комментарий исходника

```
Create new pins to show properties on archetype
```

<a id="sym-1007772"></a>

## UK2Node_ConstructObjectFromClass::IsSpawnVarPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 61 · prototype

```
UE_API bool UK2Node_ConstructObjectFromClass::IsSpawnVarPin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010746)

Комментарий исходника

```
See if this is a spawn variable pin, or a 'default' pin
```

<a id="sym-1007773"></a>

## UK2Node_ConstructObjectFromClass::GetClassPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 64 · prototype

```
UE_API UEdGraphPin * UK2Node_ConstructObjectFromClass::GetClassPin(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010752)

Комментарий исходника

```
Get the blueprint input pin
```

<a id="sym-1007774"></a>

## UK2Node_ConstructObjectFromClass::GetWorldContextPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 66 · prototype

```
UE_API UEdGraphPin * UK2Node_ConstructObjectFromClass::GetWorldContextPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010753)

Комментарий исходника

```
Get the world context input pin, can return NULL
```

<a id="sym-1007775"></a>

## UK2Node_ConstructObjectFromClass::GetResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 68 · prototype

```
UE_API UEdGraphPin * UK2Node_ConstructObjectFromClass::GetResultPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010754)

Комментарий исходника

```
Get the result output pin
```

<a id="sym-1007776"></a>

## UK2Node_ConstructObjectFromClass::GetOuterPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 70 · prototype

```
UE_API UEdGraphPin * UK2Node_ConstructObjectFromClass::GetOuterPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010737)

Комментарий исходника

```
Get the result input pin
```

<a id="sym-1007777"></a>

## UK2Node_ConstructObjectFromClass::GetClassToSpawn

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 73 · prototype

```
UE_API UClass * UK2Node_ConstructObjectFromClass::GetClassToSpawn(const TArray<UEdGraphPin * > * InPinsToSearch=NULL) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010740)

Комментарий исходника

```
Get the class that we are going to spawn, if it's defined as default value
```

<a id="sym-1007778"></a>

## UK2Node_ConstructObjectFromClass::UseWorldContext

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 76 · prototype

```
UE_API bool UK2Node_ConstructObjectFromClass::UseWorldContext() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010735)

Комментарий исходника

```
Returns if the node uses World Object Context input
```

<a id="sym-1007779"></a>

## UK2Node_ConstructObjectFromClass::UseOuter

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 79 · function

```
bool UK2Node_ConstructObjectFromClass::UseOuter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1007780"></a>

## UK2Node_ConstructObjectFromClass::GetBaseNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 83 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetBaseNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010755)

Комментарий исходника

```
Gets the node for use in lists and menus
```

<a id="sym-1007781"></a>

## UK2Node_ConstructObjectFromClass::GetDefaultNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 85 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010756)

Комментарий исходника

```
Gets the default node title when no class is selected
```

<a id="sym-1007782"></a>

## UK2Node_ConstructObjectFromClass::GetNodeTitleFormat

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 87 · prototype

```
UE_API FText UK2Node_ConstructObjectFromClass::GetNodeTitleFormat() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010757)

Комментарий исходника

```
Gets the node title when a class has been selected.
```

<a id="sym-1007783"></a>

## UK2Node_ConstructObjectFromClass::GetClassPinBaseClass

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 89 · prototype

```
UE_API UClass * UK2Node_ConstructObjectFromClass::GetClassPinBaseClass() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010734)

Комментарий исходника

```
Gets base class to use for the 'class' pin.  UObject by default.
```

<a id="sym-1007784"></a>

## UK2Node_ConstructObjectFromClass::SetPinToolTip

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 98 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::SetPinToolTip(UEdGraphPin & MutatablePin,const FText & PinDescription) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010738)

Комментарий исходника

```
Takes the specified "MutatablePin" and sets its 'PinToolTip' field (according
to the specified description)

@param   MutatablePin	The pin you want to set tool-tip text on
@param   PinDescription	A string describing the pin's purpose
```

<a id="sym-1007785"></a>

## UK2Node_ConstructObjectFromClass::OnClassPinChanged

Source/Editor/BlueprintGraph/Classes/K2Node_ConstructObjectFromClass.h, строка 101 · prototype

```
UE_API void UK2Node_ConstructObjectFromClass::OnClassPinChanged()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010747)

Комментарий исходника

```
Refresh pins when class was changed
```

<a id="sym-1007786"></a>

## UK2Node_ConvertAsset::GetTargetClass

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 31 · prototype

```
UClass * UK2Node_ConvertAsset::GetTargetClass() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010767)

Комментарий исходника

```
Returns the class for the object being converted
```

<a id="sym-1007787"></a>

## UK2Node_ConvertAsset::IsClassType

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 33 · prototype

```
bool UK2Node_ConvertAsset::IsClassType() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010768)

Комментарий исходника

```
True if this is converting a class, false for object or unknown
```

<a id="sym-1007788"></a>

## UK2Node_ConvertAsset::IsConvertToSoft

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 35 · prototype

```
bool UK2Node_ConvertAsset::IsConvertToSoft() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010769)

Комментарий исходника

```
True if this is going from hard to soft, false for opposite or unknown
```

<a id="sym-1007789"></a>

## UK2Node_ConvertAsset::GetInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 38 · prototype

```
UEdGraphPin * UK2Node_ConvertAsset::GetInputPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010765)

Комментарий исходника

```
Pin Accessors
```

<a id="sym-1007790"></a>

## UK2Node_ConvertAsset::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 39 · prototype

```
UEdGraphPin * UK2Node_ConvertAsset::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010766)

<a id="sym-1007791"></a>

## UK2Node_ConvertAsset::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 42 · prototype

```
void UK2Node_ConvertAsset::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010774)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007792"></a>

## UK2Node_ConvertAsset::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 43 · prototype

```
FText UK2Node_ConvertAsset::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010781)

<a id="sym-1007793"></a>

## UK2Node_ConvertAsset::GetKeywords

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 44 · prototype

```
FText UK2Node_ConvertAsset::GetKeywords() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010782)

<a id="sym-1007794"></a>

## UK2Node_ConvertAsset::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 45 · prototype

```
FText UK2Node_ConvertAsset::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010783)

<a id="sym-1007795"></a>

## UK2Node_ConvertAsset::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 49 · prototype

```
void UK2Node_ConvertAsset::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010772)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007796"></a>

## UK2Node_ConvertAsset::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 50 · function

```
bool UK2Node_ConvertAsset::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1007797"></a>

## UK2Node_ConvertAsset::ShouldDrawCompact

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 51 · function

```
bool UK2Node_ConvertAsset::ShouldDrawCompact() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1007798"></a>

## UK2Node_ConvertAsset::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 52 · function

```
int32 UK2Node_ConvertAsset::GetNodeRefreshPriority() const
```

AST · строки 52–52

```
52 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1007799"></a>

## UK2Node_ConvertAsset::DoesInputWildcardPinAcceptArray

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 53 · function

```
bool UK2Node_ConvertAsset::DoesInputWildcardPinAcceptArray(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1007800"></a>

## UK2Node_ConvertAsset::DoesOutputWildcardPinAcceptContainer

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 54 · function

```
bool UK2Node_ConvertAsset::DoesOutputWildcardPinAcceptContainer(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1007801"></a>

## UK2Node_ConvertAsset::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 56 · prototype

```
void UK2Node_ConvertAsset::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010778)

<a id="sym-1007802"></a>

## UK2Node_ConvertAsset::GetCompactNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 57 · prototype

```
FText UK2Node_ConvertAsset::GetCompactNodeTitle() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010779)

<a id="sym-1007803"></a>

## UK2Node_ConvertAsset::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 58 · prototype

```
bool UK2Node_ConvertAsset::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010770)

<a id="sym-1007804"></a>

## UK2Node_ConvertAsset::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 59 · prototype

```
void UK2Node_ConvertAsset::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010773)

<a id="sym-1007805"></a>

## UK2Node_ConvertAsset::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 60 · prototype

```
void UK2Node_ConvertAsset::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010776)

<a id="sym-1007806"></a>

## UK2Node_ConvertAsset::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 61 · prototype

```
FText UK2Node_ConvertAsset::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010780)

<a id="sym-1007807"></a>

## UK2Node_ConvertAsset::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 62 · prototype

```
ERedirectType UK2Node_ConvertAsset::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010775)

<a id="sym-1007808"></a>

## UK2Node_ConvertAsset::RefreshPinTypes

Source/Editor/BlueprintGraph/Classes/K2Node_ConvertAsset.h, строка 66 · prototype

```
void UK2Node_ConvertAsset::RefreshPinTypes()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010771)

<a id="sym-1007809"></a>

## UK2Node_Copy::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 28 · prototype

```
void UK2Node_Copy::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010788)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007810"></a>

## UK2Node_Copy::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 29 · prototype

```
FText UK2Node_Copy::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010789)

<a id="sym-1007811"></a>

## UK2Node_Copy::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 30 · prototype

```
FText UK2Node_Copy::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010790)

<a id="sym-1007812"></a>

## UK2Node_Copy::PinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 31 · prototype

```
void UK2Node_Copy::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010795)

<a id="sym-1007813"></a>

## UK2Node_Copy::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 35 · prototype

```
void UK2Node_Copy::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010791)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007814"></a>

## UK2Node_Copy::IsNodeSafeToIgnore

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 36 · function

```
bool UK2Node_Copy::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1007815"></a>

## UK2Node_Copy::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 37 · function

```
bool UK2Node_Copy::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1007816"></a>

## UK2Node_Copy::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 38 · prototype

```
void UK2Node_Copy::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010792)

<a id="sym-1007817"></a>

## UK2Node_Copy::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 39 · prototype

```
class:FNodeHandlingFunctor * UK2Node_Copy::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010797)

<a id="sym-1007818"></a>

## UK2Node_Copy::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 40 · prototype

```
bool UK2Node_Copy::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010796)

<a id="sym-1007819"></a>

## UK2Node_Copy::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 41 · prototype

```
void UK2Node_Copy::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010798)

<a id="sym-1007820"></a>

## UK2Node_Copy::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 42 · prototype

```
FText UK2Node_Copy::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010799)

<a id="sym-1007821"></a>

## UK2Node_Copy::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 43 · function

```
int32 UK2Node_Copy::GetNodeRefreshPriority() const
```

AST · строки 43–43

```
43 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-1007822"></a>

## UK2Node_Copy::CanSplitPin

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 44 · function

```
bool UK2Node_Copy::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1007823"></a>

## UK2Node_Copy::GetInputReferencePin

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 48 · prototype

```
UEdGraphPin * UK2Node_Copy::GetInputReferencePin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010793)

Комментарий исходника

```
Get the input reference pin
```

<a id="sym-1007824"></a>

## UK2Node_Copy::GetCopyResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 50 · prototype

```
UEdGraphPin * UK2Node_Copy::GetCopyResultPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010794)

Комментарий исходника

```
Get the return value pin
```

<a id="sym-1007825"></a>

## UK2Node_Copy::PropagatePinType

Source/Editor/BlueprintGraph/Classes/K2Node_Copy.h, строка 54 · prototype

```
void UK2Node_Copy::PropagatePinType(FEdGraphPinType & InType)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010800)

Комментарий исходника

```
Propagates pin type to the between the input and output pins
```

<a id="sym-1007826"></a>

## UK2Node_CreateDelegate::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 40 · prototype

```
void UK2Node_CreateDelegate::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010802)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007827"></a>

## UK2Node_CreateDelegate::PinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 41 · prototype

```
void UK2Node_CreateDelegate::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010809)

<a id="sym-1007828"></a>

## UK2Node_CreateDelegate::PinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 42 · prototype

```
void UK2Node_CreateDelegate::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010810)

<a id="sym-1007829"></a>

## UK2Node_CreateDelegate::NodeConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 43 · prototype

```
void UK2Node_CreateDelegate::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010811)

<a id="sym-1007830"></a>

## UK2Node_CreateDelegate::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 44 · prototype

```
FText UK2Node_CreateDelegate::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010818)

<a id="sym-1007831"></a>

## UK2Node_CreateDelegate::GetJumpTargetForDoubleClick

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 45 · prototype

```
UObject * UK2Node_CreateDelegate::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010819)

<a id="sym-1007832"></a>

## UK2Node_CreateDelegate::FindDiffs

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 46 · prototype

```
void UK2Node_CreateDelegate::FindDiffs(UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010820)

<a id="sym-1007833"></a>

## UK2Node_CreateDelegate::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 47 · prototype

```
void UK2Node_CreateDelegate::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010821)

<a id="sym-1007834"></a>

## UK2Node_CreateDelegate::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 51 · function

```
bool UK2Node_CreateDelegate::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1007835"></a>

## UK2Node_CreateDelegate::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 52 · prototype

```
void UK2Node_CreateDelegate::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010812)

<a id="sym-1007836"></a>

## UK2Node_CreateDelegate::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 53 · prototype

```
class:FNodeHandlingFunctor * UK2Node_CreateDelegate::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010822)

<a id="sym-1007837"></a>

## UK2Node_CreateDelegate::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 54 · prototype

```
void UK2Node_CreateDelegate::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010825)

<a id="sym-1007838"></a>

## UK2Node_CreateDelegate::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 55 · prototype

```
FText UK2Node_CreateDelegate::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010824)

<a id="sym-1007839"></a>

## UK2Node_CreateDelegate::GetNodeRefreshPriority

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 56 · function

```
int32 UK2Node_CreateDelegate::GetNodeRefreshPriority() const
```

AST · строки 56–56

```
56 Возвращает EBaseNodeRefreshPriority::Low_ReceivesDelegateSignature
```

<a id="sym-1007840"></a>

## UK2Node_CreateDelegate::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 57 · prototype

```
ERedirectType UK2Node_CreateDelegate::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010803)

<a id="sym-1007841"></a>

## UK2Node_CreateDelegate::IsValid

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 60 · prototype

```
bool UK2Node_CreateDelegate::IsValid(FString * OutMsg=nullptr,bool bDontUseSkeletalClassForSelf=false) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010804)

<a id="sym-1007842"></a>

## UK2Node_CreateDelegate::SetFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 63 · prototype

```
void UK2Node_CreateDelegate::SetFunction(FName Name)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010823)

Комментарий исходника

```
Set new Function name (Without notifying about the change)
```

<a id="sym-1007843"></a>

## UK2Node_CreateDelegate::GetDelegateSignature

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 65 · prototype

```
UFunction * UK2Node_CreateDelegate::GetDelegateSignature() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010813)

<a id="sym-1007844"></a>

## UK2Node_CreateDelegate::GetScopeClass

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 66 · prototype

```
UClass * UK2Node_CreateDelegate::GetScopeClass(bool bDontUseSkeletalClassForSelf=false) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010814)

<a id="sym-1007845"></a>

## UK2Node_CreateDelegate::GetFunctionName

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 68 · prototype

```
FName UK2Node_CreateDelegate::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010815)

<a id="sym-1007846"></a>

## UK2Node_CreateDelegate::GetDelegateOutPin

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 69 · prototype

```
UEdGraphPin * UK2Node_CreateDelegate::GetDelegateOutPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010816)

<a id="sym-1007847"></a>

## UK2Node_CreateDelegate::GetObjectInPin

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 70 · prototype

```
UEdGraphPin * UK2Node_CreateDelegate::GetObjectInPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010817)

<a id="sym-1007848"></a>

## UK2Node_CreateDelegate::HandleAnyChange

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 72 · prototype

```
void UK2Node_CreateDelegate::HandleAnyChange(bool bForceModify=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010808)

<a id="sym-1007849"></a>

## UK2Node_CreateDelegate::HandleAnyChangeWithoutNotifying

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 73 · prototype

```
void UK2Node_CreateDelegate::HandleAnyChangeWithoutNotifying()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010806)

<a id="sym-1007850"></a>

## UK2Node_CreateDelegate::ValidationAfterFunctionsAreCreated

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 75 · prototype

```
void UK2Node_CreateDelegate::ValidationAfterFunctionsAreCreated(class FCompilerResultsLog & MessageLog,bool bFullCompile) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010805)

<a id="sym-1007851"></a>

## UK2Node_CreateDelegate::HandleAnyChange

Source/Editor/BlueprintGraph/Classes/K2Node_CreateDelegate.h, строка 78 · prototype

```
void UK2Node_CreateDelegate::HandleAnyChange(UEdGraph * & OutGraph,UBlueprint * & OutBlueprint)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010807)

Комментарий исходника

```
return Graph and Blueprint, when they should be notified about change. It allows to call BroadcastChanged only once per blueprint.
```

<a id="sym-1007852"></a>

## UK2Node_CustomEvent::IsEditable

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 51 · prototype

```
bool UK2Node_CustomEvent::IsEditable() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010849)

<a id="sym-1007853"></a>

## UK2Node_CustomEvent::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 54 · prototype

```
void UK2Node_CustomEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010832)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007854"></a>

## UK2Node_CustomEvent::ReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 58 · prototype

```
void UK2Node_CustomEvent::ReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010846)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007855"></a>

## UK2Node_CustomEvent::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 59 · prototype

```
FText UK2Node_CustomEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010833)

<a id="sym-1007856"></a>

## UK2Node_CustomEvent::OnRenameNode

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 60 · prototype

```
void UK2Node_CustomEvent::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010838)

<a id="sym-1007857"></a>

## UK2Node_CustomEvent::MakeNameValidator

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 61 · prototype

```
TSharedPtr<class INameValidatorInterface> UK2Node_CustomEvent::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010839)

<a id="sym-1007858"></a>

## UK2Node_CustomEvent::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 62 · prototype

```
FText UK2Node_CustomEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010851)

<a id="sym-1007859"></a>

## UK2Node_CustomEvent::GetDocumentationLink

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 63 · prototype

```
FString UK2Node_CustomEvent::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010852)

<a id="sym-1007860"></a>

## UK2Node_CustomEvent::GetDocumentationExcerptName

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 64 · prototype

```
FString UK2Node_CustomEvent::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010853)

<a id="sym-1007861"></a>

## UK2Node_CustomEvent::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 65 · prototype

```
FSlateIcon UK2Node_CustomEvent::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010854)

<a id="sym-1007862"></a>

## UK2Node_CustomEvent::AutowireNewNode

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 66 · prototype

```
void UK2Node_CustomEvent::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010855)

<a id="sym-1007863"></a>

## UK2Node_CustomEvent::AddSearchMetaDataInfo

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 67 · prototype

```
void UK2Node_CustomEvent::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010856)

<a id="sym-1007864"></a>

## UK2Node_CustomEvent::GetKeywords

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 68 · prototype

```
FText UK2Node_CustomEvent::GetKeywords() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010857)

<a id="sym-1007865"></a>

## UK2Node_CustomEvent::HasDeprecatedReference

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 69 · function

```
bool UK2Node_CustomEvent::HasDeprecatedReference() const
```

AST · строки 69–69

```
69 Возвращает bIsDeprecated
```

<a id="sym-1007866"></a>

## UK2Node_CustomEvent::GetDeprecationResponse

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 70 · prototype

```
FEdGraphNodeDeprecationResponse UK2Node_CustomEvent::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010858)

<a id="sym-1007867"></a>

## UK2Node_CustomEvent::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 71 · prototype

```
bool UK2Node_CustomEvent::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010859)

<a id="sym-1007868"></a>

## UK2Node_CustomEvent::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 75 · prototype

```
void UK2Node_CustomEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010842)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007869"></a>

## UK2Node_CustomEvent::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 76 · prototype

```
void UK2Node_CustomEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010843)

<a id="sym-1007870"></a>

## UK2Node_CustomEvent::FixupPinStringDataReferences

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 77 · prototype

```
void UK2Node_CustomEvent::FixupPinStringDataReferences(FArchive * SavingArchive)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010845)

<a id="sym-1007871"></a>

## UK2Node_CustomEvent::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 78 · function

```
bool UK2Node_CustomEvent::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-1007872"></a>

## UK2Node_CustomEvent::ShouldUseConstRefParams

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 82 · function

```
bool UK2Node_CustomEvent::ShouldUseConstRefParams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-1007873"></a>

## UK2Node_CustomEvent::CreatePinFromUserDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 83 · prototype

```
UEdGraphPin * UK2Node_CustomEvent::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010835)

<a id="sym-1007874"></a>

## UK2Node_CustomEvent::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 84 · prototype

```
bool UK2Node_CustomEvent::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010834)

<a id="sym-1007875"></a>

## UK2Node_CustomEvent::ModifyUserDefinedPinDefaultValue

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 85 · prototype

```
bool UK2Node_CustomEvent::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010836)

<a id="sym-1007876"></a>

## UK2Node_CustomEvent::IsUsedByAuthorityOnlyDelegate

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 88 · prototype

```
bool UK2Node_CustomEvent::IsUsedByAuthorityOnlyDelegate() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010850)

<a id="sym-1007877"></a>

## UK2Node_CustomEvent::RenameCustomEventCloseToName

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 91 · prototype

```
void UK2Node_CustomEvent::RenameCustomEventCloseToName(int32 StartIndex=1)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010837)

Комментарий исходника

```
Rename this custom event to have unique name
```

<a id="sym-1007878"></a>

## UK2Node_CustomEvent::CreateFromFunction

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 93 · prototype

```
UK2Node_CustomEvent * UK2Node_CustomEvent::CreateFromFunction(FVector2D GraphPosition,UEdGraph * ParentGraph,const FString & Name,const UFunction * Function,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010848)

<a id="sym-1007879"></a>

## UK2Node_CustomEvent::IsOverride

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 102 · prototype

```
bool UK2Node_CustomEvent::IsOverride() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010840)

Комментарий исходника

```
Discernible from the base UK2Node_Event's bOverrideFunction field. This 
checks to see if this UK2Node_CustomEvent overrides another CustomEvent
declared in a parent blueprint.

@return True if this CustomEvent's name matches another CustomEvent's name, declared in a parent (false if not).
```

<a id="sym-1007880"></a>

## UK2Node_CustomEvent::GetNetFlags

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 111 · prototype

```
uint32 UK2Node_CustomEvent::GetNetFlags() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010841)

Комментарий исходника

```
If a CustomEvent overrides another CustomEvent, then it inherits the 
super's net flags. This method does that work for you, either returning
the super function's flags, or this node's flags (if it's not an override).

@return If this CustomEvent is an override, then this is the super's net flags, otherwise it's from the FunctionFlags set on this node.
```

<a id="sym-1007881"></a>

## UK2Node_CustomEvent::SetDelegateSignature

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 119 · prototype

```
void UK2Node_CustomEvent::SetDelegateSignature(const UFunction * DelegateSignature)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010847)

Комментарий исходника

```
Updates the Signature of this event. Empties current pins and adds the new given parameters.
Does nothing if DelegateSignature is nullptr

@param DelegateSignature	The new signature for this function to have
```

<a id="sym-1007882"></a>

## UK2Node_CustomEvent::GetUserDefinedMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_CustomEvent.h, строка 131 · function

```
FKismetUserDeclaredFunctionMetadata & UK2Node_CustomEvent::GetUserDefinedMetaData()
```

Границы Ctags · строки 131–134

```
133 Возвращает MetaData
```

<a id="sym-1007883"></a>

## UK2Node_DelegateSet::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 41 · prototype

```
void UK2Node_DelegateSet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010866)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007884"></a>

## UK2Node_DelegateSet::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 42 · prototype

```
FText UK2Node_DelegateSet::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010867)

<a id="sym-1007885"></a>

## UK2Node_DelegateSet::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 43 · prototype

```
FText UK2Node_DelegateSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010868)

<a id="sym-1007886"></a>

## UK2Node_DelegateSet::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 44 · function

```
FLinearColor UK2Node_DelegateSet::GetNodeTitleColor() const
```

Возвращает результат FColor с аргументами 216,88,88. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FColor(216,88,88)
```

<a id="sym-1007887"></a>

## UK2Node_DelegateSet::DrawNodeAsEntry

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 49 · function

```
bool UK2Node_DelegateSet::DrawNodeAsEntry() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1007888"></a>

## UK2Node_DelegateSet::NodeCausesStructuralBlueprintChange

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 50 · function

```
bool UK2Node_DelegateSet::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1007889"></a>

## UK2Node_DelegateSet::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 51 · prototype

```
void UK2Node_DelegateSet::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010872)

<a id="sym-1007890"></a>

## UK2Node_DelegateSet::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 52 · prototype

```
class:FNodeHandlingFunctor * UK2Node_DelegateSet::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010873)

<a id="sym-1007891"></a>

## UK2Node_DelegateSet::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 53 · prototype

```
ERedirectType UK2Node_DelegateSet::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010874)

<a id="sym-1007892"></a>

## UK2Node_DelegateSet::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 54 · prototype

```
void UK2Node_DelegateSet::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010875)

<a id="sym-1007893"></a>

## UK2Node_DelegateSet::GetDelegateOwner

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 58 · prototype

```
UEdGraphPin * UK2Node_DelegateSet::GetDelegateOwner() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010869)

Комментарий исходника

```
@todo document
```

<a id="sym-1007894"></a>

## UK2Node_DelegateSet::GetDelegateTargetEntryPointName

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 61 · function

```
FName UK2Node_DelegateSet::GetDelegateTargetEntryPointName() const
```

AST · строки 61–65

```
63 Объявляет — const FString TargetName = GetName() + TEXT("_") + DelegatePropertyName.ToString() + TEXT("_EP");
64 Возвращает FName(*TargetName)
```

<a id="sym-1007895"></a>

## UK2Node_DelegateSet::GetDelegateSignature

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 68 · prototype

```
UFunction * UK2Node_DelegateSet::GetDelegateSignature()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010870)

Комментарий исходника

```
@todo document
```

<a id="sym-1007896"></a>

## UK2Node_DelegateSet::GetDelegateSignature

Source/Editor/BlueprintGraph/Classes/K2Node_DelegateSet.h, строка 69 · prototype

```
UFunction * UK2Node_DelegateSet::GetDelegateSignature() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010871)

<a id="sym-1007897"></a>

## UK2Node_DoOnceMultiInput::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 31 · prototype

```
FText UK2Node_DoOnceMultiInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010877)

<a id="sym-1007898"></a>

## UK2Node_DoOnceMultiInput::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 37 · prototype

```
ERedirectType UK2Node_DoOnceMultiInput::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010876)

<a id="sym-1007899"></a>

## UK2Node_DoOnceMultiInput::GetNameForPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 43 · prototype

```
FText UK2Node_DoOnceMultiInput::GetNameForPin(int32 PinIndex,bool In)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010878)

<a id="sym-1007900"></a>

## UK2Node_DoOnceMultiInput::GetInType

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 45 · prototype

```
FEdGraphPinType UK2Node_DoOnceMultiInput::GetInType() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010886)

<a id="sym-1007901"></a>

## UK2Node_DoOnceMultiInput::GetOutType

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 46 · prototype

```
FEdGraphPinType UK2Node_DoOnceMultiInput::GetOutType() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010887)

<a id="sym-1007902"></a>

## UK2Node_DoOnceMultiInput::AddPinsInner

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 48 · prototype

```
void UK2Node_DoOnceMultiInput::AddPinsInner(int32 AdditionalPinIndex)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010889)

<a id="sym-1007903"></a>

## UK2Node_DoOnceMultiInput::CanRemovePin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 49 · prototype

```
bool UK2Node_DoOnceMultiInput::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010883)

<a id="sym-1007904"></a>

## UK2Node_DoOnceMultiInput::FindOutPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 51 · prototype

```
UEdGraphPin * UK2Node_DoOnceMultiInput::FindOutPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010880)

<a id="sym-1007905"></a>

## UK2Node_DoOnceMultiInput::FindSelfPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 52 · prototype

```
UEdGraphPin * UK2Node_DoOnceMultiInput::FindSelfPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010881)

<a id="sym-1007906"></a>

## UK2Node_DoOnceMultiInput::GetInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 55 · prototype

```
UEdGraphPin * UK2Node_DoOnceMultiInput::GetInputPin(int32 InputPinIndex)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010884)

Комментарий исходника

```
Get TRUE input type (self, etc.. are skipped)
```

<a id="sym-1007907"></a>

## UK2Node_DoOnceMultiInput::GetOutputPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 56 · prototype

```
UEdGraphPin * UK2Node_DoOnceMultiInput::GetOutputPin(int32 InputPinIndex)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010885)

<a id="sym-1007908"></a>

## UK2Node_DoOnceMultiInput::RemoveInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 58 · prototype

```
void UK2Node_DoOnceMultiInput::RemoveInputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010891)

<a id="sym-1007909"></a>

## UK2Node_DoOnceMultiInput::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 61 · prototype

```
void UK2Node_DoOnceMultiInput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010888)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007910"></a>

## UK2Node_DoOnceMultiInput::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 62 · prototype

```
void UK2Node_DoOnceMultiInput::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010892)

<a id="sym-1007911"></a>

## UK2Node_DoOnceMultiInput::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 63 · function

```
bool UK2Node_DoOnceMultiInput::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1007912"></a>

## UK2Node_DoOnceMultiInput::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 67 · prototype

```
void UK2Node_DoOnceMultiInput::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010893)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1007913"></a>

## UK2Node_DoOnceMultiInput::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 68 · prototype

```
void UK2Node_DoOnceMultiInput::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010894)

<a id="sym-1007914"></a>

## UK2Node_DoOnceMultiInput::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 69 · prototype

```
FText UK2Node_DoOnceMultiInput::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010895)

<a id="sym-1007915"></a>

## UK2Node_DoOnceMultiInput::AddInputPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 73 · prototype

```
void UK2Node_DoOnceMultiInput::AddInputPin()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010890)

Комментарий исходника

```
IK2Node_AddPinInterface interface
```

<a id="sym-1007916"></a>

## UK2Node_DoOnceMultiInput::CanAddPin

Source/Editor/BlueprintGraph/Classes/K2Node_DoOnceMultiInput.h, строка 74 · prototype

```
bool UK2Node_DoOnceMultiInput::CanAddPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010882)

<a id="sym-1007917"></a>

## UK2Node_DynamicCast::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 46 · prototype

```
void UK2Node_DynamicCast::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010897)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1007918"></a>

## UK2Node_DynamicCast::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 50 · prototype

```
void UK2Node_DynamicCast::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010900)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1007919"></a>

## UK2Node_DynamicCast::GetNodeTitleColor

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 51 · prototype

```
FLinearColor UK2Node_DynamicCast::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010901)

<a id="sym-1007920"></a>

## UK2Node_DynamicCast::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 52 · prototype

```
FText UK2Node_DynamicCast::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010903)

<a id="sym-1007921"></a>

## UK2Node_DynamicCast::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 53 · prototype

```
FText UK2Node_DynamicCast::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010904)

<a id="sym-1007922"></a>

## UK2Node_DynamicCast::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 54 · prototype

```
FSlateIcon UK2Node_DynamicCast::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010902)

<a id="sym-1007923"></a>

## UK2Node_DynamicCast::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 55 · prototype

```
void UK2Node_DynamicCast::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010905)

<a id="sym-1007924"></a>

## UK2Node_DynamicCast::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 56 · function

```
bool UK2Node_DynamicCast::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1007925"></a>

## UK2Node_DynamicCast::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 57 · prototype

```
void UK2Node_DynamicCast::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010907)

<a id="sym-1007926"></a>

## UK2Node_DynamicCast::HasExternalDependencies

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 58 · prototype

```
bool UK2Node_DynamicCast::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010917)

<a id="sym-1007927"></a>

## UK2Node_DynamicCast::DoPinsMatchForReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 62 · prototype

```
ERedirectType UK2Node_DynamicCast::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010915)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1007928"></a>

## UK2Node_DynamicCast::CreateNodeHandler

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 63 · prototype

```
class:FNodeHandlingFunctor * UK2Node_DynamicCast::CreateNodeHandler(class FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010916)

<a id="sym-1007929"></a>

## UK2Node_DynamicCast::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 64 · prototype

```
FText UK2Node_DynamicCast::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010918)

<a id="sym-1007930"></a>

## UK2Node_DynamicCast::GetSignature

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 65 · prototype

```
FBlueprintNodeSignature UK2Node_DynamicCast::GetSignature() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010919)

<a id="sym-1007931"></a>

## UK2Node_DynamicCast::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 66 · function

```
bool UK2Node_DynamicCast::IsNodePure() const
```

Результат определяет оператор == для левого операнда PureState и правого операнда EPureState::Pure.

AST · строки 66–66

```
66 Возвращает PureState == EPureState::Pure
```

<a id="sym-1007932"></a>

## UK2Node_DynamicCast::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 67 · prototype

```
bool UK2Node_DynamicCast::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010920)

<a id="sym-1007933"></a>

## UK2Node_DynamicCast::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 68 · prototype

```
void UK2Node_DynamicCast::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010921)

<a id="sym-1007934"></a>

## UK2Node_DynamicCast::ReallocatePinsDuringReconstruction

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 69 · prototype

```
void UK2Node_DynamicCast::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010922)

<a id="sym-1007935"></a>

## UK2Node_DynamicCast::ValidateNodeDuringCompilation

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 70 · prototype

```
void UK2Node_DynamicCast::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010923)

<a id="sym-1007936"></a>

## UK2Node_DynamicCast::IsActionFilteredOut

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 71 · prototype

```
bool UK2Node_DynamicCast::IsActionFilteredOut(const class FBlueprintActionFilter & Filter)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010925)

<a id="sym-1007937"></a>

## UK2Node_DynamicCast::GetValidCastPin

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 75 · prototype

```
UEdGraphPin * UK2Node_DynamicCast::GetValidCastPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010908)

Комментарий исходника

```
Get the 'valid cast' exec pin
```

<a id="sym-1007938"></a>

## UK2Node_DynamicCast::GetInvalidCastPin

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 78 · prototype

```
UEdGraphPin * UK2Node_DynamicCast::GetInvalidCastPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010909)

Комментарий исходника

```
Get the 'invalid cast' exec pin
```

<a id="sym-1007939"></a>

## UK2Node_DynamicCast::GetCastResultPin

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 81 · prototype

```
UEdGraphPin * UK2Node_DynamicCast::GetCastResultPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010910)

Комментарий исходника

```
Get the cast result pin
```

<a id="sym-1007940"></a>

## UK2Node_DynamicCast::GetCastSourcePin

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 84 · prototype

```
UEdGraphPin * UK2Node_DynamicCast::GetCastSourcePin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010911)

Комментарий исходника

```
Get the input object to be casted pin
```

<a id="sym-1007941"></a>

## UK2Node_DynamicCast::GetBoolSuccessPin

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 87 · prototype

```
UEdGraphPin * UK2Node_DynamicCast::GetBoolSuccessPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010912)

Комментарий исходника

```
Get the boolean output pin that signifies a successful/failed cast.
```

<a id="sym-1007942"></a>

## UK2Node_DynamicCast::SetPurity

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 95 · prototype

```
void UK2Node_DynamicCast::SetPurity(bool bNewPurity)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010913)

Комментарий исходника

```
Will change the node's purity, and reallocate pins accordingly (adding/
removing exec pins).

@param  bNewPurity  Whether to configure node as pure.
```

<a id="sym-1007943"></a>

## UK2Node_DynamicCast::CreateExecPins

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 99 · prototype

```
void UK2Node_DynamicCast::CreateExecPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010898)

Комментарий исходника

```
Determine purity and create exec pins if needed
```

<a id="sym-1007944"></a>

## UK2Node_DynamicCast::CreateSuccessPin

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 102 · prototype

```
void UK2Node_DynamicCast::CreateSuccessPin()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010899)

Комментарий исходника

```
Create success output signal pin (visible only if pure)
```

<a id="sym-1007945"></a>

## UK2Node_DynamicCast::TogglePurity

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 105 · prototype

```
void UK2Node_DynamicCast::TogglePurity()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010914)

Комментарий исходника

```
Flips the node's purity (adding/removing exec pins as needed).
```

<a id="sym-1007946"></a>

## UK2Node_DynamicCast::ReconnectPureExecPins

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 108 · prototype

```
bool UK2Node_DynamicCast::ReconnectPureExecPins(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010924)

Комментарий исходника

```
Update exec pins when converting from impure to pure.
```

<a id="sym-1007947"></a>

## UK2Node_DynamicCast::InitPureState

Source/Editor/BlueprintGraph/Classes/K2Node_DynamicCast.h, строка 111 · prototype

```
void UK2Node_DynamicCast::InitPureState()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010926)

Комментарий исходника

```
Sets the pure state to Pure or Impure if it's using the default one
```

<a id="sym-1007948"></a>

## FCustomPin::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 30 · prototype

```
FCustomPin::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1007949"></a>

## UK2Node_EaseFunction::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 51 · prototype

```
void UK2Node_EaseFunction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010936)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-1007950"></a>

## UK2Node_EaseFunction::GetNodeTitle

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 52 · prototype

```
FText UK2Node_EaseFunction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010937)

<a id="sym-1007951"></a>

## UK2Node_EaseFunction::GetNodeContextMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 53 · prototype

```
void UK2Node_EaseFunction::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Contex) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010955)

<a id="sym-1007952"></a>

## UK2Node_EaseFunction::IncludeParentNodeContextMenu

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 54 · function

```
bool UK2Node_EaseFunction::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1007953"></a>

## UK2Node_EaseFunction::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 55 · prototype

```
void UK2Node_EaseFunction::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010942)

<a id="sym-1007954"></a>

## UK2Node_EaseFunction::PinTypeChanged

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 56 · prototype

```
void UK2Node_EaseFunction::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010948)

<a id="sym-1007955"></a>

## UK2Node_EaseFunction::GetTooltipText

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 57 · prototype

```
FText UK2Node_EaseFunction::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010938)

<a id="sym-1007956"></a>

## UK2Node_EaseFunction::GetIconAndTint

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 58 · prototype

```
FSlateIcon UK2Node_EaseFunction::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010939)

<a id="sym-1007957"></a>

## UK2Node_EaseFunction::ExpandNode

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 62 · prototype

```
void UK2Node_EaseFunction::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010950)

Комментарий исходника

```
~ Begin UK2Node Interface.
```

<a id="sym-1007958"></a>

## UK2Node_EaseFunction::NotifyPinConnectionListChanged

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 63 · prototype

```
void UK2Node_EaseFunction::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010941)

<a id="sym-1007959"></a>

## UK2Node_EaseFunction::PostReconstructNode

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 64 · prototype

```
void UK2Node_EaseFunction::PostReconstructNode()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010943)

<a id="sym-1007960"></a>

## UK2Node_EaseFunction::IsConnectionDisallowed

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 65 · prototype

```
bool UK2Node_EaseFunction::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010944)

<a id="sym-1007961"></a>

## UK2Node_EaseFunction::GetMenuActions

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 66 · prototype

```
void UK2Node_EaseFunction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010945)

<a id="sym-1007962"></a>

## UK2Node_EaseFunction::GetMenuCategory

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 67 · prototype

```
FText UK2Node_EaseFunction::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010946)

<a id="sym-1007963"></a>

## UK2Node_EaseFunction::IsNodePure

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 68 · function

```
bool UK2Node_EaseFunction::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1007964"></a>

## UK2Node_EaseFunction::ResetToWildcards

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 73 · prototype

```
void UK2Node_EaseFunction::ResetToWildcards()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010954)

Комментарий исходника

```
Reset the A, B and Result pins to its initial wildcard state
```

<a id="sym-1007965"></a>

## UK2Node_EaseFunction::GetEaseFuncPin

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 76 · prototype

```
UEdGraphPin * UK2Node_EaseFunction::GetEaseFuncPin() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010951)

Комментарий исходника

```
returns the EaseFunc pin
```

<a id="sym-1007966"></a>

## UK2Node_EaseFunction::CanCustomizeCurve

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 79 · function

```
bool UK2Node_EaseFunction::CanCustomizeCurve() const
```

AST · строки 79–83

```
81 Объявляет — const auto EaseFuncPin = GetEaseFuncPin();
82 Возвращает EaseFuncPin && EaseFuncPin->LinkedTo.Num() == 0
```

<a id="sym-1007967"></a>

## UK2Node_EaseFunction::ChangePinType

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 90 · prototype

```
void UK2Node_EaseFunction::ChangePinType(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010947)

Комментарий исходника

```
Notification from the editor that the user wants to change the PinType on a selected pin

@param Pin	The pin the user wants to change the type for
```

<a id="sym-1007968"></a>

## UK2Node_EaseFunction::RefreshPinVisibility

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 93 · prototype

```
void UK2Node_EaseFunction::RefreshPinVisibility()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010952)

Комментарий исходника

```
Generates the available custom pins for the current ease function if applicable
```

<a id="sym-1007969"></a>

## UK2Node_EaseFunction::UpdatePin

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 96 · prototype

```
bool UK2Node_EaseFunction::UpdatePin(UEdGraphPin * MyPin,UEdGraphPin * OtherPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010949)

Комментарий исходника

```
Update MyPin with data from another pin. Return FALSE in case nothing was changed, TRUE otherwise.
```

<a id="sym-1007970"></a>

## UK2Node_EaseFunction::SetPinToolTip

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 105 · prototype

```
void UK2Node_EaseFunction::SetPinToolTip(UEdGraphPin & MutatablePin,const FText & PinDescription) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010940)

Комментарий исходника

```
Takes the specified "MutatablePin" and sets its 'PinToolTip' field (according
to the specified description)

@param   MutatablePin	The pin you want to set tool-tip text on
@param   PinDescription	A string describing the pin's purpose
```

<a id="sym-1007971"></a>

## UK2Node_EaseFunction::GenerateExtraPins

Source/Editor/BlueprintGraph/Classes/K2Node_EaseFunction.h, строка 108 · prototype

```
void UK2Node_EaseFunction::GenerateExtraPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010953)

Комментарий исходника

```
Called right after the wildcard pins has been assigned a value
```

<a id="sym-1007972"></a>

## FUserPinInfo::FUserPinInfo

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 35 · function

```
GENERATED_USTRUCT_BODY () FUserPinInfo::FUserPinInfo()
```

AST · строки 35–37

```
36 Инициализирует — : DesiredPinDirection(EGPD_MAX)
37 Пустое тело функции.
```

<a id="sym-1007973"></a>

## FUserPinInfo::FUserPinInfo

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 40 · prototype

```
FUserPinInfo::FUserPinInfo(const UEdGraphPin & InPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010980)

Комментарий исходника

```
Constructs a FUserPinInfo to match an existing Pin
```

<a id="sym-1007974"></a>

## FKismetUserDeclaredFunctionMetadata::FKismetUserDeclaredFunctionMetadata

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 104 · function

```
FKismetUserDeclaredFunctionMetadata::FKismetUserDeclaredFunctionMetadata()
```

AST · строки 104–112

```
105 Инициализирует — : InstanceTitleColor(FLinearColor::White) , bIsDeprecated(false) , bCallInEditor(false) , bThreadSafe(false) , bIsUnsafeDuringActorConstruction(false) , HasLatentFunctions(INDEX_NONE)
111 Пустое тело функции.
```

<a id="sym-1007975"></a>

## FKismetUserDeclaredFunctionMetadata::SetMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 115 · prototype

```
void FKismetUserDeclaredFunctionMetadata::SetMetaData(FName Key,FString && Value)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010958)

Комментарий исходника

```
Set a metadata value on the function
```

<a id="sym-1007976"></a>

## FKismetUserDeclaredFunctionMetadata::SetMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 117 · prototype

```
void FKismetUserDeclaredFunctionMetadata::SetMetaData(FName Key,const FStringView Value)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010959)

Комментарий исходника

```
Set a metadata value on the function
```

<a id="sym-1007977"></a>

## FKismetUserDeclaredFunctionMetadata::GetMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 119 · prototype

```
const FString & FKismetUserDeclaredFunctionMetadata::GetMetaData(FName Key) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010957)

Комментарий исходника

```
Gets a metadata value on the function; asserts if the value isn't present.
```

<a id="sym-1007978"></a>

## FKismetUserDeclaredFunctionMetadata::RemoveMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 121 · prototype

```
void FKismetUserDeclaredFunctionMetadata::RemoveMetaData(FName Key)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010960)

Комментарий исходника

```
Clear metadata value on the function
```

<a id="sym-1007979"></a>

## FKismetUserDeclaredFunctionMetadata::HasMetaData

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 123 · prototype

```
bool FKismetUserDeclaredFunctionMetadata::HasMetaData(FName Key) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010956)

Комментарий исходника

```
Checks if there is metadata for a key
```

<a id="sym-1007980"></a>

## FKismetUserDeclaredFunctionMetadata::GetMetaDataMap

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 125 · prototype

```
const TMap<FName,FString> & FKismetUserDeclaredFunctionMetadata::GetMetaDataMap() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010961)

Комментарий исходника

```
Gets all metadata associated with this function
```

<a id="sym-1007981"></a>

## UK2Node_EditablePinBase::IsEditable

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 144 · function

```
bool UK2Node_EditablePinBase::IsEditable() const
```

AST · строки 144–144

```
144 Возвращает bIsEditable
```

<a id="sym-1007982"></a>

## UK2Node_EditablePinBase::Serialize

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 147 · prototype

```
void UK2Node_EditablePinBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010973)

Комментарий исходника

```
UObject interface
```

<a id="sym-1007983"></a>

## UK2Node_EditablePinBase::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 148 · prototype

```
void UK2Node_EditablePinBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010974)

<a id="sym-1007984"></a>

## UK2Node_EditablePinBase::ExportCustomProperties

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 149 · prototype

```
void UK2Node_EditablePinBase::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010971)

<a id="sym-1007985"></a>

## UK2Node_EditablePinBase::ImportCustomProperties

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 150 · prototype

```
void UK2Node_EditablePinBase::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010972)

<a id="sym-1007986"></a>

## UK2Node_EditablePinBase::AllocateDefaultPins

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 154 · prototype

```
void UK2Node_EditablePinBase::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010964)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1007987"></a>

## UK2Node_EditablePinBase::PinDefaultValueChanged

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 155 · prototype

```
void UK2Node_EditablePinBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010975)

<a id="sym-1007988"></a>

## UK2Node_EditablePinBase::ShouldShowNodeProperties

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 159 · function

```
bool UK2Node_EditablePinBase::ShouldShowNodeProperties() const
```

AST · строки 159–159

```
159 Возвращает bIsEditable
```

<a id="sym-1007989"></a>

## UK2Node_EditablePinBase::CanCreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 169 · function

```
bool UK2Node_EditablePinBase::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-1007990"></a>

## UK2Node_EditablePinBase::CreateUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 178 · prototype

```
UEdGraphPin * UK2Node_EditablePinBase::CreateUserDefinedPin(const FName InPinName,const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,bool bUseUniqueName=true)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010965)

Комментарий исходника

```
Creates a UserPinInfo from the specified information, and also adds a pin based on that description to the node

@param	InPinName				Name of the pin to create
@param	InPinType				The type info for the pin to create
@param	InDesiredDirection		Desired direction of the pin, will auto-correct if the direction is not allowed on the pin.
```

<a id="sym-1007991"></a>

## UK2Node_EditablePinBase::RemoveUserDefinedPin

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 185 · prototype

```
void UK2Node_EditablePinBase::RemoveUserDefinedPin(TSharedPtr<FUserPinInfo> PinToRemove)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010966)

Комментарий исходника

```
Removes a pin from the user-defined array, and removes the pin with the same name from the Pins array

@param	PinToRemove	Shared pointer to the pin to remove from the UserDefinedPins array.  Corresponding pin in the Pins array will also be removed
```

<a id="sym-1007992"></a>

## UK2Node_EditablePinBase::RemoveUserDefinedPinByName

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 192 · prototype

```
void UK2Node_EditablePinBase::RemoveUserDefinedPinByName(const FName PinName)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010967)

Комментарий исходника

```
Removes from the user-defined array, and removes the pin with the same name from the Pins array

@param	PinName name of pin to remove
```

<a id="sym-1007993"></a>

## UK2Node_EditablePinBase::UserDefinedPinExists

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 200 · prototype

```
bool UK2Node_EditablePinBase::UserDefinedPinExists(const FName PinName) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010969)

Комментарий исходника

```
Check if a pin with this name exists in the user defined pin set

@param	PinName name of pin check existence of
@return	True if a user defined pin with this name exists
```

<a id="sym-1007994"></a>

## UK2Node_EditablePinBase::CreatePinFromUserDefinition

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 208 · function

```
UEdGraphPin * UK2Node_EditablePinBase::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 208–208

```
208 Возвращает nullptr
```

<a id="sym-1007995"></a>

## UK2Node_EditablePinBase::ModifyUserDefinedPinDefaultValue

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 211 · prototype

```
bool UK2Node_EditablePinBase::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010976)

Комментарий исходника

```
Modifies the default value of an existing pin on the node, this will update both the UserPinInfo and the linked editor pin
```

<a id="sym-1007996"></a>

## UK2Node_EditablePinBase::UpdateUserDefinedPinDefaultValues

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 214 · prototype

```
bool UK2Node_EditablePinBase::UpdateUserDefinedPinDefaultValues()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010977)

Комментарий исходника

```
Copies default value data from the graph pins to the user pins, returns true if any were modified
```

<a id="sym-1007997"></a>

## UK2Node_EditablePinBase::CreateUserDefinedPinsForFunctionEntryExit

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 219 · prototype

```
bool UK2Node_EditablePinBase::CreateUserDefinedPinsForFunctionEntryExit(const UFunction * Function,bool bForFunctionEntry)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010979)

Комментарий исходника

```
Creates function pins that are user defined based on a function signature.
```

<a id="sym-1007998"></a>

## UK2Node_EditablePinBase::CanModifyExecutionWires

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 224 · function

```
bool UK2Node_EditablePinBase::CanModifyExecutionWires()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–224

```
224 Возвращает false
```

<a id="sym-1007999"></a>

## UK2Node_EditablePinBase::CanUseRefParams

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 229 · function

```
bool UK2Node_EditablePinBase::CanUseRefParams() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–229

```
229 Возвращает false
```

<a id="sym-1008000"></a>

## UK2Node_EditablePinBase::ShouldUseConstRefParams

Source/Editor/BlueprintGraph/Classes/K2Node_EditablePinBase.h, строка 234 · function

```
bool UK2Node_EditablePinBase::ShouldUseConstRefParams() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 234–234

```
234 Возвращает false
```

