# Записи 738001–739000

[По модулям](README.md) · [Предыдущий том](symbols-0738.md) · [Следующий том](symbols-0740.md)

<a id="sym-738001"></a>

## URigVMController::SetPinCategoryIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1432 · prototype

```
UE_API bool URigVMController::SetPinCategoryIndex(const URigVMNode * InNode,const FString & InPinCategory,int32 InNewIndex,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734718)

<a id="sym-738002"></a>

## URigVMController::SetPinCategoryExpansion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1433 · prototype

```
UE_API bool URigVMController::SetPinCategoryExpansion(const URigVMNode * InNode,const FString & InPinCategory,bool bIsExpanded,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734720)

<a id="sym-738003"></a>

## URigVMController::SetPinIndexInCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1434 · prototype

```
UE_API bool URigVMController::SetPinIndexInCategory(URigVMPin * InPin,int32 InIndexInCategory,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734722)

<a id="sym-738004"></a>

## URigVMController::SetNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1435 · prototype

```
UE_API bool URigVMController::SetNodeLayout(const URigVMNode * InNode,FRigVMNodeLayout InLayout,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0735.md#sym-734724)

<a id="sym-738005"></a>

## URigVMController::ClearNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1436 · prototype

```
UE_API bool URigVMController::ClearNodeLayout(const URigVMNode * InNode,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0735.md#sym-734726)

<a id="sym-738006"></a>

## URigVMController::SetPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1437 · prototype

```
UE_API bool URigVMController::SetPinCategories(const FName & InNodeName,const TArray<FString> & InCategories,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734727)

<a id="sym-738007"></a>

## URigVMController::SetPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1438 · prototype

```
UE_API bool URigVMController::SetPinCategories(const URigVMNode * InNode,const TArray<FString> & InCategories,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734728)

<a id="sym-738008"></a>

## URigVMController::SetVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1439 · prototype

```
UE_API bool URigVMController::SetVariableName(URigVMVariableNode * InVariableNode,const FName & InVariableName,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734837)

<a id="sym-738009"></a>

## URigVMController::ForEveryPinRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1440 · prototype

```
UE_API void URigVMController::ForEveryPinRecursively(URigVMPin * InPin,TFunction<void (URigVMPin *)> OnEachPinFunction)
```

[Разбор связанной реализации](symbols-0735.md#sym-734866)

<a id="sym-738010"></a>

## URigVMController::ForEveryPinRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1441 · prototype

```
UE_API void URigVMController::ForEveryPinRecursively(URigVMNode * InNode,TFunction<void (URigVMPin *)> OnEachPinFunction)
```

[Разбор связанной реализации](symbols-0735.md#sym-734867)

<a id="sym-738011"></a>

## URigVMController::CollapseNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1442 · prototype

```
UE_API URigVMCollapseNode * URigVMController::CollapseNodes(const TArray<URigVMNode * > & InNodes,const FString & InCollapseNodeName,bool bSetupUndoRedo,bool bIsAggregate)
```

[Разбор связанной реализации](symbols-0735.md#sym-734639)

<a id="sym-738012"></a>

## URigVMController::ExpandLibraryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1443 · prototype

```
UE_API TArray<URigVMNode * > URigVMController::ExpandLibraryNode(URigVMLibraryNode * InNode,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734655)

<a id="sym-738013"></a>

## URigVMController::PromoteCollapseNodeToFunctionReferenceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1444 · prototype

```
UE_API URigVMFunctionReferenceNode * URigVMController::PromoteCollapseNodeToFunctionReferenceNode(URigVMCollapseNode * InCollapseNode,bool bSetupUndoRedo,const FString & InExistingFunctionDefinitionPath)
```

[Разбор связанной реализации](symbols-0735.md#sym-734659)

<a id="sym-738014"></a>

## URigVMController::PromoteFunctionReferenceNodeToCollapseNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1445 · prototype

```
UE_API URigVMCollapseNode * URigVMController::PromoteFunctionReferenceNodeToCollapseNode(URigVMFunctionReferenceNode * InFunctionRefNode,bool bSetupUndoRedo,bool bRemoveFunctionDefinition)
```

[Разбор связанной реализации](symbols-0735.md#sym-734661)

<a id="sym-738015"></a>

## URigVMController::SetReferencedFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1446 · prototype

```
UE_API void URigVMController::SetReferencedFunction(URigVMFunctionReferenceNode * InFunctionRefNode,URigVMLibraryNode * InNewReferencedNode,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734662)

<a id="sym-738016"></a>

## URigVMController::RefreshFunctionPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1448 · prototype

```
UE_API void URigVMController::RefreshFunctionPins(URigVMNode * InNode,bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734663)

<a id="sym-738017"></a>

## URigVMController::ReportRemovedLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1450 · prototype

```
UE_API void URigVMController::ReportRemovedLink(const FString & InSourcePinPath,const FString & InTargetPinPath,const FString & Reason=FString ())
```

[Разбор связанной реализации](symbols-0735.md#sym-734664)

<a id="sym-738018"></a>

## URigVMController::GetRedirectedPinPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1464 · prototype

```
UE_API TMap<FString,FString> URigVMController::GetRedirectedPinPaths(URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734906)

<a id="sym-738019"></a>

## URigVMController::GetPinState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1465 · prototype

```
UE_API FPinState URigVMController::GetPinState(const URigVMPin * InPin,bool bStoreWeakInjectionInfos=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734907)

<a id="sym-738020"></a>

## URigVMController::GetPinStates

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1466 · prototype

```
UE_API TMap<FString,FPinState> URigVMController::GetPinStates(URigVMNode * InNode,bool bStoreWeakInjectionInfos=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-738021"></a>

## URigVMController::ApplyPinState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1467 · prototype

```
UE_API void URigVMController::ApplyPinState(URigVMPin * InPin,const FPinState & InPinState,bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734909)

<a id="sym-738022"></a>

## URigVMController::PostProcessDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1471 · prototype

```
UE_API void URigVMController::PostProcessDefaultValue(const URigVMPin * Pin,FString & OutDefaultValue)
```

[Разбор связанной реализации](symbols-0735.md#sym-734924)

<a id="sym-738023"></a>

## URigVMController::GetColorFromMetadata

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1475 · prototype

```
UE_API FLinearColor URigVMController::GetColorFromMetadata(const FString & InMetadata)
```

[Разбор связанной реализации](symbols-0735.md#sym-734905)

<a id="sym-738024"></a>

## URigVMController::CreateDefaultValueForStructIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1476 · prototype

```
UE_API void URigVMController::CreateDefaultValueForStructIfRequired(UScriptStruct * InStruct,FString & InOutDefaultValue)
```

[Разбор связанной реализации](symbols-0735.md#sym-734923)

<a id="sym-738025"></a>

## URigVMController::OverrideDefaultValueMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1477 · prototype

```
UE_API void URigVMController::OverrideDefaultValueMember(const FString & InMemberName,const FString & InMemberValue,FString & InOutDefaultValue)
```

[Разбор связанной реализации](symbols-0735.md#sym-734925)

<a id="sym-738026"></a>

## URigVMController::ResolveTemplateNodeMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1479 · prototype

```
UE_API void URigVMController::ResolveTemplateNodeMetaData(URigVMTemplateNode * InNode,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734927)

<a id="sym-738027"></a>

## URigVMController::ResolveTemplateNodeMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1480 · prototype

```
UE_API void URigVMController::ResolveTemplateNodeMetaData(URigVMTemplateNode * InNode,const TArray<int32> & InFilteredPermutationIndices,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0735.md#sym-734926)

<a id="sym-738028"></a>

## URigVMController::ChangePinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1485 · prototype

```
UE_API bool URigVMController::ChangePinType(const FString & InPinPath,const FString & InCPPType,const FName & InCPPTypeObjectPath,bool bSetupUndoRedo,bool bSetupOrphanPins=true,bool bBreakLinks=true,bool bRemoveSubPins=true,bool bInitializeDefaultValue=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734943)

<a id="sym-738029"></a>

## URigVMController::ChangePinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1486 · prototype

```
UE_API bool URigVMController::ChangePinType(URigVMPin * InPin,const FString & InCPPType,const FName & InCPPTypeObjectPath,bool bSetupUndoRedo,bool bSetupOrphanPins=true,bool bBreakLinks=true,bool bRemoveSubPins=true,bool bInitializeDefaultValue=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734944)

<a id="sym-738030"></a>

## URigVMController::ChangePinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1487 · prototype

```
UE_API bool URigVMController::ChangePinType(URigVMPin * InPin,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo,bool bSetupOrphanPins=true,bool bBreakLinks=true,bool bRemoveSubPins=true,bool bInitializeDefaultValue=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734945)

<a id="sym-738031"></a>

## URigVMController::ChangePinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1488 · prototype

```
UE_API bool URigVMController::ChangePinType(URigVMPin * InPin,TRigVMTypeIndex InTypeIndex,bool bSetupUndoRedo,bool bSetupOrphanPins=true,bool bBreakLinks=true,bool bRemoveSubPins=true,bool bInitializeDefaultValue=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734946)

<a id="sym-738032"></a>

## URigVMController::MarkPackageDirty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1490 · prototype

```
UE_API bool URigVMController::MarkPackageDirty(const UObject * InObjectToDirty) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734951)

<a id="sym-738033"></a>

## URigVMController::RenameObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1491 · prototype

```
UE_API bool URigVMController::RenameObject(UObject * InObjectToRename,const TCHAR * InNewName,UObject * InNewOuter=nullptr,ERenameFlags InFlags=REN_None) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734952)

<a id="sym-738034"></a>

## URigVMController::DestroyObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1492 · prototype

```
UE_API void URigVMController::DestroyObject(UObject * InObjectToDestroy) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734953)

<a id="sym-738035"></a>

## URigVMController::MakeExecutePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1493 · prototype

```
UE_API URigVMPin * URigVMController::MakeExecutePin(URigVMNode * InNode,const FName & InName)
```

[Разбор связанной реализации](symbols-0735.md#sym-734954)

<a id="sym-738036"></a>

## URigVMController::MakeExecutePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1494 · prototype

```
UE_API bool URigVMController::MakeExecutePin(URigVMPin * InOutPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734955)

<a id="sym-738037"></a>

## URigVMController::AddGraphNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1495 · prototype

```
UE_API bool URigVMController::AddGraphNode(URigVMNode * InNode,bool bNotify)
```

[Разбор связанной реализации](symbols-0735.md#sym-734957)

<a id="sym-738038"></a>

## URigVMController::AddNodePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1496 · prototype

```
UE_API void URigVMController::AddNodePin(URigVMNode * InNode,URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734958)

<a id="sym-738039"></a>

## URigVMController::AddSubPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1497 · prototype

```
UE_API void URigVMController::AddSubPin(URigVMPin * InParentPin,URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734959)

<a id="sym-738040"></a>

## URigVMController::EnsurePinValidity

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1498 · prototype

```
UE_API bool URigVMController::EnsurePinValidity(URigVMPin * InPin,bool bRecursive)
```

[Разбор связанной реализации](symbols-0735.md#sym-734960)

<a id="sym-738041"></a>

## URigVMController::ValidatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1499 · prototype

```
UE_API void URigVMController::ValidatePin(URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0735.md#sym-734962)

<a id="sym-738042"></a>

## URigVMController::EnsureLocalVariableValidity

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1503 · prototype

```
UE_API bool URigVMController::EnsureLocalVariableValidity()
```

[Разбор связанной реализации](symbols-0735.md#sym-734963)

Комментарий исходника

```
recreate the CPP type strings for variables that reference a type object
they can get out of sync when the variable references a user defined struct
```

<a id="sym-738043"></a>

## URigVMController::GetAllVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1505 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMController::GetAllVariables(const bool bIncludeInputArguments=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734967)

<a id="sym-738044"></a>

## URigVMController::RefreshFunctionReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1507 · prototype

```
UE_API void URigVMController::RefreshFunctionReferences(const URigVMLibraryNode * InFunctionDefinition,bool bSetupUndoRedo,bool bLoadIfNecessary)
```

[Разбор связанной реализации](symbols-0735.md#sym-734969)

<a id="sym-738045"></a>

## URigVMController::PropagateNotificationToFunctionReferences

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1508 · prototype

```
UE_API void URigVMController::PropagateNotificationToFunctionReferences(const URigVMLibraryNode * InFunctionDefinition,ERigVMGraphNotifType InNotifType,UObject * InSubject,bool bLoadIfNecessary)
```

[Разбор связанной реализации](symbols-0735.md#sym-734972)

<a id="sym-738046"></a>

## URigVMController::PropagateExposedPinTypeChangeToReferencesAndInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1512 · prototype

```
UE_API void URigVMController::PropagateExposedPinTypeChangeToReferencesAndInterface(const URigVMLibraryNode * InFunctionDefinition,bool bSetupOrphanPins)
```

[Разбор связанной реализации](symbols-0735.md#sym-734971)

Комментарий исходника

```
Mirror of the cross-graph pin layout propagation in ChangeExposedPinType_Internal —
not on the action stack on its own, so FRigVMChangePinTypeAction::Undo/Redo replays it.
```

<a id="sym-738047"></a>

## URigVMController::GetVariableByProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1516 · prototype

```
UE_API FRigVMExternalVariable URigVMController::GetVariableByProperty(const FProperty * InExternalVariableProperty) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734964)

<a id="sym-738048"></a>

## URigVMController::GetVariableByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1517 · prototype

```
UE_API FRigVMExternalVariable URigVMController::GetVariableByName(const FName & InExternalVariableName,const bool bIncludeInputArguments=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734965)

<a id="sym-738049"></a>

## URigVMController::GetVariableByGuid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1518 · prototype

```
UE_API FRigVMExternalVariable URigVMController::GetVariableByGuid(const FGuid & InExternalVariableGuid,const bool bIncludeInputArguments=false) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734966)

<a id="sym-738050"></a>

## URigVMController::FLinkedPath::FLinkedPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1522 · function

```
URigVMController::FLinkedPath::FLinkedPath()
```

AST · строки 1522–1525

```
1523 Инициализирует — : bSourceNodeIsInjected(false) , bTargetNodeIsInjected(false)
1525 Пустое тело функции.
```

<a id="sym-738051"></a>

## URigVMController::FLinkedPath::FLinkedPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1527 · prototype

```
URigVMController::FLinkedPath::FLinkedPath(URigVMLink * InLink)
```

[Разбор связанной реализации](symbols-0735.md#sym-734974)

<a id="sym-738052"></a>

## URigVMController::FLinkedPath::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1529 · prototype

```
URigVMGraph * URigVMController::FLinkedPath::GetGraph(URigVMGraph * InGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734975)

<a id="sym-738053"></a>

## URigVMController::FLinkedPath::GetPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1530 · prototype

```
FString URigVMController::FLinkedPath::GetPinPathRepresentation() const
```

[Разбор связанной реализации](symbols-0735.md#sym-734976)

<a id="sym-738054"></a>

## URigVMController::FLinkedPath::GetSourcePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1531 · prototype

```
URigVMPin * URigVMController::FLinkedPath::GetSourcePin(URigVMGraph * InGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734977)

<a id="sym-738055"></a>

## URigVMController::FLinkedPath::GetTargetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1532 · prototype

```
URigVMPin * URigVMController::FLinkedPath::GetTargetPin(URigVMGraph * InGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734978)

<a id="sym-738056"></a>

## URigVMController::FLinkedPath::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1536 · function

```
bool URigVMController::FLinkedPath::operator ==(const FLinkedPath & InOther) const
```

AST · строки 1536–1536

```
1536 Возвращает GetTypeHash(*this) == GetTypeHash(InOther)
```

<a id="sym-738057"></a>

## URigVMController::FLinkedPath::operator !=

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1537 · function

```
bool URigVMController::FLinkedPath::operator !=(const FLinkedPath & InOther) const
```

AST · строки 1537–1537

```
1537 Возвращает !(*this == InOther)
```

<a id="sym-738058"></a>

## URigVMController::FRestoreLinkedPathSettings::FRestoreLinkedPathSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1549 · function

```
URigVMController::FRestoreLinkedPathSettings::FRestoreLinkedPathSettings()
```

AST · строки 1549–1554

```
1550 Инициализирует — : bFollowCoreRedirectors(false) , bRelayToOrphanPins(false) , bIsImportingFromText(false) , UserDirection(ERigVMPinDirection::Invalid)
1554 Пустое тело функции.
```

<a id="sym-738059"></a>

## URigVMController::GetLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1565 · prototype

```
UE_API TArray<FLinkedPath> URigVMController::GetLinkedPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-738060"></a>

## URigVMController::GetLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1566 · prototype

```
UE_API TArray<FLinkedPath> URigVMController::GetLinkedPaths(const TArray<URigVMLink * > & InLinks)
```

Реализация для этой записи пока не установлена.

<a id="sym-738061"></a>

## URigVMController::GetLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1567 · prototype

```
UE_API TArray<FLinkedPath> URigVMController::GetLinkedPaths(URigVMNode * InNode,bool bIncludeInjectionNodes=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-738062"></a>

## URigVMController::GetLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1568 · prototype

```
UE_API TArray<FLinkedPath> URigVMController::GetLinkedPaths(const TArray<URigVMNode * > & InNodes,bool bIncludeInjectionNodes=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-738063"></a>

## URigVMController::GetLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1569 · prototype

```
UE_API TArray<FLinkedPath> URigVMController::GetLinkedPaths(const URigVMPin * InPin,bool bSourceLinksRecursive=false,bool bTargetLinksRecursive=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-738064"></a>

## URigVMController::BreakLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1570 · prototype

```
UE_API bool URigVMController::BreakLinkedPaths(const TArray<FLinkedPath> & InLinkedPaths,bool bSetupUndoRedo=false,bool bRelyOnBreakLink=true)
```

[Разбор связанной реализации](symbols-0735.md#sym-734985)

<a id="sym-738065"></a>

## URigVMController::RestoreLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1571 · prototype

```
UE_API bool URigVMController::RestoreLinkedPaths(const TArray<FLinkedPath> & InLinkedPaths,const FRestoreLinkedPathSettings & InSettings=FRestoreLinkedPathSettings (),bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734991)

<a id="sym-738066"></a>

## URigVMController::RemapLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1575 · prototype

```
UE_API TArray<FLinkedPath> URigVMController::RemapLinkedPaths(const TArray<FLinkedPath> & InLinkedPaths,const FRestoreLinkedPathSettings & InSettings=FRestoreLinkedPathSettings (),bool bSetupUndoRedo=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-738067"></a>

## URigVMController::FastBreakLinkedPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1579 · prototype

```
UE_API bool URigVMController::FastBreakLinkedPaths(const TArray<FLinkedPath> & InLinkedPaths,bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0735.md#sym-734986)

<a id="sym-738068"></a>

## URigVMController::FindLinkFromPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1580 · prototype

```
UE_API URigVMLink * URigVMController::FindLinkFromPinPathRepresentation(const FString & InPinPathRepresentation,bool bLookForDetachedLink) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734987)

<a id="sym-738069"></a>

## URigVMController::ProcessDetachedLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1581 · prototype

```
UE_API void URigVMController::ProcessDetachedLinks(const FRestoreLinkedPathSettings & InSettings=FRestoreLinkedPathSettings ())
```

[Разбор связанной реализации](symbols-0735.md#sym-734994)

<a id="sym-738070"></a>

## URigVMController::RegisterUseOfTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1585 · prototype

```
UE_API void URigVMController::RegisterUseOfTemplate(const URigVMTemplateNode * InNode)
```

[Разбор связанной реализации](symbols-0735.md#sym-734995)

Комментарий исходника

```
Registers this template node's use for later determining the commonly used types
```

<a id="sym-738071"></a>

## URigVMController::GetCommonlyUsedTypesForTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1588 · prototype

```
UE_API FRigVMTemplate::FTypeMap URigVMController::GetCommonlyUsedTypesForTemplate(const URigVMTemplateNode * InNode) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734996)

Комментарий исходника

```
Inquire on the commonly used types for a template node. This can be used to resolve a node without user input (as a default)
```

<a id="sym-738072"></a>

## URigVMController::GetActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1592 · prototype

```
UE_API URigVMActionStack * URigVMController::GetActionStack() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735026)

<a id="sym-738073"></a>

## URigVMController::GetActionStack_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1593 · prototype

```
UE_API URigVMActionStack * URigVMController::GetActionStack_NoLock() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735027)

<a id="sym-738074"></a>

## URigVMController::SetActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1596 · prototype

```
UE_API void URigVMController::SetActionStack(URigVMActionStack * InActionStack)
```

[Разбор связанной реализации](symbols-0736.md#sym-735029)

<a id="sym-738075"></a>

## URigVMController::SetActionStack_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1597 · prototype

```
UE_API void URigVMController::SetActionStack_NoLock(URigVMActionStack * InActionStack)
```

[Разбор связанной реализации](symbols-0736.md#sym-735030)

<a id="sym-738076"></a>

## URigVMController::ConvertRerouteNodeToDispatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1599 · prototype

```
UE_API URigVMNode * URigVMController::ConvertRerouteNodeToDispatch(URigVMRerouteNode * InRerouteNode,const FName & InTemplateNotation,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0735.md#sym-734997)

<a id="sym-738077"></a>

## URigVMController::GetClientHost_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1603 · prototype

```
UE_API IRigVMClientHost * URigVMController::GetClientHost_Internal(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0735.md#sym-734537)

<a id="sym-738078"></a>

## URigVMController::CreatePinFromPinInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1604 · prototype

```
UE_API URigVMPin * URigVMController::CreatePinFromPinInfo(const FRigVMRegistry & InRegistry,const FRigVMPinInfoArray & InPreviousPinInfos,const FRigVMPinInfo & InPinInfo,const FString & InPinPath,UObject * InOuter)
```

[Разбор связанной реализации](symbols-0735.md#sym-734911)

<a id="sym-738079"></a>

## URigVMController::UpdateGraphSectionsIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1605 · prototype

```
void URigVMController::UpdateGraphSectionsIfRequired()
```

[Разбор связанной реализации](symbols-0735.md#sym-734912)

<a id="sym-738080"></a>

## URigVMController::PatchRerouteNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1608 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchRerouteNodesOnLoad()
```

[Разбор связанной реализации](symbols-0735.md#sym-734999)

Комментарий исходника

```
backwards compatibility code
```

<a id="sym-738081"></a>

## URigVMController::PatchUnitNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1609 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchUnitNodesOnLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735002)

<a id="sym-738082"></a>

## URigVMController::PatchDispatchNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1610 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchDispatchNodesOnLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735003)

<a id="sym-738083"></a>

## URigVMController::PatchBranchNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1611 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchBranchNodesOnLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735004)

<a id="sym-738084"></a>

## URigVMController::PatchIfSelectNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1612 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchIfSelectNodesOnLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735006)

<a id="sym-738085"></a>

## URigVMController::PatchArrayNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1613 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchArrayNodesOnLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735008)

<a id="sym-738086"></a>

## URigVMController::PatchReduceArrayFloatDoubleConvertsionsOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1614 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchReduceArrayFloatDoubleConvertsionsOnLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735010)

<a id="sym-738087"></a>

## URigVMController::PatchInvalidLinksOnWildcards

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1615 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchInvalidLinksOnWildcards()
```

[Разбор связанной реализации](symbols-0736.md#sym-735011)

<a id="sym-738088"></a>

## URigVMController::PatchFunctionsWithInvalidReturnPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1616 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchFunctionsWithInvalidReturnPaths()
```

[Разбор связанной реализации](symbols-0736.md#sym-735012)

<a id="sym-738089"></a>

## URigVMController::PatchExecutePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1617 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchExecutePins()
```

[Разбор связанной реализации](symbols-0736.md#sym-735016)

<a id="sym-738090"></a>

## URigVMController::PatchLazyPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1618 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchLazyPins()
```

[Разбор связанной реализации](symbols-0736.md#sym-735017)

<a id="sym-738091"></a>

## URigVMController::PatchConstantPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1619 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchConstantPins()
```

[Разбор связанной реализации](symbols-0736.md#sym-735018)

<a id="sym-738092"></a>

## URigVMController::PatchPinDefaultValues

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1620 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchPinDefaultValues()
```

[Разбор связанной реализации](symbols-0736.md#sym-735019)

<a id="sym-738093"></a>

## URigVMController::PatchUserDefinedStructPinNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1621 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchUserDefinedStructPinNames()
```

[Разбор связанной реализации](symbols-0736.md#sym-735020)

<a id="sym-738094"></a>

## URigVMController::PatchLocalVariableTypes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1622 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchLocalVariableTypes()
```

[Разбор связанной реализации](symbols-0736.md#sym-735021)

<a id="sym-738095"></a>

## URigVMController::PatchPinGuidInCollapseNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1623 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchPinGuidInCollapseNodes()
```

[Разбор связанной реализации](symbols-0736.md#sym-735022)

<a id="sym-738096"></a>

## URigVMController::PatchExternalVariablesToArguments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1624 · prototype

```
UE_API FRigVMClientPatchResult URigVMController::PatchExternalVariablesToArguments(bool bInSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0736.md#sym-735023)

<a id="sym-738097"></a>

## URigVMController::GetDefaultValueType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1626 · prototype

```
UE_API ERigVMPinDefaultValueType URigVMController::GetDefaultValueType(const URigVMPin * InPin,const FString & InDefaultValue) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735025)

<a id="sym-738098"></a>

## URigVMController::SortGraphElementsByGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1629 · function

```
void URigVMController::SortGraphElementsByGraphDepth(TArray<T * > & InOutElements,bool bReverse=false)
```

AST · строки 1629–1667

```
1631 Если (InOutElements.IsEmpty())
1633   Завершает вызов без значения
1636 Объявляет — int32 MinDepth = InOutElements[0]->GetGraphDepth();
1637 Объявляет — int32 MaxDepth = MinDepth;
1638 Объявляет — int32 Increment = 1;
1639 Объявляет — TMap<int32, TArray<T*>> ElementsPerDepth;
1640 Перебор — for(T* Element : InOutElements)
1642   Объявляет — const int32 Depth = Element->GetGraphDepth();
1643   Вызывает ElementsPerDepth.FindOrAdd(Depth).Add(Element)
1644   Записывает в MinDepth значение FMath::Min<int32>(MinDepth, Depth)
1645   Записывает в MaxDepth значение FMath::Max<int32>(MaxDepth, Depth)
1648 Если (bReverse)
1650   Вызывает Swap(MinDepth, MaxDepth)
1651   Записывает в Increment значение -1
1654 Вызывает InOutElements.Reset()
1655 Цикл — for(int32 Depth = MinDepth; /* no exit condition */; Depth += Increment)
1657   Если (const TArray<T*>* Elements = ElementsPerDepth.Find(Depth))
1659     Вызывает InOutElements.Append(*Elements)
1662   Если (Depth == MaxDepth)
1664     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-738099"></a>

## URigVMController::SortGraphElementsByImportOrder

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1670 · function

```
void URigVMController::SortGraphElementsByImportOrder(TArray<TObjectPtr<T>> InOutElements,const TArray<T * > & InElementsInImportOrder,const TArray<T * > & InPreviousElementPriorToImport)
```

AST · строки 1670–1684

```
1675 Вызывает Algo::SortBy(InOutElements, [InElementsInImportOrder, InPreviousElementPriorToImport](T* Element) -> int32 { const int32 ImportOrderIndex = InElementsInImportOrder.Find(Element); if(ImportOrderIndex != INDEX_NONE) { return ImportOrderIndex + InPreviousElementPriorToImport.Num(); } return InPreviousElementPriorToImport.Find(Element); })
```

<a id="sym-738100"></a>

## URigVMController::SortGraphElementsByImportOrder::__anon5efab3a90102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1676 · function

```
int32 URigVMController::SortGraphElementsByImportOrder::__anon5efab3a90102(T* Element)
```

Лямбда AST · строки 1676–1683

```
1675 Захват лямбды — [InElementsInImportOrder, InPreviousElementPriorToImport]
1677 Объявляет — const int32 ImportOrderIndex = InElementsInImportOrder.Find(Element);
1678 Если (ImportOrderIndex != INDEX_NONE)
1680   Возвращает ImportOrderIndex + InPreviousElementPriorToImport.Num()
1682 Возвращает InPreviousElementPriorToImport.Find(Element)
```

<a id="sym-738101"></a>

## URigVMController::FRigVMStructPinRedirectorKey::FRigVMStructPinRedirectorKey

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1714 · function

```
URigVMController::FRigVMStructPinRedirectorKey::FRigVMStructPinRedirectorKey()
```

AST · строки 1714–1716

```
1715 Пустое тело функции.
```

<a id="sym-738102"></a>

## URigVMController::FRigVMStructPinRedirectorKey::FRigVMStructPinRedirectorKey

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1718 · function

```
URigVMController::FRigVMStructPinRedirectorKey::FRigVMStructPinRedirectorKey(UScriptStruct * InScriptStruct,const FString & InPinPathInNode)
```

AST · строки 1718–1722

```
1719 Инициализирует — : Struct(InScriptStruct) , PinPathInNode(InPinPathInNode)
1721 Пустое тело функции.
```

<a id="sym-738103"></a>

## URigVMController::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1724 · function

```
uint32 URigVMController::GetTypeHash(const FRigVMStructPinRedirectorKey & Cache)
```

AST · строки 1724–1727

```
1726 Возвращает HashCombine(GetTypeHash(Cache.Struct), GetTypeHash(Cache.PinPathInNode))
```

<a id="sym-738104"></a>

## URigVMController::FRigVMStructPinRedirectorKey::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1729 · function

```
bool URigVMController::FRigVMStructPinRedirectorKey::operator ==(const FRigVMStructPinRedirectorKey & Other) const
```

AST · строки 1729–1732

```
1731 Возвращает Struct == Other.Struct && PinPathInNode == Other.PinPathInNode
```

<a id="sym-738105"></a>

## URigVMController::FRigVMStructPinRedirectorKey::operator !=

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1734 · function

```
bool URigVMController::FRigVMStructPinRedirectorKey::operator !=(const FRigVMStructPinRedirectorKey & Other) const
```

AST · строки 1734–1737

```
1736 Возвращает Struct != Other.Struct || PinPathInNode != Other.PinPathInNode
```

<a id="sym-738106"></a>

## FRigVMControllerNotifGuard::FRigVMControllerNotifGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1799 · function

```
FRigVMControllerNotifGuard::FRigVMControllerNotifGuard(URigVMController * InController,bool bInSuspendNotifications=true)
```

AST · строки 1799–1804

```
1800 Инициализирует — : Controller(InController)
1802 Записывает в bPreviousSuspendNotifications значение Controller->bSuspendNotifications
1803 Записывает в Controller->bSuspendNotifications значение bInSuspendNotifications
```

<a id="sym-738107"></a>

## FRigVMControllerNotifGuard::~FRigVMControllerNotifGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1806 · function

```
FRigVMControllerNotifGuard::~FRigVMControllerNotifGuard()
```

Выполняет присваивание Controller->bSuspendNotifications из bPreviousSuspendNotifications. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1806–1809

```
1808 Записывает в Controller->bSuspendNotifications значение bPreviousSuspendNotifications
```

<a id="sym-738108"></a>

## FRigVMDefaultValueTypeGuard::FRigVMDefaultValueTypeGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1821 · function

```
FRigVMDefaultValueTypeGuard::FRigVMDefaultValueTypeGuard(URigVMController * InController,ERigVMPinDefaultValueType InDefaultValueType=ERigVMPinDefaultValueType::Override,bool bForce=false)
```

AST · строки 1821–1829

```
1822 Инициализирует — : Controller(InController)
1824 Записывает в bPreviousDefaultValueType значение Controller->OptionalDefaultValueType
1825 Если (!bPreviousDefaultValueType.IsSet() || bForce)
1827   Записывает в Controller->OptionalDefaultValueType значение InDefaultValueType
```

<a id="sym-738109"></a>

## FRigVMDefaultValueTypeGuard::~FRigVMDefaultValueTypeGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1831 · function

```
FRigVMDefaultValueTypeGuard::~FRigVMDefaultValueTypeGuard()
```

Выполняет присваивание Controller->OptionalDefaultValueType из bPreviousDefaultValueType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1831–1834

```
1833 Записывает в Controller->OptionalDefaultValueType значение bPreviousDefaultValueType
```

<a id="sym-738110"></a>

## FRigVMControllerASTLinkCheckGuard::FRigVMControllerASTLinkCheckGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1846 · function

```
FRigVMControllerASTLinkCheckGuard::FRigVMControllerASTLinkCheckGuard(URigVMController * InController,bool bInSuspendASTLinkChecks=true)
```

AST · строки 1846–1851

```
1847 Инициализирует — : Controller(InController)
1849 Записывает в bPreviousSuspendASTLinkChecks значение Controller->bSuspendASTLinkChecks
1850 Записывает в Controller->bSuspendASTLinkChecks значение bInSuspendASTLinkChecks
```

<a id="sym-738111"></a>

## FRigVMControllerASTLinkCheckGuard::~FRigVMControllerASTLinkCheckGuard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1853 · function

```
FRigVMControllerASTLinkCheckGuard::~FRigVMControllerASTLinkCheckGuard()
```

Выполняет присваивание Controller->bSuspendASTLinkChecks из bPreviousSuspendASTLinkChecks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1853–1856

```
1855 Записывает в Controller->bSuspendASTLinkChecks значение bPreviousSuspendASTLinkChecks
```

<a id="sym-738112"></a>

## URigVMControllerSettings::URigVMControllerSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1881 · prototype

```
UE_API URigVMControllerSettings::URigVMControllerSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0736.md#sym-735032)

<a id="sym-738113"></a>

## FRigVMControllerGraphSectionsScope::FRigVMControllerGraphSectionsScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1901 · function

```
FRigVMControllerGraphSectionsScope::FRigVMControllerGraphSectionsScope(URigVMController * InController)
```

AST · строки 1901–1908

```
1902 Инициализирует — : Controller(InController)
1904 Если (Controller)
1906   Операция — Controller->UpdateGraphSectionsBracket++
```

<a id="sym-738114"></a>

## FRigVMControllerGraphSectionsScope::~FRigVMControllerGraphSectionsScope

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMController.h, строка 1910 · function

```
FRigVMControllerGraphSectionsScope::~FRigVMControllerGraphSectionsScope()
```

AST · строки 1910–1916

```
1912 Если (Controller)
1914   Операция — Controller->UpdateGraphSectionsBracket--
```

<a id="sym-738115"></a>

## FRigVMActionKey::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 55 · prototype

```
UScriptStruct * FRigVMActionKey::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735033)

<a id="sym-738116"></a>

## FRigVMActionKey::GetAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 56 · prototype

```
TSharedPtr<FStructOnScope> FRigVMActionKey::GetAction() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735034)

<a id="sym-738117"></a>

## FRigVMActionKey::Set

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 59 · function

```
void FRigVMActionKey::Set(const ActionType & InAction)
```

AST · строки 59–70

```
61 Объявляет — UScriptStruct* ScriptStruct = ActionType::StaticStruct();
62 Объявляет — FRigVMActionKey Key;
63 Записывает в ScriptStructPath значение ScriptStruct->GetPathName()
65 Объявляет — TArray<uint8, TAlignedHeapAllocator<16>> DefaultStructData;
66 Вызывает DefaultStructData.AddZeroed(ScriptStruct->GetStructureSize())
67 Вызывает ScriptStruct->InitializeDefaultValue(DefaultStructData.GetData())
69 Вызывает ScriptStruct->ExportText(ExportedText, &InAction, DefaultStructData.GetData(), nullptr, PPF_None, nullptr)
```

<a id="sym-738118"></a>

## FRigVMActionWrapper::FRigVMActionWrapper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 79 · prototype

```
FRigVMActionWrapper::FRigVMActionWrapper(const FRigVMActionKey & Key)
```

[Разбор связанной реализации](symbols-0736.md#sym-735035)

<a id="sym-738119"></a>

## FRigVMActionWrapper::~FRigVMActionWrapper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 80 · prototype

```
FRigVMActionWrapper::~FRigVMActionWrapper()
```

[Разбор связанной реализации](symbols-0736.md#sym-735036)

<a id="sym-738120"></a>

## FRigVMActionWrapper::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 82 · prototype

```
const UScriptStruct * FRigVMActionWrapper::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735037)

<a id="sym-738121"></a>

## FRigVMActionWrapper::GetAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 83 · prototype

```
FRigVMBaseAction * FRigVMActionWrapper::GetAction(URigVMController * InLastController=nullptr) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735038)

<a id="sym-738122"></a>

## FRigVMActionWrapper::ExportText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 84 · prototype

```
FString FRigVMActionWrapper::ExportText() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735039)

<a id="sym-738123"></a>

## FRigVMActionWrapper::FRigVMActionWrapper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 87 · prototype

```
FRigVMActionWrapper::FRigVMActionWrapper(const FRigVMActionWrapper & Other)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-738124"></a>

## FRigVMActionWrapper::operator =

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 88 · prototype

```
FRigVMActionWrapper & FRigVMActionWrapper::operator =(const FRigVMActionWrapper & Other)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-738125"></a>

## FRigVMBaseAction::FRigVMBaseAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 130 · prototype

```
FRigVMBaseAction::FRigVMBaseAction(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0736.md#sym-735049)

Комментарий исходника

```
Default constructor
```

<a id="sym-738126"></a>

## FRigVMBaseAction::~FRigVMBaseAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 133 · prototype

```
FRigVMBaseAction::~FRigVMBaseAction()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738127"></a>

## FRigVMBaseAction::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 136 · prototype

```
URigVMController * FRigVMBaseAction::GetController() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735050)

Комментарий исходника

```
Returns the controller of this action
```

<a id="sym-738128"></a>

## FRigVMBaseAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 139 · function

```
UScriptStruct * FRigVMBaseAction::GetScriptStruct() const
```

Возвращает результат FRigVMBaseAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает FRigVMBaseAction::StaticStruct()
```

<a id="sym-738129"></a>

## FRigVMBaseAction::IsEmpty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 142 · function

```
bool FRigVMBaseAction::IsEmpty() const
```

Возвращает результат SubActions.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает SubActions.IsEmpty()
```

<a id="sym-738130"></a>

## FRigVMBaseAction::GetTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 145 · function

```
FString FRigVMBaseAction::GetTitle() const
```

AST · строки 145–145

```
145 Возвращает Title
```

<a id="sym-738131"></a>

## FRigVMBaseAction::SetTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 148 · function

```
void FRigVMBaseAction::SetTitle(const FString & InTitle)
```

Выполняет присваивание Title из InTitle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в Title значение InTitle
```

<a id="sym-738132"></a>

## FRigVMBaseAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 152 · prototype

```
bool FRigVMBaseAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735052)

Комментарий исходника

```
Trys to merge the action with another action and
returns true if successfull.
```

<a id="sym-738133"></a>

## FRigVMBaseAction::MakesObsolete

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 155 · prototype

```
bool FRigVMBaseAction::MakesObsolete(const FRigVMBaseAction * Other) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735053)

Комментарий исходника

```
Returns true if this action makes the other action obsolete.
```

<a id="sym-738134"></a>

## FRigVMBaseAction::CanUndoRedo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 158 · function

```
bool FRigVMBaseAction::CanUndoRedo() const
```

AST · строки 158–158

```
158 Возвращает GetController() != nullptr
```

<a id="sym-738135"></a>

## FRigVMBaseAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 161 · prototype

```
bool FRigVMBaseAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735054)

Комментарий исходника

```
Un-does the action and returns true if successfull.
```

<a id="sym-738136"></a>

## FRigVMBaseAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 164 · prototype

```
bool FRigVMBaseAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735055)

Комментарий исходника

```
Re-does the action and returns true if successfull.
```

<a id="sym-738137"></a>

## FRigVMBaseAction::AddAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 168 · function

```
void FRigVMBaseAction::AddAction(const ActionType & InAction)
```

AST · строки 168–174

```
170 Вызывает check(InAction.CanUndoRedo())
171 Объявляет — FRigVMActionKey Key;
172 Вызывает Key.Set<ActionType>(InAction)
173 Вызывает SubActions.Add(Key)
```

<a id="sym-738138"></a>

## FRigVMBaseAction::StoreNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 176 · prototype

```
bool FRigVMBaseAction::StoreNode(const URigVMNode * InNode,bool bIsPriorChange=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735056)

<a id="sym-738139"></a>

## FRigVMBaseAction::RestoreNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 177 · prototype

```
bool FRigVMBaseAction::RestoreNode(const FName & InNodeName,bool bIsUndoing)
```

[Разбор связанной реализации](symbols-0736.md#sym-735057)

<a id="sym-738140"></a>

## FRigVMBaseAction::LogAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 182 · prototype

```
void FRigVMBaseAction::LogAction(const FString & InPrefix) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735058)

Комментарий исходника

```
Logs the action to the console / output log
```

<a id="sym-738141"></a>

## FRigVMBaseAction::FRigVMBaseAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 187 · function

```
FRigVMBaseAction::FRigVMBaseAction()
```

AST · строки 187–191

```
188 Инициализирует — : WeakController(nullptr) , Title(TEXT("Action"))
190 Пустое тело функции.
```

<a id="sym-738142"></a>

## FRigVMBaseAction::EnsureControllerValidity

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 195 · prototype

```
void FRigVMBaseAction::EnsureControllerValidity() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735051)

<a id="sym-738143"></a>

## URigVMActionStack::~URigVMActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 234 · function

```
URigVMActionStack::~URigVMActionStack()
```

AST · строки 234–237

```
236 Вызывает ensure(CurrentActions.IsEmpty())
```

<a id="sym-738144"></a>

## URigVMActionStack::GetDisabledActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 241 · prototype

```
URigVMActionStack * URigVMActionStack::GetDisabledActionStack()
```

[Разбор связанной реализации](symbols-0736.md#sym-735040)

<a id="sym-738145"></a>

## URigVMActionStack::BeginAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 245 · function

```
void URigVMActionStack::BeginAction(ActionType & InAction)
```

AST · строки 245–264

```
247 Если (IsDisabled())
249   Завершает вызов без значения
251 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
252   Объявляет — TGuardValue<int32> TabDepthGuard(LogActionDepth, CurrentActions.Num());
253   Вызывает LogAction<ActionType>(InAction, FRigVMBaseAction::BeginActionPrefix)
256 Если (CurrentActions.Num() > 0)
259   Вызывает ensure(CurrentActions.Last() != &InAction)
261 Вызывает CurrentActions.Add((FRigVMBaseAction*)&InAction)
263 Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketOpened, nullptr, nullptr)
```

<a id="sym-738146"></a>

## URigVMActionStack::EndAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 268 · function

```
void URigVMActionStack::EndAction(ActionType & InAction,bool bPerformMerge=false)
```

AST · строки 268–290

```
270 Если (IsDisabled())
272   Завершает вызов без значения
274 Вызывает ensure(CurrentActions.Num() > 0)
275 Вызывает ensure((FRigVMBaseAction*)&InAction == CurrentActions.Last())
276 Вызывает CurrentActions.Pop()
279 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
280   Объявляет — TGuardValue<bool> LogGuard(bSuspendLogActions, true);
282 Вызывает AddAction(InAction, bPerformMerge)
285 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
286   Объявляет — TGuardValue<int32> TabDepthGuard(LogActionDepth, CurrentActions.Num());
287   Вызывает LogAction<ActionType>(InAction, FRigVMBaseAction::EndActionPrefix)
289 Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketClosed, nullptr, nullptr)
```

<a id="sym-738147"></a>

## URigVMActionStack::CancelAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 295 · function

```
void URigVMActionStack::CancelAction(ActionType & InAction)
```

AST · строки 295–312

```
297 Если (IsDisabled())
299   Завершает вызов без значения
301 Вызывает ensure(CurrentActions.Num() > 0)
302 Вызывает ensure((FRigVMBaseAction*)&InAction == CurrentActions.Last())
303 Вызывает CurrentActions.Pop()
305 Вызывает InAction.Undo()
307 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
308   Объявляет — TGuardValue<int32> TabDepthGuard(LogActionDepth, CurrentActions.Num());
309   Вызывает LogAction<ActionType>(InAction, FRigVMBaseAction::CancelActionPrefix)
311 Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketCanceled, nullptr, nullptr)
```

<a id="sym-738148"></a>

## URigVMActionStack::AddAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 318 · function

```
void URigVMActionStack::AddAction(const ActionType & InAction,bool bPerformMerge=false,bool bMarkDirty=true)
```

AST · строки 318–389

```
320 Если (IsDisabled())
322   Завершает вызов без значения
324 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
325   Объявляет — TGuardValue<int32> TabDepthGuard(LogActionDepth, CurrentActions.Num());
326   Вызывает LogAction<ActionType>(InAction, FRigVMBaseAction::AddActionPrefix)
328 Объявляет — TArray<FRigVMActionKey>* ActionList = &UndoActions;
329 Если (CurrentActions.Num() > 0)
331   Записывает в ActionList значение &CurrentActions[CurrentActions.Num()-1]->SubActions
334 Объявляет — bool bMergeIfPossible = false;
335 Объявляет — bool bIgnoreAction = false;
337 Если (ActionList->Num() > 0 && InAction.SubActions.Num() == 0)
339   Объявляет — const FRigVMActionWrapper Wrapper((*ActionList)[ActionList->Num() - 1]);
340   Если (Wrapper.GetAction()->SubActions.Num() == 0)
342     Объявляет — FRigVMBaseAction* OtherAction = Wrapper.GetAction();
344     Если (ActionList->Last().ScriptStructPath == ActionType::StaticStruct()->GetPathName())
346       Если (bPerformMerge)
348         Записывает в bMergeIfPossible значение OtherAction->Merge(&InAction)
349         Если (bMergeIfPossible)
351           Записывает в (*ActionList)[ActionList->Num()-1].ExportedText значение Wrapper.ExportText()
356     Если (!bMergeIfPossible)
358       Если (InAction.MakesObsolete(OtherAction))
362         Вызывает ActionList->Pop()
363         Записывает в bIgnoreAction значение true
369 Если (!bMergeIfPossible && !bIgnoreAction)
371   Объявляет — FRigVMActionKey Key;
372   Вызывает Key.Set<ActionType>(InAction)
374   Вызывает ActionList->Add(Key)
376   Если (CurrentActions.Num() == 0)
378     Вызывает RedoActions.Reset()
380     Ветка препроцессора — #if WITH_EDITOR
381       Объявляет — const FScopedTransaction Transaction(FText::FromString(InAction.GetTitle()));
382       Вызывает SetFlags(RF_Transactional)
383       Вызывает Modify(bMarkDirty)
386     Записывает в ActionIndex значение ActionIndex + 1
```

<a id="sym-738149"></a>

## URigVMActionStack::OpenUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 394 · prototype

```
bool URigVMActionStack::OpenUndoBracket(URigVMController * InController,const FString & InTitle)
```

[Разбор связанной реализации](symbols-0736.md#sym-735041)

Комментарий исходника

```
Opens an undo bracket / scope to record actions into.
This is primary useful for Python.
```

<a id="sym-738150"></a>

## URigVMActionStack::CloseUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 399 · prototype

```
bool URigVMActionStack::CloseUndoBracket(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0736.md#sym-735042)

Комментарий исходника

```
Closes an undo bracket / scope.
This is primary useful for Python.
```

<a id="sym-738151"></a>

## URigVMActionStack::CancelUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 404 · prototype

```
bool URigVMActionStack::CancelUndoBracket(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0736.md#sym-735043)

Комментарий исходника

```
Cancels an undo bracket / scope.
This is primary useful for Python.
```

<a id="sym-738152"></a>

## URigVMActionStack::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 410 · prototype

```
bool URigVMActionStack::Undo(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0736.md#sym-735044)

Комментарий исходника

```
Pops the last action from the undo stack and perform undo on it.
Note: This should really only be used for unit tests,
use the GEditor's main Undo method instead.
```

<a id="sym-738153"></a>

## URigVMActionStack::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 416 · prototype

```
bool URigVMActionStack::Redo(URigVMController * InController)
```

[Разбор связанной реализации](symbols-0736.md#sym-735045)

Комментарий исходника

```
Pops the last action from the redo stack and perform redo on it.
Note: This should really only be used for unit tests,
use the GEditor's main Redo method instead.
```

<a id="sym-738154"></a>

## URigVMActionStack::PostTransacted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 419 · prototype

```
void URigVMActionStack::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0736.md#sym-735046)

<a id="sym-738155"></a>

## URigVMActionStack::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 422 · function

```
FRigVMGraphModifiedEvent & URigVMActionStack::OnModified()
```

Границы Ctags · строки 422–422

```
422 Возвращает ModifiedEvent
```

<a id="sym-738156"></a>

## URigVMActionStack::LogAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 428 · function

```
void URigVMActionStack::LogAction(const ActionType & InAction,const FString & InPrefix)
```

AST · строки 428–431

```
430 Вызывает LogAction(ActionType::StaticStruct(), InAction, InPrefix)
```

<a id="sym-738157"></a>

## URigVMActionStack::LogAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 433 · prototype

```
void URigVMActionStack::LogAction(const UScriptStruct * InActionStruct,const FRigVMBaseAction & InAction,const FString & InPrefix)
```

[Разбор связанной реализации](symbols-0736.md#sym-735048)

<a id="sym-738158"></a>

## URigVMActionStack::IsDisabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 436 · prototype

```
bool URigVMActionStack::IsDisabled() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735047)

<a id="sym-738159"></a>

## FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 472 · prototype

```
FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735059)

<a id="sym-738160"></a>

## FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 473 · prototype

```
FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction(URigVMController * InController,URigVMInjectionInfo * InInjectionInfo)
```

[Разбор связанной реализации](symbols-0736.md#sym-735060)

<a id="sym-738161"></a>

## FRigVMInjectNodeIntoPinAction::~FRigVMInjectNodeIntoPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 474 · prototype

```
FRigVMInjectNodeIntoPinAction::~FRigVMInjectNodeIntoPinAction()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738162"></a>

## FRigVMInjectNodeIntoPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 475 · function

```
UScriptStruct * FRigVMInjectNodeIntoPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMInjectNodeIntoPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает FRigVMInjectNodeIntoPinAction::StaticStruct()
```

<a id="sym-738163"></a>

## FRigVMInjectNodeIntoPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 476 · prototype

```
bool FRigVMInjectNodeIntoPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735061)

<a id="sym-738164"></a>

## FRigVMInjectNodeIntoPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 477 · prototype

```
bool FRigVMInjectNodeIntoPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735062)

<a id="sym-738165"></a>

## FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 505 · prototype

```
FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735063)

<a id="sym-738166"></a>

## FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 506 · prototype

```
FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction(URigVMController * InController,URigVMInjectionInfo * InInjectionInfo)
```

[Разбор связанной реализации](symbols-0736.md#sym-735064)

<a id="sym-738167"></a>

## FRigVMEjectNodeFromPinAction::~FRigVMEjectNodeFromPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 507 · prototype

```
FRigVMEjectNodeFromPinAction::~FRigVMEjectNodeFromPinAction()
```

Явное объявление · строки 507–507

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738168"></a>

## FRigVMEjectNodeFromPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 508 · function

```
UScriptStruct * FRigVMEjectNodeFromPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMEjectNodeFromPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает FRigVMEjectNodeFromPinAction::StaticStruct()
```

<a id="sym-738169"></a>

## FRigVMEjectNodeFromPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 509 · prototype

```
bool FRigVMEjectNodeFromPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735065)

<a id="sym-738170"></a>

## FRigVMEjectNodeFromPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 510 · prototype

```
bool FRigVMEjectNodeFromPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735066)

<a id="sym-738171"></a>

## FRigVMRemoveNodesAction::FRigVMRemoveNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 523 · prototype

```
FRigVMRemoveNodesAction::FRigVMRemoveNodesAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735067)

<a id="sym-738172"></a>

## FRigVMRemoveNodesAction::FRigVMRemoveNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 524 · prototype

```
FRigVMRemoveNodesAction::FRigVMRemoveNodesAction(URigVMController * InController,TArray<URigVMNode * > InNodes)
```

[Разбор связанной реализации](symbols-0736.md#sym-735068)

<a id="sym-738173"></a>

## FRigVMRemoveNodesAction::~FRigVMRemoveNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 525 · prototype

```
FRigVMRemoveNodesAction::~FRigVMRemoveNodesAction()
```

Явное объявление · строки 525–525

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738174"></a>

## FRigVMRemoveNodesAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 526 · function

```
UScriptStruct * FRigVMRemoveNodesAction::GetScriptStruct() const
```

Возвращает результат FRigVMRemoveNodesAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает FRigVMRemoveNodesAction::StaticStruct()
```

<a id="sym-738175"></a>

## FRigVMRemoveNodesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 527 · prototype

```
bool FRigVMRemoveNodesAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735070)

<a id="sym-738176"></a>

## FRigVMRemoveNodesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 528 · prototype

```
bool FRigVMRemoveNodesAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735071)

<a id="sym-738177"></a>

## FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 547 · prototype

```
FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735072)

<a id="sym-738178"></a>

## FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 548 · prototype

```
FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction(URigVMController * InController,URigVMGraph * InGraph,TArray<FName> InNewSelection)
```

[Разбор связанной реализации](symbols-0736.md#sym-735073)

<a id="sym-738179"></a>

## FRigVMSetNodeSelectionAction::~FRigVMSetNodeSelectionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 549 · prototype

```
FRigVMSetNodeSelectionAction::~FRigVMSetNodeSelectionAction()
```

Явное объявление · строки 549–549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738180"></a>

## FRigVMSetNodeSelectionAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 550 · function

```
UScriptStruct * FRigVMSetNodeSelectionAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeSelectionAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–550

```
550 Возвращает FRigVMSetNodeSelectionAction::StaticStruct()
```

<a id="sym-738181"></a>

## FRigVMSetNodeSelectionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 551 · prototype

```
bool FRigVMSetNodeSelectionAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735074)

<a id="sym-738182"></a>

## FRigVMSetNodeSelectionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 552 · prototype

```
bool FRigVMSetNodeSelectionAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735075)

<a id="sym-738183"></a>

## FRigVMSetNodePositionAction::FRigVMSetNodePositionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 571 · prototype

```
FRigVMSetNodePositionAction::FRigVMSetNodePositionAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735076)

<a id="sym-738184"></a>

## FRigVMSetNodePositionAction::FRigVMSetNodePositionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 572 · prototype

```
FRigVMSetNodePositionAction::FRigVMSetNodePositionAction(URigVMController * InController,URigVMNode * InNode,const FVector2D & InNewPosition)
```

[Разбор связанной реализации](symbols-0736.md#sym-735077)

<a id="sym-738185"></a>

## FRigVMSetNodePositionAction::~FRigVMSetNodePositionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 573 · prototype

```
FRigVMSetNodePositionAction::~FRigVMSetNodePositionAction()
```

Явное объявление · строки 573–573

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738186"></a>

## FRigVMSetNodePositionAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 574 · function

```
UScriptStruct * FRigVMSetNodePositionAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodePositionAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–574

```
574 Возвращает FRigVMSetNodePositionAction::StaticStruct()
```

<a id="sym-738187"></a>

## FRigVMSetNodePositionAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 575 · prototype

```
bool FRigVMSetNodePositionAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735078)

<a id="sym-738188"></a>

## FRigVMSetNodePositionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 576 · prototype

```
bool FRigVMSetNodePositionAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735079)

<a id="sym-738189"></a>

## FRigVMSetNodePositionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 577 · prototype

```
bool FRigVMSetNodePositionAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735080)

<a id="sym-738190"></a>

## FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 599 · prototype

```
FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735081)

<a id="sym-738191"></a>

## FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 600 · prototype

```
FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction(URigVMController * InController,URigVMNode * InNode,const FVector2D & InNewSize)
```

[Разбор связанной реализации](symbols-0736.md#sym-735082)

<a id="sym-738192"></a>

## FRigVMSetNodeSizeAction::~FRigVMSetNodeSizeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 601 · prototype

```
FRigVMSetNodeSizeAction::~FRigVMSetNodeSizeAction()
```

Явное объявление · строки 601–601

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738193"></a>

## FRigVMSetNodeSizeAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 602 · function

```
UScriptStruct * FRigVMSetNodeSizeAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeSizeAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–602

```
602 Возвращает FRigVMSetNodeSizeAction::StaticStruct()
```

<a id="sym-738194"></a>

## FRigVMSetNodeSizeAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 603 · prototype

```
bool FRigVMSetNodeSizeAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735083)

<a id="sym-738195"></a>

## FRigVMSetNodeSizeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 604 · prototype

```
bool FRigVMSetNodeSizeAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735084)

<a id="sym-738196"></a>

## FRigVMSetNodeSizeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 605 · prototype

```
bool FRigVMSetNodeSizeAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735085)

<a id="sym-738197"></a>

## FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 627 · prototype

```
FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735086)

<a id="sym-738198"></a>

## FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 628 · prototype

```
FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction(URigVMController * InController,URigVMNode * InNode,const FString & InNewTitle)
```

[Разбор связанной реализации](symbols-0736.md#sym-735087)

<a id="sym-738199"></a>

## FRigVMSetNodeTitleAction::~FRigVMSetNodeTitleAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 629 · prototype

```
FRigVMSetNodeTitleAction::~FRigVMSetNodeTitleAction()
```

Явное объявление · строки 629–629

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738200"></a>

## FRigVMSetNodeTitleAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 630 · function

```
UScriptStruct * FRigVMSetNodeTitleAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeTitleAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает FRigVMSetNodeTitleAction::StaticStruct()
```

<a id="sym-738201"></a>

## FRigVMSetNodeTitleAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 631 · prototype

```
bool FRigVMSetNodeTitleAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735088)

<a id="sym-738202"></a>

## FRigVMSetNodeTitleAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 632 · prototype

```
bool FRigVMSetNodeTitleAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735089)

<a id="sym-738203"></a>

## FRigVMSetNodeTitleAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 633 · prototype

```
bool FRigVMSetNodeTitleAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735090)

<a id="sym-738204"></a>

## FRigVMSetNodeColorAction::FRigVMSetNodeColorAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 655 · prototype

```
FRigVMSetNodeColorAction::FRigVMSetNodeColorAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735091)

<a id="sym-738205"></a>

## FRigVMSetNodeColorAction::FRigVMSetNodeColorAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 656 · prototype

```
FRigVMSetNodeColorAction::FRigVMSetNodeColorAction(URigVMController * InController,URigVMNode * InNode,const FLinearColor & InNewColor)
```

[Разбор связанной реализации](symbols-0736.md#sym-735092)

<a id="sym-738206"></a>

## FRigVMSetNodeColorAction::~FRigVMSetNodeColorAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 657 · prototype

```
FRigVMSetNodeColorAction::~FRigVMSetNodeColorAction()
```

Явное объявление · строки 657–657

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738207"></a>

## FRigVMSetNodeColorAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 658 · function

```
UScriptStruct * FRigVMSetNodeColorAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeColorAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–658

```
658 Возвращает FRigVMSetNodeColorAction::StaticStruct()
```

<a id="sym-738208"></a>

## FRigVMSetNodeColorAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 659 · prototype

```
bool FRigVMSetNodeColorAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735093)

<a id="sym-738209"></a>

## FRigVMSetNodeColorAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 660 · prototype

```
bool FRigVMSetNodeColorAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735094)

<a id="sym-738210"></a>

## FRigVMSetNodeColorAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 661 · prototype

```
bool FRigVMSetNodeColorAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735095)

<a id="sym-738211"></a>

## FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 683 · prototype

```
FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735096)

<a id="sym-738212"></a>

## FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 684 · prototype

```
FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction(URigVMController * InController,URigVMCollapseNode * InNode,const FString & InNewCategory)
```

[Разбор связанной реализации](symbols-0736.md#sym-735097)

<a id="sym-738213"></a>

## FRigVMSetNodeCategoryAction::~FRigVMSetNodeCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 685 · prototype

```
FRigVMSetNodeCategoryAction::~FRigVMSetNodeCategoryAction()
```

Явное объявление · строки 685–685

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738214"></a>

## FRigVMSetNodeCategoryAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 686 · function

```
UScriptStruct * FRigVMSetNodeCategoryAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeCategoryAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–686

```
686 Возвращает FRigVMSetNodeCategoryAction::StaticStruct()
```

<a id="sym-738215"></a>

## FRigVMSetNodeCategoryAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 687 · prototype

```
bool FRigVMSetNodeCategoryAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735098)

<a id="sym-738216"></a>

## FRigVMSetNodeCategoryAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 688 · prototype

```
bool FRigVMSetNodeCategoryAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735099)

<a id="sym-738217"></a>

## FRigVMSetNodeCategoryAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 689 · prototype

```
bool FRigVMSetNodeCategoryAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735100)

<a id="sym-738218"></a>

## FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 712 · prototype

```
FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735101)

<a id="sym-738219"></a>

## FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 713 · prototype

```
FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction(URigVMController * InController,URigVMCollapseNode * InNode,const FString & InNewKeywords)
```

[Разбор связанной реализации](symbols-0736.md#sym-735102)

<a id="sym-738220"></a>

## FRigVMSetNodeKeywordsAction::~FRigVMSetNodeKeywordsAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 714 · prototype

```
FRigVMSetNodeKeywordsAction::~FRigVMSetNodeKeywordsAction()
```

Явное объявление · строки 714–714

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738221"></a>

## FRigVMSetNodeKeywordsAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 715 · function

```
UScriptStruct * FRigVMSetNodeKeywordsAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeKeywordsAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–715

```
715 Возвращает FRigVMSetNodeKeywordsAction::StaticStruct()
```

<a id="sym-738222"></a>

## FRigVMSetNodeKeywordsAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 716 · prototype

```
bool FRigVMSetNodeKeywordsAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735103)

<a id="sym-738223"></a>

## FRigVMSetNodeKeywordsAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 717 · prototype

```
bool FRigVMSetNodeKeywordsAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735104)

<a id="sym-738224"></a>

## FRigVMSetNodeKeywordsAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 718 · prototype

```
bool FRigVMSetNodeKeywordsAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735105)

<a id="sym-738225"></a>

## FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 740 · prototype

```
FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735106)

<a id="sym-738226"></a>

## FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 741 · prototype

```
FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction(URigVMController * InController,URigVMCollapseNode * InNode,const FString & InNewDescription)
```

[Разбор связанной реализации](symbols-0736.md#sym-735107)

<a id="sym-738227"></a>

## FRigVMSetNodeDescriptionAction::~FRigVMSetNodeDescriptionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 742 · prototype

```
FRigVMSetNodeDescriptionAction::~FRigVMSetNodeDescriptionAction()
```

Явное объявление · строки 742–742

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738228"></a>

## FRigVMSetNodeDescriptionAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 743 · function

```
UScriptStruct * FRigVMSetNodeDescriptionAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetNodeDescriptionAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает FRigVMSetNodeDescriptionAction::StaticStruct()
```

<a id="sym-738229"></a>

## FRigVMSetNodeDescriptionAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 744 · prototype

```
bool FRigVMSetNodeDescriptionAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735108)

<a id="sym-738230"></a>

## FRigVMSetNodeDescriptionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 745 · prototype

```
bool FRigVMSetNodeDescriptionAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735109)

<a id="sym-738231"></a>

## FRigVMSetNodeDescriptionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 746 · prototype

```
bool FRigVMSetNodeDescriptionAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735110)

<a id="sym-738232"></a>

## FRigVMSetCommentTextAction::FRigVMSetCommentTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 768 · prototype

```
FRigVMSetCommentTextAction::FRigVMSetCommentTextAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735111)

<a id="sym-738233"></a>

## FRigVMSetCommentTextAction::FRigVMSetCommentTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 769 · prototype

```
FRigVMSetCommentTextAction::FRigVMSetCommentTextAction(URigVMController * InController,URigVMCommentNode * InNode,const FString & InNewText,const int32 & InNewFontSize,const bool & bInNewBubbleVisible,const bool & bInNewColorBubble)
```

[Разбор связанной реализации](symbols-0736.md#sym-735112)

<a id="sym-738234"></a>

## FRigVMSetCommentTextAction::~FRigVMSetCommentTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 770 · prototype

```
FRigVMSetCommentTextAction::~FRigVMSetCommentTextAction()
```

Явное объявление · строки 770–770

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738235"></a>

## FRigVMSetCommentTextAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 771 · function

```
UScriptStruct * FRigVMSetCommentTextAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetCommentTextAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–771

```
771 Возвращает FRigVMSetCommentTextAction::StaticStruct()
```

<a id="sym-738236"></a>

## FRigVMSetCommentTextAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 772 · prototype

```
bool FRigVMSetCommentTextAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735113)

<a id="sym-738237"></a>

## FRigVMSetCommentTextAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 773 · prototype

```
bool FRigVMSetCommentTextAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735114)

<a id="sym-738238"></a>

## FRigVMRenameVariableAction::FRigVMRenameVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 813 · prototype

```
FRigVMRenameVariableAction::FRigVMRenameVariableAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735115)

<a id="sym-738239"></a>

## FRigVMRenameVariableAction::FRigVMRenameVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 814 · prototype

```
FRigVMRenameVariableAction::FRigVMRenameVariableAction(URigVMController * InController,const FGuid & InVariableGuid,const FName & InOldVariableName,const FName & InNewVariableName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735116)

<a id="sym-738240"></a>

## FRigVMRenameVariableAction::~FRigVMRenameVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 815 · prototype

```
FRigVMRenameVariableAction::~FRigVMRenameVariableAction()
```

Явное объявление · строки 815–815

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738241"></a>

## FRigVMRenameVariableAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 816 · function

```
UScriptStruct * FRigVMRenameVariableAction::GetScriptStruct() const
```

Возвращает результат FRigVMRenameVariableAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–816

```
816 Возвращает FRigVMRenameVariableAction::StaticStruct()
```

<a id="sym-738242"></a>

## FRigVMRenameVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 817 · prototype

```
bool FRigVMRenameVariableAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735117)

<a id="sym-738243"></a>

## FRigVMRenameVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 818 · prototype

```
bool FRigVMRenameVariableAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735118)

<a id="sym-738244"></a>

## FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 840 · prototype

```
FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735119)

<a id="sym-738245"></a>

## FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 841 · prototype

```
FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction(URigVMController * InController,URigVMPin * InPin,bool bNewIsExpanded)
```

[Разбор связанной реализации](symbols-0736.md#sym-735120)

<a id="sym-738246"></a>

## FRigVMSetPinExpansionAction::~FRigVMSetPinExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 842 · prototype

```
FRigVMSetPinExpansionAction::~FRigVMSetPinExpansionAction()
```

Явное объявление · строки 842–842

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738247"></a>

## FRigVMSetPinExpansionAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 843 · function

```
UScriptStruct * FRigVMSetPinExpansionAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinExpansionAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–843

```
843 Возвращает FRigVMSetPinExpansionAction::StaticStruct()
```

<a id="sym-738248"></a>

## FRigVMSetPinExpansionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 844 · prototype

```
bool FRigVMSetPinExpansionAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735121)

<a id="sym-738249"></a>

## FRigVMSetPinExpansionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 845 · prototype

```
bool FRigVMSetPinExpansionAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735122)

<a id="sym-738250"></a>

## FRigVMSetPinWatchAction::FRigVMSetPinWatchAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 867 · prototype

```
FRigVMSetPinWatchAction::FRigVMSetPinWatchAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735144)

<a id="sym-738251"></a>

## FRigVMSetPinWatchAction::FRigVMSetPinWatchAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 868 · prototype

```
FRigVMSetPinWatchAction::FRigVMSetPinWatchAction(URigVMController * InController,URigVMPin * InPin,bool bNewIsWatched)
```

[Разбор связанной реализации](symbols-0736.md#sym-735145)

<a id="sym-738252"></a>

## FRigVMSetPinWatchAction::~FRigVMSetPinWatchAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 869 · prototype

```
FRigVMSetPinWatchAction::~FRigVMSetPinWatchAction()
```

Явное объявление · строки 869–869

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738253"></a>

## FRigVMSetPinWatchAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 870 · function

```
UScriptStruct * FRigVMSetPinWatchAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinWatchAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–870

```
870 Возвращает FRigVMSetPinWatchAction::StaticStruct()
```

<a id="sym-738254"></a>

## FRigVMSetPinWatchAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 871 · prototype

```
bool FRigVMSetPinWatchAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735146)

<a id="sym-738255"></a>

## FRigVMSetPinWatchAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 872 · prototype

```
bool FRigVMSetPinWatchAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735147)

<a id="sym-738256"></a>

## FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 894 · prototype

```
FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735123)

<a id="sym-738257"></a>

## FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 895 · prototype

```
FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction(URigVMController * InController,URigVMPin * InPin,const FString & InNewDisplayName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735124)

<a id="sym-738258"></a>

## FRigVMSetPinDisplayNameAction::~FRigVMSetPinDisplayNameAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 896 · prototype

```
FRigVMSetPinDisplayNameAction::~FRigVMSetPinDisplayNameAction()
```

Явное объявление · строки 896–896

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738259"></a>

## FRigVMSetPinDisplayNameAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 897 · function

```
UScriptStruct * FRigVMSetPinDisplayNameAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinDisplayNameAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–897

```
897 Возвращает FRigVMSetPinDisplayNameAction::StaticStruct()
```

<a id="sym-738260"></a>

## FRigVMSetPinDisplayNameAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 898 · prototype

```
bool FRigVMSetPinDisplayNameAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735125)

<a id="sym-738261"></a>

## FRigVMSetPinDisplayNameAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 899 · prototype

```
bool FRigVMSetPinDisplayNameAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735126)

<a id="sym-738262"></a>

## FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 921 · prototype

```
FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735127)

<a id="sym-738263"></a>

## FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 922 · prototype

```
FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction(URigVMController * InController,URigVMPin * InPin,const FString & InNewCategory)
```

[Разбор связанной реализации](symbols-0736.md#sym-735128)

<a id="sym-738264"></a>

## FRigVMSetPinCategoryAction::~FRigVMSetPinCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 923 · prototype

```
FRigVMSetPinCategoryAction::~FRigVMSetPinCategoryAction()
```

Явное объявление · строки 923–923

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738265"></a>

## FRigVMSetPinCategoryAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 924 · function

```
UScriptStruct * FRigVMSetPinCategoryAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinCategoryAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–924

```
924 Возвращает FRigVMSetPinCategoryAction::StaticStruct()
```

<a id="sym-738266"></a>

## FRigVMSetPinCategoryAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 925 · prototype

```
bool FRigVMSetPinCategoryAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735129)

<a id="sym-738267"></a>

## FRigVMSetPinCategoryAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 926 · prototype

```
bool FRigVMSetPinCategoryAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735130)

<a id="sym-738268"></a>

## FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 951 · prototype

```
FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735131)

<a id="sym-738269"></a>

## FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 952 · prototype

```
FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction(URigVMController * InController,const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0736.md#sym-735132)

<a id="sym-738270"></a>

## FRigVMChangeNodePinCategoriesAction::~FRigVMChangeNodePinCategoriesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 953 · prototype

```
FRigVMChangeNodePinCategoriesAction::~FRigVMChangeNodePinCategoriesAction()
```

Явное объявление · строки 953–953

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738271"></a>

## FRigVMChangeNodePinCategoriesAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 954 · function

```
UScriptStruct * FRigVMChangeNodePinCategoriesAction::GetScriptStruct() const
```

Возвращает результат FRigVMChangeNodePinCategoriesAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–954

```
954 Возвращает FRigVMChangeNodePinCategoriesAction::StaticStruct()
```

<a id="sym-738272"></a>

## FRigVMChangeNodePinCategoriesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 955 · prototype

```
bool FRigVMChangeNodePinCategoriesAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735133)

<a id="sym-738273"></a>

## FRigVMChangeNodePinCategoriesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 956 · prototype

```
bool FRigVMChangeNodePinCategoriesAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735134)

<a id="sym-738274"></a>

## FRigVMChangeNodePinCategoriesAction::UpdateAfterModification

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 958 · prototype

```
void FRigVMChangeNodePinCategoriesAction::UpdateAfterModification(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0736.md#sym-735135)

<a id="sym-738275"></a>

## FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 980 · prototype

```
FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735136)

<a id="sym-738276"></a>

## FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 981 · prototype

```
FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction(URigVMController * InController,const URigVMNode * InNode,const FString & InPinCategory)
```

[Разбор связанной реализации](symbols-0736.md#sym-735137)

<a id="sym-738277"></a>

## FRigVMSetPinCategoryExpansionAction::~FRigVMSetPinCategoryExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 982 · prototype

```
FRigVMSetPinCategoryExpansionAction::~FRigVMSetPinCategoryExpansionAction()
```

Явное объявление · строки 982–982

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738278"></a>

## FRigVMSetPinCategoryExpansionAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 983 · function

```
UScriptStruct * FRigVMSetPinCategoryExpansionAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinCategoryExpansionAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–983

```
983 Возвращает FRigVMSetPinCategoryExpansionAction::StaticStruct()
```

<a id="sym-738279"></a>

## FRigVMSetPinCategoryExpansionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 984 · prototype

```
bool FRigVMSetPinCategoryExpansionAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735138)

<a id="sym-738280"></a>

## FRigVMSetPinCategoryExpansionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 985 · prototype

```
bool FRigVMSetPinCategoryExpansionAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735139)

<a id="sym-738281"></a>

## FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1007 · prototype

```
FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735140)

<a id="sym-738282"></a>

## FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1008 · prototype

```
FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction(URigVMController * InController,URigVMPin * InPin,int32 InNewIndexInCategory)
```

[Разбор связанной реализации](symbols-0736.md#sym-735141)

<a id="sym-738283"></a>

## FRigVMSetPinIndexInCategoryAction::~FRigVMSetPinIndexInCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1009 · prototype

```
FRigVMSetPinIndexInCategoryAction::~FRigVMSetPinIndexInCategoryAction()
```

Явное объявление · строки 1009–1009

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738284"></a>

## FRigVMSetPinIndexInCategoryAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1010 · function

```
UScriptStruct * FRigVMSetPinIndexInCategoryAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinIndexInCategoryAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1010

```
1010 Возвращает FRigVMSetPinIndexInCategoryAction::StaticStruct()
```

<a id="sym-738285"></a>

## FRigVMSetPinIndexInCategoryAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1011 · prototype

```
bool FRigVMSetPinIndexInCategoryAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735142)

<a id="sym-738286"></a>

## FRigVMSetPinIndexInCategoryAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1012 · prototype

```
bool FRigVMSetPinIndexInCategoryAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735143)

<a id="sym-738287"></a>

## FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1034 · prototype

```
FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735148)

<a id="sym-738288"></a>

## FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1035 · prototype

```
FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction(URigVMController * InController,URigVMPin * InPin,const FString & InNewDefaultValue)
```

[Разбор связанной реализации](symbols-0736.md#sym-735149)

<a id="sym-738289"></a>

## FRigVMSetPinDefaultValueAction::~FRigVMSetPinDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1036 · prototype

```
FRigVMSetPinDefaultValueAction::~FRigVMSetPinDefaultValueAction()
```

Явное объявление · строки 1036–1036

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738290"></a>

## FRigVMSetPinDefaultValueAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1037 · function

```
UScriptStruct * FRigVMSetPinDefaultValueAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinDefaultValueAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1037

```
1037 Возвращает FRigVMSetPinDefaultValueAction::StaticStruct()
```

<a id="sym-738291"></a>

## FRigVMSetPinDefaultValueAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1038 · prototype

```
bool FRigVMSetPinDefaultValueAction::Merge(const FRigVMBaseAction * Other)
```

[Разбор связанной реализации](symbols-0736.md#sym-735150)

<a id="sym-738292"></a>

## FRigVMSetPinDefaultValueAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1039 · prototype

```
bool FRigVMSetPinDefaultValueAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735151)

<a id="sym-738293"></a>

## FRigVMSetPinDefaultValueAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1040 · prototype

```
bool FRigVMSetPinDefaultValueAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735152)

<a id="sym-738294"></a>

## FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1068 · prototype

```
FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735153)

<a id="sym-738295"></a>

## FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1069 · prototype

```
FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction(URigVMController * InController,URigVMPin * InArrayPin,int32 InIndex,const FString & InNewDefaultValue,const ERigVMPinDefaultValueType & InNewDefaultValueType)
```

[Разбор связанной реализации](symbols-0736.md#sym-735154)

<a id="sym-738296"></a>

## FRigVMInsertArrayPinAction::~FRigVMInsertArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1070 · prototype

```
FRigVMInsertArrayPinAction::~FRigVMInsertArrayPinAction()
```

Явное объявление · строки 1070–1070

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738297"></a>

## FRigVMInsertArrayPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1071 · function

```
UScriptStruct * FRigVMInsertArrayPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMInsertArrayPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1071

```
1071 Возвращает FRigVMInsertArrayPinAction::StaticStruct()
```

<a id="sym-738298"></a>

## FRigVMInsertArrayPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1072 · prototype

```
bool FRigVMInsertArrayPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735155)

<a id="sym-738299"></a>

## FRigVMInsertArrayPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1073 · prototype

```
bool FRigVMInsertArrayPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735156)

<a id="sym-738300"></a>

## FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1098 · prototype

```
FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735157)

<a id="sym-738301"></a>

## FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1099 · prototype

```
FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction(URigVMController * InController,URigVMPin * InArrayElementPin)
```

[Разбор связанной реализации](symbols-0736.md#sym-735158)

<a id="sym-738302"></a>

## FRigVMRemoveArrayPinAction::~FRigVMRemoveArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1100 · prototype

```
FRigVMRemoveArrayPinAction::~FRigVMRemoveArrayPinAction()
```

Явное объявление · строки 1100–1100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738303"></a>

## FRigVMRemoveArrayPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1101 · function

```
UScriptStruct * FRigVMRemoveArrayPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMRemoveArrayPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1101

```
1101 Возвращает FRigVMRemoveArrayPinAction::StaticStruct()
```

<a id="sym-738304"></a>

## FRigVMRemoveArrayPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1102 · prototype

```
bool FRigVMRemoveArrayPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735159)

<a id="sym-738305"></a>

## FRigVMRemoveArrayPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1103 · prototype

```
bool FRigVMRemoveArrayPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735160)

<a id="sym-738306"></a>

## FRigVMAddLinkAction::FRigVMAddLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1128 · prototype

```
FRigVMAddLinkAction::FRigVMAddLinkAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735161)

<a id="sym-738307"></a>

## FRigVMAddLinkAction::FRigVMAddLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1129 · prototype

```
FRigVMAddLinkAction::FRigVMAddLinkAction(URigVMController * InController,URigVMPin * InOutputPin,URigVMPin * InInputPin)
```

[Разбор связанной реализации](symbols-0736.md#sym-735162)

<a id="sym-738308"></a>

## FRigVMAddLinkAction::~FRigVMAddLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1130 · prototype

```
FRigVMAddLinkAction::~FRigVMAddLinkAction()
```

Явное объявление · строки 1130–1130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738309"></a>

## FRigVMAddLinkAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1131 · function

```
UScriptStruct * FRigVMAddLinkAction::GetScriptStruct() const
```

Возвращает результат FRigVMAddLinkAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1131–1131

```
1131 Возвращает FRigVMAddLinkAction::StaticStruct()
```

<a id="sym-738310"></a>

## FRigVMAddLinkAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1132 · prototype

```
bool FRigVMAddLinkAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735163)

<a id="sym-738311"></a>

## FRigVMAddLinkAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1133 · prototype

```
bool FRigVMAddLinkAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735164)

<a id="sym-738312"></a>

## FRigVMBreakLinkAction::FRigVMBreakLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1152 · prototype

```
FRigVMBreakLinkAction::FRigVMBreakLinkAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735165)

<a id="sym-738313"></a>

## FRigVMBreakLinkAction::FRigVMBreakLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1153 · prototype

```
FRigVMBreakLinkAction::FRigVMBreakLinkAction(URigVMController * InController,URigVMPin * InOutputPin,URigVMPin * InInputPin)
```

[Разбор связанной реализации](symbols-0736.md#sym-735166)

<a id="sym-738314"></a>

## FRigVMBreakLinkAction::~FRigVMBreakLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1154 · prototype

```
FRigVMBreakLinkAction::~FRigVMBreakLinkAction()
```

Явное объявление · строки 1154–1154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738315"></a>

## FRigVMBreakLinkAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1155 · function

```
UScriptStruct * FRigVMBreakLinkAction::GetScriptStruct() const
```

Возвращает результат FRigVMBreakLinkAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1155

```
1155 Возвращает FRigVMBreakLinkAction::StaticStruct()
```

<a id="sym-738316"></a>

## FRigVMBreakLinkAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1156 · prototype

```
bool FRigVMBreakLinkAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735167)

<a id="sym-738317"></a>

## FRigVMBreakLinkAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1157 · prototype

```
bool FRigVMBreakLinkAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735168)

<a id="sym-738318"></a>

## FRigVMChangePinTypeAction::FRigVMChangePinTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1179 · prototype

```
FRigVMChangePinTypeAction::FRigVMChangePinTypeAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735169)

<a id="sym-738319"></a>

## FRigVMChangePinTypeAction::FRigVMChangePinTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1180 · prototype

```
FRigVMChangePinTypeAction::FRigVMChangePinTypeAction(URigVMController * InController,URigVMPin * InPin,int32 InTypeIndex,bool InSetupOrphanPins,bool InBreakLinks,bool InRemoveSubPins)
```

[Разбор связанной реализации](symbols-0736.md#sym-735170)

<a id="sym-738320"></a>

## FRigVMChangePinTypeAction::~FRigVMChangePinTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1181 · prototype

```
FRigVMChangePinTypeAction::~FRigVMChangePinTypeAction()
```

Явное объявление · строки 1181–1181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738321"></a>

## FRigVMChangePinTypeAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1182 · function

```
UScriptStruct * FRigVMChangePinTypeAction::GetScriptStruct() const
```

Возвращает результат FRigVMChangePinTypeAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1182

```
1182 Возвращает FRigVMChangePinTypeAction::StaticStruct()
```

<a id="sym-738322"></a>

## FRigVMChangePinTypeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1183 · prototype

```
bool FRigVMChangePinTypeAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735171)

<a id="sym-738323"></a>

## FRigVMChangePinTypeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1184 · prototype

```
bool FRigVMChangePinTypeAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735172)

<a id="sym-738324"></a>

## FRigVMCollapseNodesAction::FRigVMCollapseNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1215 · prototype

```
FRigVMCollapseNodesAction::FRigVMCollapseNodesAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735173)

<a id="sym-738325"></a>

## FRigVMCollapseNodesAction::FRigVMCollapseNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1216 · prototype

```
FRigVMCollapseNodesAction::FRigVMCollapseNodesAction(URigVMController * InController,const TArray<URigVMNode * > & InNodes,const FString & InNodePath,const bool bIsAggregate)
```

[Разбор связанной реализации](symbols-0736.md#sym-735174)

<a id="sym-738326"></a>

## FRigVMCollapseNodesAction::~FRigVMCollapseNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1217 · prototype

```
FRigVMCollapseNodesAction::~FRigVMCollapseNodesAction()
```

Явное объявление · строки 1217–1217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738327"></a>

## FRigVMCollapseNodesAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1218 · function

```
UScriptStruct * FRigVMCollapseNodesAction::GetScriptStruct() const
```

Возвращает результат FRigVMCollapseNodesAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1218–1218

```
1218 Возвращает FRigVMCollapseNodesAction::StaticStruct()
```

<a id="sym-738328"></a>

## FRigVMCollapseNodesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1219 · prototype

```
bool FRigVMCollapseNodesAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735175)

<a id="sym-738329"></a>

## FRigVMCollapseNodesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1220 · prototype

```
bool FRigVMCollapseNodesAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735176)

<a id="sym-738330"></a>

## FRigVMExpandNodeAction::FRigVMExpandNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1245 · prototype

```
FRigVMExpandNodeAction::FRigVMExpandNodeAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735177)

<a id="sym-738331"></a>

## FRigVMExpandNodeAction::FRigVMExpandNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1246 · prototype

```
FRigVMExpandNodeAction::FRigVMExpandNodeAction(URigVMController * InController,URigVMLibraryNode * InLibraryNode)
```

[Разбор связанной реализации](symbols-0736.md#sym-735178)

<a id="sym-738332"></a>

## FRigVMExpandNodeAction::~FRigVMExpandNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1247 · prototype

```
FRigVMExpandNodeAction::~FRigVMExpandNodeAction()
```

Явное объявление · строки 1247–1247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738333"></a>

## FRigVMExpandNodeAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1248 · function

```
UScriptStruct * FRigVMExpandNodeAction::GetScriptStruct() const
```

Возвращает результат FRigVMExpandNodeAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1248

```
1248 Возвращает FRigVMExpandNodeAction::StaticStruct()
```

<a id="sym-738334"></a>

## FRigVMExpandNodeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1249 · prototype

```
bool FRigVMExpandNodeAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735179)

<a id="sym-738335"></a>

## FRigVMExpandNodeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1250 · prototype

```
bool FRigVMExpandNodeAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735181)

<a id="sym-738336"></a>

## FRigVMRenameNodeAction::FRigVMRenameNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1272 · prototype

```
FRigVMRenameNodeAction::FRigVMRenameNodeAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735182)

<a id="sym-738337"></a>

## FRigVMRenameNodeAction::FRigVMRenameNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1273 · prototype

```
FRigVMRenameNodeAction::FRigVMRenameNodeAction(URigVMController * InController,const FName & InOldNodeName,const FName & InNewNodeName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735183)

<a id="sym-738338"></a>

## FRigVMRenameNodeAction::~FRigVMRenameNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1274 · prototype

```
FRigVMRenameNodeAction::~FRigVMRenameNodeAction()
```

Явное объявление · строки 1274–1274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738339"></a>

## FRigVMRenameNodeAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1275 · function

```
UScriptStruct * FRigVMRenameNodeAction::GetScriptStruct() const
```

Возвращает результат FRigVMRenameNodeAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1275

```
1275 Возвращает FRigVMRenameNodeAction::StaticStruct()
```

<a id="sym-738340"></a>

## FRigVMRenameNodeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1276 · prototype

```
bool FRigVMRenameNodeAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735184)

<a id="sym-738341"></a>

## FRigVMRenameNodeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1277 · prototype

```
bool FRigVMRenameNodeAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735185)

<a id="sym-738342"></a>

## FRigVMAddExposedPinAction::FRigVMAddExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1296 · prototype

```
FRigVMAddExposedPinAction::FRigVMAddExposedPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735186)

<a id="sym-738343"></a>

## FRigVMAddExposedPinAction::FRigVMAddExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1297 · prototype

```
FRigVMAddExposedPinAction::FRigVMAddExposedPinAction(URigVMController * InController,URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0736.md#sym-735187)

<a id="sym-738344"></a>

## FRigVMAddExposedPinAction::~FRigVMAddExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1298 · prototype

```
FRigVMAddExposedPinAction::~FRigVMAddExposedPinAction()
```

Явное объявление · строки 1298–1298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738345"></a>

## FRigVMAddExposedPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1299 · function

```
UScriptStruct * FRigVMAddExposedPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMAddExposedPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1299

```
1299 Возвращает FRigVMAddExposedPinAction::StaticStruct()
```

<a id="sym-738346"></a>

## FRigVMAddExposedPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1300 · prototype

```
bool FRigVMAddExposedPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735188)

<a id="sym-738347"></a>

## FRigVMAddExposedPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1301 · prototype

```
bool FRigVMAddExposedPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735189)

<a id="sym-738348"></a>

## FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1329 · prototype

```
FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735190)

<a id="sym-738349"></a>

## FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1330 · prototype

```
FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction(URigVMController * InController,URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0736.md#sym-735191)

<a id="sym-738350"></a>

## FRigVMRemoveExposedPinAction::~FRigVMRemoveExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1331 · prototype

```
FRigVMRemoveExposedPinAction::~FRigVMRemoveExposedPinAction()
```

Явное объявление · строки 1331–1331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738351"></a>

## FRigVMRemoveExposedPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1332 · function

```
UScriptStruct * FRigVMRemoveExposedPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMRemoveExposedPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1332

```
1332 Возвращает FRigVMRemoveExposedPinAction::StaticStruct()
```

<a id="sym-738352"></a>

## FRigVMRemoveExposedPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1333 · prototype

```
bool FRigVMRemoveExposedPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735192)

<a id="sym-738353"></a>

## FRigVMRemoveExposedPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1334 · prototype

```
bool FRigVMRemoveExposedPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735193)

<a id="sym-738354"></a>

## FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1365 · prototype

```
FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735194)

<a id="sym-738355"></a>

## FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1366 · prototype

```
FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction(URigVMController * InController,const FName & InOldPinName,const FName & InNewPinName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735195)

<a id="sym-738356"></a>

## FRigVMRenameExposedPinAction::~FRigVMRenameExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1367 · prototype

```
FRigVMRenameExposedPinAction::~FRigVMRenameExposedPinAction()
```

Явное объявление · строки 1367–1367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738357"></a>

## FRigVMRenameExposedPinAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1368 · function

```
UScriptStruct * FRigVMRenameExposedPinAction::GetScriptStruct() const
```

Возвращает результат FRigVMRenameExposedPinAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1368

```
1368 Возвращает FRigVMRenameExposedPinAction::StaticStruct()
```

<a id="sym-738358"></a>

## FRigVMRenameExposedPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1369 · prototype

```
bool FRigVMRenameExposedPinAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735196)

<a id="sym-738359"></a>

## FRigVMRenameExposedPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1370 · prototype

```
bool FRigVMRenameExposedPinAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735197)

<a id="sym-738360"></a>

## FRigVMSetPinIndexAction::FRigVMSetPinIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1389 · prototype

```
FRigVMSetPinIndexAction::FRigVMSetPinIndexAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735198)

<a id="sym-738361"></a>

## FRigVMSetPinIndexAction::FRigVMSetPinIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1390 · prototype

```
FRigVMSetPinIndexAction::FRigVMSetPinIndexAction(URigVMController * InController,URigVMPin * InPin,int32 InNewIndex)
```

[Разбор связанной реализации](symbols-0736.md#sym-735199)

<a id="sym-738362"></a>

## FRigVMSetPinIndexAction::~FRigVMSetPinIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1391 · prototype

```
FRigVMSetPinIndexAction::~FRigVMSetPinIndexAction()
```

Явное объявление · строки 1391–1391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738363"></a>

## FRigVMSetPinIndexAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1392 · function

```
UScriptStruct * FRigVMSetPinIndexAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetPinIndexAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1392

```
1392 Возвращает FRigVMSetPinIndexAction::StaticStruct()
```

<a id="sym-738364"></a>

## FRigVMSetPinIndexAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1393 · prototype

```
bool FRigVMSetPinIndexAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735200)

<a id="sym-738365"></a>

## FRigVMSetPinIndexAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1394 · prototype

```
bool FRigVMSetPinIndexAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735201)

<a id="sym-738366"></a>

## FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1416 · prototype

```
FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735202)

<a id="sym-738367"></a>

## FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1417 · prototype

```
FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction(URigVMController * InController,URigVMPin * InPin,bool bNewDefinedAsExternalVariableState)
```

[Разбор связанной реализации](symbols-0736.md#sym-735203)

<a id="sym-738368"></a>

## FRigVMMarkExposedPinAsInputVariableAction::~FRigVMMarkExposedPinAsInputVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1418 · prototype

```
FRigVMMarkExposedPinAsInputVariableAction::~FRigVMMarkExposedPinAsInputVariableAction()
```

Явное объявление · строки 1418–1418

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738369"></a>

## FRigVMMarkExposedPinAsInputVariableAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1419 · function

```
UScriptStruct * FRigVMMarkExposedPinAsInputVariableAction::GetScriptStruct() const
```

Возвращает результат FRigVMMarkExposedPinAsInputVariableAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1419–1419

```
1419 Возвращает FRigVMMarkExposedPinAsInputVariableAction::StaticStruct()
```

<a id="sym-738370"></a>

## FRigVMMarkExposedPinAsInputVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1420 · prototype

```
bool FRigVMMarkExposedPinAsInputVariableAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735204)

<a id="sym-738371"></a>

## FRigVMMarkExposedPinAsInputVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1421 · prototype

```
bool FRigVMMarkExposedPinAsInputVariableAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735205)

<a id="sym-738372"></a>

## FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1443 · prototype

```
FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735206)

<a id="sym-738373"></a>

## FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1444 · prototype

```
FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable)
```

[Разбор связанной реализации](symbols-0736.md#sym-735207)

<a id="sym-738374"></a>

## FRigVMAddLocalVariableAction::~FRigVMAddLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1445 · prototype

```
FRigVMAddLocalVariableAction::~FRigVMAddLocalVariableAction()
```

Явное объявление · строки 1445–1445

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738375"></a>

## FRigVMAddLocalVariableAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1446 · function

```
UScriptStruct * FRigVMAddLocalVariableAction::GetScriptStruct() const
```

Возвращает результат FRigVMAddLocalVariableAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1446–1446

```
1446 Возвращает FRigVMAddLocalVariableAction::StaticStruct()
```

<a id="sym-738376"></a>

## FRigVMAddLocalVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1447 · prototype

```
bool FRigVMAddLocalVariableAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735208)

<a id="sym-738377"></a>

## FRigVMAddLocalVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1448 · prototype

```
bool FRigVMAddLocalVariableAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735209)

<a id="sym-738378"></a>

## FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1464 · prototype

```
FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735210)

<a id="sym-738379"></a>

## FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1465 · prototype

```
FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable)
```

[Разбор связанной реализации](symbols-0736.md#sym-735211)

<a id="sym-738380"></a>

## FRigVMRemoveLocalVariableAction::~FRigVMRemoveLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1466 · prototype

```
FRigVMRemoveLocalVariableAction::~FRigVMRemoveLocalVariableAction()
```

Явное объявление · строки 1466–1466

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738381"></a>

## FRigVMRemoveLocalVariableAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1467 · function

```
UScriptStruct * FRigVMRemoveLocalVariableAction::GetScriptStruct() const
```

Возвращает результат FRigVMRemoveLocalVariableAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1467–1467

```
1467 Возвращает FRigVMRemoveLocalVariableAction::StaticStruct()
```

<a id="sym-738382"></a>

## FRigVMRemoveLocalVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1468 · prototype

```
bool FRigVMRemoveLocalVariableAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735212)

<a id="sym-738383"></a>

## FRigVMRemoveLocalVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1469 · prototype

```
bool FRigVMRemoveLocalVariableAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735213)

<a id="sym-738384"></a>

## FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1485 · prototype

```
FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735214)

<a id="sym-738385"></a>

## FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1486 · prototype

```
FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction(URigVMController * InController,const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735215)

<a id="sym-738386"></a>

## FRigVMRenameLocalVariableAction::~FRigVMRenameLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1487 · prototype

```
FRigVMRenameLocalVariableAction::~FRigVMRenameLocalVariableAction()
```

Явное объявление · строки 1487–1487

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738387"></a>

## FRigVMRenameLocalVariableAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1488 · function

```
UScriptStruct * FRigVMRenameLocalVariableAction::GetScriptStruct() const
```

Возвращает результат FRigVMRenameLocalVariableAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1488–1488

```
1488 Возвращает FRigVMRenameLocalVariableAction::StaticStruct()
```

<a id="sym-738388"></a>

## FRigVMRenameLocalVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1489 · prototype

```
bool FRigVMRenameLocalVariableAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735216)

<a id="sym-738389"></a>

## FRigVMRenameLocalVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1490 · prototype

```
bool FRigVMRenameLocalVariableAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735217)

<a id="sym-738390"></a>

## FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1508 · prototype

```
FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735218)

<a id="sym-738391"></a>

## FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1509 · prototype

```
FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable,const FString & InCPPType,UObject * InCPPTypeObject)
```

[Разбор связанной реализации](symbols-0736.md#sym-735219)

<a id="sym-738392"></a>

## FRigVMChangeLocalVariableTypeAction::~FRigVMChangeLocalVariableTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1510 · prototype

```
FRigVMChangeLocalVariableTypeAction::~FRigVMChangeLocalVariableTypeAction()
```

Явное объявление · строки 1510–1510

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738393"></a>

## FRigVMChangeLocalVariableTypeAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1511 · function

```
UScriptStruct * FRigVMChangeLocalVariableTypeAction::GetScriptStruct() const
```

Возвращает результат FRigVMChangeLocalVariableTypeAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1511–1511

```
1511 Возвращает FRigVMChangeLocalVariableTypeAction::StaticStruct()
```

<a id="sym-738394"></a>

## FRigVMChangeLocalVariableTypeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1512 · prototype

```
bool FRigVMChangeLocalVariableTypeAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735220)

<a id="sym-738395"></a>

## FRigVMChangeLocalVariableTypeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1513 · prototype

```
bool FRigVMChangeLocalVariableTypeAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735221)

<a id="sym-738396"></a>

## FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1534 · prototype

```
FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735222)

<a id="sym-738397"></a>

## FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1535 · prototype

```
FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable,const FString & InDefaultValue)
```

[Разбор связанной реализации](symbols-0736.md#sym-735223)

<a id="sym-738398"></a>

## FRigVMChangeLocalVariableDefaultValueAction::~FRigVMChangeLocalVariableDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1536 · prototype

```
FRigVMChangeLocalVariableDefaultValueAction::~FRigVMChangeLocalVariableDefaultValueAction()
```

Явное объявление · строки 1536–1536

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738399"></a>

## FRigVMChangeLocalVariableDefaultValueAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1537 · function

```
UScriptStruct * FRigVMChangeLocalVariableDefaultValueAction::GetScriptStruct() const
```

Возвращает результат FRigVMChangeLocalVariableDefaultValueAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1537–1537

```
1537 Возвращает FRigVMChangeLocalVariableDefaultValueAction::StaticStruct()
```

<a id="sym-738400"></a>

## FRigVMChangeLocalVariableDefaultValueAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1538 · prototype

```
bool FRigVMChangeLocalVariableDefaultValueAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735224)

<a id="sym-738401"></a>

## FRigVMChangeLocalVariableDefaultValueAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1539 · prototype

```
bool FRigVMChangeLocalVariableDefaultValueAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735225)

<a id="sym-738402"></a>

## FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1557 · prototype

```
FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735226)

<a id="sym-738403"></a>

## FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1558 · prototype

```
FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction(URigVMController * InController,const FGuid & InVariableGuid,int32 InOldIndex,int32 InNewIndex)
```

[Разбор связанной реализации](symbols-0736.md#sym-735227)

<a id="sym-738404"></a>

## FRigVMSetLocalVariableIndexAction::~FRigVMSetLocalVariableIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1559 · prototype

```
FRigVMSetLocalVariableIndexAction::~FRigVMSetLocalVariableIndexAction()
```

Явное объявление · строки 1559–1559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738405"></a>

## FRigVMSetLocalVariableIndexAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1560 · function

```
UScriptStruct * FRigVMSetLocalVariableIndexAction::GetScriptStruct() const
```

Возвращает результат FRigVMSetLocalVariableIndexAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1560–1560

```
1560 Возвращает FRigVMSetLocalVariableIndexAction::StaticStruct()
```

<a id="sym-738406"></a>

## FRigVMSetLocalVariableIndexAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1561 · prototype

```
bool FRigVMSetLocalVariableIndexAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735228)

<a id="sym-738407"></a>

## FRigVMSetLocalVariableIndexAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1562 · prototype

```
bool FRigVMSetLocalVariableIndexAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735229)

<a id="sym-738408"></a>

## FRigVMPromoteNodeAction::FRigVMPromoteNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1584 · prototype

```
FRigVMPromoteNodeAction::FRigVMPromoteNodeAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735230)

<a id="sym-738409"></a>

## FRigVMPromoteNodeAction::FRigVMPromoteNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1585 · prototype

```
FRigVMPromoteNodeAction::FRigVMPromoteNodeAction(URigVMController * InController,const URigVMNode * InNodeToPromote,const FString & InNodePath,const FString & InFunctionDefinitionPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735231)

<a id="sym-738410"></a>

## FRigVMPromoteNodeAction::~FRigVMPromoteNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1586 · prototype

```
FRigVMPromoteNodeAction::~FRigVMPromoteNodeAction()
```

Явное объявление · строки 1586–1586

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738411"></a>

## FRigVMPromoteNodeAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1587 · function

```
UScriptStruct * FRigVMPromoteNodeAction::GetScriptStruct() const
```

Возвращает результат FRigVMPromoteNodeAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1587–1587

```
1587 Возвращает FRigVMPromoteNodeAction::StaticStruct()
```

<a id="sym-738412"></a>

## FRigVMPromoteNodeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1588 · prototype

```
bool FRigVMPromoteNodeAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735232)

<a id="sym-738413"></a>

## FRigVMPromoteNodeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1589 · prototype

```
bool FRigVMPromoteNodeAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735233)

<a id="sym-738414"></a>

## FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1611 · prototype

```
FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735234)

<a id="sym-738415"></a>

## FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1612 · prototype

```
FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction(URigVMController * InController,const FName & InFunctionName,bool bInIsPublic)
```

[Разбор связанной реализации](symbols-0736.md#sym-735235)

<a id="sym-738416"></a>

## FRigVMMarkFunctionPublicAction::~FRigVMMarkFunctionPublicAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1613 · prototype

```
FRigVMMarkFunctionPublicAction::~FRigVMMarkFunctionPublicAction()
```

Явное объявление · строки 1613–1613

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738417"></a>

## FRigVMMarkFunctionPublicAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1614 · function

```
UScriptStruct * FRigVMMarkFunctionPublicAction::GetScriptStruct() const
```

Возвращает результат FRigVMMarkFunctionPublicAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1614–1614

```
1614 Возвращает FRigVMMarkFunctionPublicAction::StaticStruct()
```

<a id="sym-738418"></a>

## FRigVMMarkFunctionPublicAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1615 · prototype

```
bool FRigVMMarkFunctionPublicAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735236)

<a id="sym-738419"></a>

## FRigVMMarkFunctionPublicAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1616 · prototype

```
bool FRigVMMarkFunctionPublicAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735237)

<a id="sym-738420"></a>

## FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1635 · prototype

```
FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735238)

<a id="sym-738421"></a>

## FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1636 · prototype

```
FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction(URigVMController * InController,const FName & InFunctionName,const FName & InNewFunctionName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735239)

<a id="sym-738422"></a>

## FRigVMCreateFunctionVariantAction::~FRigVMCreateFunctionVariantAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1637 · prototype

```
FRigVMCreateFunctionVariantAction::~FRigVMCreateFunctionVariantAction()
```

Явное объявление · строки 1637–1637

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738423"></a>

## FRigVMCreateFunctionVariantAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1638 · function

```
UScriptStruct * FRigVMCreateFunctionVariantAction::GetScriptStruct() const
```

Возвращает результат FRigVMCreateFunctionVariantAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1638–1638

```
1638 Возвращает FRigVMCreateFunctionVariantAction::StaticStruct()
```

<a id="sym-738424"></a>

## FRigVMCreateFunctionVariantAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1639 · prototype

```
bool FRigVMCreateFunctionVariantAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735240)

<a id="sym-738425"></a>

## FRigVMCreateFunctionVariantAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1640 · prototype

```
bool FRigVMCreateFunctionVariantAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735241)

<a id="sym-738426"></a>

## FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1659 · prototype

```
FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735242)

<a id="sym-738427"></a>

## FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1660 · prototype

```
FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction(URigVMController * InController,const FName & InFunctionName,const FRigVMTag & InTag)
```

[Разбор связанной реализации](symbols-0736.md#sym-735243)

<a id="sym-738428"></a>

## FRigVMAddFunctionVariantTagAction::~FRigVMAddFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1661 · prototype

```
FRigVMAddFunctionVariantTagAction::~FRigVMAddFunctionVariantTagAction()
```

Явное объявление · строки 1661–1661

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738429"></a>

## FRigVMAddFunctionVariantTagAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1662 · function

```
UScriptStruct * FRigVMAddFunctionVariantTagAction::GetScriptStruct() const
```

Возвращает результат FRigVMCreateFunctionVariantAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1662

```
1662 Возвращает FRigVMCreateFunctionVariantAction::StaticStruct()
```

<a id="sym-738430"></a>

## FRigVMAddFunctionVariantTagAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1663 · prototype

```
bool FRigVMAddFunctionVariantTagAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735244)

<a id="sym-738431"></a>

## FRigVMAddFunctionVariantTagAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1664 · prototype

```
bool FRigVMAddFunctionVariantTagAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735245)

<a id="sym-738432"></a>

## FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1683 · prototype

```
FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735246)

<a id="sym-738433"></a>

## FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1684 · prototype

```
FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction(URigVMController * InController,const FName & InFunctionName,const FName & InTagName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735247)

<a id="sym-738434"></a>

## FRigVMRemoveFunctionVariantTagAction::~FRigVMRemoveFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1685 · prototype

```
FRigVMRemoveFunctionVariantTagAction::~FRigVMRemoveFunctionVariantTagAction()
```

Явное объявление · строки 1685–1685

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738435"></a>

## FRigVMRemoveFunctionVariantTagAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1686 · function

```
UScriptStruct * FRigVMRemoveFunctionVariantTagAction::GetScriptStruct() const
```

Возвращает результат FRigVMCreateFunctionVariantAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1686–1686

```
1686 Возвращает FRigVMCreateFunctionVariantAction::StaticStruct()
```

<a id="sym-738436"></a>

## FRigVMRemoveFunctionVariantTagAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1687 · prototype

```
bool FRigVMRemoveFunctionVariantTagAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735249)

<a id="sym-738437"></a>

## FRigVMRemoveFunctionVariantTagAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1688 · prototype

```
bool FRigVMRemoveFunctionVariantTagAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735250)

<a id="sym-738438"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1707 · prototype

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735251)

<a id="sym-738439"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1708 · prototype

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction(URigVMController * InController,const FString & InContent,const TArray<FName> & InTopLevelNodeNames)
```

[Разбор связанной реализации](symbols-0736.md#sym-735252)

<a id="sym-738440"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1709 · prototype

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction(URigVMController * InController,URigVMNode * InNode,bool bIncludeExteriorLinks=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735253)

<a id="sym-738441"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1710 · prototype

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction(URigVMController * InController,const TArray<URigVMNode * > & InNodes,bool bIncludeExteriorLinks=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735254)

<a id="sym-738442"></a>

## FRigVMImportFromTextAction::SetContent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1711 · prototype

```
void FRigVMImportFromTextAction::SetContent(const TArray<URigVMNode * > & InNodes,bool bIncludeExteriorLinks=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735255)

<a id="sym-738443"></a>

## FRigVMImportFromTextAction::~FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1712 · prototype

```
FRigVMImportFromTextAction::~FRigVMImportFromTextAction()
```

Явное объявление · строки 1712–1712

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738444"></a>

## FRigVMImportFromTextAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1713 · function

```
UScriptStruct * FRigVMImportFromTextAction::GetScriptStruct() const
```

Возвращает результат FRigVMImportFromTextAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1713–1713

```
1713 Возвращает FRigVMImportFromTextAction::StaticStruct()
```

<a id="sym-738445"></a>

## FRigVMImportFromTextAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1714 · prototype

```
bool FRigVMImportFromTextAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735257)

<a id="sym-738446"></a>

## FRigVMImportFromTextAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1715 · prototype

```
bool FRigVMImportFromTextAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735258)

<a id="sym-738447"></a>

## FRigVMReplaceNodesAction::FRigVMReplaceNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1734 · prototype

```
FRigVMReplaceNodesAction::FRigVMReplaceNodesAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735259)

<a id="sym-738448"></a>

## FRigVMReplaceNodesAction::FRigVMReplaceNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1735 · prototype

```
FRigVMReplaceNodesAction::FRigVMReplaceNodesAction(URigVMController * InController,const TArray<URigVMNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0736.md#sym-735260)

<a id="sym-738449"></a>

## FRigVMReplaceNodesAction::~FRigVMReplaceNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1736 · prototype

```
FRigVMReplaceNodesAction::~FRigVMReplaceNodesAction()
```

Явное объявление · строки 1736–1736

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738450"></a>

## FRigVMReplaceNodesAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1737 · function

```
UScriptStruct * FRigVMReplaceNodesAction::GetScriptStruct() const
```

Возвращает результат FRigVMReplaceNodesAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1737

```
1737 Возвращает FRigVMReplaceNodesAction::StaticStruct()
```

<a id="sym-738451"></a>

## FRigVMReplaceNodesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1738 · prototype

```
bool FRigVMReplaceNodesAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735261)

<a id="sym-738452"></a>

## FRigVMReplaceNodesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1739 · prototype

```
bool FRigVMReplaceNodesAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735262)

<a id="sym-738453"></a>

## FRigVMAddTraitAction::FRigVMAddTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1752 · prototype

```
FRigVMAddTraitAction::FRigVMAddTraitAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735263)

<a id="sym-738454"></a>

## FRigVMAddTraitAction::FRigVMAddTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1753 · prototype

```
FRigVMAddTraitAction::FRigVMAddTraitAction(URigVMController * InController,const URigVMNode * InNode,const FName & InTraitName,const UScriptStruct * InTraitScriptStruct,const FString & InTraitDefault,int32 InPinIndex)
```

[Разбор связанной реализации](symbols-0736.md#sym-735264)

<a id="sym-738455"></a>

## FRigVMAddTraitAction::~FRigVMAddTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1754 · prototype

```
FRigVMAddTraitAction::~FRigVMAddTraitAction()
```

Явное объявление · строки 1754–1754

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738456"></a>

## FRigVMAddTraitAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1755 · function

```
UScriptStruct * FRigVMAddTraitAction::GetScriptStruct() const
```

Возвращает результат FRigVMAddTraitAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1755–1755

```
1755 Возвращает FRigVMAddTraitAction::StaticStruct()
```

<a id="sym-738457"></a>

## FRigVMAddTraitAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1756 · prototype

```
bool FRigVMAddTraitAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735265)

<a id="sym-738458"></a>

## FRigVMAddTraitAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1757 · prototype

```
bool FRigVMAddTraitAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735266)

<a id="sym-738459"></a>

## FRigVMRemoveTraitAction::FRigVMRemoveTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1785 · prototype

```
FRigVMRemoveTraitAction::FRigVMRemoveTraitAction()
```

[Разбор связанной реализации](symbols-0736.md#sym-735267)

<a id="sym-738460"></a>

## FRigVMRemoveTraitAction::FRigVMRemoveTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1786 · prototype

```
FRigVMRemoveTraitAction::FRigVMRemoveTraitAction(URigVMController * InController,const URigVMNode * InNode,const FName & InTraitName,const UScriptStruct * InTraitScriptStruct,const FString & InTraitDefault,int32 InPinIndex)
```

[Разбор связанной реализации](symbols-0736.md#sym-735268)

<a id="sym-738461"></a>

## FRigVMRemoveTraitAction::~FRigVMRemoveTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1787 · prototype

```
FRigVMRemoveTraitAction::~FRigVMRemoveTraitAction()
```

Явное объявление · строки 1787–1787

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738462"></a>

## FRigVMRemoveTraitAction::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1788 · function

```
UScriptStruct * FRigVMRemoveTraitAction::GetScriptStruct() const
```

Возвращает результат FRigVMRemoveTraitAction::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1788–1788

```
1788 Возвращает FRigVMRemoveTraitAction::StaticStruct()
```

<a id="sym-738463"></a>

## FRigVMRemoveTraitAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1789 · prototype

```
bool FRigVMRemoveTraitAction::Undo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735269)

<a id="sym-738464"></a>

## FRigVMRemoveTraitAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMControllerActions.h, строка 1790 · prototype

```
bool FRigVMRemoveTraitAction::Redo()
```

[Разбор связанной реализации](symbols-0736.md#sym-735270)

<a id="sym-738465"></a>

## FRigVMExternalDependency::FRigVMExternalDependency

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 18 · function

```
FRigVMExternalDependency::FRigVMExternalDependency()
```

AST · строки 18–22

```
19 Инициализирует — : ExternalPath() , InternalPath() , Category(NAME_None)
22 Пустое тело функции.
```

<a id="sym-738466"></a>

## FRigVMExternalDependency::FRigVMExternalDependency

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 24 · function

```
FRigVMExternalDependency::FRigVMExternalDependency(const FString & InPath,const FName & InCategory)
```

AST · строки 24–28

```
25 Инициализирует — : ExternalPath(InPath) , InternalPath() , Category(InCategory)
28 Пустое тело функции.
```

<a id="sym-738467"></a>

## FRigVMExternalDependency::IsExternal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 30 · function

```
bool FRigVMExternalDependency::IsExternal() const
```

Возвращает результат InternalPath.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает InternalPath.IsEmpty()
```

<a id="sym-738468"></a>

## FRigVMExternalDependency::IsInternal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 31 · function

```
bool FRigVMExternalDependency::IsInternal() const
```

AST · строки 31–31

```
31 Возвращает !IsExternal()
```

<a id="sym-738469"></a>

## FRigVMExternalDependency::GetExternalPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 33 · function

```
const FString & FRigVMExternalDependency::GetExternalPath() const
```

Границы Ctags · строки 33–33

```
33 Возвращает ExternalPath
```

<a id="sym-738470"></a>

## FRigVMExternalDependency::GetInternalPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 34 · function

```
const FString & FRigVMExternalDependency::GetInternalPath() const
```

Границы Ctags · строки 34–34

```
34 Возвращает InternalPath
```

<a id="sym-738471"></a>

## FRigVMExternalDependency::GetCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 35 · function

```
const FName & FRigVMExternalDependency::GetCategory() const
```

Границы Ctags · строки 35–35

```
35 Возвращает Category
```

<a id="sym-738472"></a>

## FRigVMExternalDependency::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 37 · function

```
bool FRigVMExternalDependency::operator ==(const FRigVMExternalDependency & InOther) const
```

AST · строки 37–42

```
39 Возвращает ExternalPath == InOther.ExternalPath && InternalPath == InOther.InternalPath && Category == InOther.Category
```

<a id="sym-738473"></a>

## IRigVMExternalDependencyManager::GetExternalDependencyCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 69 · prototype

```
UE_API const TArray<FName> & IRigVMExternalDependencyManager::GetExternalDependencyCategories() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735271)

<a id="sym-738474"></a>

## IRigVMExternalDependencyManager::GetExternalDependenciesForCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 70 · prototype

```
TArray<FRigVMExternalDependency> IRigVMExternalDependencyManager::GetExternalDependenciesForCategory(const FName & InCategory) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-738475"></a>

## IRigVMExternalDependencyManager::GetAllExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 71 · prototype

```
UE_API TArray<FRigVMExternalDependency> IRigVMExternalDependencyManager::GetAllExternalDependencies() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735272)

<a id="sym-738476"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 79 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMClient * InClient) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735273)

<a id="sym-738477"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 80 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionStore * InFunctionStore) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735274)

<a id="sym-738478"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 81 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionData * InFunction) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735275)

<a id="sym-738479"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 82 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionHeader * InHeader) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735276)

<a id="sym-738480"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 83 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMFunctionCompilationData * InCompilationData) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735277)

<a id="sym-738481"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 84 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735278)

<a id="sym-738482"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 85 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735279)

<a id="sym-738483"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 86 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735280)

<a id="sym-738484"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 87 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735281)

<a id="sym-738485"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 88 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UEnum * InEnum) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735282)

<a id="sym-738486"></a>

## IRigVMExternalDependencyManager::CollectExternalDependenciesForCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMExternalDependency.h, строка 89 · prototype

```
UE_API void IRigVMExternalDependencyManager::CollectExternalDependenciesForCPPTypeObject(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735283)

<a id="sym-738487"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(const FSoftObjectPath,URigVMFunctionLibrary_GetFunctionHostObjectPath)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSoftObjectPath,URigVMFunctionLibrary_GetFunctionHostObjectPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-738488"></a>

## URigVMFunctionLibrary::URigVMFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 28 · prototype

```
UE_API URigVMFunctionLibrary::URigVMFunctionLibrary()
```

[Разбор связанной реализации](symbols-0736.md#sym-735284)

Комментарий исходника

```
Default constructor
```

<a id="sym-738489"></a>

## URigVMFunctionLibrary::GetNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 31 · prototype

```
UE_API FString URigVMFunctionLibrary::GetNodePath() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735285)

Комментарий исходника

```
URigVMGraph interface
```

<a id="sym-738490"></a>

## URigVMFunctionLibrary::GetDefaultFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 32 · prototype

```
UE_API URigVMFunctionLibrary * URigVMFunctionLibrary::GetDefaultFunctionLibrary() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735286)

<a id="sym-738491"></a>

## URigVMFunctionLibrary::GetFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 37 · prototype

```
UE_API TArray<URigVMLibraryNode * > URigVMFunctionLibrary::GetFunctions() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735287)

Комментарий исходника

```
Returns all of the stored functions
```

<a id="sym-738492"></a>

## URigVMFunctionLibrary::FindFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 41 · prototype

```
UE_API URigVMLibraryNode * URigVMFunctionLibrary::FindFunction(const FName & InFunctionName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735288)

Комментарий исходника

```
Finds a function by name
```

<a id="sym-738493"></a>

## URigVMFunctionLibrary::FindFunctionForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 45 · prototype

```
UE_API URigVMLibraryNode * URigVMFunctionLibrary::FindFunctionForNode(URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735289)

Комментарий исходника

```
Finds a function by a node within a function (or a sub graph of that)
```

<a id="sym-738494"></a>

## URigVMFunctionLibrary::GetReferencesForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 49 · prototype

```
UE_API TArray<TSoftObjectPtr<URigVMFunctionReferenceNode>> URigVMFunctionLibrary::GetReferencesForFunction(const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735290)

Комментарий исходника

```
Returns all references for a given function name
```

<a id="sym-738495"></a>

## URigVMFunctionLibrary::GetReferencePathsForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 53 · prototype

```
UE_API TArray<FString> URigVMFunctionLibrary::GetReferencePathsForFunction(const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735292)

Комментарий исходника

```
Returns all references for a given function name
```

<a id="sym-738496"></a>

## URigVMFunctionLibrary::ForEachReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 61 · prototype

```
UE_API void URigVMFunctionLibrary::ForEachReference(const FName & InFunctionName,TFunction<void (URigVMFunctionReferenceNode *)> PerReferenceFunction,bool bLoadIfNecessary=true) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735294)

Комментарий исходника

```
Iterator function to invoke a lambda / TFunction for each reference of a function
@param InFunctionName The function name to iterate all references for
@param PerReferenceFunction The function to invoke for each reference
@param bLoadIfNecessary If true, will load packages when needed
```

<a id="sym-738497"></a>

## URigVMFunctionLibrary::ForEachReferenceSoftPtr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 68 · prototype

```
UE_API void URigVMFunctionLibrary::ForEachReferenceSoftPtr(const FName & InFunctionName,TFunction<void (TSoftObjectPtr<URigVMFunctionReferenceNode>)> PerReferenceFunction) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735295)

Комментарий исходника

```
Iterator function to invoke a lambda / TFunction for each reference of a function
@param InFunctionName The function name to iterate all references for
@param PerReferenceFunction The function to invoke for each reference
```

<a id="sym-738498"></a>

## URigVMFunctionLibrary::FindPreviouslyLocalizedFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 73 · prototype

```
UE_API URigVMLibraryNode * URigVMFunctionLibrary::FindPreviouslyLocalizedFunction(FRigVMGraphFunctionIdentifier InFunctionToLocalize)
```

[Разбор связанной реализации](symbols-0736.md#sym-735296)

Комментарий исходника

```
Returns a function that has been previously localized based on the provided function to localize.
We maintain meta data on what functions have been created locally based on which other ones,
and use this method to avoid redundant localizations.
```

<a id="sym-738499"></a>

## URigVMFunctionLibrary::GetFunctionHostObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 75 · prototype

```
UE_API const FSoftObjectPath URigVMFunctionLibrary::GetFunctionHostObjectPath() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735297)

<a id="sym-738500"></a>

## URigVMFunctionLibrary::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 78 · function

```
bool URigVMFunctionLibrary::IsFunctionPublic(const FName & InFunctionName) const
```

Возвращает результат PublicFunctionNames.Contains с аргументами InFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает PublicFunctionNames.Contains(InFunctionName)
```

<a id="sym-738501"></a>

## URigVMFunctionLibrary::GetFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 80 · prototype

```
UE_API const FRigVMVariant * URigVMFunctionLibrary::GetFunctionVariant(const FName & InFunctionName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735298)

<a id="sym-738502"></a>

## URigVMFunctionLibrary::GetFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMFunctionLibrary.h, строка 81 · prototype

```
UE_API FRigVMVariant * URigVMFunctionLibrary::GetFunctionVariant(const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735299)

<a id="sym-738503"></a>

## URigVMGraph::URigVMGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 38 · prototype

```
UE_API URigVMGraph::URigVMGraph()
```

[Разбор связанной реализации](symbols-0736.md#sym-735300)

Комментарий исходника

```
Default constructor
```

<a id="sym-738504"></a>

## URigVMGraph::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 40 · prototype

```
UE_API void URigVMGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735301)

<a id="sym-738505"></a>

## URigVMGraph::GetNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 44 · prototype

```
UE_API const TArray<URigVMNode * > & URigVMGraph::GetNodes() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735302)

Комментарий исходника

```
Returns all of the Nodes within this Graph.
```

<a id="sym-738506"></a>

## URigVMGraph::GetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 48 · prototype

```
UE_API const TArray<URigVMLink * > & URigVMGraph::GetLinks() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735303)

Комментарий исходника

```
Returns all of the Links within this Graph.
```

<a id="sym-738507"></a>

## URigVMGraph::ContainsLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 52 · prototype

```
UE_API bool URigVMGraph::ContainsLink(const FString & InPinPathRepresentation) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735304)

Комментарий исходника

```
Returns true if the graph contains a link given its string representation
```

<a id="sym-738508"></a>

## URigVMGraph::GetContainedGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 56 · prototype

```
UE_API TArray<URigVMGraph * > URigVMGraph::GetContainedGraphs(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735305)

Комментарий исходника

```
Returns all of the contained graphs
```

<a id="sym-738509"></a>

## URigVMGraph::GetParentGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 60 · prototype

```
UE_API URigVMGraph * URigVMGraph::GetParentGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735306)

Комментарий исходника

```
Returns the parent graph of this graph
```

<a id="sym-738510"></a>

## URigVMGraph::GetRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 64 · prototype

```
UE_API URigVMGraph * URigVMGraph::GetRootGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735307)

Комментарий исходника

```
Returns the root / top level parent graph of this graph (or this if it is the root graph)
```

<a id="sym-738511"></a>

## URigVMGraph::GetGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 68 · prototype

```
UE_API int32 URigVMGraph::GetGraphDepth() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735308)

Комментарий исходника

```
Returns the root / top level parent graph of this graph (or this if it is the root graph)
```

<a id="sym-738512"></a>

## URigVMGraph::IsRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 72 · prototype

```
UE_API bool URigVMGraph::IsRootGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735309)

Комментарий исходника

```
Returns true if this graph is a root / top level graph
```

<a id="sym-738513"></a>

## URigVMGraph::GetEntryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 76 · prototype

```
UE_API URigVMFunctionEntryNode * URigVMGraph::GetEntryNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735310)

Комментарий исходника

```
Returns the entry node of this graph
```

<a id="sym-738514"></a>

## URigVMGraph::GetReturnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 80 · prototype

```
UE_API URigVMFunctionReturnNode * URigVMGraph::GetReturnNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735311)

Комментарий исходника

```
Returns the return node of this graph
```

<a id="sym-738515"></a>

## URigVMGraph::GetEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 84 · prototype

```
UE_API TArray<FName> URigVMGraph::GetEventNames() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735312)

Комментарий исходника

```
Returns array of event names
```

<a id="sym-738516"></a>

## URigVMGraph::GetVariableDescriptions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 89 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMGraph::GetVariableDescriptions() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735313)

Комментарий исходника

```
Returns a list of unique Variable descriptions within this Graph.
Multiple Variable Nodes can share the same description.
```

<a id="sym-738517"></a>

## URigVMGraph::GetNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 93 · prototype

```
UE_API FString URigVMGraph::GetNodePath() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735314)

Комментарий исходника

```
Returns the path of this graph as defined by its invoking nodes
```

<a id="sym-738518"></a>

## URigVMGraph::GetGraphName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 97 · prototype

```
UE_API FString URigVMGraph::GetGraphName() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735315)

Комментарий исходника

```
Returns the name of this graph (as defined by the node path)
```

<a id="sym-738519"></a>

## URigVMGraph::FindNodeByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 101 · prototype

```
UE_API URigVMNode * URigVMGraph::FindNodeByName(const FName & InNodeName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735316)

Комментарий исходника

```
Returns a Node given its name (or nullptr).
```

<a id="sym-738520"></a>

## URigVMGraph::FindNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 106 · prototype

```
UE_API URigVMNode * URigVMGraph::FindNode(const FString & InNodePath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735317)

Комментарий исходника

```
Returns a Node given its path (or nullptr).
(for now this is the same as finding a node by its name.)
```

<a id="sym-738521"></a>

## URigVMGraph::FindPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 110 · prototype

```
UE_API URigVMPin * URigVMGraph::FindPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735318)

Комментарий исходника

```
Returns a Pin given its path, for example "Node.Color.R".
```

<a id="sym-738522"></a>

## URigVMGraph::FindLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 115 · prototype

```
UE_API URigVMLink * URigVMGraph::FindLink(const FString & InLinkPinPathRepresentation) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735319)

Комментарий исходника

```
Returns a link given its string representation,
for example "NodeA.Color.R -> NodeB.Translation.X"
```

<a id="sym-738523"></a>

## URigVMGraph::IsNodeSelected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 119 · prototype

```
UE_API bool URigVMGraph::IsNodeSelected(const FName & InNodeName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735320)

Комментарий исходника

```
Returns true if a Node with a given name is selected.
```

<a id="sym-738524"></a>

## URigVMGraph::GetSelectNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 123 · prototype

```
UE_API const TArray<FName> & URigVMGraph::GetSelectNodes() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735321)

Комментарий исходника

```
Returns the names of all currently selected Nodes.
```

<a id="sym-738525"></a>

## URigVMGraph::IsNodeHighlighted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 127 · prototype

```
UE_API bool URigVMGraph::IsNodeHighlighted(const FName & InNodeName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735322)

Комментарий исходника

```
Returns true if a node matches the currently selected subset
```

<a id="sym-738526"></a>

## URigVMGraph::IsTopLevelGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 131 · prototype

```
UE_API bool URigVMGraph::IsTopLevelGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735323)

Комментарий исходника

```
Returns true if this graph is the top level graph
```

<a id="sym-738527"></a>

## URigVMGraph::GetDefaultFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 135 · prototype

```
UE_API URigVMFunctionLibrary * URigVMGraph::GetDefaultFunctionLibrary() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735324)

Комментарий исходника

```
Returns the locally available function library
```

<a id="sym-738528"></a>

## URigVMGraph::SetDefaultFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 138 · prototype

```
UE_API void URigVMGraph::SetDefaultFunctionLibrary(URigVMFunctionLibrary * InFunctionLibrary)
```

[Разбор связанной реализации](symbols-0736.md#sym-735325)

<a id="sym-738529"></a>

## URigVMGraph::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 140 · prototype

```
UE_API TArray<FRigVMExternalVariable> URigVMGraph::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735326)

<a id="sym-738530"></a>

## URigVMGraph::GetLocalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 144 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMGraph::GetLocalVariables(bool bIncludeInputArguments=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735327)

Комментарий исходника

```
Returns the local variables of this function
```

<a id="sym-738531"></a>

## URigVMGraph::GetInputArguments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 148 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMGraph::GetInputArguments() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735328)

Комментарий исходника

```
Returns the input arguments of this graph
```

<a id="sym-738532"></a>

## URigVMGraph::GetOutputArguments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 152 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMGraph::GetOutputArguments() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735329)

Комментарий исходника

```
Returns the output arguments of this graph
```

<a id="sym-738533"></a>

## URigVMGraph::GetInputVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 156 · prototype

```
UE_API TArray<FRigVMGraphVariableDescription> URigVMGraph::GetInputVariables() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735330)

Комментарий исходника

```
Returns the input variables of this function
```

<a id="sym-738534"></a>

## URigVMGraph::GetSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 160 · prototype

```
UE_API URigVMSchema * URigVMGraph::GetSchema() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735331)

Комментарий исходника

```
Returns the schema used by this graph
```

<a id="sym-738535"></a>

## URigVMGraph::GetSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 164 · function

```
TSubclassOf<URigVMSchema> URigVMGraph::GetSchemaClass() const
```

AST · строки 164–164

```
164 Возвращает SchemaClass
```

<a id="sym-738536"></a>

## URigVMGraph::SetSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 168 · prototype

```
UE_API void URigVMGraph::SetSchemaClass(TSubclassOf<URigVMSchema> InSchemaClass)
```

[Разбор связанной реализации](symbols-0736.md#sym-735332)

Комментарий исходника

```
Sets the schema class on the graph
```

<a id="sym-738537"></a>

## URigVMGraph::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 172 · prototype

```
UE_API FRigVMGraphModifiedEvent & URigVMGraph::OnModified()
```

[Разбор связанной реализации](symbols-0736.md#sym-735333)

Комментарий исходника

```
Returns the modified event, which can be used to
subscribe to changes happening within the Graph.
```

<a id="sym-738538"></a>

## URigVMGraph::SetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 175 · prototype

```
UE_API void URigVMGraph::SetExecuteContextStruct(UScriptStruct * InExecuteContextStruct)
```

[Разбор связанной реализации](symbols-0736.md#sym-735334)

Комментарий исходника

```
Sets the execute context struct type to use
```

<a id="sym-738539"></a>

## URigVMGraph::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 177 · prototype

```
UE_API UScriptStruct * URigVMGraph::GetExecuteContextStruct() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735335)

<a id="sym-738540"></a>

## URigVMGraph::PrepareCycleChecking

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 179 · prototype

```
UE_API void URigVMGraph::PrepareCycleChecking(URigVMPin * InPin,bool bAsInput)
```

[Разбор связанной реализации](symbols-0736.md#sym-735352)

<a id="sym-738541"></a>

## URigVMGraph::CanLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 180 · prototype

```
UE_API bool URigVMGraph::CanLink(URigVMPin * InSourcePin,URigVMPin * InTargetPin,FString * OutFailureReason,const FRigVMByteCode * InByteCode,ERigVMPinDirection InUserLinkDirection=ERigVMPinDirection::IO,bool bEnableTypeCasting=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735356)

<a id="sym-738542"></a>

## URigVMGraph::GetDiagnosticsAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 182 · prototype

```
UE_API TSharedPtr<FRigVMParserAST> URigVMGraph::GetDiagnosticsAST(bool bForceRefresh=false,TArray<URigVMLink * > InLinksToSkip=TArray<URigVMLink * > ())
```

[Разбор связанной реализации](symbols-0736.md#sym-735340)

<a id="sym-738543"></a>

## URigVMGraph::GetRuntimeAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 183 · prototype

```
UE_API TSharedPtr<FRigVMParserAST> URigVMGraph::GetRuntimeAST(const FRigVMParserASTSettings & InSettings=FRigVMParserASTSettings::Optimized (),bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0736.md#sym-735341)

<a id="sym-738544"></a>

## URigVMGraph::ClearAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 184 · prototype

```
UE_API void URigVMGraph::ClearAST(bool bClearDiagnostics=true,bool bClearRuntime=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735342)

<a id="sym-738545"></a>

## URigVMGraph::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 186 · prototype

```
UE_API uint32 URigVMGraph::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735343)

<a id="sym-738546"></a>

## URigVMGraph::GetSerializedStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 187 · function

```
uint32 URigVMGraph::GetSerializedStructureHash() const
```

AST · строки 187–187

```
187 Возвращает LastStructureHash
```

<a id="sym-738547"></a>

## URigVMGraph::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 189 · prototype

```
UE_API void URigVMGraph::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0736.md#sym-735344)

<a id="sym-738548"></a>

## URigVMGraph::AreSectionsEnabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 191 · prototype

```
UE_API bool URigVMGraph::AreSectionsEnabled() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735345)

<a id="sym-738549"></a>

## URigVMGraph::GetSelectedSections

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 192 · function

```
const TArray<FRigVMGraphSection> & URigVMGraph::GetSelectedSections() const
```

Границы Ctags · строки 192–192

```
192 Возвращает SelectedSections
```

<a id="sym-738550"></a>

## URigVMGraph::GetSectionsMatchingTheSelection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 193 · function

```
const TArray<FRigVMGraphSection> & URigVMGraph::GetSectionsMatchingTheSelection() const
```

Границы Ctags · строки 193–193

```
193 Возвращает SectionsMatchingTheSelection
```

<a id="sym-738551"></a>

## URigVMGraph::GetMatchingSections

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 194 · prototype

```
UE_API TArray<FRigVMGraphSection> URigVMGraph::GetMatchingSections(const FRigVMGraphSection & InSection) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735336)

<a id="sym-738552"></a>

## URigVMGraph::UpdateSections

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 195 · prototype

```
UE_API void URigVMGraph::UpdateSections(bool bForce=false)
```

[Разбор связанной реализации](symbols-0736.md#sym-735337)

<a id="sym-738553"></a>

## URigVMGraph::SetupScribbleGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 197 · prototype

```
UE_API TSharedPtr<FScribbleGraphData> URigVMGraph::SetupScribbleGraph(bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0736.md#sym-735348)

<a id="sym-738554"></a>

## URigVMGraph::Notify

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 202 · prototype

```
UE_API void URigVMGraph::Notify(ERigVMGraphNotifType InNotifType,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0736.md#sym-735339)

<a id="sym-738555"></a>

## URigVMGraph::IsNameAvailable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 251 · prototype

```
UE_API bool URigVMGraph::IsNameAvailable(const FString & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735346)

<a id="sym-738556"></a>

## URigVMGraph::IsNameAvailable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraph.h, строка 252 · prototype

```
UE_API bool URigVMGraph::IsNameAvailable(FName InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735347)

<a id="sym-738557"></a>

## FRigVMGraphSectionLink::FindSourcePinSkippingReroutes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 36 · prototype

```
URigVMPin * FRigVMGraphSectionLink::FindSourcePinSkippingReroutes(const URigVMLink * InLink)
```

[Разбор связанной реализации](symbols-0736.md#sym-735357)

<a id="sym-738558"></a>

## FRigVMGraphSectionLink::FindTargetPinsSkippingReroutes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 37 · prototype

```
TArray<URigVMPin * > FRigVMGraphSectionLink::FindTargetPinsSkippingReroutes(const URigVMLink * InLink)
```

[Разбор связанной реализации](symbols-0736.md#sym-735358)

<a id="sym-738559"></a>

## FRigVMGraphSectionLink::FindLinksSkippingReroutes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 38 · prototype

```
TArray<FPinTuple> FRigVMGraphSectionLink::FindLinksSkippingReroutes(const URigVMNode * InNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-738560"></a>

## FRigVMGraphSectionLink::FindSourceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 39 · prototype

```
const URigVMNode * FRigVMGraphSectionLink::FindSourceNode(const URigVMNode * InTargetNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735360)

<a id="sym-738561"></a>

## FRigVMGraphSectionLink::FindTargetNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 40 · prototype

```
TArray<const URigVMNode * > FRigVMGraphSectionLink::FindTargetNodes(const URigVMNode * InSourceNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735361)

<a id="sym-738562"></a>

## FRigVMGraphSection::FRigVMGraphSection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 50 · prototype

```
UE_API FRigVMGraphSection::FRigVMGraphSection()
```

[Разбор связанной реализации](symbols-0736.md#sym-735362)

<a id="sym-738563"></a>

## FRigVMGraphSection::FRigVMGraphSection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 51 · prototype

```
UE_API FRigVMGraphSection::FRigVMGraphSection(const TArray<URigVMNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0736.md#sym-735363)

<a id="sym-738564"></a>

## FRigVMGraphSection::GetSectionsFromSelection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 53 · prototype

```
UE_API TArray<FRigVMGraphSection> FRigVMGraphSection::GetSectionsFromSelection(const URigVMGraph * InGraph)
```

[Разбор связанной реализации](symbols-0736.md#sym-735369)

<a id="sym-738565"></a>

## FRigVMGraphSection::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 55 · prototype

```
UE_API bool FRigVMGraphSection::IsValid() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735371)

<a id="sym-738566"></a>

## FRigVMGraphSection::IsValidNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 56 · prototype

```
UE_API bool FRigVMGraphSection::IsValidNode(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0736.md#sym-735372)

<a id="sym-738567"></a>

## FRigVMGraphSection::FindMatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 73 · prototype

```
UE_API TArray<FRigVMGraphSection> FRigVMGraphSection::FindMatches(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735376)

<a id="sym-738568"></a>

## FRigVMGraphSection::FindMatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 74 · prototype

```
UE_API TArray<FRigVMGraphSection> FRigVMGraphSection::FindMatches(const TArray<URigVMNode * > & InAvailableNodes) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735377)

<a id="sym-738569"></a>

## FRigVMGraphSection::ContainsNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 76 · prototype

```
UE_API bool FRigVMGraphSection::ContainsNode(const FName & InNodeName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735380)

<a id="sym-738570"></a>

## FRigVMGraphSection::MatchesNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 77 · prototype

```
UE_API bool FRigVMGraphSection::MatchesNode(const URigVMNode * InNode,const TArray<URigVMNode * > & InAvailableNodes,TArray<URigVMNode * > * OutMatchingNodesForSet=nullptr) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735381)

<a id="sym-738571"></a>

## FRigVMGraphSection::Reset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 81 · prototype

```
void FRigVMGraphSection::Reset()
```

[Разбор связанной реализации](symbols-0736.md#sym-735373)

<a id="sym-738572"></a>

## FRigVMGraphSection::GetNodeIslands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 83 · prototype

```
TArray<TArray<URigVMNode * >> FRigVMGraphSection::GetNodeIslands(const TArray<URigVMNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0736.md#sym-735379)

<a id="sym-738573"></a>

## FRigVMGraphSection::GetNodeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 85 · prototype

```
uint32 FRigVMGraphSection::GetNodeHash(const URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0736.md#sym-735374)

<a id="sym-738574"></a>

## FRigVMGraphSection::GetLinkHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 86 · prototype

```
uint32 FRigVMGraphSection::GetLinkHash(const FRigVMGraphSectionLink & InLink)
```

[Разбор связанной реализации](symbols-0736.md#sym-735375)

<a id="sym-738575"></a>

## FRigVMGraphSection::MatchesNode_Impl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMGraphSection.h, строка 88 · prototype

```
bool FRigVMGraphSection::MatchesNode_Impl(const URigVMNode * InNode,const TArray<URigVMNode * > & InAvailableNodes,int32 InNodeIndex,TArray<URigVMNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735382)

<a id="sym-738576"></a>

## URigVMLink::URigVMLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 28 · prototype

```
URigVMLink::URigVMLink()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738577"></a>

## URigVMLink::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 31 · prototype

```
UE_API void URigVMLink::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0736.md#sym-735385)

Комментарий исходника

```
Serialization override
```

<a id="sym-738578"></a>

## URigVMLink::GetLinkIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 35 · prototype

```
UE_API int32 URigVMLink::GetLinkIndex() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735386)

Комментарий исходника

```
Returns the current index of this Link within its owning Graph.
```

<a id="sym-738579"></a>

## URigVMLink::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 39 · prototype

```
UE_API URigVMGraph * URigVMLink::GetGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735383)

Комментарий исходника

```
Returns the Link's owning Graph/
```

<a id="sym-738580"></a>

## URigVMLink::GetGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 43 · prototype

```
UE_API int32 URigVMLink::GetGraphDepth() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735384)

Комментарий исходника

```
Returns the graph nesting depth of this link
```

<a id="sym-738581"></a>

## URigVMLink::GetSourcePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 47 · prototype

```
UE_API URigVMPin * URigVMLink::GetSourcePin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735387)

Комментарий исходника

```
Returns the source Pin of this Link (or nullptr)
```

<a id="sym-738582"></a>

## URigVMLink::GetTargetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 51 · prototype

```
UE_API URigVMPin * URigVMLink::GetTargetPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735388)

Комментарий исходника

```
Returns the target Pin of this Link (or nullptr)
```

<a id="sym-738583"></a>

## URigVMLink::GetSourceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 55 · prototype

```
UE_API URigVMNode * URigVMLink::GetSourceNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735389)

Комментарий исходника

```
Returns the source Node of this Link (or nullptr)
```

<a id="sym-738584"></a>

## URigVMLink::GetTargetNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 59 · prototype

```
UE_API URigVMNode * URigVMLink::GetTargetNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735390)

Комментарий исходника

```
Returns the target Node of this Link (or nullptr)
```

<a id="sym-738585"></a>

## URigVMLink::GetSourcePinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 62 · prototype

```
UE_API FString URigVMLink::GetSourcePinPath() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735391)

Комментарий исходника

```
Returns the source pin's path pin of this Link
```

<a id="sym-738586"></a>

## URigVMLink::GetTargetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 65 · prototype

```
UE_API FString URigVMLink::GetTargetPinPath() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735392)

Комментарий исходника

```
Returns the target pin's path pin of this Link
```

<a id="sym-738587"></a>

## URigVMLink::SetSourcePinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 68 · prototype

```
UE_API bool URigVMLink::SetSourcePinPath(const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735393)

Комментарий исходника

```
Sets the source pin's path pin of this Link
```

<a id="sym-738588"></a>

## URigVMLink::SetTargetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 71 · prototype

```
UE_API bool URigVMLink::SetTargetPinPath(const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735394)

Комментарий исходника

```
Sets the target pin's path pin of this Link
```

<a id="sym-738589"></a>

## URigVMLink::SetSourceAndTargetPinPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 74 · prototype

```
UE_API bool URigVMLink::SetSourceAndTargetPinPaths(const FString & InSourcePinPath,const FString & InTargetPinPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735395)

Комментарий исходника

```
Sets the target pin's path pin of this Link
```

<a id="sym-738590"></a>

## URigVMLink::GetOppositePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 78 · prototype

```
UE_API URigVMPin * URigVMLink::GetOppositePin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735401)

Комментарий исходника

```
Returns the opposite Pin of this Link given one of its edges (or nullptr)
```

<a id="sym-738591"></a>

## URigVMLink::GetPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 84 · prototype

```
UE_API FString URigVMLink::GetPinPathRepresentation() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735402)

Комментарий исходника

```
Returns a string representation of the Link,
for example: "NodeA.Color.R -> NodeB.Translation.X"
note: can be split again using SplitPinPathRepresentation
```

<a id="sym-738592"></a>

## URigVMLink::GetPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 89 · prototype

```
UE_API FString URigVMLink::GetPinPathRepresentation(const FString & InSourcePinPath,const FString & InTargetPinPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735403)

Комментарий исходника

```
Returns a string representation of the Link given the two pin paths
for example: "NodeA.Color.R -> NodeB.Translation.X"
note: can be split again using SplitPinPathRepresentation
```

<a id="sym-738593"></a>

## URigVMLink::SplitPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 94 · prototype

```
UE_API bool URigVMLink::SplitPinPathRepresentation(const FString & InString,FString & OutSource,FString & OutTarget)
```

[Разбор связанной реализации](symbols-0736.md#sym-735404)

Комментарий исходника

```
Splits a pin path representation of a link
for example: "NodeA.Color.R -> NodeB.Translation.X"
into its two pin paths
```

<a id="sym-738594"></a>

## URigVMLink::UpdatePinPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 96 · prototype

```
UE_API void URigVMLink::UpdatePinPaths()
```

[Разбор связанной реализации](symbols-0736.md#sym-735399)

<a id="sym-738595"></a>

## URigVMLink::UpdatePinPointers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 97 · prototype

```
UE_API void URigVMLink::UpdatePinPointers() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735400)

<a id="sym-738596"></a>

## URigVMLink::Detach

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 98 · prototype

```
UE_API bool URigVMLink::Detach()
```

[Разбор связанной реализации](symbols-0736.md#sym-735397)

<a id="sym-738597"></a>

## URigVMLink::IsAttached

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 105 · prototype

```
UE_API bool URigVMLink::IsAttached() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735396)

Комментарий исходника

```
Returns true if the link is attached.
Attached links rely on the pin pointers first and the pin path second.
Deattached links never rely on the pin pointers and always try to resolve from string.
```

<a id="sym-738598"></a>

## URigVMLink::Attach

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMLink.h, строка 106 · prototype

```
UE_API bool URigVMLink::Attach(FString * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-0736.md#sym-735398)

<a id="sym-738599"></a>

## TRigVMModelCachedValue::TRigVMModelCachedValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 19 · function

```
TRigVMModelCachedValue::TRigVMModelCachedValue()
```

AST · строки 19–22

```
20 Инициализирует — : LastObjectVersion(UINT_MAX)
21 Пустое тело функции.
```

<a id="sym-738600"></a>

## TRigVMModelCachedValue::TRigVMModelCachedValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 25 · function

```
TRigVMModelCachedValue::TRigVMModelCachedValue(const VersionObjectType * InObject)
```

AST · строки 25–29

```
26 Инициализирует — : VersionedObjectWeakPtr(InObject) , LastObjectVersion(UINT_MAX)
28 Пустое тело функции.
```

<a id="sym-738601"></a>

## TRigVMModelCachedValue::TRigVMModelCachedValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 32 · function

```
TRigVMModelCachedValue::TRigVMModelCachedValue(VersionObjectType * InObject,const ValueType & InValue)
```

AST · строки 32–37

```
33 Инициализирует — : VersionedObjectWeakPtr(InObject) , LastObjectVersion(UINT_MAX)
36 Вызывает Set(InObject ? InObject->GetCachedValueVersion() : 0, InValue)
```

<a id="sym-738602"></a>

## TRigVMModelCachedValue::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 40 · function

```
bool TRigVMModelCachedValue::IsValid() const
```

AST · строки 40–50

```
42 Если (Value.IsSet())
44   Если (const VersionObjectType* VersionedObject = VersionedObjectWeakPtr.Get())
46     Возвращает VersionedObject->GetCachedValueVersion() == LastObjectVersion
49 Возвращает false
```

<a id="sym-738603"></a>

## TRigVMModelCachedValue::IsBound

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 53 · function

```
bool TRigVMModelCachedValue::IsBound() const
```

Возвращает результат VersionedObjectWeakPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает VersionedObjectWeakPtr.IsValid()
```

<a id="sym-738604"></a>

## TRigVMModelCachedValue::Bind

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 59 · function

```
void TRigVMModelCachedValue::Bind(const VersionObjectType * InVersionedObject)
```

AST · строки 59–70

```
61 Если (VersionedObjectWeakPtr.IsValid())
63   Если (VersionedObjectWeakPtr.Get() == InVersionedObject)
65     Завершает вызов без значения
68 Записывает в VersionedObjectWeakPtr значение InVersionedObject
69 Вызывает ResetCachedValue()
```

<a id="sym-738605"></a>

## TRigVMModelCachedValue::Unbind

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 73 · function

```
void TRigVMModelCachedValue::Unbind()
```

Передаёт управление Bind с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Bind(nullptr)
```

<a id="sym-738606"></a>

## TRigVMModelCachedValue::Get

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 79 · function

```
const ValueType & TRigVMModelCachedValue::Get(const ValueType & InDefault) const
```

Границы Ctags · строки 79–86

```
81 Если (IsValid())
83   Возвращает GetValue()
85 Возвращает InDefault
```

<a id="sym-738607"></a>

## TRigVMModelCachedValue::GetValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 89 · function

```
const ValueType & TRigVMModelCachedValue::GetValue() const
```

Границы Ctags · строки 89–93

```
91 Вызывает check(IsValid())
92 Возвращает Value.GetValue()
```

<a id="sym-738608"></a>

## TRigVMModelCachedValue::Set

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 96 · function

```
void TRigVMModelCachedValue::Set(const ValueType & InValue)
```

AST · строки 96–103

```
98 Объявляет — const VersionObjectType* VersionedObject = VersionedObjectWeakPtr.Get();
99 Вызывает check(VersionedObject)
101 Записывает в Value значение InValue
102 Записывает в LastObjectVersion значение VersionedObject->GetCachedValueVersion()
```

<a id="sym-738609"></a>

## TRigVMModelCachedValue::ResetCachedValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 106 · function

```
void TRigVMModelCachedValue::ResetCachedValue()
```

AST · строки 106–110

```
108 Вызывает Value.Reset()
109 Записывает в LastObjectVersion значение UINT_MAX
```

<a id="sym-738610"></a>

## TRigVMModelCachedValue::operator =

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 113 · function

```
TRigVMModelCachedValue & TRigVMModelCachedValue::operator =(const ValueType & InValueType)
```

Границы Ctags · строки 113–117

```
115 Вызывает Set(InValueType)
116 Возвращает *this
```

<a id="sym-738611"></a>

## TRigVMModelCachedValue::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 120 · function

```
bool TRigVMModelCachedValue::operator ==(const ValueType & InValueType) const
```

AST · строки 120–127

```
122 Если (IsValid())
124   Возвращает GetValue() == InValueType
126 Возвращает false
```

<a id="sym-738612"></a>

## TRigVMModelCachedValue::operator !=

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMModelCachedValue.h, строка 130 · function

```
bool TRigVMModelCachedValue::operator !=(const ValueType & InValueType) const
```

AST · строки 130–137

```
132 Если (IsValid())
134   Возвращает GetValue() != InValueType
136 Возвращает true
```

<a id="sym-738613"></a>

## URigVMNode::URigVMNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 52 · prototype

```
UE_API URigVMNode::URigVMNode()
```

[Разбор связанной реализации](symbols-0736.md#sym-735405)

Комментарий исходника

```
Default constructor
```

<a id="sym-738614"></a>

## URigVMNode::~URigVMNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 55 · prototype

```
UE_API URigVMNode::~URigVMNode()
```

[Разбор связанной реализации](symbols-0736.md#sym-735406)

Комментарий исходника

```
Default destructor
```

<a id="sym-738615"></a>

## URigVMNode::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 57 · prototype

```
UE_API void URigVMNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0736.md#sym-735407)

<a id="sym-738616"></a>

## URigVMNode::GetNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 63 · prototype

```
UE_API FString URigVMNode::GetNodePath(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735408)

Комментарий исходника

```
Returns the a . separated string containing all of the
names used to reach this Node within the Graph.
(for now this is the same as the Node's name)
```

<a id="sym-738617"></a>

## URigVMNode::SplitNodePathAtStart

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 66 · prototype

```
UE_API bool URigVMNode::SplitNodePathAtStart(const FString & InNodePath,FString & LeftMost,FString & Right)
```

[Разбор связанной реализации](symbols-0736.md#sym-735409)

Комментарий исходника

```
Splits a NodePath at the start, so for example "CollapseNodeA|CollapseNodeB|CollapseNodeC" becomes "CollapseNodeA" and "CollapseNodeB|CollapseNodeC"
```

<a id="sym-738618"></a>

## URigVMNode::SplitNodePathAtEnd

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 69 · prototype

```
UE_API bool URigVMNode::SplitNodePathAtEnd(const FString & InNodePath,FString & Left,FString & RightMost)
```

[Разбор связанной реализации](symbols-0736.md#sym-735410)

Комментарий исходника

```
Splits a NodePath at the end, so for example "CollapseNodeA|CollapseNodeB|CollapseNodeC" becomes "CollapseNodeA|CollapseNodeB" and "CollapseNodeC"
```

<a id="sym-738619"></a>

## URigVMNode::SplitNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 72 · prototype

```
UE_API bool URigVMNode::SplitNodePath(const FString & InNodePath,TArray<FString> & Parts)
```

[Разбор связанной реализации](symbols-0736.md#sym-735411)

Комментарий исходника

```
Splits a NodePath into all segments, so for example "Node.Color.R" becomes ["Node", "Color", "R"]
```

<a id="sym-738620"></a>

## URigVMNode::JoinNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 75 · prototype

```
UE_API FString URigVMNode::JoinNodePath(const FString & Left,const FString & Right)
```

[Разбор связанной реализации](symbols-0736.md#sym-735412)

Комментарий исходника

```
Joins a NodePath from to segments, so for example "CollapseNodeA" and "CollapseNodeB|CollapseNodeC" becomes "CollapseNodeA|CollapseNodeB|CollapseNodeC"
```

<a id="sym-738621"></a>

## URigVMNode::JoinNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 78 · prototype

```
UE_API FString URigVMNode::JoinNodePath(const TArray<FString> & InParts)
```

[Разбор связанной реализации](symbols-0736.md#sym-735413)

Комментарий исходника

```
Joins a NodePath from to segments, so for example ["CollapseNodeA", "CollapseNodeB", "CollapseNodeC"] becomes "CollapseNodeA|CollapseNodeB|CollapseNodeC"
```

<a id="sym-738622"></a>

## URigVMNode::GetNodeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 82 · prototype

```
UE_API int32 URigVMNode::GetNodeIndex() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735414)

Комментарий исходника

```
Returns the current index of the Node within the Graph.
```

<a id="sym-738623"></a>

## URigVMNode::GetPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 86 · prototype

```
UE_API const TArray<URigVMPin * > & URigVMNode::GetPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735415)

Комментарий исходника

```
Returns all of the top-level Pins of this Node.
```

<a id="sym-738624"></a>

## URigVMNode::GetAllPinsRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 90 · prototype

```
UE_API TArray<URigVMPin * > URigVMNode::GetAllPinsRecursively() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735416)

Комментарий исходника

```
Returns all of the Pins of this Node (including SubPins).
```

<a id="sym-738625"></a>

## URigVMNode::GetPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 94 · prototype

```
UE_API TArray<FString> URigVMNode::GetPinCategories() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735418)

Комментарий исходника

```
Returns all user defined categories on this node
```

<a id="sym-738626"></a>

## URigVMNode::GetPinCategoryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 98 · prototype

```
UE_API FString URigVMNode::GetPinCategoryName(const FString InCategory) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735423)

Комментарий исходника

```
Returns the name of pin category
```

<a id="sym-738627"></a>

## URigVMNode::GetSubPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 102 · prototype

```
UE_API TArray<FString> URigVMNode::GetSubPinCategories(const FString InCategory,bool bOnlyExisting=false,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735419)

Комментарий исходника

```
Returns all sub user defined categories of a given parent category
```

<a id="sym-738628"></a>

## URigVMNode::GetParentPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 106 · prototype

```
UE_API FString URigVMNode::GetParentPinCategory(const FString InCategory,bool bOnlyExisting=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735424)

Комментарий исходника

```
Returns the parent pin category of the given category (or an empty string in case there's no parent)
```

<a id="sym-738629"></a>

## URigVMNode::GetParentPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 110 · prototype

```
UE_API TArray<FString> URigVMNode::GetParentPinCategories(const FString InCategory,bool bOnlyExisting=false,bool bIncludeSelf=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735425)

Комментарий исходника

```
Returns all parent categories of a given
```

<a id="sym-738630"></a>

## URigVMNode::GetPinCategoryDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 113 · prototype

```
UE_API int32 URigVMNode::GetPinCategoryDepth(const FString & InCategory)
```

[Разбор связанной реализации](symbols-0736.md#sym-735427)

Комментарий исходника

```
Returns the depth of the category (starting with 0 for "Foo" and 2 for "Foo|Bar|Waldo")
```

<a id="sym-738631"></a>

## URigVMNode::GetPinsForCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 117 · prototype

```
UE_API TArray<URigVMPin * > URigVMNode::GetPinsForCategory(FString InCategory) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735428)

Комментарий исходника

```
Returns all pins for a given category
```

<a id="sym-738632"></a>

## URigVMNode::IsPinCategoryExpanded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 121 · prototype

```
UE_API bool URigVMNode::IsPinCategoryExpanded(FString InCategory) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735430)

Комментарий исходника

```
Returns all pins for a given category
```

<a id="sym-738633"></a>

## URigVMNode::GetLastAffectedPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 123 · function

```
const FString & URigVMNode::GetLastAffectedPinCategory() const
```

Границы Ctags · строки 123–123

```
123 Возвращает LastAffectedPinCategory
```

<a id="sym-738634"></a>

## URigVMNode::GetNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 127 · prototype

```
UE_API FRigVMNodeLayout URigVMNode::GetNodeLayout(bool bIncludeEmptyCategories=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735431)

Комментарий исходника

```
Returns the pin UI layout for this node
```

<a id="sym-738635"></a>

## URigVMNode::GetOriginalPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 130 · prototype

```
UE_API FString URigVMNode::GetOriginalPinDefaultValue(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735433)

Комментарий исходника

```
Returns the default value for a given pin
```

<a id="sym-738636"></a>

## URigVMNode::GetPinDefaultValueOverrideState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 135 · prototype

```
UE_API ERigVMNodeDefaultValueOverrideState::Type URigVMNode::GetPinDefaultValueOverrideState() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735437)

Комментарий исходника

```
Returns 0 if there's no override on this node,
1 if some pins have an override and
2 if all pins are overriden
```

<a id="sym-738637"></a>

## URigVMNode::FindPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 140 · prototype

```
UE_API URigVMPin * URigVMNode::FindPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735438)

Комментарий исходника

```
Returns a Pin given it's partial pin path below
this node (for example: "Color.R")
```

<a id="sym-738638"></a>

## URigVMNode::FindRootPinByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 144 · prototype

```
UE_API URigVMPin * URigVMNode::FindRootPinByName(const FName & InPinName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735439)

Комментарий исходника

```
Returns a root pin given its name
```

<a id="sym-738639"></a>

## URigVMNode::FindExecutePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 148 · prototype

```
UE_API URigVMPin * URigVMNode::FindExecutePin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735440)

Комментарий исходника

```
Returns the first execute pin
```

<a id="sym-738640"></a>

## URigVMNode::GetOrphanedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 152 · prototype

```
UE_API const TArray<URigVMPin * > & URigVMNode::GetOrphanedPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735441)

Комментарий исходника

```
Returns all of the top-level orphaned Pins of this Node.
```

<a id="sym-738641"></a>

## URigVMNode::HasOrphanedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 156 · function

```
bool URigVMNode::HasOrphanedPins() const
```

AST · строки 156–156

```
156 Возвращает GetOrphanedPins().Num() > 0
```

<a id="sym-738642"></a>

## URigVMNode::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 160 · prototype

```
UE_API URigVMGraph * URigVMNode::GetGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735442)

Комментарий исходника

```
Returns the Graph of this Node
```

<a id="sym-738643"></a>

## URigVMNode::GetRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 164 · prototype

```
UE_API URigVMGraph * URigVMNode::GetRootGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735443)

Комментарий исходника

```
Returns the top level / root Graph of this Node
```

<a id="sym-738644"></a>

## URigVMNode::GetGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 168 · prototype

```
UE_API int32 URigVMNode::GetGraphDepth() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735444)

Комментарий исходника

```
Returns the graph nesting depth of this node
```

<a id="sym-738645"></a>

## URigVMNode::GetInjectionInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 172 · prototype

```
UE_API URigVMInjectionInfo * URigVMNode::GetInjectionInfo() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735445)

Комментарий исходника

```
Returns the injection info of this Node (or nullptr)
```

<a id="sym-738646"></a>

## URigVMNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 176 · prototype

```
UE_API FString URigVMNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735446)

Комментарий исходника

```
Returns the title of this Node - used for UI.
```

<a id="sym-738647"></a>

## URigVMNode::GetNodeTitleRaw

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 180 · prototype

```
UE_API const FString & URigVMNode::GetNodeTitleRaw() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735447)

Комментарий исходника

```
Returns currently node title set in the node, without any transformations
Warning : The raw title might be ignored by some nodes overrides to GetNodeTitle
```

<a id="sym-738648"></a>

## URigVMNode::GetNodeSubTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 184 · prototype

```
UE_API FString URigVMNode::GetNodeSubTitle() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735448)

Комментарий исходника

```
Get the subtitle of the node
```

<a id="sym-738649"></a>

## URigVMNode::SupportsRenaming

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 187 · prototype

```
UE_API bool URigVMNode::SupportsRenaming() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735449)

Комментарий исходника

```
Returns true if this node can be renamed by the user
```

<a id="sym-738650"></a>

## URigVMNode::GetPosition

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 191 · prototype

```
UE_API FVector2D URigVMNode::GetPosition() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735450)

Комментарий исходника

```
Returns the 2d position of this node - used for UI.
```

<a id="sym-738651"></a>

## URigVMNode::GetSize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 195 · prototype

```
UE_API FVector2D URigVMNode::GetSize() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735451)

Комментарий исходника

```
Returns the 2d size of this node - used for UI.
```

<a id="sym-738652"></a>

## URigVMNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 199 · prototype

```
UE_API FLinearColor URigVMNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735452)

Комментарий исходника

```
Returns the color of this node - used for UI.
```

<a id="sym-738653"></a>

## URigVMNode::GetNodeIcon

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 202 · prototype

```
UE_API FSlateIcon URigVMNode::GetNodeIcon() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735453)

Комментарий исходника

```
Returns the icon of this node - used for UI.
```

<a id="sym-738654"></a>

## URigVMNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 206 · prototype

```
UE_API FText URigVMNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735454)

Комментарий исходника

```
Returns the tooltip of this node
```

<a id="sym-738655"></a>

## URigVMNode::IsSelected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 210 · prototype

```
UE_API bool URigVMNode::IsSelected() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735459)

Комментарий исходника

```
Returns true if this Node is currently selected.
```

<a id="sym-738656"></a>

## URigVMNode::IsHighlighted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 214 · prototype

```
UE_API bool URigVMNode::IsHighlighted() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735460)

Комментарий исходника

```
Returns true if this Node should be highlighted
```

<a id="sym-738657"></a>

## URigVMNode::IsInjected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 219 · prototype

```
UE_API bool URigVMNode::IsInjected() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735461)

Комментарий исходника

```
Returns true if this is an injected node.
Injected nodes are managed by pins are are not visible to the user.
```

<a id="sym-738658"></a>

## URigVMNode::IsVisibleInUI

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 223 · prototype

```
UE_API bool URigVMNode::IsVisibleInUI() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735462)

Комментарий исходника

```
Returns true if this should be visible in the UI
```

<a id="sym-738659"></a>

## URigVMNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 228 · prototype

```
UE_API bool URigVMNode::IsPure() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735463)

Комментарий исходника

```
Returns true if this Node has no side-effects
and no internal state.
```

<a id="sym-738660"></a>

## URigVMNode::IsDefinedAsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 232 · function

```
bool URigVMNode::IsDefinedAsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 232–232

```
232 Возвращает false
```

<a id="sym-738661"></a>

## URigVMNode::IsDefinedAsVarying

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 236 · function

```
bool URigVMNode::IsDefinedAsVarying() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-738662"></a>

## URigVMNode::IsMutable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 241 · prototype

```
UE_API bool URigVMNode::IsMutable() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735464)

Комментарий исходника

```
Returns true if this Node has side effects or
internal state.
```

<a id="sym-738663"></a>

## URigVMNode::HasWildCardPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 244 · prototype

```
UE_API bool URigVMNode::HasWildCardPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735465)

Комментарий исходника

```
Returns true if this node has an unknown type pin
```

<a id="sym-738664"></a>

## URigVMNode::ContributesToResult

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 246 · function

```
bool URigVMNode::ContributesToResult() const
```

Возвращает результат IsMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает IsMutable()
```

<a id="sym-738665"></a>

## URigVMNode::IsEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 250 · prototype

```
UE_API bool URigVMNode::IsEvent() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735466)

Комментарий исходника

```
Returns true if this Node is the beginning of a scope
```

<a id="sym-738666"></a>

## URigVMNode::GetEventName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 254 · prototype

```
UE_API FName URigVMNode::GetEventName() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735467)

Комментарий исходника

```
Returns the name of the event
```

<a id="sym-738667"></a>

## URigVMNode::CanOnlyExistOnce

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 258 · prototype

```
UE_API bool URigVMNode::CanOnlyExistOnce() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735468)

Комментарий исходника

```
Returns true if this node can only exist once in a graph
```

<a id="sym-738668"></a>

## URigVMNode::HasInputPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 262 · prototype

```
UE_API bool URigVMNode::HasInputPin(bool bIncludeIO=true) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735469)

Комментарий исходника

```
Returns true if the node has any input pins
```

<a id="sym-738669"></a>

## URigVMNode::HasIOPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 266 · prototype

```
UE_API bool URigVMNode::HasIOPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735470)

Комментарий исходника

```
Returns true if the node has any io pins
```

<a id="sym-738670"></a>

## URigVMNode::HasLazyPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 270 · prototype

```
UE_API bool URigVMNode::HasLazyPin(bool bOnlyConsiderPinsWithLinks=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735471)

Комментарий исходника

```
Returns true if the node has any lazily evaluating pins
```

<a id="sym-738671"></a>

## URigVMNode::HasOutputPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 274 · prototype

```
UE_API bool URigVMNode::HasOutputPin(bool bIncludeIO=true) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735473)

Комментарий исходника

```
Returns true if the node has any output pins
```

<a id="sym-738672"></a>

## URigVMNode::HasPinOfDirection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 278 · prototype

```
UE_API bool URigVMNode::HasPinOfDirection(ERigVMPinDirection InDirection) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735474)

Комментарий исходника

```
Returns true if the node has any pins of the provided direction
```

<a id="sym-738673"></a>

## URigVMNode::IsLinkedTo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 283 · prototype

```
UE_API bool URigVMNode::IsLinkedTo(URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735475)

Комментарий исходника

```
Returns true if this Node is linked to another
given node through any of the Nodes' Pins.
```

<a id="sym-738674"></a>

## URigVMNode::GetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 287 · prototype

```
UE_API TArray<URigVMLink * > URigVMNode::GetLinks() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735497)

Комментарий исходника

```
Returns all links to any pin on this node
```

<a id="sym-738675"></a>

## URigVMNode::GetLinkedSourceNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 292 · prototype

```
UE_API TArray<URigVMNode * > URigVMNode::GetLinkedSourceNodes() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735499)

Комментарий исходника

```
Returns a list of Nodes connected as sources to
this Node as the target.
```

<a id="sym-738676"></a>

## URigVMNode::GetLinkedTargetNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 297 · prototype

```
UE_API TArray<URigVMNode * > URigVMNode::GetLinkedTargetNodes() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735500)

Комментарий исходника

```
Returns a list of Nodes connected as targets to
this Node as the source.
```

<a id="sym-738677"></a>

## URigVMNode::GetPreviousFName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 301 · function

```
FName URigVMNode::GetPreviousFName() const
```

AST · строки 301–301

```
301 Возвращает PreviousName
```

<a id="sym-738678"></a>

## URigVMNode::GetInstructionsForVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 304 · prototype

```
UE_API const TArray<int32> & URigVMNode::GetInstructionsForVM(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy=FRigVMASTProxy ()) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735503)

Комментарий исходника

```
Returns the indices of associated instructions for this node
```

<a id="sym-738679"></a>

## URigVMNode::GetInstructionVisitedCount

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 307 · prototype

```
UE_API int32 URigVMNode::GetInstructionVisitedCount(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy=FRigVMASTProxy ()) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735505)

Комментарий исходника

```
Returns the number of visited / run instructions for this node
```

<a id="sym-738680"></a>

## URigVMNode::GetInstructionMicroSeconds

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 310 · prototype

```
UE_API double URigVMNode::GetInstructionMicroSeconds(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy=FRigVMASTProxy ()) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735506)

Комментарий исходника

```
Returns the accumulated duration of all of instructions for this node
```

<a id="sym-738681"></a>

## URigVMNode::IsLoopNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 314 · prototype

```
UE_API bool URigVMNode::IsLoopNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735507)

Комментарий исходника

```
return true if this node is a loop node
```

<a id="sym-738682"></a>

## URigVMNode::IsControlFlowNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 318 · prototype

```
UE_API bool URigVMNode::IsControlFlowNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735508)

Комментарий исходника

```
return true if this node is a control flow node
```

<a id="sym-738683"></a>

## URigVMNode::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 321 · prototype

```
UE_API const TArray<FName> & URigVMNode::GetControlFlowBlocks() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735509)

Комментарий исходника

```
returns the names of the control flow blocks of this node
```

<a id="sym-738684"></a>

## URigVMNode::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 324 · prototype

```
UE_API const bool URigVMNode::IsControlFlowBlockSliced(const FName & InBlockName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735510)

Комментарий исходника

```
returns true if a control flow block requires slicing
```

<a id="sym-738685"></a>

## URigVMNode::IsWithinLoop

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 327 · prototype

```
UE_API bool URigVMNode::IsWithinLoop() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735511)

Комментарий исходника

```
returns true if the node is within a loop
```

<a id="sym-738686"></a>

## URigVMNode::CanBeUpgraded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 331 · function

```
bool URigVMNode::CanBeUpgraded() const
```

AST · строки 331–331

```
331 Возвращает GetUpgradeInfo().IsValid()
```

<a id="sym-738687"></a>

## URigVMNode::GetSupportedWorkflows

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 335 · prototype

```
UE_API TArray<FRigVMUserWorkflow> URigVMNode::GetSupportedWorkflows(ERigVMUserWorkflowType InType,const UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735512)

Комментарий исходника

```
returns all supported workflows of the node
```

<a id="sym-738688"></a>

## URigVMNode::HasBreakpoint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 339 · function

```
bool URigVMNode::HasBreakpoint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 339–339

```
339 Возвращает false
```

<a id="sym-738689"></a>

## URigVMNode::SetHasBreakpoint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 343 · function

```
void URigVMNode::SetHasBreakpoint(const bool bValue)
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-738690"></a>

## URigVMNode::HasEarlyExitMarker

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 346 · prototype

```
UE_API bool URigVMNode::HasEarlyExitMarker() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735513)

<a id="sym-738691"></a>

## URigVMNode::SetHasEarlyExitMarker

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 349 · prototype

```
UE_API void URigVMNode::SetHasEarlyExitMarker(const bool bValue)
```

[Разбор связанной реализации](symbols-0736.md#sym-735514)

<a id="sym-738692"></a>

## URigVMNode::IsExcludedByEarlyExit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 352 · prototype

```
UE_API bool URigVMNode::IsExcludedByEarlyExit() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735515)

<a id="sym-738693"></a>

## URigVMNode::SetIsExcludedByEarlyExit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 355 · prototype

```
UE_API void URigVMNode::SetIsExcludedByEarlyExit(bool bIsExcluded)
```

[Разбор связанной реализации](symbols-0736.md#sym-735516)

<a id="sym-738694"></a>

## URigVMNode::ExecutionIsHaltedAtThisNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 359 · function

```
bool URigVMNode::ExecutionIsHaltedAtThisNode() const
```

Возвращает результат HasEarlyExitMarker без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает HasEarlyExitMarker()
```

<a id="sym-738695"></a>

## URigVMNode::SetExecutionIsHaltedAtThisNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 363 · function

```
void URigVMNode::SetExecutionIsHaltedAtThisNode(const bool bValue)
```

Передаёт управление SetHasEarlyExitMarker с аргументами bValue. Сам вызов записан как отдельная инструкция.

AST · строки 363–363

```
363 Вызывает SetHasEarlyExitMarker(bValue)
```

<a id="sym-738696"></a>

## URigVMNode::IsAggregate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 366 · prototype

```
UE_API bool URigVMNode::IsAggregate() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735517)

<a id="sym-738697"></a>

## URigVMNode::GetFirstAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 369 · prototype

```
UE_API URigVMPin * URigVMNode::GetFirstAggregatePin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735518)

<a id="sym-738698"></a>

## URigVMNode::GetSecondAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 372 · prototype

```
UE_API URigVMPin * URigVMNode::GetSecondAggregatePin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735519)

<a id="sym-738699"></a>

## URigVMNode::GetOppositeAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 375 · prototype

```
UE_API URigVMPin * URigVMNode::GetOppositeAggregatePin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735520)

<a id="sym-738700"></a>

## URigVMNode::IsInputAggregate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 378 · prototype

```
UE_API bool URigVMNode::IsInputAggregate() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735521)

<a id="sym-738701"></a>

## URigVMNode::GetAggregateInputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 381 · function

```
TArray<URigVMPin * > URigVMNode::GetAggregateInputs() const
```

AST · строки 381–381

```
381 Возвращает {}
```

<a id="sym-738702"></a>

## URigVMNode::GetAggregateOutputs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 384 · function

```
TArray<URigVMPin * > URigVMNode::GetAggregateOutputs() const
```

AST · строки 384–384

```
384 Возвращает {}
```

<a id="sym-738703"></a>

## URigVMNode::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 387 · function

```
FName URigVMNode::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

AST · строки 387–387

```
387 Возвращает NAME_None
```

<a id="sym-738704"></a>

## URigVMNode::FindFunctionForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 390 · prototype

```
UE_API URigVMLibraryNode * URigVMNode::FindFunctionForNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735495)

<a id="sym-738705"></a>

## URigVMNode::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 392 · function

```
FRigVMStructUpgradeInfo URigVMNode::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-738706"></a>

## URigVMNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 394 · prototype

```
UE_API uint32 URigVMNode::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735476)

<a id="sym-738707"></a>

## URigVMNode::HasNonNativePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 397 · function

```
bool URigVMNode::HasNonNativePins() const
```

AST · строки 397–397

```
397 Возвращает !TraitRootPinNames.IsEmpty()
```

<a id="sym-738708"></a>

## URigVMNode::GetTraitPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 400 · prototype

```
UE_API TArray<URigVMPin * > URigVMNode::GetTraitPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735477)

<a id="sym-738709"></a>

## URigVMNode::GetTraitNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 402 · function

```
const TArray<FString> & URigVMNode::GetTraitNames() const
```

Границы Ctags · строки 402–402

```
402 Возвращает TraitRootPinNames
```

<a id="sym-738710"></a>

## URigVMNode::IsTraitPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 405 · prototype

```
UE_API bool URigVMNode::IsTraitPin(FName InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735478)

<a id="sym-738711"></a>

## URigVMNode::IsTraitPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 407 · prototype

```
UE_API bool URigVMNode::IsTraitPin(const URigVMPin * InTraitPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735479)

<a id="sym-738712"></a>

## URigVMNode::FindTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 409 · prototype

```
UE_API URigVMPin * URigVMNode::FindTrait(const FName & InName,const FString & InSubPinPath=FString ()) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735480)

<a id="sym-738713"></a>

## URigVMNode::FindTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 411 · prototype

```
UE_API URigVMPin * URigVMNode::FindTrait(const URigVMPin * InTraitPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735481)

<a id="sym-738714"></a>

## URigVMNode::GetTraitInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 413 · prototype

```
UE_API TSharedPtr<FStructOnScope> URigVMNode::GetTraitInstance(const FName & InName,bool bUseDefaultValueFromPin=true) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735482)

<a id="sym-738715"></a>

## URigVMNode::GetTraitInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 415 · prototype

```
UE_API TSharedPtr<FStructOnScope> URigVMNode::GetTraitInstance(const URigVMPin * InTraitPin,bool bUseDefaultValueFromPin=true) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735483)

<a id="sym-738716"></a>

## URigVMNode::GetTraitScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 417 · prototype

```
UE_API UScriptStruct * URigVMNode::GetTraitScriptStruct(const FName & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735484)

<a id="sym-738717"></a>

## URigVMNode::GetTraitScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 419 · prototype

```
UE_API UScriptStruct * URigVMNode::GetTraitScriptStruct(const URigVMPin * InTraitPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735485)

<a id="sym-738718"></a>

## URigVMNode::IsOutDated

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 421 · function

```
bool URigVMNode::IsOutDated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 421–424

```
423 Возвращает false
```

<a id="sym-738719"></a>

## URigVMNode::GetDeprecatedMetadata

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 426 · function

```
FString URigVMNode::GetDeprecatedMetadata() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает FString()
```

<a id="sym-738720"></a>

## URigVMNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 432 · prototype

```
UE_API FName URigVMNode::GetDisplayNameForPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735486)

Комментарий исходника

```
returns the display name for a pin
```

<a id="sym-738721"></a>

## URigVMNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 433 · prototype

```
UE_API FName URigVMNode::GetDisplayNameForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735487)

<a id="sym-738722"></a>

## URigVMNode::GetDisplayNameForStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 436 · prototype

```
UE_API FName URigVMNode::GetDisplayNameForStructMember(const URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0736.md#sym-735489)

Комментарий исходника

```
returns the display name for a struct member
```

<a id="sym-738723"></a>

## URigVMNode::GetDisplayNameForStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 437 · prototype

```
UE_API FName URigVMNode::GetDisplayNameForStructMember(const UStruct * InStruct,const FString & InPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735490)

<a id="sym-738724"></a>

## URigVMNode::GetDisplayNameForProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 440 · prototype

```
UE_API FName URigVMNode::GetDisplayNameForProperty(const FProperty * InProperty,const FString & InRemainingPath)
```

[Разбор связанной реализации](symbols-0736.md#sym-735491)

Комментарий исходника

```
returns the display name within a property
```

<a id="sym-738725"></a>

## URigVMNode::GetCategoryForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 443 · prototype

```
UE_API FString URigVMNode::GetCategoryForPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735492)

Комментарий исходника

```
returns the category for a pin
```

<a id="sym-738726"></a>

## URigVMNode::GetIndexInCategoryForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 446 · prototype

```
UE_API int32 URigVMNode::GetIndexInCategoryForPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735493)

Комментарий исходника

```
returns the index of a pin within a category
```

<a id="sym-738727"></a>

## URigVMNode::GetTypedToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 448 · prototype

```
UE_API FText URigVMNode::GetTypedToolTipText(const URigVMPin * InPin,const FText & ToolTipBody) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735494)

<a id="sym-738728"></a>

## URigVMNode::IsLinkedToRecursive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 454 · prototype

```
UE_API bool URigVMNode::IsLinkedToRecursive(URigVMPin * InPin,URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735496)

<a id="sym-738729"></a>

## URigVMNode::GetLinkedNodesRecursive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 455 · prototype

```
UE_API void URigVMNode::GetLinkedNodesRecursive(URigVMPin * InPin,bool bLookForSources,TArray<URigVMNode * > & OutNodes) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735501)

<a id="sym-738730"></a>

## URigVMNode::InvalidateCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 459 · prototype

```
UE_API void URigVMNode::InvalidateCache()
```

[Разбор связанной реализации](symbols-0736.md#sym-735502)

<a id="sym-738731"></a>

## URigVMNode::GetInstructionsForVMImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 460 · prototype

```
UE_API TArray<int32> URigVMNode::GetInstructionsForVMImpl(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy=FRigVMASTProxy ()) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735504)

<a id="sym-738732"></a>

## URigVMNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 461 · prototype

```
UE_API FText URigVMNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735455)

<a id="sym-738733"></a>

## URigVMNode::AllowsLinksOn

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 462 · function

```
bool URigVMNode::AllowsLinksOn(const URigVMPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 462–462

```
462 Возвращает true
```

<a id="sym-738734"></a>

## URigVMNode::ShouldInputPinComputeLazily

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 463 · function

```
bool URigVMNode::ShouldInputPinComputeLazily(const URigVMPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 463–463

```
463 Возвращает false
```

<a id="sym-738735"></a>

## URigVMNode::IsPinConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 464 · function

```
bool URigVMNode::IsPinConstant(const URigVMPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 464–464

```
464 Возвращает false
```

<a id="sym-738736"></a>

## URigVMNode::GetOriginalDefaultValueForRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 465 · prototype

```
UE_API FString URigVMNode::GetOriginalDefaultValueForRootPin(const URigVMPin * InRootPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735456)

<a id="sym-738737"></a>

## URigVMNode::UpdateTraitRootPinNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 467 · prototype

```
UE_API void URigVMNode::UpdateTraitRootPinNames()
```

[Разбор связанной реализации](symbols-0736.md#sym-735457)

<a id="sym-738738"></a>

## URigVMNode::GetCachedValueVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 470 · function

```
const uint32 & URigVMNode::GetCachedValueVersion() const
```

Границы Ctags · строки 470–473

```
472 Возвращает NodeVersion
```

<a id="sym-738739"></a>

## URigVMNode::IncrementVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 476 · prototype

```
UE_API void URigVMNode::IncrementVersion()
```

[Разбор связанной реализации](symbols-0736.md#sym-735458)

<a id="sym-738740"></a>

## URigVMNode::UpdateProfilingCacheIfNeeded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNode.h, строка 539 · prototype

```
UE_API const FProfilingCache * URigVMNode::UpdateProfilingCacheIfNeeded(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-738741"></a>

## DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNotifications.h, строка 74 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FRigVMGraphModifiedEvent,ERigVMGraphNotifType,URigVMGraph *,UObject *)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
A delegate for subscribing / reacting to graph modifications.
```

<a id="sym-738742"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMNotifications.h, строка 77 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FRigVMGraphModifiedDynamicEvent,ERigVMGraphNotifType,NotifType,URigVMGraph *,Graph,UObject *,Subject)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FRigVMGraphModifiedDynamicEvent,ERigVMGraphNotifType,NotifType,URigVMGraph *,Graph,UObject *,Subject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-738743"></a>

## URigVMInjectionInfo::URigVMInjectionInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 41 · function

```
URigVMInjectionInfo::URigVMInjectionInfo()
```

Выполняет присваивание bInjectedAsInput из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в bInjectedAsInput значение true
```

<a id="sym-738744"></a>

## URigVMInjectionInfo::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 65 · prototype

```
UE_API URigVMGraph * URigVMInjectionInfo::GetGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735523)

Комментарий исходника

```
Returns the graph of this injected node.
```

<a id="sym-738745"></a>

## URigVMInjectionInfo::GetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 69 · prototype

```
UE_API URigVMPin * URigVMInjectionInfo::GetPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735524)

Комментарий исходника

```
Returns the pin of this injected node.
```

<a id="sym-738746"></a>

## URigVMInjectionInfo::GetWeakInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 79 · prototype

```
UE_API FWeakInfo URigVMInjectionInfo::GetWeakInfo() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735525)

<a id="sym-738747"></a>

## URigVMPin::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 109 · prototype

```
void URigVMPin::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0736.md#sym-735526)

Комментарий исходника

```
UObject interface
```

<a id="sym-738748"></a>

## URigVMPin::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 110 · prototype

```
void URigVMPin::PostLoad()
```

[Разбор связанной реализации](symbols-0736.md#sym-735527)

<a id="sym-738749"></a>

## URigVMPin::FPinOverrideValue::FPinOverrideValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 115 · function

```
URigVMPin::FPinOverrideValue::FPinOverrideValue()
```

AST · строки 115–118

```
116 Инициализирует — : DefaultValue() , BoundVariablePath()
118 Пустое тело функции.
```

<a id="sym-738750"></a>

## URigVMPin::FPinOverrideValue::FPinOverrideValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 120 · function

```
URigVMPin::FPinOverrideValue::FPinOverrideValue(URigVMPin * InPin)
```

AST · строки 120–124

```
121 Инициализирует — : DefaultValue(InPin->GetDefaultValue()) , BoundVariablePath(InPin->GetBoundVariablePath())
123 Пустое тело функции.
```

<a id="sym-738751"></a>

## URigVMPin::FPinOverrideValue::FPinOverrideValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 126 · function

```
URigVMPin::FPinOverrideValue::FPinOverrideValue(URigVMPin * InPin,const TPair<FRigVMASTProxy,const TMap<FRigVMASTProxy,FPinOverrideValue> &> & InOverride)
```

AST · строки 126–130

```
127 Инициализирует — : DefaultValue(InPin->GetDefaultValue(InOverride)) , BoundVariablePath(InPin->GetBoundVariablePath())
129 Пустое тело функции.
```

<a id="sym-738752"></a>

## URigVMPin::SplitPinPathAtStart

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 143 · prototype

```
UE_API bool URigVMPin::SplitPinPathAtStart(const FString & InPinPath,FString & LeftMost,FString & Right)
```

[Разбор связанной реализации](symbols-0736.md#sym-735528)

Комментарий исходника

```
Splits a PinPath at the start, so for example "Node.Color.R" becomes "Node" and "Color.R"
```

<a id="sym-738753"></a>

## URigVMPin::SplitPinPathAtStart

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 144 · prototype

```
UE_API bool URigVMPin::SplitPinPathAtStart(FStringView InPinPath,FStringView & LeftMost,FStringView & Right)
```

[Разбор связанной реализации](symbols-0736.md#sym-735529)

<a id="sym-738754"></a>

## URigVMPin::SplitPinPathAtEnd

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 147 · prototype

```
UE_API bool URigVMPin::SplitPinPathAtEnd(const FString & InPinPath,FString & Left,FString & RightMost)
```

[Разбор связанной реализации](symbols-0736.md#sym-735530)

Комментарий исходника

```
Splits a PinPath at the start, so for example "Node.Color.R" becomes "Node.Color" and "R"
```

<a id="sym-738755"></a>

## URigVMPin::SplitPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 150 · prototype

```
UE_API bool URigVMPin::SplitPinPath(const FString & InPinPath,TArray<FString> & Parts)
```

[Разбор связанной реализации](symbols-0736.md#sym-735531)

Комментарий исходника

```
Splits a PinPath into all segments, so for example "Node.Color.R" becomes ["Node", "Color", "R"]
```

<a id="sym-738756"></a>

## URigVMPin::JoinPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 153 · prototype

```
UE_API FString URigVMPin::JoinPinPath(const FString & Left,const FString & Right)
```

[Разбор связанной реализации](symbols-0736.md#sym-735532)

Комментарий исходника

```
Joins a PinPath from to segments, so for example "Node.Color" and "R" becomes "Node.Color.R"
```

<a id="sym-738757"></a>

## URigVMPin::JoinPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 156 · prototype

```
UE_API FString URigVMPin::JoinPinPath(const TArray<FString> & InParts)
```

[Разбор связанной реализации](symbols-0736.md#sym-735533)

Комментарий исходника

```
Joins a PinPath from to segments, so for example ["Node", "Color", "R"] becomes "Node.Color.R"
```

<a id="sym-738758"></a>

## URigVMPin::SplitDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 159 · prototype

```
UE_API TArray<FString> URigVMPin::SplitDefaultValue(const FString & InDefaultValue)
```

[Разбор связанной реализации](symbols-0736.md#sym-735534)

Комментарий исходника

```
Splits the default value into name-value pairs
```

<a id="sym-738759"></a>

## URigVMPin::GetDefaultValueForArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 161 · prototype

```
UE_API FString URigVMPin::GetDefaultValueForArray(TConstArrayView<FString> InDefaultValues)
```

[Разбор связанной реализации](symbols-0736.md#sym-735535)

Комментарий исходника

```
Joins a collection of element DefaultValues into a default value for an array of those elements
```

<a id="sym-738760"></a>

## URigVMPin::URigVMPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 164 · prototype

```
UE_API URigVMPin::URigVMPin()
```

[Разбор связанной реализации](symbols-0736.md#sym-735536)

Комментарий исходника

```
Default constructor
```

<a id="sym-738761"></a>

## URigVMPin::NameEquals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 167 · prototype

```
UE_API bool URigVMPin::NameEquals(FStringView InName,bool bFollowCoreRedirectors=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735537)

Комментарий исходника

```
returns true if the name of this pin matches a given name
```

<a id="sym-738762"></a>

## URigVMPin::GetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 172 · prototype

```
UE_API FString URigVMPin::GetPinPath(bool bUseNodePath=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735538)

Комментарий исходника

```
Returns a . separated path containing all names of the pin and its owners,
this includes the node name, for example "Node.Color.R"
```

<a id="sym-738763"></a>

## URigVMPin::GetSubPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 177 · prototype

```
UE_API FString URigVMPin::GetSubPinPath(const URigVMPin * InParentPin,bool bIncludeParentPinName=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735539)

Комментарий исходника

```
Returns a . separated path containing all names of the pin and its owners
until we hit the provided parent pin.
```

<a id="sym-738764"></a>

## URigVMPin::GetCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 182 · prototype

```
UE_API FString URigVMPin::GetCategory() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735540)

Комментарий исходника

```
Returns the category on a pin. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-738765"></a>

## URigVMPin::GetIndexInCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 187 · prototype

```
UE_API int32 URigVMPin::GetIndexInCategory() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735541)

Комментарий исходника

```
Returns index within a category on a pin. The category is UI relevant only and used
to order pins in the user interface of the node as well as on the details panel.
```

<a id="sym-738766"></a>

## URigVMPin::GetSegmentPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 196 · prototype

```
UE_API FString URigVMPin::GetSegmentPath(bool bIncludeRootPin=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735542)

Комментарий исходника

```
Returns a . separated path containing all names of the pin within its main
memory owner / storage. This is typically used to create an offset pointer
within memory (FRigVMRegisterOffset).
So for example for a PinPath such as "Node.Transform.Translation.X" the
corresponding SegmentPath is "Translation.X", since the transform is the
storage / memory.
```

<a id="sym-738767"></a>

## URigVMPin::GetExposedPinChain

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 201 · prototype

```
UE_API void URigVMPin::GetExposedPinChain(TArray<const URigVMPin * > & OutExposedPins) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735543)

Комментарий исходника

```
Populates an array of pins which will be reduced to the same operand in the
VM. This includes Source-Target pins in different nodes, pins in collapse and
referenced function nodes, and their corresponding entry and return nodes.
```

<a id="sym-738768"></a>

## URigVMPin::GetDisplayName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 205 · prototype

```
UE_API FName URigVMPin::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735546)

Комментарий исходника

```
Returns the display label of the pin
```

<a id="sym-738769"></a>

## URigVMPin::GetDirection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 209 · prototype

```
UE_API ERigVMPinDirection URigVMPin::GetDirection() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735547)

Комментарий исходника

```
Returns the direction of the pin
```

<a id="sym-738770"></a>

## URigVMPin::IsExpanded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 213 · prototype

```
UE_API bool URigVMPin::IsExpanded() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735548)

Комментарий исходника

```
Returns true if the pin is currently expanded
```

<a id="sym-738771"></a>

## URigVMPin::IsDefinedAsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 217 · prototype

```
UE_API bool URigVMPin::IsDefinedAsConstant() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735549)

Комментарий исходника

```
Returns true if the pin is defined as a constant value / literal
```

<a id="sym-738772"></a>

## URigVMPin::IsDefinedAsInputVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 221 · prototype

```
UE_API bool URigVMPin::IsDefinedAsInputVariable() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735550)

Комментарий исходника

```
Returns true if the pin is defined as an input variable
```

<a id="sym-738773"></a>

## URigVMPin::GetInputVariableDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 224 · prototype

```
UE_API FRigVMGraphVariableDescription URigVMPin::GetInputVariableDescription() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735551)

Комментарий исходника

```
Returns the description of the input variable
```

<a id="sym-738774"></a>

## URigVMPin::RequiresWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 228 · prototype

```
UE_API bool URigVMPin::RequiresWatch(const bool bCheckExposedPinChain=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735552)

Комментарий исходника

```
Returns true if the pin should be watched
```

<a id="sym-738775"></a>

## URigVMPin::IsEnum

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 232 · prototype

```
UE_API bool URigVMPin::IsEnum() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735553)

Комментарий исходника

```
Returns true if the data type of the Pin is a enum
```

<a id="sym-738776"></a>

## URigVMPin::IsStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 236 · prototype

```
UE_API bool URigVMPin::IsStruct() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735554)

Комментарий исходника

```
Returns true if the data type of the Pin is a struct
```

<a id="sym-738777"></a>

## URigVMPin::IsStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 240 · prototype

```
UE_API bool URigVMPin::IsStructMember() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735555)

Комментарий исходника

```
Returns true if the Pin is a SubPin within a struct
```

<a id="sym-738778"></a>

## URigVMPin::IsUObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 244 · prototype

```
UE_API bool URigVMPin::IsUObject() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735556)

Комментарий исходника

```
Returns true if the data type of the Pin is a uobject
```

<a id="sym-738779"></a>

## URigVMPin::IsInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 248 · prototype

```
UE_API bool URigVMPin::IsInterface() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735557)

Комментарий исходника

```
Returns true if the data type of the Pin is a interface
```

<a id="sym-738780"></a>

## URigVMPin::IsArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 252 · prototype

```
UE_API bool URigVMPin::IsArray() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735558)

Комментарий исходника

```
Returns true if the data type of the Pin is an array
```

<a id="sym-738781"></a>

## URigVMPin::IsArrayElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 256 · prototype

```
UE_API bool URigVMPin::IsArrayElement() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735559)

Комментарий исходника

```
Returns true if the Pin is a SubPin within an array
```

<a id="sym-738782"></a>

## URigVMPin::IsDynamicArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 260 · prototype

```
UE_API bool URigVMPin::IsDynamicArray() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735560)

Комментарий исходника

```
Returns true if this pin represents a dynamic array
```

<a id="sym-738783"></a>

## URigVMPin::IsReferenceCountedContainer

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 264 · function

```
bool URigVMPin::IsReferenceCountedContainer() const
```

Возвращает результат IsDynamicArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает IsDynamicArray()
```

<a id="sym-738784"></a>

## URigVMPin::IsLazy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 268 · prototype

```
UE_API bool URigVMPin::IsLazy() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735561)

Комментарий исходника

```
Returns true if this pin's value may be executed lazily
```

<a id="sym-738785"></a>

## URigVMPin::GetPinIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 272 · prototype

```
UE_API int32 URigVMPin::GetPinIndex() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735562)

Комментарий исходника

```
Returns the index of the Pin within the node / parent Pin
```

<a id="sym-738786"></a>

## URigVMPin::GetAbsolutePinIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 276 · prototype

```
UE_API int32 URigVMPin::GetAbsolutePinIndex() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735563)

Комментарий исходника

```
Returns the absolute index of the Pin within the node / parent Pin
```

<a id="sym-738787"></a>

## URigVMPin::GetArraySize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 280 · prototype

```
UE_API int32 URigVMPin::GetArraySize() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735567)

Комментарий исходника

```
Returns the number of elements within an array Pin
```

<a id="sym-738788"></a>

## URigVMPin::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 284 · prototype

```
UE_API FString URigVMPin::GetCPPType() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735568)

Комментарий исходника

```
Returns the C++ data type of the pin
```

<a id="sym-738789"></a>

## URigVMPin::GetArrayElementCppType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 288 · prototype

```
UE_API FString URigVMPin::GetArrayElementCppType() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735569)

Комментарий исходника

```
Returns the C++ data type of an element of the Pin array
```

<a id="sym-738790"></a>

## URigVMPin::GetTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 291 · prototype

```
UE_API FRigVMTemplateArgumentType URigVMPin::GetTemplateArgumentType() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735570)

Комментарий исходника

```
Returns the argument type this pin would represent within a template
```

<a id="sym-738791"></a>

## URigVMPin::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 294 · prototype

```
UE_API TRigVMTypeIndex URigVMPin::GetTypeIndex() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735571)

Комментарий исходника

```
Returns the argument type index this pin would represent within a template
```

<a id="sym-738792"></a>

## URigVMPin::IsStringType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 298 · prototype

```
UE_API bool URigVMPin::IsStringType() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735572)

Комментарий исходника

```
Returns true if the C++ data type is FString or FName
```

<a id="sym-738793"></a>

## URigVMPin::IsExecuteContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 302 · prototype

```
UE_API bool URigVMPin::IsExecuteContext() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735573)

Комментарий исходника

```
Returns true if the C++ data type is an execute context
```

<a id="sym-738794"></a>

## URigVMPin::IsWildCard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 306 · prototype

```
UE_API bool URigVMPin::IsWildCard() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735574)

Комментарий исходника

```
Returns true if the C++ data type is unknown
```

<a id="sym-738795"></a>

## URigVMPin::ContainsWildCardSubPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 310 · prototype

```
UE_API bool URigVMPin::ContainsWildCardSubPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735575)

Комментарий исходника

```
Returns true if any of the subpins is a wildcard
```

<a id="sym-738796"></a>

## URigVMPin::IsFixedSizeArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 314 · prototype

```
UE_API bool URigVMPin::IsFixedSizeArray() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735576)

Комментарий исходника

```
Returns true if this pin is an array that should be displayed as elements only
```

<a id="sym-738797"></a>

## URigVMPin::ShouldOnlyShowSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 318 · prototype

```
UE_API bool URigVMPin::ShouldOnlyShowSubPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735577)

Комментарий исходника

```
Returns true if this pin is an array that should be displayed as elements only
```

<a id="sym-738798"></a>

## URigVMPin::ShouldHideSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 322 · prototype

```
UE_API bool URigVMPin::ShouldHideSubPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735578)

Комментарий исходника

```
Returns true if this pin's subpins should be hidden in the UI
```

<a id="sym-738799"></a>

## URigVMPin::GetOriginalDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 325 · prototype

```
UE_API FString URigVMPin::GetOriginalDefaultValue() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735579)

<a id="sym-738800"></a>

## URigVMPin::HasOriginalDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 328 · prototype

```
UE_API bool URigVMPin::HasOriginalDefaultValue() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735580)

<a id="sym-738801"></a>

## URigVMPin::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 336 · prototype

```
UE_API FString URigVMPin::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735581)

Комментарий исходника

```
Returns the default value of the Pin as a string.
Note that this value is computed based on the Pin's
SubPins - so for example for a FVector typed Pin
the default value is actually composed out of the
default values of the X, Y and Z SubPins.
```

<a id="sym-738802"></a>

## URigVMPin::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 339 · prototype

```
UE_API FString URigVMPin::GetDefaultValue(const FPinOverride & InOverride,bool bAdaptValueForPinType=true) const
```

Комментарий исходника

```
Returns the default value with an additional override ma
```

<a id="sym-738803"></a>

## URigVMPin::GetDefaultValueObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 342 · prototype

```
UE_API UObject * URigVMPin::GetDefaultValueObject() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735583)

Комментарий исходника

```
Returns the default value object if this pin represents a UObject
```

<a id="sym-738804"></a>

## URigVMPin::GetDefaultValueStoredByUserInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 345 · prototype

```
UE_API FString URigVMPin::GetDefaultValueStoredByUserInterface() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735584)

Комментарий исходника

```
Returns the default value as stored by the user.
```

<a id="sym-738805"></a>

## URigVMPin::IsValidDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 349 · prototype

```
UE_API bool URigVMPin::IsValidDefaultValue(const FString & InDefaultValue) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735586)

Комментарий исходника

```
Returns true if the default value provided is valid
```

<a id="sym-738806"></a>

## URigVMPin::HasUserProvidedDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 354 · prototype

```
UE_API bool URigVMPin::HasUserProvidedDefaultValue() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735587)

Комментарий исходника

```
Returns true if the default value was ever changed by the user
```

<a id="sym-738807"></a>

## URigVMPin::HasDefaultValueOverride

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 358 · prototype

```
UE_API bool URigVMPin::HasDefaultValueOverride() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735588)

Комментарий исходника

```
Returns true if the default value was ever changed by the user
```

<a id="sym-738808"></a>

## URigVMPin::GetDefaultValueType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 362 · function

```
ERigVMPinDefaultValueType URigVMPin::GetDefaultValueType() const
```

AST · строки 362–362

```
362 Возвращает DefaultValueType
```

<a id="sym-738809"></a>

## URigVMPin::CanProvideDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 366 · prototype

```
UE_API bool URigVMPin::CanProvideDefaultValue() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735589)

Комментарий исходника

```
Returns true if the pin can / may provide a default value
```

<a id="sym-738810"></a>

## URigVMPin::ClampDefaultValueFromMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 369 · prototype

```
UE_API FString URigVMPin::ClampDefaultValueFromMetaData(const FString & InDefaultValue) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735590)

Комментарий исходника

```
Returns the default value clamped with the limit meta values defined by the UPROPERTY in URigVMUnitNodes
```

<a id="sym-738811"></a>

## URigVMPin::GetMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 373 · prototype

```
UE_API FString URigVMPin::GetMetaData(FName InKey) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735592)

Комментарий исходника

```
Returns the keyed metadata associated with this pin, if any
```

<a id="sym-738812"></a>

## URigVMPin::HasMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 377 · prototype

```
UE_API bool URigVMPin::HasMetaData(FName InKey) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735593)

Комментарий исходника

```
Returns whether the keyed metadata associated with this pin exists (can be empty)
```

<a id="sym-738813"></a>

## URigVMPin::GetCustomWidgetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 382 · prototype

```
UE_API FName URigVMPin::GetCustomWidgetName() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735591)

Комментарий исходника

```
Returns the name of a custom widget to be used
for editing the Pin.
```

<a id="sym-738814"></a>

## URigVMPin::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 386 · prototype

```
UE_API FText URigVMPin::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735594)

Комментарий исходника

```
Returns the tooltip of this pin
```

<a id="sym-738815"></a>

## URigVMPin::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 391 · prototype

```
UE_API UObject * URigVMPin::GetCPPTypeObject() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735617)

Комментарий исходника

```
Returns the struct of the data type of the Pin,
or nullptr otherwise.
```

<a id="sym-738816"></a>

## URigVMPin::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 396 · prototype

```
UE_API UScriptStruct * URigVMPin::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735618)

Комментарий исходника

```
Returns the struct of the data type of the Pin,
or nullptr otherwise.
```

<a id="sym-738817"></a>

## URigVMPin::GetParentScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 400 · prototype

```
UE_API UScriptStruct * URigVMPin::GetParentScriptStruct(const URigVMUnitNode * FallbackNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735619)

Комментарий исходника

```
Returns the parent struct of the data type of the Pin
```

<a id="sym-738818"></a>

## URigVMPin::GetEnum

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 405 · prototype

```
UE_API UEnum * URigVMPin::GetEnum() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735620)

Комментарий исходника

```
Returns the enum of the data type of the Pin,
or nullptr otherwise.
```

<a id="sym-738819"></a>

## URigVMPin::GetParentPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 410 · prototype

```
UE_API URigVMPin * URigVMPin::GetParentPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735621)

Комментарий исходника

```
Returns the parent Pin - or nullptr if the Pin
is nested directly below a node.
```

<a id="sym-738820"></a>

## URigVMPin::GetRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 416 · prototype

```
UE_API URigVMPin * URigVMPin::GetRootPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735622)

Комментарий исходника

```
Returns the top-most parent Pin, so for example
for "Node.Transform.Translation.X" this returns
the Pin for "Node.Transform".
```

<a id="sym-738821"></a>

## URigVMPin::IsRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 420 · prototype

```
UE_API bool URigVMPin::IsRootPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735623)

Комментарий исходника

```
Returns true if this pin is a root pin
```

<a id="sym-738822"></a>

## URigVMPin::GetPinForLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 426 · prototype

```
UE_API URigVMPin * URigVMPin::GetPinForLink() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735624)

Комментарий исходника

```
Returns the pin to be used for a link.
This might differ from this actual pin, since
the pin might contain injected nodes.
```

<a id="sym-738823"></a>

## URigVMPin::FindLinkForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 432 · prototype

```
UE_API URigVMLink * URigVMPin::FindLinkForPin(const URigVMPin * InOtherPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735625)

Комментарий исходника

```
Returns the link that represents the connection
between this pin and InOtherPin. nullptr is returned
if the pins are not connected.
```

<a id="sym-738824"></a>

## URigVMPin::GetOriginalPinFromInjectedNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 438 · prototype

```
UE_API URigVMPin * URigVMPin::GetOriginalPinFromInjectedNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735626)

Комментарий исходника

```
Returns the original pin for a pin on an injected
node. This can be used to determine where a link
should go in the user interface
```

<a id="sym-738825"></a>

## URigVMPin::GetSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 442 · prototype

```
UE_API const TArray<URigVMPin * > & URigVMPin::GetSubPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735627)

Комментарий исходника

```
Returns all of the SubPins of this one.
```

<a id="sym-738826"></a>

## URigVMPin::GetAllSubPinsRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 446 · prototype

```
UE_API TArray<URigVMPin * > URigVMPin::GetAllSubPinsRecursively() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735628)

Комментарий исходника

```
Returns all of the SubPins of this one including sub-sub-pins
```

<a id="sym-738827"></a>

## URigVMPin::FindSubPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 450 · prototype

```
UE_API URigVMPin * URigVMPin::FindSubPin(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735630)

Комментарий исходника

```
Returns a SubPin given a name / path or nullptr.
```

<a id="sym-738828"></a>

## URigVMPin::FindSubPinView

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 451 · prototype

```
UE_API URigVMPin * URigVMPin::FindSubPinView(FStringView InPinPath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735629)

<a id="sym-738829"></a>

## URigVMPin::IsLinkedTo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 455 · prototype

```
UE_API bool URigVMPin::IsLinkedTo(const URigVMPin * InPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735631)

Комментарий исходника

```
Returns true if this Pin is linked to another Pin
```

<a id="sym-738830"></a>

## URigVMPin::IsLinked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 458 · prototype

```
UE_API bool URigVMPin::IsLinked(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735632)

Комментарий исходника

```
Returns true if the pin has any link
```

<a id="sym-738831"></a>

## URigVMPin::GetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 462 · prototype

```
UE_API const TArray<URigVMLink * > & URigVMPin::GetLinks() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735633)

Комментарий исходника

```
Returns all of the links linked to this Pin.
```

<a id="sym-738832"></a>

## URigVMPin::GetLinkedSourcePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 467 · prototype

```
UE_API TArray<URigVMPin * > URigVMPin::GetLinkedSourcePins(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735634)

Комментарий исходника

```
Returns all of the linked source Pins,
using this Pin as the target.
```

<a id="sym-738833"></a>

## URigVMPin::GetLinkedTargetPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 472 · prototype

```
UE_API TArray<URigVMPin * > URigVMPin::GetLinkedTargetPins(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735635)

Комментарий исходника

```
Returns all of the linked target Pins,
using this Pin as the source.
```

<a id="sym-738834"></a>

## URigVMPin::GetSourceLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 477 · prototype

```
UE_API TArray<URigVMLink * > URigVMPin::GetSourceLinks(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735636)

Комментарий исходника

```
Returns all of the source pins
using this Pin as the target.
```

<a id="sym-738835"></a>

## URigVMPin::GetTargetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 482 · prototype

```
UE_API TArray<URigVMLink * > URigVMPin::GetTargetLinks(bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735637)

Комментарий исходника

```
Returns all of the target links,
using this Pin as the source.
```

<a id="sym-738836"></a>

## URigVMPin::GetNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 486 · prototype

```
UE_API URigVMNode * URigVMPin::GetNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735638)

Комментарий исходника

```
Returns the node of this Pin.
```

<a id="sym-738837"></a>

## URigVMPin::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 490 · prototype

```
UE_API URigVMGraph * URigVMPin::GetGraph() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735639)

Комментарий исходника

```
Returns the graph of this Pin.
```

<a id="sym-738838"></a>

## URigVMPin::CanLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 494 · prototype

```
UE_API bool URigVMPin::CanLink(const URigVMPin * InSourcePin,const URigVMPin * InTargetPin,FString * OutFailureReason,const FRigVMByteCode * InByteCode,ERigVMPinDirection InUserLinkDirection=ERigVMPinDirection::IO,bool bInAllowWildcard=false,bool bEnableTypeCasting=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735640)

Комментарий исходника

```
Returns true is the two provided source and target Pins
can be linked to one another.
```

<a id="sym-738839"></a>

## URigVMPin::HasInjectedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 497 · function

```
bool URigVMPin::HasInjectedNodes() const
```

AST · строки 497–497

```
497 Возвращает InjectionInfos.Num() > 0
```

<a id="sym-738840"></a>

## URigVMPin::HasInjectedUnitNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 500 · prototype

```
UE_API bool URigVMPin::HasInjectedUnitNodes() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735642)

Комментарий исходника

```
Returns true if this pin has injected nodes
```

<a id="sym-738841"></a>

## URigVMPin::GetInjectedNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 503 · function

```
const TArray<URigVMInjectionInfo * > URigVMPin::GetInjectedNodes() const
```

AST · строки 503–503

```
503 Возвращает InjectionInfos
```

<a id="sym-738842"></a>

## URigVMPin::GetBoundVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 505 · prototype

```
UE_API URigVMVariableNode * URigVMPin::GetBoundVariableNode() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735595)

<a id="sym-738843"></a>

## URigVMPin::GetBoundVariablePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 508 · prototype

```
UE_API const FString URigVMPin::GetBoundVariablePath() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735596)

Комментарий исходника

```
Returns the variable bound to this pin (or NAME_None)
```

<a id="sym-738844"></a>

## URigVMPin::GetBoundVariablePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 511 · prototype

```
UE_API const FString URigVMPin::GetBoundVariablePath(const FPinOverride & InOverride) const
```

Комментарий исходника

```
Returns the variable bound to this pin (or NAME_None)
```

<a id="sym-738845"></a>

## URigVMPin::GetBoundVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 514 · prototype

```
UE_API FString URigVMPin::GetBoundVariableName() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735598)

Комментарий исходника

```
Returns the variable bound to this pin (or NAME_None)
```

<a id="sym-738846"></a>

## URigVMPin::IsBoundToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 517 · prototype

```
UE_API bool URigVMPin::IsBoundToVariable() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735599)

Комментарий исходника

```
Returns true if this pin is bound to a variable
```

<a id="sym-738847"></a>

## URigVMPin::IsBoundToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 520 · prototype

```
UE_API bool URigVMPin::IsBoundToVariable(const FPinOverride & InOverride) const
```

Комментарий исходника

```
Returns true if this pin is bound to a variable
```

<a id="sym-738848"></a>

## URigVMPin::IsBoundToExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 523 · prototype

```
UE_API bool URigVMPin::IsBoundToExternalVariable() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735601)

Комментарий исходника

```
Returns true if this pin is bound to an external variable
```

<a id="sym-738849"></a>

## URigVMPin::IsBoundToLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 526 · prototype

```
UE_API bool URigVMPin::IsBoundToLocalVariable() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735602)

Комментарий исходника

```
Returns true if this pin is bound to a local variable
```

<a id="sym-738850"></a>

## URigVMPin::IsBoundToInputArgument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 529 · prototype

```
UE_API bool URigVMPin::IsBoundToInputArgument() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735603)

Комментарий исходника

```
Returns true if this pin is bound to an input argument
```

<a id="sym-738851"></a>

## URigVMPin::CanBeBoundToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 532 · prototype

```
UE_API bool URigVMPin::CanBeBoundToVariable(const FRigVMExternalVariable & InExternalVariable,const FString & InSegmentPath=FString ()) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735604)

Комментарий исходника

```
Returns true if the pin can be bound to a given variable
```

<a id="sym-738852"></a>

## URigVMPin::ShowInDetailsPanelOnly

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 535 · prototype

```
UE_API bool URigVMPin::ShowInDetailsPanelOnly() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735605)

Комментарий исходника

```
Returns true if the pin should not show up on a node, but in the details panel
```

<a id="sym-738853"></a>

## URigVMPin::ToExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 538 · prototype

```
UE_API FRigVMExternalVariable URigVMPin::ToExternalVariable() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735606)

Комментарий исходника

```
Returns an external variable matching this pin's type
```

<a id="sym-738854"></a>

## URigVMPin::IsOrphanPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 541 · prototype

```
UE_API bool URigVMPin::IsOrphanPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735607)

Комментарий исходника

```
Returns true if the pin has been orphaned
```

<a id="sym-738855"></a>

## URigVMPin::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 543 · prototype

```
UE_API uint32 URigVMPin::GetStructureHash() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735608)

<a id="sym-738856"></a>

## URigVMPin::IsTraitPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 547 · prototype

```
UE_API bool URigVMPin::IsTraitPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735609)

Комментарий исходника

```
Returns true if this pin represents a trait
```

<a id="sym-738857"></a>

## URigVMPin::IsProgrammaticPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 550 · prototype

```
UE_API bool URigVMPin::IsProgrammaticPin() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735610)

Комментарий исходника

```
Returns true if this pin represents a trait's programmatic pin
```

<a id="sym-738858"></a>

## URigVMPin::GetProgrammaticSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 553 · prototype

```
UE_API TArray<URigVMPin * > URigVMPin::GetProgrammaticSubPins() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735611)

Комментарий исходника

```
Get all the sub-pins that are programmatic
```

<a id="sym-738859"></a>

## URigVMPin::GetTraitInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 556 · prototype

```
UE_API TSharedPtr<FStructOnScope> URigVMPin::GetTraitInstance(bool bUseDefaultValueFromPin=true) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735612)

Комментарий исходника

```
Returns the trait backing up this pin
```

<a id="sym-738860"></a>

## URigVMPin::GetTraitScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 559 · prototype

```
UE_API UScriptStruct * URigVMPin::GetTraitScriptStruct() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735613)

Комментарий исходника

```
Returns the struct of the trait backing up this pin
```

<a id="sym-738861"></a>

## URigVMPin::GetNodeCachedValueVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 561 · prototype

```
UE_API const uint32 & URigVMPin::GetNodeCachedValueVersion() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735614)

<a id="sym-738862"></a>

## URigVMPin::GetCachedValueVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 562 · prototype

```
UE_API const uint32 & URigVMPin::GetCachedValueVersion() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735615)

<a id="sym-738863"></a>

## URigVMPin::UpdateTypeInformationIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 566 · prototype

```
UE_API void URigVMPin::UpdateTypeInformationIfRequired() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735616)

<a id="sym-738864"></a>

## URigVMPin::SetNameFromIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 567 · prototype

```
UE_API void URigVMPin::SetNameFromIndex()
```

[Разбор связанной реализации](symbols-0736.md#sym-735564)

<a id="sym-738865"></a>

## URigVMPin::SetDisplayName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 568 · prototype

```
UE_API void URigVMPin::SetDisplayName(const FName & InDisplayName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735565)

<a id="sym-738866"></a>

## URigVMPin::IncrementVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 569 · prototype

```
UE_API void URigVMPin::IncrementVersion(bool bAffectParentPin=true,bool bAffectSubPins=true)
```

[Разбор связанной реализации](symbols-0736.md#sym-735566)

<a id="sym-738867"></a>

## URigVMPin::GetExposedPinChainImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 571 · prototype

```
UE_API void URigVMPin::GetExposedPinChainImpl(TArray<const URigVMPin * > & OutExposedPins,TArray<const URigVMPin * > & VisitedPins) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735544)

<a id="sym-738868"></a>

## URigVMPin::ClearPinPathCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 573 · prototype

```
UE_API void URigVMPin::ClearPinPathCache() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735545)

<a id="sym-738869"></a>

## FRigVMPinDefaultValueImportErrorContext::FRigVMPinDefaultValueImportErrorContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 688 · function

```
FRigVMPinDefaultValueImportErrorContext::FRigVMPinDefaultValueImportErrorContext(ELogVerbosity::Type InMaxVerbosity=ELogVerbosity::Warning)
```

AST · строки 688–693

```
689 Инициализирует — : FOutputDevice() , NumErrors(0) , MaxVerbosity(InMaxVerbosity)
692 Пустое тело функции.
```

<a id="sym-738870"></a>

## FRigVMPinDefaultValueImportErrorContext::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 695 · function

```
void FRigVMPinDefaultValueImportErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 695–701

```
697 Если (Verbosity <= MaxVerbosity)
699   Операция — NumErrors++
```

<a id="sym-738871"></a>

## FRigVMPinDefaultValueImportErrorContext::GetMaxVerbosity

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMPin.h, строка 703 · function

```
ELogVerbosity::Type FRigVMPinDefaultValueImportErrorContext::GetMaxVerbosity() const
```

AST · строки 703–703

```
703 Возвращает MaxVerbosity
```

<a id="sym-738872"></a>

## URigVMSchema::URigVMSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 41 · prototype

```
UE_API URigVMSchema::URigVMSchema()
```

[Разбор связанной реализации](symbols-0736.md#sym-735643)

Комментарий исходника

```
Default constructor
```

<a id="sym-738873"></a>

## URigVMSchema::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 44 · function

```
UScriptStruct * URigVMSchema::GetExecuteContextStruct() const
```

AST · строки 44–44

```
44 Возвращает ExecuteContextStruct
```

<a id="sym-738874"></a>

## URigVMSchema::GetEdGraphSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 47 · prototype

```
UE_API UClass * URigVMSchema::GetEdGraphSchemaClass() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735645)

Комментарий исходника

```
Returns the corresponding Ed Graph Schema class
```

<a id="sym-738875"></a>

## URigVMSchema::GetRuntimeAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 50 · prototype

```
UE_API UClass * URigVMSchema::GetRuntimeAssetClass() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735646)

Комментарий исходника

```
Returns the corresponding runtime asset class to use for this schema
```

<a id="sym-738876"></a>

## URigVMSchema::GetEditorAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 53 · prototype

```
UE_API UClass * URigVMSchema::GetEditorAssetClass() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735647)

Комментарий исходника

```
Returns the corresponding editor asset class to use for this schema
```

<a id="sym-738877"></a>

## URigVMSchema::SupportsType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 56 · prototype

```
UE_API bool URigVMSchema::SupportsType(URigVMController * InController,TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735648)

Комментарий исходника

```
Returns true if a graph supports a given type
```

<a id="sym-738878"></a>

## URigVMSchema::SupportsType_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 57 · prototype

```
UE_API bool URigVMSchema::SupportsType_NoLock(URigVMController * InController,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735649)

<a id="sym-738879"></a>

## URigVMSchema::SupportsUnitFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 60 · prototype

```
UE_API bool URigVMSchema::SupportsUnitFunction(URigVMController * InController,const FRigVMFunction * InUnitFunction) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735650)

Комментарий исходника

```
Returns true if a graph supports a given unit function
```

<a id="sym-738880"></a>

## URigVMSchema::SupportsUnitFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 61 · prototype

```
UE_API bool URigVMSchema::SupportsUnitFunction_NoLock(URigVMController * InController,const FRigVMFunction * InUnitFunction,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735651)

<a id="sym-738881"></a>

## URigVMSchema::SupportsDispatchFactory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 64 · prototype

```
UE_API bool URigVMSchema::SupportsDispatchFactory(URigVMController * InController,const FRigVMDispatchFactory * InDispatchFactory) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735652)

Комментарий исходника

```
Returns true if a graph supports a given dispatch factory
```

<a id="sym-738882"></a>

## URigVMSchema::SupportsDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 65 · prototype

```
UE_API bool URigVMSchema::SupportsDispatchFactory_NoLock(URigVMController * InController,const FRigVMDispatchFactory * InDispatchFactory,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735653)

<a id="sym-738883"></a>

## URigVMSchema::SupportsTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 68 · prototype

```
UE_API bool URigVMSchema::SupportsTemplate(URigVMController * InController,const FRigVMTemplate * InTemplate) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735654)

Комментарий исходника

```
Returns true if a graph supports a given template
```

<a id="sym-738884"></a>

## URigVMSchema::SupportsTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 69 · prototype

```
UE_API bool URigVMSchema::SupportsTemplate_NoLock(URigVMController * InController,const FRigVMTemplate * InTemplate,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735655)

<a id="sym-738885"></a>

## URigVMSchema::SupportsGraphFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 72 · prototype

```
UE_API bool URigVMSchema::SupportsGraphFunction(URigVMController * InController,const FRigVMGraphFunctionHeader * InGraphFunction) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735656)

Комментарий исходника

```
Returns true if a graph supports a given graph based function
```

<a id="sym-738886"></a>

## URigVMSchema::SupportsGraphFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 73 · prototype

```
UE_API bool URigVMSchema::SupportsGraphFunction_NoLock(URigVMController * InController,const FRigVMGraphFunctionHeader * InGraphFunction,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735657)

<a id="sym-738887"></a>

## URigVMSchema::SupportsExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 76 · prototype

```
UE_API bool URigVMSchema::SupportsExternalVariable(URigVMController * InController,const FRigVMExternalVariable * InExternalVariable) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735658)

Комментарий исходника

```
Returns true if a graph supports a given external variable
```

<a id="sym-738888"></a>

## URigVMSchema::SupportsExternalVariable_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 77 · prototype

```
UE_API bool URigVMSchema::SupportsExternalVariable_NoLock(URigVMController * InController,const FRigVMExternalVariable * InExternalVariable,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735659)

<a id="sym-738889"></a>

## URigVMSchema::SupportsNodeLayouts

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 80 · prototype

```
UE_API bool URigVMSchema::SupportsNodeLayouts(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735660)

Комментарий исходника

```
Returns true if a graph supports pin categories / node layouts
```

<a id="sym-738890"></a>

## URigVMSchema::ShouldUnfoldStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 83 · prototype

```
UE_API bool URigVMSchema::ShouldUnfoldStruct(URigVMController * InController,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735661)

Комментарий исходника

```
Returns true if the pin for a given struct should be unfolded into subpins for a graph
```

<a id="sym-738891"></a>

## URigVMSchema::IsValidNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 86 · prototype

```
UE_API bool URigVMSchema::IsValidNodeName(const URigVMGraph * InGraph,const FName & InNodeName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735662)

Комментарий исходника

```
Returns true if a node name is valid for a given graph
```

<a id="sym-738892"></a>

## URigVMSchema::CanAddNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 89 · prototype

```
UE_API bool URigVMSchema::CanAddNode(URigVMController * InController,const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735663)

Комментарий исходника

```
Returns true if a given node can be added the graph
```

<a id="sym-738893"></a>

## URigVMSchema::CanRemoveNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 92 · prototype

```
UE_API bool URigVMSchema::CanRemoveNode(URigVMController * InController,const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735664)

Комментарий исходника

```
Returns true if a given node can be removed from the graph
```

<a id="sym-738894"></a>

## URigVMSchema::CanRenameNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 95 · prototype

```
UE_API bool URigVMSchema::CanRenameNode(URigVMController * InController,const URigVMNode * InNode,const FName & InNewNodeName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735665)

Комментарий исходника

```
Returns true if a given node can be added the graph
```

<a id="sym-738895"></a>

## URigVMSchema::CanMoveNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 98 · prototype

```
UE_API bool URigVMSchema::CanMoveNode(URigVMController * InController,const URigVMNode * InNode,const FVector2D & InNewPosition=FVector2D::ZeroVector) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735666)

Комментарий исходника

```
Returns true if a node can moved to a new position
```

<a id="sym-738896"></a>

## URigVMSchema::CanResizeNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 101 · prototype

```
UE_API bool URigVMSchema::CanResizeNode(URigVMController * InController,const URigVMNode * InNode,const FVector2D & InNewSize={100, 100}) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735667)

Комментарий исходника

```
Returns true if a node can resized to a new size
```

<a id="sym-738897"></a>

## URigVMSchema::CanSetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 104 · prototype

```
UE_API bool URigVMSchema::CanSetNodeTitle(URigVMController * InController,const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735668)

Комментарий исходника

```
Returns true if a node supports setting a node title
```

<a id="sym-738898"></a>

## URigVMSchema::CanRecolorNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 107 · prototype

```
UE_API bool URigVMSchema::CanRecolorNode(URigVMController * InController,const URigVMNode * InNode,const FLinearColor & InNewColor=FLinearColor::White) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735669)

Комментарий исходника

```
Returns true if a node can recolored to a new color
```

<a id="sym-738899"></a>

## URigVMSchema::CanAddLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 110 · prototype

```
UE_API bool URigVMSchema::CanAddLink(URigVMController * InController,const URigVMPin * InSourcePin,const URigVMPin * InTargetPin,const FRigVMByteCode * InByteCode,ERigVMPinDirection InUserLinkDirection=ERigVMPinDirection::IO,bool bInAllowWildcard=false,bool bEnableTypeCasting=true,FString * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735670)

Комментарий исходника

```
Returns true if a link can be added between two pins
```

<a id="sym-738900"></a>

## URigVMSchema::CanBreakLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 113 · prototype

```
UE_API bool URigVMSchema::CanBreakLink(URigVMController * InController,const URigVMPin * InSourcePin,const URigVMPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735671)

Комментарий исходника

```
Returns true if a link exists between two pins and can be broken / removed
```

<a id="sym-738901"></a>

## URigVMSchema::CanCollapseNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 116 · prototype

```
UE_API bool URigVMSchema::CanCollapseNodes(URigVMController * InController,const TArrayView<URigVMNode * const> & InNodesToCollapse) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735672)

Комментарий исходника

```
Returns true if a set of nodes can be collapsed
```

<a id="sym-738902"></a>

## URigVMSchema::CanExpandNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 119 · prototype

```
UE_API bool URigVMSchema::CanExpandNode(URigVMController * InController,const URigVMNode * InNodeToExpand) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735673)

Комментарий исходника

```
Returns true if a node can be expanded within a graph
```

<a id="sym-738903"></a>

## URigVMSchema::CanUnfoldPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 122 · prototype

```
UE_API bool URigVMSchema::CanUnfoldPin(URigVMController * InController,const URigVMPin * InPinToUnfold) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735674)

Комментарий исходника

```
Returns true if a pin should be unfolded (represented by its subpins)
```

<a id="sym-738904"></a>

## URigVMSchema::CanBindVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 125 · prototype

```
UE_API bool URigVMSchema::CanBindVariable(URigVMController * InController,const URigVMPin * InPinToBind,const FRigVMExternalVariable * InVariableToBind,const FString & InNewBoundVariablePath) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735675)

Комментарий исходника

```
Returns true if a variable can be bound to a pin
```

<a id="sym-738905"></a>

## URigVMSchema::CanUnbindVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 128 · prototype

```
UE_API bool URigVMSchema::CanUnbindVariable(URigVMController * InController,const URigVMPin * InBoundPin) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735676)

Комментарий исходника

```
Returns true if a variable can be unbound from a pin
```

<a id="sym-738906"></a>

## URigVMSchema::CanAddFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 131 · prototype

```
UE_API bool URigVMSchema::CanAddFunction(URigVMController * InController,const URigVMNode * InFunctionNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735677)

Комментарий исходника

```
Returns true if functions definitions (not refs) can be added to the graph
```

<a id="sym-738907"></a>

## URigVMSchema::CanRemoveFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 134 · prototype

```
UE_API bool URigVMSchema::CanRemoveFunction(URigVMController * InController,const URigVMNode * InFunctionNode) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735678)

Комментарий исходника

```
Returns true if a function can be removed
```

<a id="sym-738908"></a>

## URigVMSchema::GetMaxNameLength

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 136 · function

```
int32 URigVMSchema::GetMaxNameLength()
```

AST · строки 136–136

```
136 Возвращает 100
```

<a id="sym-738909"></a>

## URigVMSchema::GetSanitizedName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 137 · prototype

```
UE_API FString URigVMSchema::GetSanitizedName(const FString & InName,bool bAllowPeriod,bool bAllowSpace) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735679)

<a id="sym-738910"></a>

## URigVMSchema::GetSanitizedGraphName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 138 · prototype

```
UE_API FString URigVMSchema::GetSanitizedGraphName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735680)

<a id="sym-738911"></a>

## URigVMSchema::GetSanitizedNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 139 · prototype

```
UE_API FString URigVMSchema::GetSanitizedNodeName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735681)

<a id="sym-738912"></a>

## URigVMSchema::GetSanitizedVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 140 · prototype

```
UE_API FString URigVMSchema::GetSanitizedVariableName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735682)

<a id="sym-738913"></a>

## URigVMSchema::GetSanitizedPinName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 141 · prototype

```
UE_API FString URigVMSchema::GetSanitizedPinName(const FString & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735683)

<a id="sym-738914"></a>

## URigVMSchema::GetSanitizedPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 142 · prototype

```
UE_API FString URigVMSchema::GetSanitizedPinPath(const FString & InName) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735684)

<a id="sym-738915"></a>

## URigVMSchema::GetGraphOuterName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 143 · prototype

```
UE_API FString URigVMSchema::GetGraphOuterName(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735685)

<a id="sym-738916"></a>

## URigVMSchema::GetValidNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 144 · prototype

```
UE_API FString URigVMSchema::GetValidNodeName(const URigVMGraph * InGraph,const FString & InPrefix) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735686)

<a id="sym-738917"></a>

## URigVMSchema::SanitizeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 145 · prototype

```
UE_API void URigVMSchema::SanitizeName(FString & InOutName,bool bAllowPeriod,bool bAllowSpace)
```

[Разбор связанной реализации](symbols-0736.md#sym-735688)

<a id="sym-738918"></a>

## URigVMSchema::GetUniqueName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 148 · prototype

```
UE_API FName URigVMSchema::GetUniqueName(const FName & InName,TFunction<bool (const FName &)> IsNameAvailablePredicate,bool bAllowPeriod,bool bAllowSpace)
```

[Разбор связанной реализации](symbols-0736.md#sym-735689)

Комментарий исходника

```
Returns a unique name based on a IsNameAvailable predicate
```

<a id="sym-738919"></a>

## URigVMSchema::SetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 153 · prototype

```
UE_API void URigVMSchema::SetExecuteContextStruct(UScriptStruct * InExecuteContextStruct)
```

[Разбор связанной реализации](symbols-0736.md#sym-735690)

Комментарий исходника

```
Sets the execute context struct this schema is using
```

<a id="sym-738920"></a>

## URigVMSchema::IsGraphEditable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 155 · prototype

```
UE_API bool URigVMSchema::IsGraphEditable(const URigVMGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735691)

<a id="sym-738921"></a>

## URigVMSchema::FindEventNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 156 · prototype

```
UE_API TObjectPtr<URigVMNode> URigVMSchema::FindEventNode(URigVMController * InController,const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735692)

<a id="sym-738922"></a>

## URigVMSchema::ShouldPatchGraphSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMSchema.h, строка 159 · function

```
bool URigVMSchema::ShouldPatchGraphSchema() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-738923"></a>

## FRigVMTraitDefaultValueStruct::Init

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMTraitDefaultValueStruct.h, строка 16 · prototype

```
void FRigVMTraitDefaultValueStruct::Init(UScriptStruct * InTraitScriptStruct)
```

[Разбор связанной реализации](symbols-0736.md#sym-735694)

<a id="sym-738924"></a>

## FRigVMTraitDefaultValueStruct::SetValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMTraitDefaultValueStruct.h, строка 17 · prototype

```
void FRigVMTraitDefaultValueStruct::SetValue(const FString & InDefaultValue)
```

[Разбор связанной реализации](symbols-0736.md#sym-735695)

<a id="sym-738925"></a>

## FRigVMTraitDefaultValueStruct::GetValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMModel/RigVMTraitDefaultValueStruct.h, строка 18 · prototype

```
FString FRigVMTraitDefaultValueStruct::GetValue() const
```

[Разбор связанной реализации](symbols-0736.md#sym-735696)

<a id="sym-738926"></a>

## RigVMPythonUtils::PythonizeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 27 · prototype

```
FString RigVMPythonUtils::PythonizeName(FStringView InName,const EPythonizeNameCase InNameCase=EPythonizeNameCase::Lower)
```

Реализация для этой записи пока не установлена.

<a id="sym-738927"></a>

## RigVMPythonUtils::TransformToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 29 · prototype

```
FString RigVMPythonUtils::TransformToPythonString(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0736.md#sym-735698)

<a id="sym-738928"></a>

## RigVMPythonUtils::Vector2DToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 31 · prototype

```
FString RigVMPythonUtils::Vector2DToPythonString(const FVector2D & Vector)
```

[Разбор связанной реализации](symbols-0736.md#sym-735699)

<a id="sym-738929"></a>

## RigVMPythonUtils::LinearColorToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 33 · prototype

```
FString RigVMPythonUtils::LinearColorToPythonString(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0736.md#sym-735700)

<a id="sym-738930"></a>

## RigVMPythonUtils::EnumValueToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 35 · prototype

```
FString RigVMPythonUtils::EnumValueToPythonString(UEnum * Enum,int64 Value)
```

[Разбор связанной реализации](symbols-0736.md#sym-735701)

<a id="sym-738931"></a>

## RigVMPythonUtils::EnumValueToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 38 · function

```
FString RigVMPythonUtils::EnumValueToPythonString(int64 Value)
```

AST · строки 38–41

```
40 Возвращает EnumValueToPythonString(StaticEnum<T>(), Value)
```

<a id="sym-738932"></a>

## RigVMPythonUtils::Print

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 44 · prototype

```
void RigVMPythonUtils::Print(const FString & BlueprintTitle,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0736.md#sym-735702)

<a id="sym-738933"></a>

## RigVMPythonUtils::PrintPythonContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMPythonUtils.h, строка 46 · prototype

```
void RigVMPythonUtils::PrintPythonContext(const FString & InBlueprintName)
```

[Разбор связанной реализации](symbols-0736.md#sym-735703)

<a id="sym-738934"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMUserWorkflowRegistry.h, строка 24 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(TArray<FRigVMUserWorkflow>,FRigVMUserWorkflowProvider,const UObject *,InSubject)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FRigVMUserWorkflow>,FRigVMUserWorkflowProvider,const UObject *,InSubject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-738935"></a>

## URigVMUserWorkflowRegistry::Get

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMUserWorkflowRegistry.h, строка 34 · prototype

```
UE_API URigVMUserWorkflowRegistry * URigVMUserWorkflowRegistry::Get()
```

[Разбор связанной реализации](symbols-0736.md#sym-735704)

<a id="sym-738936"></a>

## URigVMUserWorkflowRegistry::RegisterProvider

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMUserWorkflowRegistry.h, строка 37 · prototype

```
UE_API int32 URigVMUserWorkflowRegistry::RegisterProvider(const UScriptStruct * InStruct,FRigVMUserWorkflowProvider InProvider)
```

[Разбор связанной реализации](symbols-0736.md#sym-735705)

<a id="sym-738937"></a>

## URigVMUserWorkflowRegistry::RegisterProviderForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMUserWorkflowRegistry.h, строка 40 · prototype

```
UE_API int32 URigVMUserWorkflowRegistry::RegisterProviderForFunction(const FString InFunctionNotation,FRigVMUserWorkflowProvider InProvider)
```

[Разбор связанной реализации](symbols-0736.md#sym-735706)

<a id="sym-738938"></a>

## URigVMUserWorkflowRegistry::UnregisterProvider

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMUserWorkflowRegistry.h, строка 43 · prototype

```
UE_API void URigVMUserWorkflowRegistry::UnregisterProvider(int32 InHandle)
```

[Разбор связанной реализации](symbols-0736.md#sym-735707)

<a id="sym-738939"></a>

## URigVMUserWorkflowRegistry::GetWorkflows

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMUserWorkflowRegistry.h, строка 46 · prototype

```
UE_API TArray<FRigVMUserWorkflow> URigVMUserWorkflowRegistry::GetWorkflows(ERigVMUserWorkflowType InType,const UScriptStruct * InStruct,const UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0736.md#sym-735710)

<a id="sym-738940"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FPrivateToken::FPrivateToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 26 · prototype

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738941"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FRigVMEdGraphNodeRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 29 · prototype

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FRigVMEdGraphNodeRegistry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-738942"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FRigVMEdGraphNodeRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 32 · prototype

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FRigVMEdGraphNodeRegistry(const TScriptInterface<IRigVMEditorAssetInterface> & InRigVMAssetInterface,UClass * InRigVMNodeClass,FPrivateToken)
```

Комментарий исходника

```
Constructor, not ment to be used, instead use GetOrCreateRegistry to create instances.
```

<a id="sym-738943"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetOrCreateRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 44 · prototype

```
UE_API TSharedRef<FRigVMEdGraphNodeRegistry> UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetOrCreateRegistry(const TScriptInterface<IRigVMEditorAssetInterface> & InRigVMAssetInterface,UClass * InRigVMNodeClass,const bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-0740.md#sym-739981)

Комментарий исходника

```
Creates a registry instance. 
Note, The registry will be destroyed when the all references are released.

@param InRigVMAssetInterface			The Asset for which this registry is constructed 
@param InRigVMNodeClass				The Rig VM Node Class for which Ed Graph nodes are held
@param bForceUpdate					(Optional) If set to true, the registry instantly updates.

@return								The registry instance
```

<a id="sym-738944"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetConnectedEdGrapNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 50 · function

```
UE_API const TArray<TWeakObjectPtr<URigVMEdGraphNode>> & UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetConnectedEdGrapNodes() const
```

Границы Ctags · строки 50–50

```
50 Возвращает WeakConnectedEdGraphNodes
```

<a id="sym-738945"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetDisconnectedEdGrapNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 53 · function

```
UE_API const TArray<TWeakObjectPtr<URigVMEdGraphNode>> & UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetDisconnectedEdGrapNodes() const
```

Границы Ctags · строки 53–53

```
53 Возвращает WeakDisconnectedEdGraphNodes
```

<a id="sym-738946"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetType

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 59 · function

```
const UClass * UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetType() const
```

AST · строки 59–59

```
59 Возвращает RigVMNodeClass
```

<a id="sym-738947"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 63 · prototype

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::Initialize()
```

[Разбор связанной реализации](symbols-0740.md#sym-739983)

Комментарий исходника

```
Initializes the registry
```

<a id="sym-738948"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::RequestUpdate

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 66 · prototype

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::RequestUpdate()
```

[Разбор связанной реализации](symbols-0740.md#sym-739984)

Комментарий исходника

```
Requests to Update the registry
```

<a id="sym-738949"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::ForceUpdate

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 72 · prototype

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::ForceUpdate()
```

[Разбор связанной реализации](symbols-0740.md#sym-739986)

Комментарий исходника

```
Forces the registry to update. Mind the registry tracks changes and notifies via OnPostRegistryUpdated.
ForceUpdate only needs to be called where handling changes via OnPostRegistryUpdated is not adequate.
```

<a id="sym-738950"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::PostGraphModified

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 75 · prototype

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::PostGraphModified(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0740.md#sym-739987)

Комментарий исходника

```
Called after a graph was modified
```

<a id="sym-738951"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected

Plugins/Runtime/RigVM/Source/RigVMEditor/Internal/Editor/RigVMEdGraphNodeRegistry.h, строка 78 · prototype

```
bool UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected(const URigVMEdGraphNode & EdGraphNode,const bool bOnlyConsiderExecPin) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739988)

Комментарий исходника

```
Returns true if the node is considered connected
```

<a id="sym-738952"></a>

## URigVMEdGraphEnumNodeSpawner::URigVMEdGraphEnumNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.cpp, строка 22 · function

```
URigVMEdGraphEnumNodeSpawner::URigVMEdGraphEnumNodeSpawner(UEnum * InEnum,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

AST · строки 22–32

```
24 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
25 Записывает в Enum значение InEnum
27 Записывает в MenuName значение InMenuDesc
28 Записывает в MenuTooltip значение InTooltip
29 Записывает в MenuCategory значение InCategory
30 Записывает в MenuKeywords значение FText::FromString(TEXT("Enum"))
31 Записывает в MenuIcon значение FSlateIcon(TEXT("RigVMEditorStyle"), TEXT("RigVM.Unit"))
```

<a id="sym-738953"></a>

## URigVMEdGraphEnumNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.cpp, строка 34 · function

```
FString URigVMEdGraphEnumNodeSpawner::GetSpawnerSignature() const
```

AST · строки 34–37

```
36 Возвращает FString("RigUnit=" + Enum->GetFName().ToString())
```

<a id="sym-738954"></a>

## URigVMEdGraphEnumNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.cpp, строка 39 · function

```
URigVMEdGraphNode * URigVMEdGraphEnumNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

AST · строки 39–87

```
41 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
43 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
44 Если (bIsTemplateNode)
46   Объявляет — TArray<FPinInfo> Pins;
47   Вызывает Pins.Emplace(URigVMEnumNode::EnumValueName, ERigVMPinDirection::Output, RigVMTypeUtils::Int32TypeName, nullptr)
48   Возвращает SpawnTemplateNode(ParentGraph, Pins)
52 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(ParentGraph);
53 Если (RigGraph == nullptr)
53   Возвращает nullptr
54 Объявляет — FRigVMEditorAssetInterfacePtr RigBlueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
55 Вызывает check(RigBlueprint)
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (GEditor)
60     Вызывает GEditor->CancelTransaction(0)
64 Объявляет — URigVMController* Controller = RigBlueprint->GetController(ParentGraph);
66 Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), URigVMEnumNode::EnumName))
68 Если (URigVMEnumNode* ModelNode = Controller->AddEnumNode(*Enum->GetPathName(), Location, URigVMEnumNode::EnumName, true, true))
70   Записывает в NewNode значение Cast<URigVMEdGraphNode>(RigGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
72   Если (NewNode)
74     Вызывает Controller->ClearNodeSelection(true)
75     Вызывает Controller->SelectNode(ModelNode, true, true)
78   Вызывает Controller->CloseUndoBracket()
80 Иначе
82   Вызывает Controller->CancelUndoBracket()
86 Возвращает NewNode
```

<a id="sym-738955"></a>

## URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 33 · function

```
URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner(URigVMLibraryNode * InFunction)
```

AST · строки 33–81

```
35 Вызывает check(InFunction)
37 Записывает в ReferencedPublicFunctionHeader значение InFunction->GetFunctionHeader()
38 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
39 Записывает в bIsLocalFunction значение true
40 Записывает в FunctionPath значение InFunction->GetPathName()
42 Объявляет — const FString Category = InFunction->GetNodeCategory();
44 Записывает в MenuName значение FText::FromString(InFunction->GetName())
45 Записывает в MenuTooltip значение InFunction->GetToolTipText()
47 Объявляет — static const FString LocalFunctionString = TEXT("Local Function");
48 Если (MenuTooltip.IsEmpty())
50   Записывает в MenuTooltip значение FText::FromString(LocalFunctionString)
52 Иначе
54   Объявляет — static constexpr TCHAR Format[] = TEXT("%s\n\n%s");
55   Записывает в MenuTooltip значение FText::FromString(FString::Printf(Format, *MenuTooltip.ToString(), *LocalFunctionString))
58 Записывает в MenuCategory значение FText::FromString(Category)
59 Записывает в MenuKeywords значение FText::FromString(InFunction->GetNodeKeywords())
63 Если (MenuKeywords.IsEmpty())
66   Записывает в MenuKeywords значение FText::FromString(TEXT(" "))
69 Записывает в MenuIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon")
71 Ветка препроцессора — #if WITH_EDITOR
72   Если (InFunction->IsMutable())
74     Записывает в MenuIconTint значение GetDefault<UGraphEditorSettings>()->FunctionCallNodeTitleColor
76   Иначе
78     Записывает в MenuIconTint значение GetDefault<UGraphEditorSettings>()->PureFunctionCallNodeTitleColor
```

<a id="sym-738956"></a>

## URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 83 · function

```
URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner(const FAssetData & InAssetData,const FRigVMGraphFunctionHeader & InPublicFunction)
```

AST · строки 83–127

```
85 Записывает в ReferencedPublicFunctionHeader значение InPublicFunction
86 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
87 Записывает в bIsLocalFunction значение false
88 Записывает в AssetPath значение InAssetData.ToSoftObjectPath()
90 Записывает в MenuName значение FText::FromName(InPublicFunction.Name)
91 Записывает в MenuCategory значение FText::FromString(InPublicFunction.Category)
92 Записывает в MenuKeywords значение FText::FromString(InPublicFunction.Keywords)
93 Записывает в MenuTooltip значение InPublicFunction.GetTooltip()
95 Объявляет — const FString PackagePathString = InAssetData.PackageName.ToString();
96 Если (MenuTooltip.IsEmpty())
98   Записывает в MenuTooltip значение FText::FromString(PackagePathString)
100 Иначе
102   Объявляет — static constexpr TCHAR Format[] = TEXT("%s\n\n%s");
103   Записывает в MenuTooltip значение FText::FromString(FString::Printf(Format, *MenuTooltip.ToString(), *PackagePathString))
108 Если (MenuKeywords.IsEmpty())
111   Записывает в MenuKeywords значение FText::FromString(TEXT(" "))
114 Записывает в MenuIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon")
116 Ветка препроцессора — #if WITH_EDITOR
117   Если (InPublicFunction.IsMutable())
119     Записывает в MenuIconTint значение GetDefault<UGraphEditorSettings>()->FunctionCallNodeTitleColor
121   Иначе
123     Записывает в MenuIconTint значение GetDefault<UGraphEditorSettings>()->PureFunctionCallNodeTitleColor
```

<a id="sym-738957"></a>

## URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 129 · function

```
URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner(const FAssetData & InAssetData,const FRigVMOldPublicFunctionData & InPublicFunction)
```

AST · строки 129–197

```
131 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
132 Записывает в bIsLocalFunction значение false
134 Объявляет — FRigVMGraphFunctionHeader& Header = ReferencedPublicFunctionHeader;
135 Записывает в Header.Name значение InPublicFunction.Name
136 Вызывает Header.Arguments.Reserve(InPublicFunction.Arguments.Num())
137 Перебор — for (const FRigVMOldPublicFunctionArg& Arg : InPublicFunction.Arguments)
139   Объявляет — FRigVMGraphFunctionArgument NewArgument;
140   Записывает в NewArgument.Name значение Arg.Name
141   Записывает в NewArgument.Direction значение Arg.Direction
142   Записывает в NewArgument.bIsArray значение Arg.bIsArray
143   Записывает в NewArgument.CPPType значение Arg.CPPType
144   Записывает в NewArgument.CPPTypeObject значение FSoftObjectPath(Arg.CPPTypeObjectPath.ToString())
145   Вызывает Header.Arguments.Add(NewArgument)
147 Записывает в AssetPath значение InAssetData.ToSoftObjectPath()
149 Объявляет — const FString Category = InPublicFunction.Category;
151 Записывает в MenuName значение FText::FromName(InPublicFunction.Name)
152 Записывает в MenuCategory значение FText::FromString(Category)
153 Записывает в MenuKeywords значение FText::FromString(InPublicFunction.Keywords)
155 Если (const FRigVMEditorAssetInterfacePtr ReferencedBlueprint = InAssetData.FastGetAsset(false))
157   Если (const URigVMFunctionLibrary* FunctionLibrary = ReferencedBlueprint->GetLocalFunctionLibrary())
159     Если (const URigVMLibraryNode* FunctionNode = FunctionLibrary->FindFunction(InPublicFunction.Name))
161       Записывает в MenuTooltip значение FunctionNode->GetToolTipText()
166 Объявляет — const FString ObjectPathString = InAssetData.GetObjectPathString();
167 Если (MenuTooltip.IsEmpty())
169   Записывает в MenuTooltip значение FText::FromString(ObjectPathString)
171 Иначе
173   Объявляет — static constexpr TCHAR Format[] = TEXT("%s\n\n%s");
174   Записывает в MenuTooltip значение FText::FromString(FString::Printf(Format, *MenuTooltip.ToString(), *ObjectPathString))
179 Если (MenuKeywords.IsEmpty())
182   Записывает в MenuKeywords значение FText::FromString(TEXT(" "))
185 Записывает в MenuIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon")
187 Ветка препроцессора — #if WITH_EDITOR
188   Если (InPublicFunction.IsMutable())
190     Записывает в MenuIconTint значение GetDefault<UGraphEditorSettings>()->FunctionCallNodeTitleColor
192   Иначе
194     Записывает в MenuIconTint значение GetDefault<UGraphEditorSettings>()->PureFunctionCallNodeTitleColor
```

<a id="sym-738958"></a>

## URigVMEdGraphFunctionRefNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 199 · function

```
FString URigVMEdGraphFunctionRefNodeSpawner::GetSpawnerSignature() const
```

AST · строки 199–222

```
201 Объявляет — FString SignatureString = TEXT("Invalid RigFunction");
202 Если (ReferencedPublicFunctionHeader.IsValid())
204   Записывает в SignatureString значение FString::Printf(TEXT("RigFunction=%s"), *ReferencedPublicFunctionHeader.GetHash())
208 Иначе
210   Записывает в SignatureString значение FString::Printf(TEXT("RigFunction=%s:%s"), *GetResolvedAssetPath().ToString(), *ReferencedPublicFunctionHeader.Name.ToString())
216 Если (bIsLocalFunction)
218   Обновляет SignatureString операцией += с TEXT(" (local)")
221 Возвращает SignatureString
```

<a id="sym-738959"></a>

## URigVMEdGraphFunctionRefNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 224 · function

```
URigVMEdGraphNode * URigVMEdGraphFunctionRefNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

AST · строки 224–270

```
226 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
229 Если (!FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph))
231   Если (GetResolvedAssetPath().IsValid())
233     Если (UObject* BlueprintObj = GetResolvedAssetPath().TryLoad())
235       Если (BlueprintObj->Implements<URigVMEditorAssetInterface>())
237         Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = BlueprintObj;
238         Записывает в ReferencedPublicFunctionHeader значение Blueprint->GetLocalFunctionLibrary()->FindFunction(ReferencedPublicFunctionHeader.Name)->GetFunctionHeader()
244 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
245 Если (ReferencedPublicFunctionHeader.IsValid() && !bIsTemplateNode)
247   Ветка препроцессора — #if WITH_EDITOR
248     Если (GEditor)
250       Вызывает GEditor->CancelTransaction(0)
254   Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
255   Записывает в NewNode значение SpawnNode(ParentGraph, Blueprint, ReferencedPublicFunctionHeader, Location)
257 Иначе
260   Объявляет — TArray<FPinInfo> Pins;
261   Перебор — for(const FRigVMGraphFunctionArgument& Arg : ReferencedPublicFunctionHeader.Arguments)
263     Вызывает Pins.Emplace(Arg.Name, Arg.Direction, Arg.CPPType, Arg.CPPTypeObject.Get())
266   Записывает в NewNode значение SpawnTemplateNode(ParentGraph, Pins)
269 Возвращает NewNode
```

<a id="sym-738960"></a>

## URigVMEdGraphFunctionRefNodeSpawner::SpawnNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 272 · function

```
URigVMEdGraphNode * URigVMEdGraphFunctionRefNodeSpawner::SpawnNode(UEdGraph * ParentGraph,FRigVMEditorAssetInterfacePtr Blueprint,FRigVMGraphFunctionHeader & InFunction,FVector2D const Location)
```

AST · строки 272–324

```
274 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
275 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(ParentGraph);
277 Если (Blueprint != nullptr && RigGraph != nullptr)
279   Объявляет — FName Name = FRigVMBlueprintUtils::ValidateName(Blueprint, InFunction.Name.ToString());
280   Объявляет — URigVMController* Controller = Blueprint->GetController(ParentGraph);
282   Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), *Name.ToString()))
284   Если (URigVMFunctionReferenceNode* ModelNode = Controller->AddFunctionReferenceNodeFromDescription(InFunction, Location, Name.ToString(), true, true))
286     Записывает в NewNode значение Cast<URigVMEdGraphNode>(RigGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
287     Вызывает check(NewNode)
289     Если (NewNode)
291       Вызывает Controller->ClearNodeSelection(true)
292       Вызывает Controller->SelectNode(ModelNode, true, true)
294       Вызывает URigVMEdGraphUnitNodeSpawner::HookupMutableNode(ModelNode, Blueprint)
297     Перебор — for(URigVMNode* OtherModelNode : ModelNode->GetGraph()->GetNodes())
299       Если (OtherModelNode == ModelNode)
301         Переходит к следующей итерации — continue;
304       Объявляет — URigVMFunctionReferenceNode* ExistingFunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(OtherModelNode);
305       Если (ExistingFunctionReferenceNode == nullptr)
307         Переходит к следующей итерации — continue;
310       Если (!(ExistingFunctionReferenceNode->GetReferencedFunctionHeader().LibraryPointer == InFunction.LibraryPointer))
312         Переходит к следующей итерации — continue;
316     Вызывает Controller->CloseUndoBracket()
318   Иначе
320     Вызывает Controller->CancelUndoBracket()
323 Возвращает NewNode
```

<a id="sym-738961"></a>

## URigVMEdGraphFunctionRefNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 326 · function

```
bool URigVMEdGraphFunctionRefNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

AST · строки 326–370

```
328 Если (URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut(InAssets, InGraphs, InPins))
330   Возвращает true
334 Если (ReferencedPublicFunctionHeader.IsValid())
336   Перебор — for(const FRigVMTag& Tag : ReferencedPublicFunctionHeader.Variant.Tags)
338     Если (Tag.bMarksSubjectAsInvalid)
340       Возвращает true
345 Если (bIsLocalFunction)
347   Если (ReferencedPublicFunctionHeader.IsValid())
349     Перебор — for (UObject* Blueprint : InAssets)
351       Если (IRigVMEditorAssetInterface* Asset = Cast<IRigVMEditorAssetInterface>(Blueprint))
353         Если (Asset->GetRigVMClientHost()->GetRigVMGraphFunctionHost() != ReferencedPublicFunctionHeader.GetFunctionHostObject())
355           Возвращает true
361 Объявляет — const FString ReferencedAssetObjectPathString = ReferencedPublicFunctionHeader.LibraryPointer.GetNodeSoftPath().GetAssetName();
362 Перебор — for (UObject* Blueprint : InAssets)
364   Если (Blueprint->GetPathName() == ReferencedAssetObjectPathString)
366     Возвращает true
369 Возвращает false
```

<a id="sym-738962"></a>

## URigVMEdGraphFunctionRefNodeSpawner::GetResolvedAssetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.cpp, строка 372 · function

```
FSoftObjectPath URigVMEdGraphFunctionRefNodeSpawner::GetResolvedAssetPath() const
```

AST · строки 372–382

```
374 Если (!FunctionPath.IsEmpty())
376   Объявляет — const FAssetData Asset = UE::RigVM::Editor::Tools::FindAssetFromAnyPath(FunctionPath, true);
377   Записывает в AssetPath значение Asset.ToSoftObjectPath()
378   Вызывает FunctionPath.Reset()
381 Возвращает AssetPath
```

<a id="sym-738963"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::URigVMEdGraphInvokeEntryNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.cpp, строка 24 · function

```
URigVMEdGraphInvokeEntryNodeSpawner::URigVMEdGraphInvokeEntryNodeSpawner(FRigVMEditorAssetInterfacePtr InBlueprint,const FName & InEntryName,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

AST · строки 24–35

```
26 Записывает в Blueprint значение InBlueprint
27 Записывает в EntryName значение InEntryName
28 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
30 Записывает в MenuName значение InMenuDesc
31 Записывает в MenuTooltip значение InTooltip
32 Записывает в MenuCategory значение InCategory
33 Записывает в MenuKeywords значение FText::FromString(TEXT("Event,Entry,Invoke,Run,Launch,Start"))
34 Записывает в MenuIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
```

<a id="sym-738964"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.cpp, строка 37 · function

```
FString URigVMEdGraphInvokeEntryNodeSpawner::GetSpawnerSignature() const
```

AST · строки 37–40

```
39 Возвращает FString("InvokeEntryNode=" + EntryName.ToString())
```

<a id="sym-738965"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.cpp, строка 42 · function

```
URigVMEdGraphNode * URigVMEdGraphInvokeEntryNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

AST · строки 42–109

```
44 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
46 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
49 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(ParentGraph);
50 Если (RigGraph == nullptr)
50   Возвращает nullptr
51 Объявляет — FRigVMEditorAssetInterfacePtr RigBlueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
52 Вызывает check(RigBlueprint)
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (GEditor && !bIsTemplateNode)
57     Вызывает GEditor->CancelTransaction(0)
61 Объявляет — FString NodeName;
62 Если (bIsTemplateNode)
66   Объявляет — static constexpr TCHAR InvokeEntryNodeNameFormat[] = TEXT("InvokeEntryNode_%s");
67   Записывает в NodeName значение FString::Printf(InvokeEntryNodeNameFormat, *EntryName.ToString())
69   Объявляет — TArray<FPinInfo> Pins;
71   Объявляет — static UScriptStruct* ExecuteScriptStruct = FRigVMExecuteContext::StaticStruct();
72   Объявляет — static const FLazyName ExecuteStructName(*ExecuteScriptStruct->GetStructCPPName());
73   Вызывает Pins.Emplace(FRigVMStruct::ExecuteName, ERigVMPinDirection::IO, ExecuteStructName, ExecuteScriptStruct)
75   Возвращает SpawnTemplateNode(ParentGraph, Pins, *NodeName)
78 Объявляет — URigVMController* Controller = RigBlueprint->GetController(ParentGraph);
79 Вызывает Controller->OpenUndoBracket(TEXT("Add Run Event"))
81 Если (URigVMNode* ModelNode = Controller->AddInvokeEntryNode(EntryName, Location, NodeName, true, true))
83   Перебор — for (UEdGraphNode* Node : ParentGraph->Nodes)
85     Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Node))
87       Если (RigNode->GetModelNodeName() == ModelNode->GetFName())
89         Записывает в NewNode значение RigNode
90         Выходит из ближайшего цикла или switch — break;
95   Если (NewNode)
97     Вызывает Controller->ClearNodeSelection(true)
98     Вызывает Controller->SelectNode(ModelNode, true, true)
100   Вызывает Controller->CloseUndoBracket()
102 Иначе
104   Вызывает Controller->CancelUndoBracket()
108 Возвращает NewNode
```

<a id="sym-738966"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.cpp, строка 111 · function

```
bool URigVMEdGraphInvokeEntryNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

AST · строки 111–126

```
113 Если (URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut(InAssets, InGraphs, InPins))
115   Возвращает true
118 Если (Blueprint.IsValid())
120   Если (!InAssets.Contains(Blueprint.GetObject()))
122     Возвращает true
125 Возвращает false
```

<a id="sym-738967"></a>

## URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 11 · function

```
bool URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

AST · строки 11–24

```
13 Вызывает check(RelatedBlueprintClass)
15 Перебор — for(const UObject* Asset : InAssets)
17   Если (Asset->GetClass() != RelatedBlueprintClass)
19     Возвращает true
23 Возвращает false
```

<a id="sym-738968"></a>

## URigVMEdGraphNodeSpawner::SetRelatedBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 26 · function

```
void URigVMEdGraphNodeSpawner::SetRelatedBlueprintClass(UClass * InClass)
```

Выполняет присваивание RelatedBlueprintClass из InClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в RelatedBlueprintClass значение InClass
```

<a id="sym-738969"></a>

## URigVMEdGraphNodeSpawner::SpawnTemplateNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 31 · function

```
URigVMEdGraphNode * URigVMEdGraphNodeSpawner::SpawnTemplateNode(URigVMEdGraph * InParentGraph,const TArray<FPinInfo> & InPins,const FName & InNodeName)
```

AST · строки 31–69

```
33 Объявляет — URigVMEdGraphNode* NewNode = NewObject<URigVMEdGraphNode>(InParentGraph, InNodeName);
34 Вызывает InParentGraph->AddNode(NewNode, false)
36 Вызывает NewNode->CreateNewGuid()
37 Вызывает NewNode->PostPlacedNewNode()
39 Перебор — for(const FPinInfo& PinInfo : InPins)
41   Объявляет — const FName PinName = *RigVMStringUtils::JoinPinPath(NewNode->GetName(), PinInfo.Name.ToString());
43   Если (PinInfo.Direction == ERigVMPinDirection::Input || PinInfo.Direction == ERigVMPinDirection::IO)
46     Объявляет — UEdGraphPin* InputPin = UEdGraphPin::CreatePin(NewNode);
47     Записывает в InputPin->PinName значение PinName
48     Вызывает NewNode->Pins.Add(InputPin)
50     Записывает в InputPin->Direction значение EGPD_Input
51     Записывает в InputPin->PinType значение RigVMTypeUtils::PinTypeFromCPPType(PinInfo.CPPType, PinInfo.CPPTypeObject)
54   Если (PinInfo.Direction == ERigVMPinDirection::Output || PinInfo.Direction == ERigVMPinDirection::IO)
57     Объявляет — UEdGraphPin* OutputPin = UEdGraphPin::CreatePin(NewNode);
58     Записывает в OutputPin->PinName значение PinName
59     Вызывает NewNode->Pins.Add(OutputPin)
61     Записывает в OutputPin->Direction значение EGPD_Output
62     Записывает в OutputPin->PinType значение RigVMTypeUtils::PinTypeFromCPPType(PinInfo.CPPType, PinInfo.CPPTypeObject)
66 Вызывает NewNode->SetFlags(RF_Transactional)
68 Возвращает NewNode
```

<a id="sym-738970"></a>

## URigVMEdGraphNodeBlueprintSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 71 · function

```
FBlueprintNodeSignature URigVMEdGraphNodeBlueprintSpawner::GetSpawnerSignature() const
```

Возвращает результат RigVMSpawner->GetSpawnerSignature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает RigVMSpawner->GetSpawnerSignature()
```

<a id="sym-738971"></a>

## URigVMEdGraphNodeBlueprintSpawner::GetUiSpec

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 76 · function

```
FBlueprintActionUiSpec URigVMEdGraphNodeBlueprintSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

AST · строки 76–83

```
78 Объявляет — UEdGraph* TargetGraph = (Context.Graphs.Num() > 0) ? Context.Graphs[0] : nullptr;
79 Объявляет — FBlueprintActionUiSpec MenuSignature = PrimeDefaultUiSpec(TargetGraph);
81 Вызывает DynamicUiSignatureGetter.ExecuteIfBound(Context, Bindings, &MenuSignature)
82 Возвращает MenuSignature
```

<a id="sym-738972"></a>

## URigVMEdGraphNodeBlueprintSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 85 · function

```
UEdGraphNode * URigVMEdGraphNodeBlueprintSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 85–88

```
87 Возвращает RigVMSpawner->Invoke(Cast<URigVMEdGraph>(ParentGraph), Location)
```

<a id="sym-738973"></a>

## URigVMEdGraphNodeBlueprintSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 90 · function

```
bool URigVMEdGraphNodeBlueprintSpawner::IsTemplateNodeFilteredOut(FBlueprintActionFilter const & Filter) const
```

AST · строки 90–95

```
92 Объявляет — TArray<UObject*> BlueprintObjs;
93 Вызывает Algo::Transform(Filter.Context.Blueprints, BlueprintObjs, [](UBlueprint* Blueprint) { return Blueprint; })
94 Возвращает RigVMSpawner->IsTemplateNodeFilteredOut(BlueprintObjs, Filter.Context.Graphs, Filter.Context.Pins)
```

<a id="sym-738974"></a>

## URigVMEdGraphNodeBlueprintSpawner::IsTemplateNodeFilteredOut::__anon823a600b0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 93 · function

```
URigVMEdGraphNodeBlueprintSpawner::IsTemplateNodeFilteredOut::__anon823a600b0102(UBlueprint* Blueprint)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Возвращает Blueprint
```

<a id="sym-738975"></a>

## URigVMEdGraphNodeBlueprintSpawner::Prime

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.cpp, строка 97 · function

```
void URigVMEdGraphNodeBlueprintSpawner::Prime()
```

AST · строки 97–101

```
98 Пустое тело функции.
```

<a id="sym-738976"></a>

## URigVMEdGraphTemplateNodeSpawner::URigVMEdGraphTemplateNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.cpp, строка 26 · function

```
URigVMEdGraphTemplateNodeSpawner::URigVMEdGraphTemplateNodeSpawner(const FName & InNotation,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

AST · строки 26–56

```
28 Записывает в TemplateNotation значение InNotation
29 Записывает в Template значение FRigVMRegistry::Get().FindTemplate(InNotation)
30 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
32 Записывает в MenuName значение InMenuDesc
33 Записывает в MenuTooltip значение InTooltip
34 Записывает в MenuCategory значение InCategory
36 Если (const FRigVMTemplate* RigVMTemplate = FRigVMRegistry::Get().FindTemplate(InNotation))
38   Ветка препроцессора — #if WITH_EDITOR
39     Объявляет — FString KeywordsMetadata = RigVMTemplate->GetKeywords();
40     Записывает в MenuKeywords значение FText::FromString(KeywordsMetadata)
48 Если (MenuKeywords.IsEmpty())
51   Записывает в MenuKeywords значение FText::FromString(TEXT(" "))
55 Записывает в MenuIcon значение FSlateIcon(TEXT("RigVMEditorStyle"), TEXT("RigVM.Unit"))
```

<a id="sym-738977"></a>

## URigVMEdGraphTemplateNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.cpp, строка 58 · function

```
FString URigVMEdGraphTemplateNodeSpawner::GetSpawnerSignature() const
```

AST · строки 58–62

```
60 Объявляет — const int32 NotationHash = (int32)GetTypeHash(TemplateNotation);
61 Возвращает FString("RigVMTemplate_") + FString::FromInt(NotationHash)
```

<a id="sym-738978"></a>

## URigVMEdGraphTemplateNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.cpp, строка 64 · function

```
bool URigVMEdGraphTemplateNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

AST · строки 64–123

```
66 Если (URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut(InAssets, InGraphs, InPins))
68   Возвращает true
71 Перебор — for (const UEdGraphPin* Pin : InPins)
73   Перебор — for (UEdGraph* Graph : InGraphs)
75     Если (!Graph->Nodes.Contains(Pin->GetOwningNode()))
77       Переходит к следующей итерации — continue;
80     Если (const URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(Graph))
82       Если (const URigVMGraph* RigGraph = EdGraph->GetModel())
84         Если (const URigVMPin* ModelPin = RigGraph->FindPin(Pin->GetName()))
87           Если (ModelPin->GetCPPType() != RigVMTypeUtils::GetWildCardCPPType())
89             Если (Template)
91               Если (ModelPin->IsExecuteContext())
93                 Объявляет — FRigVMDispatchContext DispatchContext;
94                 Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(ModelPin->GetNode()))
96                   Записывает в DispatchContext значение DispatchNode->GetDispatchContext()
99                 Если (Template->NumExecuteArguments(DispatchContext) > 0)
101                   Возвращает false
105               Цикл — for (int32 i=0; i<Template->NumArguments(); ++i)
107                 Объявляет — const FRigVMTemplateArgument* Argument = Template->GetArgument(i);
108                 Если (Template->ArgumentSupportsTypeIndex(Argument->GetName(), ModelPin->GetTypeIndex()))
110                   Возвращает false
113               Возвращает true
122 Возвращает false
```

<a id="sym-738979"></a>

## URigVMEdGraphTemplateNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.cpp, строка 125 · function

```
URigVMEdGraphNode * URigVMEdGraphTemplateNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

AST · строки 125–190

```
127 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
129 Если (Template)
131   Ветка препроцессора — #if WITH_EDITOR
132     Если (GEditor)
134       Вызывает GEditor->CancelTransaction(0)
138   Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
139   Если (bIsTemplateNode)
141     Объявляет — const int32 NotationHash = (int32)GetTypeHash(Template->GetNotation());
142     Объявляет — const FString TemplateName = TEXT("RigVMTemplate_") + FString::FromInt(NotationHash);
143     Объявляет — FName Name = *TemplateName;
145     Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
147     Объявляет — TArray<FPinInfo> Pins;
149     Объявляет — const FRigVMDispatchContext Context;
150     Цикл — for (int32 Index = 0; Index < Template->NumExecuteArguments(Context); Index++)
152       Объявляет — const FRigVMExecuteArgument* Argument = Template->GetExecuteArgument(Index, Context);
153       Вызывает check(Argument)
154       Объявляет — static UScriptStruct* ExecuteScriptStruct = FRigVMExecuteContext::StaticStruct();
155       Объявляет — static const FLazyName ExecuteStructName(*ExecuteScriptStruct->GetStructCPPName());
156       Вызывает Pins.Emplace(Argument->Name, Argument->Direction, ExecuteStructName, ExecuteScriptStruct)
159     Цикл — for (int32 Index = 0; Index < Template->NumArguments(); Index++)
161       Объявляет — const FRigVMTemplateArgument* Argument = Template->GetArgument(Index);
162       Вызывает check(Argument)
164       Объявляет — FName CPPType = RigVMTypeUtils::GetWildCardCPPTypeName();
165       Объявляет — UObject* CPPTypeObject = RigVMTypeUtils::GetWildCardCPPTypeObject();
167       Если (Argument->IsSingleton())
169         Объявляет — const TRigVMTypeIndex TypeIndex = Argument->GetTypeIndex(0);
170         Объявляет — const FRigVMTemplateArgumentType& Type = Registry.GetType(TypeIndex);
171         Записывает в CPPType значение Type.CPPType
172         Записывает в CPPTypeObject значение Type.CPPTypeObject
175       Вызывает Pins.Emplace(Argument->GetName(), Argument->GetDirection(), CPPType, CPPTypeObject)
177     Записывает в NewNode значение SpawnTemplateNode(ParentGraph, Pins, Name)
178     Если (NewNode)
180       Записывает в NewNode->ModelNodePath значение Template->GetNotation().ToString()
182     Возвращает NewNode
185   Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
186   Записывает в NewNode значение SpawnNode(ParentGraph, Blueprint, Template, Location)
189 Возвращает NewNode
```

<a id="sym-738980"></a>

## URigVMEdGraphTemplateNodeSpawner::SpawnNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.cpp, строка 192 · function

```
URigVMEdGraphNode * URigVMEdGraphTemplateNodeSpawner::SpawnNode(URigVMEdGraph * ParentGraph,FRigVMEditorAssetInterfacePtr RigBlueprint,const FRigVMTemplate * Template,FVector2D const Location)
```

AST · строки 192–229

```
194 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
195 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(ParentGraph);
197 Если (RigBlueprint != nullptr && RigGraph != nullptr)
199   Объявляет — const FName Name = FRigVMBlueprintUtils::ValidateName(RigBlueprint, Template->GetNodeName().ToString());
200   Объявляет — URigVMController* Controller = RigBlueprint->GetController(ParentGraph);
202   Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), *Name.ToString()))
204   Если (URigVMTemplateNode* ModelNode = Controller->AddTemplateNode(Template->GetNotation(), Location, Name.ToString(), true, true))
206     Записывает в NewNode значение Cast<URigVMEdGraphNode>(RigGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
208     Если (NewNode)
210       Вызывает Controller->ClearNodeSelection(true)
211       Вызывает Controller->SelectNode(ModelNode, true, true)
213       Вызывает URigVMEdGraphUnitNodeSpawner::HookupMutableNode(ModelNode, RigBlueprint)
215       Если (NewNode->GetCanRenameNode())
217         Вызывает NewNode->RequestRename()
221     Вызывает Controller->CloseUndoBracket()
223   Иначе
225     Вызывает Controller->CancelUndoBracket()
228 Возвращает NewNode
```

<a id="sym-738981"></a>

## URigVMEdGraphUnitNodeSpawner::URigVMEdGraphUnitNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.cpp, строка 28 · function

```
URigVMEdGraphUnitNodeSpawner::URigVMEdGraphUnitNodeSpawner(UScriptStruct * InStruct,const FName & InMethodName,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

AST · строки 28–110

```
30 Записывает в StructTemplate значение InStruct
31 Записывает в MethodName значение InMethodName
32 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
34 Записывает в MenuName значение InMenuDesc
35 Записывает в MenuTooltip значение InTooltip
36 Записывает в MenuCategory значение InCategory
38 Объявляет — FString KeywordsMetadata, TemplateNameMetadata;
39 Вызывает InStruct->GetStringMetaDataHierarchical(FRigVMStruct::KeywordsMetaName, &KeywordsMetadata)
40 Если (!TemplateNameMetadata.IsEmpty())
42   Если (KeywordsMetadata.IsEmpty())
44     Записывает в KeywordsMetadata значение TemplateNameMetadata
46   Иначе
48     Записывает в KeywordsMetadata значение KeywordsMetadata + TEXT(",") + TemplateNameMetadata
51 Записывает в MenuKeywords значение FText::FromString(KeywordsMetadata)
57 Если (MenuKeywords.IsEmpty())
60   Записывает в MenuKeywords значение FText::FromString(TEXT(" "))
64 Объявляет — FStructOnScope StructScope(InStruct);
65 Объявляет — const FRigVMStruct* StructInstance = (const FRigVMStruct*)StructScope.GetStructMemory();
66 Если (StructInstance->GetEventName().IsNone())
68   Если (InStruct->HasMetaDataHierarchical(FRigVMStruct::IconMetaName))
70     Объявляет — FString IconPath;
71     Объявляет — const int32 NumOfIconPathNames = 4;
73     Объявляет — FName IconPathNames[NumOfIconPathNames] = { NAME_None, // StyleSetName NAME_None, // StyleName NAME_None, // SmallStyleName NAME_None // StatusOverlayStyleName };
80     Вызывает InStruct->GetStringMetaDataHierarchical(FRigVMStruct::IconMetaName, &IconPath)
82     Объявляет — int32 NameIndex = 0;
84     Цикл с условием — while (!IconPath.IsEmpty() && NameIndex < NumOfIconPathNames)
86       Объявляет — FString Left;
87       Объявляет — FString Right;
89       Если (!IconPath.Split(TEXT("|"), &Left, &Right))
91         Записывает в Left значение IconPath
94       Записывает в IconPathNames[NameIndex] значение FName(*Left)
96       Операция — NameIndex++
97       Записывает в IconPath значение Right
99     Записывает в MenuIcon значение FSlateIcon(IconPathNames[0], IconPathNames[1], IconPathNames[2], IconPathNames[3])
101   Иначе
103     Записывает в MenuIcon значение FSlateIcon(TEXT("RigVMEditorStyle"), TEXT("RigVM.Unit"))
106 Иначе
108   Записывает в MenuIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x")
```

<a id="sym-738982"></a>

## URigVMEdGraphUnitNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.cpp, строка 112 · function

```
FString URigVMEdGraphUnitNodeSpawner::GetSpawnerSignature() const
```

AST · строки 112–115

```
114 Возвращает FString("RigUnit=" + StructTemplate->GetFName().ToString())
```

<a id="sym-738983"></a>

## URigVMEdGraphUnitNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.cpp, строка 117 · function

```
URigVMEdGraphNode * URigVMEdGraphUnitNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

AST · строки 117–135

```
119 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
121 Если (StructTemplate)
123   Ветка препроцессора — #if WITH_EDITOR
124     Если (GEditor)
126       Вызывает GEditor->CancelTransaction(0)
130   Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
131   Записывает в NewNode значение SpawnNode(ParentGraph, Blueprint, StructTemplate, MethodName, Location)
134 Возвращает NewNode
```

<a id="sym-738984"></a>

## URigVMEdGraphUnitNodeSpawner::SpawnNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.cpp, строка 137 · function

```
URigVMEdGraphNode * URigVMEdGraphUnitNodeSpawner::SpawnNode(URigVMEdGraph * ParentGraph,FRigVMEditorAssetInterfacePtr RigBlueprint,UScriptStruct * StructTemplate,const FName & InMethodName,FVector2D const Location)
```

AST · строки 137–351

```
139 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
140 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(ParentGraph);
142 Если (RigBlueprint != nullptr && RigGraph != nullptr)
144   Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
146   Объявляет — FName Name = bIsTemplateNode ? *StructTemplate->GetStructCPPName() : FRigVMBlueprintUtils::ValidateName(RigBlueprint, StructTemplate->GetFName().ToString());
148   Если (bIsTemplateNode)
150     Объявляет — TArray<FPinInfo> Pins;
151     Цикл — for (TFieldIterator<FProperty> It(StructTemplate); It; ++It)
153       Объявляет — FPinInfo Pin;
154       Объявляет — const FProperty* Property = *It;
155       Записывает в Pin.Name значение Property->GetFName()
156       Вызывает RigVMPropertyUtils::GetTypeFromProperty(Property, Pin.CPPType, Pin.CPPTypeObject)
157       Если (Pin.CPPType.IsNone())
159         Переходит к следующей итерации — continue;
162       Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Pin.CPPTypeObject))
164         Объявляет — static UScriptStruct* ExecuteScriptStruct = FRigVMExecuteContext::StaticStruct();
165         Объявляет — static const FLazyName ExecuteStructName(*ExecuteScriptStruct->GetStructCPPName());
167         Если (ScriptStruct->IsChildOf(ExecuteScriptStruct))
169           Записывает в Pin.CPPType значение ExecuteStructName
170           Записывает в Pin.CPPTypeObject значение ExecuteScriptStruct
174       Объявляет — const bool bInput = Property->HasMetaData(FRigVMStruct::InputMetaName);
175       Объявляет — const bool bOutput = Property->HasMetaData(FRigVMStruct::OutputMetaName);
177       Если (bInput && bOutput)
179         Записывает в Pin.Direction значение ERigVMPinDirection::IO
181       Иначе
181         Если (bInput)
183           Записывает в Pin.Direction значение ERigVMPinDirection::Input
185         Иначе
185           Если (bOutput)
187             Записывает в Pin.Direction значение ERigVMPinDirection::Output
190       Вызывает Pins.Add(Pin)
192     Возвращает SpawnTemplateNode(ParentGraph, Pins, Name)
195   Объявляет — FStructOnScope StructScope(StructTemplate);
196   Объявляет — const FRigVMStruct* StructInstance = (const FRigVMStruct*)StructScope.GetStructMemory();
197   Объявляет — const FName EventName = StructInstance->GetEventName();
200   Если (!EventName.IsNone())
202     Если (StructInstance->CanOnlyExistOnce() && (StructTemplate != FRigVMFunction_UserDefinedEvent::StaticStruct()))
205       Объявляет — const TArray<URigVMGraph*> Models = RigBlueprint->GetAllModels();
206       Перебор — for(URigVMGraph* Model : Models)
208         Если (Model->IsRootGraph() && !Model->IsA<URigVMFunctionLibrary>())
210           Перебор — for(const URigVMNode* Node : Model->GetNodes())
212             Если (Node->GetEventName() == EventName)
214               Вызывает RigBlueprint->OnRequestJumpToHyperlink().Execute(Node)
215               Возвращает nullptr
223   Объявляет — URigVMController* Controller = RigBlueprint->GetController(ParentGraph);
224   Если (Controller == nullptr)
226     Возвращает nullptr
229   Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), *Name.ToString()))
231   Объявляет — FRigVMUnitNodeCreatedContext& UnitNodeCreatedContext = Controller->GetUnitNodeCreatedContext();
232   Объявляет — TScriptInterface<IRigVMClientHost> ClientHost = RigBlueprint.GetObject();
233   Объявляет — FRigVMUnitNodeCreatedContext::FScope ReasonScope(UnitNodeCreatedContext, ERigVMNodeCreatedReason::NodeSpawner, ClientHost.GetInterface());
235   Если (URigVMUnitNode* ModelNode = Controller->AddUnitNode(StructTemplate, InMethodName, Location, Name.ToString(), true, true))
237     Записывает в NewNode значение Cast<URigVMEdGraphNode>(RigGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
238     Вызывает check(NewNode)
240     Если (NewNode)
242       Если (StructTemplate == FRigVMFunction_UserDefinedEvent::StaticStruct())
244         Объявляет — const URigVMEdGraphSchema* Schema = CastChecked<URigVMEdGraphSchema>(NewNode->GetSchema());
247         Объявляет — TArray<FName> ExistingEventNames;
249         Объявляет — const TArray<URigVMGraph*> Models = RigBlueprint->GetAllModels();
250         Перебор — for(URigVMGraph* Model : Models)
252           Перебор — for(const URigVMNode* Node : Model->GetNodes())
254             Если (Node != ModelNode)
256               Объявляет — const FName ExistingEventName = Node->GetEventName();
257               Если (!ExistingEventName.IsNone())
259                 Вызывает ExistingEventNames.AddUnique(ExistingEventName)
265         Объявляет — FName SafeEventName = Controller->GetSchema()->GetUniqueName(EventName, [ExistingEventNames, Schema](const FName& NameToCheck) -> bool { return !ExistingEventNames.Contains(NameToCheck) && !Schema->IsRigVMDefaultEvent(NameToCheck); }, false, true);
270         Вызывает Controller->SetPinDefaultValue(ModelNode->FindPin(TEXT("EventName"))->GetPinPath(), SafeEventName.ToString(), false, true, false, true)
273       Вызывает Controller->ClearNodeSelection(true)
274       Вызывает Controller->SelectNode(ModelNode, true, true)
276       Вызывает HookupMutableNode(ModelNode, RigBlueprint)
279     Ветка препроцессора — #if WITH_EDITORONLY_DATA
338     Вызывает Controller->CloseUndoBracket()
340     Если (NewNode->GetCanRenameNode())
342       Вызывает NewNode->RequestRename()
345   Иначе
347     Вызывает Controller->CancelUndoBracket()
350 Возвращает NewNode
```

<a id="sym-738985"></a>

## URigVMEdGraphUnitNodeSpawner::SpawnNode::__anon5b54342b0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.cpp, строка 266 · function

```
bool URigVMEdGraphUnitNodeSpawner::SpawnNode::__anon5b54342b0102(const FName& NameToCheck)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [ExistingEventNames, Schema]
267 Возвращает !ExistingEventNames.Contains(NameToCheck) && !Schema->IsRigVMDefaultEvent(NameToCheck)
```

<a id="sym-738986"></a>

## URigVMEdGraphUnitNodeSpawner::HookupMutableNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.cpp, строка 353 · function

```
void URigVMEdGraphUnitNodeSpawner::HookupMutableNode(URigVMNode * InModelNode,FRigVMEditorAssetInterfacePtr InRigBlueprint)
```

AST · строки 353–440

```
355 Если (!InRigBlueprint->GetRigVMEditorSettings()->bAutoLinkMutableNodes)
357   Завершает вызов без значения
360 Объявляет — URigVMController* Controller = InRigBlueprint->GetController(InModelNode->GetGraph());
362 Вызывает Controller->ClearNodeSelection(true)
363 Вызывает Controller->SelectNode(InModelNode, true, true)
366 Объявляет — URigVMPin* ModelNodeExecutePin = nullptr;
367 Перебор — for (URigVMPin* Pin : InModelNode->GetPins())
369   Если (Pin->GetScriptStruct())
371     Если (Pin->GetScriptStruct()->IsChildOf(FRigVMExecutePin::StaticStruct()))
373       Если (Pin->GetDirection() == ERigVMPinDirection::IO || Pin->GetDirection() == ERigVMPinDirection::Input)
375         Записывает в ModelNodeExecutePin значение Pin
376         Выходит из ближайшего цикла или switch — break;
383 Если (ModelNodeExecutePin)
385   Объявляет — URigVMPin* ClosestOtherModelNodeExecutePin = nullptr;
387   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
388   Если (Schema->LastPinForCompatibleCheck)
390     Объявляет — URigVMPin* FromPin = Controller->GetGraph()->FindPin(Schema->LastPinForCompatibleCheck->GetName());
391     Если (FromPin)
393       Если (FromPin->IsExecuteContext() && (FromPin->GetDirection() == ERigVMPinDirection::IO || FromPin->GetDirection() == ERigVMPinDirection::Output))
396         Записывает в ClosestOtherModelNodeExecutePin значение FromPin
402   Если (ClosestOtherModelNodeExecutePin == nullptr)
404     Объявляет — double ClosestDistance = DBL_MAX;
406     Перебор — for (URigVMNode* OtherModelNode : Controller->GetGraph()->GetNodes())
408       Если (OtherModelNode == InModelNode)
410         Переходит к следующей итерации — continue;
413       Перебор — for (URigVMPin* Pin : OtherModelNode->GetPins())
415         Если (Pin->IsExecuteContext())
417           Если (Pin->GetDirection() == ERigVMPinDirection::IO || Pin->GetDirection() == ERigVMPinDirection::Output)
419             Если (Pin->GetLinkedTargetPins().Num() == 0)
421               Объявляет — double Distance = (OtherModelNode->GetPosition() - InModelNode->GetPosition()).Size();
422               Если (Distance < ClosestDistance)
424                 Записывает в ClosestOtherModelNodeExecutePin значение Pin
425                 Записывает в ClosestDistance значение Distance
426                 Выходит из ближайшего цикла или switch — break;
435   Если (ClosestOtherModelNodeExecutePin)
437     Вызывает Controller->AddLink(ClosestOtherModelNodeExecutePin->GetPinPath(), ModelNodeExecutePin->GetPinPath(), true)
```

<a id="sym-738987"></a>

## URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.cpp, строка 26 · function

```
URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner(FRigVMEditorAssetInterfacePtr InBlueprint,const FRigVMExternalVariable & InExternalVariable,bool bInIsGetter,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

AST · строки 26–40

```
28 Записывает в Blueprint значение InBlueprint
29 Записывает в ExternalVariable значение InExternalVariable
30 Записывает в bIsGetter значение bInIsGetter
31 Записывает в NodeClass значение URigVMEdGraphNode::StaticClass()
33 Записывает в MenuName значение FText::FromString(FString::Printf(TEXT("%s %s"), bInIsGetter ? TEXT("Get") : TEXT("Set"), *InMenuDesc.ToString()))
34 Записывает в MenuTooltip значение InTooltip
35 Записывает в MenuCategory значение InCategory
36 Записывает в MenuKeywords значение FText::FromString(TEXT("Variable"))
38 Объявляет — FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromExternalVariable(InExternalVariable);
39 Записывает в MenuIcon значение UK2Node_Variable::GetVarIconFromPinType(PinType, MenuIconTint)
```

<a id="sym-738988"></a>

## URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.cpp, строка 42 · function

```
URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner(FRigVMEditorAssetInterfacePtr InBlueprint,URigVMGraph * InGraphOwner,const FRigVMGraphVariableDescription & InLocalVariable,bool bInIsGetter,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

AST · строки 42–49

```
45 Инициализирует — : URigVMEdGraphVariableNodeSpawner(InBlueprint, InLocalVariable.ToExternalVariable(), bInIsGetter, InMenuDesc, InCategory, InTooltip)
47 Записывает в bIsLocalVariable значение true
48 Записывает в GraphOwner значение InGraphOwner
```

<a id="sym-738989"></a>

## URigVMEdGraphVariableNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.cpp, строка 51 · function

```
bool URigVMEdGraphVariableNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

AST · строки 51–86

```
53 Если (URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut(InAssets, InGraphs, InPins))
55   Возвращает true
58 Если (Blueprint.IsValid())
60   Если (!InAssets.Contains(Blueprint.GetObject()))
62     Возвращает true
65   Если (bIsLocalVariable)
67     Объявляет — bool bIsFiltered = true;
68     Если (InGraphs.Num() == 1 && GraphOwner.IsValid())
70       Если (URigVMEdGraph* Graph = Cast<URigVMEdGraph>(InGraphs[0]))
72         Если (GraphOwner.Get() == Graph->GetModel())
74           Записывает в bIsFiltered значение false
79     Если (bIsFiltered)
81       Возвращает true
85 Возвращает false
```

<a id="sym-738990"></a>

## URigVMEdGraphVariableNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.cpp, строка 88 · function

```
FString URigVMEdGraphVariableNodeSpawner::GetSpawnerSignature() const
```

AST · строки 88–91

```
90 Возвращает FString("ExternalVariable=" + ExternalVariable.GetName().ToString())
```

<a id="sym-738991"></a>

## URigVMEdGraphVariableNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.cpp, строка 93 · function

```
URigVMEdGraphNode * URigVMEdGraphVariableNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

AST · строки 93–183

```
95 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
97 Объявляет — bool const bIsTemplateNode = FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph);
100 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(ParentGraph);
101 Если (RigGraph == nullptr)
101   Возвращает nullptr
102 Объявляет — FRigVMEditorAssetInterfacePtr RigBlueprint = FRigVMBlueprintUtils::FindAssetForGraph(ParentGraph);
103 Вызывает check(RigBlueprint)
105 Объявляет — FName MemberName = NAME_None;
107 Ветка препроцессора — #if WITH_EDITOR
108   Если (GEditor && !bIsTemplateNode)
110     Вызывает GEditor->CancelTransaction(0)
114 Объявляет — FString ObjectPath;
115 Если (ExternalVariable.GetCPPTypeObject())
117   Записывает в ObjectPath значение ExternalVariable.GetCPPTypeObject()->GetPathName()
120 Объявляет — const FString TypeName = ExternalVariable.GetExtendedCPPType().ToString();
122 Объявляет — FString NodeName;
123 Если (bIsTemplateNode)
129   Объявляет — static constexpr TCHAR VariableNodeNameFormat[] = TEXT("VariableNode_%s_%s");
130   Объявляет — static const FString GetterPrefix = TEXT("Getter");
131   Объявляет — static const FString SetterPrefix = TEXT("Setter");
132   Записывает в NodeName значение FString::Printf(VariableNodeNameFormat, bIsGetter ? *GetterPrefix : *SetterPrefix, *ExternalVariable.GetName().ToString())
134   Объявляет — TArray<FPinInfo> Pins;
136   Если (!bIsGetter)
138     Объявляет — static UScriptStruct* ExecuteScriptStruct = FRigVMExecuteContext::StaticStruct();
139     Объявляет — static const FLazyName ExecuteStructName(*ExecuteScriptStruct->GetStructCPPName());
140     Вызывает Pins.Emplace(FRigVMStruct::ExecuteName, ERigVMPinDirection::IO, ExecuteStructName, ExecuteScriptStruct)
143   Вызывает Pins.Emplace( URigVMVariableNode::ValueName, bIsGetter ? ERigVMPinDirection::Output : ERigVMPinDirection::Input, ExternalVariable.GetExtendedCPPType(), const_cast<UObject*>(ExternalVariable.GetCPPTypeObject()))
149   Возвращает SpawnTemplateNode(ParentGraph, Pins, *NodeName)
152 Объявляет — URigVMController* Controller = RigBlueprint->GetController(ParentGraph);
153 Вызывает Controller->OpenUndoBracket(TEXT("Add Variable"))
155 Если (URigVMNode* ModelNode = Controller->AddVariableNodeFromObjectPath(ExternalVariable.GetName(), TypeName, ObjectPath, bIsGetter, FString(), Location, NodeName, true, true))
157   Перебор — for (UEdGraphNode* Node : ParentGraph->Nodes)
159     Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Node))
161       Если (RigNode->GetModelNodeName() == ModelNode->GetFName())
163         Записывает в NewNode значение RigNode
164         Выходит из ближайшего цикла или switch — break;
169   Если (NewNode)
171     Вызывает Controller->ClearNodeSelection(true)
172     Вызывает Controller->SelectNode(ModelNode, true, true)
174   Вызывает Controller->CloseUndoBracket()
176 Иначе
178   Вызывает Controller->CancelUndoBracket()
182 Возвращает NewNode
```

<a id="sym-738992"></a>

## FRigVMEdGraphConnectionDrawingPolicy::SetIncompatiblePinDrawState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 12 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::SetIncompatiblePinDrawState(const TSharedPtr<SGraphPin> & StartPin,const TSet<TSharedRef<SWidget>> & VisiblePins)
```

AST · строки 12–27

```
14 Объявляет — UEdGraphPin* Pin = StartPin->GetPinObj();
15 Если (Pin != nullptr)
17   Объявляет — URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Pin->GetOwningNode());
18   Если (RigNode)
20     Если (URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(Pin->GetName()))
22       Вызывает ModelPin->GetGraph()->PrepareCycleChecking(ModelPin->GetPinForLink(), Pin->Direction == EGPD_Input)
26 Вызывает FKismetConnectionDrawingPolicy::SetIncompatiblePinDrawState(StartPin, VisiblePins)
```

<a id="sym-738993"></a>

## FRigVMEdGraphConnectionDrawingPolicy::ResetIncompatiblePinDrawState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 29 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::ResetIncompatiblePinDrawState(const TSet<TSharedRef<SWidget>> & VisiblePins)
```

AST · строки 29–48

```
31 Если (VisiblePins.Num() > 0)
33   Объявляет — TSharedRef<SWidget> WidgetRef = *VisiblePins.begin();
34   Объявляет — const SGraphPin* PinWidget = (const SGraphPin*)&WidgetRef.Get();
35   Объявляет — UEdGraphPin* Pin = PinWidget->GetPinObj();
36   Если (Pin != nullptr)
38     Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Pin->GetOwningNode()))
40       Если (URigVMGraph* ModelGraph = RigNode->GetModel())
42         Вызывает ModelGraph->PrepareCycleChecking(nullptr, true)
47 Вызывает FKismetConnectionDrawingPolicy::ResetIncompatiblePinDrawState(VisiblePins)
```

<a id="sym-738994"></a>

## FRigVMEdGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 50 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

AST · строки 50–83

```
52 Вызывает FKismetConnectionDrawingPolicy::BuildPinToPinWidgetMap(InPinGeometries)
55 Цикл — for (TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator ConnectorIt(InPinGeometries); ConnectorIt; ++ConnectorIt)
57   Операция — struct Local { static void AddSubPins_Recursive(UEdGraphPin* PinObj, TMap<UEdGraphPin*, TSharedPtr<SGraphPin>>& InPinToPinWidgetMap, TSharedPtr<SGraphPin>& InGraphPinWidget) { if (PinObj) { for(UEdGraphPin* SubPin : PinObj->SubPins) { // Only add to the pin-to-pin widget map if the sub-pin widget is not there already TSharedPtr<SGraphPin>* SubPinWidgetPtr = InPinToPinWidgetMap.Find(SubPin); if(SubPinWidgetPtr == nullptr) { SubPinWidgetPtr = &InGraphPinWidget; } TSharedPtr<SGraphPin> PinWidgetPtr = *SubPinWidgetPtr; InPinToPinWidgetMap.Add(SubPin, PinWidgetPtr); AddSubPins_Recursive(SubPin, InPinToPinWidgetMap, PinWidgetPtr); } } } }
80   Объявляет — TSharedPtr<SGraphPin> GraphPinWidget = StaticCastSharedRef<SGraphPin>(ConnectorIt.Key());
81   Вызывает Local::AddSubPins_Recursive(GraphPinWidget->GetPinObj(), PinToPinWidgetMap, GraphPinWidget)
```

<a id="sym-738995"></a>

## FRigVMEdGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap::Local::AddSubPins_Recursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 59 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap::Local::AddSubPins_Recursive(UEdGraphPin * PinObj,TMap<UEdGraphPin *,TSharedPtr<SGraphPin>> & InPinToPinWidgetMap,TSharedPtr<SGraphPin> & InGraphPinWidget)
```

AST · строки 59–77

```
61 Если (PinObj)
63   Перебор — for(UEdGraphPin* SubPin : PinObj->SubPins)
66     Объявляет — TSharedPtr<SGraphPin>* SubPinWidgetPtr = InPinToPinWidgetMap.Find(SubPin);
67     Если (SubPinWidgetPtr == nullptr)
69       Записывает в SubPinWidgetPtr значение &InGraphPinWidget
72     Объявляет — TSharedPtr<SGraphPin> PinWidgetPtr = *SubPinWidgetPtr;
73     Вызывает InPinToPinWidgetMap.Add(SubPin, PinWidgetPtr)
74     Вызывает AddSubPins_Recursive(SubPin, InPinToPinWidgetMap, PinWidgetPtr)
```

<a id="sym-738996"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 85 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 85–149

```
87 Объявляет — auto DrawPin = [this, &ArrangedNodes](UEdGraphPin* ThePin, TSharedRef<SWidget>& InSomePinWidget) { if (ThePin->Direction == EGPD_Output) { for (int32 LinkIndex=0; LinkIndex < ThePin->LinkedTo.Num(); ++LinkIndex) { FArrangedWidget* LinkStartWidgetGeometry = nullptr; FArrangedWidget* LinkEndWidgetGeometry = nullptr; UEdGraphPin* TargetPin = ThePin->LinkedTo[LinkIndex]; DetermineLinkGeometry(ArrangedNodes, InSomePinWidget, ThePin, TargetPin, /*out*/ LinkStartWidgetGeometry, /*out*/ LinkEndWidgetGeometry); if (( LinkEndWidgetGeometry && LinkStartWidgetGeometry ) && !IsConnectionCulled( *LinkStartWidgetGeometry, *LinkEndWidgetGeometry )) { FConnectionParams Params; DetermineWiringStyle(ThePin, TargetPin, /*inout*/ Params); if(UseLowDetailConnections()) { const float StartFudgeX = 4.0f; const float EndFudgeX = 4.0f; const FVector2D StartPoint = FGeometryHelper::VerticalMiddleRightOf(LinkStartWidgetGeometry->Geometry) - FVector2D(StartFudgeX, 0.0f); const FVector2D EndPoint = FGeometryHelper::VerticalMiddleLeftOf(LinkEndWidgetGeometry->Geometry) - FVector2D(EndFudgeX, 0); static TArray<FVector2D> LinePoints; LinePoints.SetNum(2); LinePoints[0] = StartPoint; LinePoints[1] = EndPoint; FSlateDrawElement::MakeLines(DrawElementsList, WireLayerID, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, Params.WireColor); } else { DrawSplineWithArrow(LinkStartWidgetGeometry->Geometry, LinkEndWidgetGeometry->Geometry, Params); } } } } };
129 Цикл — for (TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator ConnectorIt(InPinGeometries); ConnectorIt; ++ConnectorIt)
131   Объявляет — TSharedRef<SWidget> SomePinWidget = ConnectorIt.Key();
132   Объявляет — SGraphPin& PinWidget = static_cast<SGraphPin&>(SomePinWidget.Get());
134   Операция — struct Local { static void DrawSubPins_Recursive(UEdGraphPin* PinObj, TSharedRef<SWidget>& InSomePinWidget, const TFunctionRef<void(UEdGraphPin* Pin, TSharedRef<SWidget>& PinWidget)>& DrawPinFunction) { DrawPinFunction(PinObj, InSomePinWidget); for(UEdGraphPin* SubPin : PinObj->SubPins) { DrawSubPins_Recursive(SubPin, InSomePinWidget, DrawPinFunction); } } }
147   Вызывает Local::DrawSubPins_Recursive(PinWidget.GetPinObj(), SomePinWidget, DrawPin)
```

<a id="sym-738997"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries::__anon745a1e690102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 88 · function

```
FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries::__anon745a1e690102(UEdGraphPin* ThePin, TSharedRef<SWidget>& InSomePinWidget)
```

Лямбда AST · строки 88–127

```
87 Захват лямбды — [this, &ArrangedNodes]
89 Если (ThePin->Direction == EGPD_Output)
91   Цикл — for (int32 LinkIndex=0; LinkIndex < ThePin->LinkedTo.Num(); ++LinkIndex)
93     Объявляет — FArrangedWidget* LinkStartWidgetGeometry = nullptr;
94     Объявляет — FArrangedWidget* LinkEndWidgetGeometry = nullptr;
96     Объявляет — UEdGraphPin* TargetPin = ThePin->LinkedTo[LinkIndex];
98     Вызывает DetermineLinkGeometry(ArrangedNodes, InSomePinWidget, ThePin, TargetPin, /*out*/ LinkStartWidgetGeometry, /*out*/ LinkEndWidgetGeometry)
100     Если (( LinkEndWidgetGeometry && LinkStartWidgetGeometry ) && !IsConnectionCulled( *LinkStartWidgetGeometry, *LinkEndWidgetGeometry ))
102       Объявляет — FConnectionParams Params;
103       Вызывает DetermineWiringStyle(ThePin, TargetPin, /*inout*/ Params)
105       Если (UseLowDetailConnections())
107         Объявляет — const float StartFudgeX = 4.0f;
108         Объявляет — const float EndFudgeX = 4.0f;
110         Объявляет — const FVector2D StartPoint = FGeometryHelper::VerticalMiddleRightOf(LinkStartWidgetGeometry->Geometry) - FVector2D(StartFudgeX, 0.0f);
111         Объявляет — const FVector2D EndPoint = FGeometryHelper::VerticalMiddleLeftOf(LinkEndWidgetGeometry->Geometry) - FVector2D(EndFudgeX, 0);
113         Объявляет — static TArray<FVector2D> LinePoints;
114         Вызывает LinePoints.SetNum(2)
115         Записывает в LinePoints[0] значение StartPoint
116         Записывает в LinePoints[1] значение EndPoint
118         Вызывает FSlateDrawElement::MakeLines(DrawElementsList, WireLayerID, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, Params.WireColor)
120       Иначе
122         Вызывает DrawSplineWithArrow(LinkStartWidgetGeometry->Geometry, LinkEndWidgetGeometry->Geometry, Params)
```

<a id="sym-738998"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries::Local::DrawSubPins_Recursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 136 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries::Local::DrawSubPins_Recursive(UEdGraphPin * PinObj,TSharedRef<SWidget> & InSomePinWidget,const TFunctionRef<void (UEdGraphPin * Pin,TSharedRef<SWidget> & PinWidget)> & DrawPinFunction)
```

AST · строки 136–144

```
138 Вызывает DrawPinFunction(PinObj, InSomePinWidget)
140 Перебор — for(UEdGraphPin* SubPin : PinObj->SubPins)
142   Вызывает DrawSubPins_Recursive(SubPin, InSomePinWidget, DrawPinFunction)
```

<a id="sym-738999"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DetermineLinkGeometry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 151 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

AST · строки 151–169

```
160 Если (TSharedPtr<SGraphPin>* pOutputWidget = PinToPinWidgetMap.Find(OutputPin))
162   Записывает в StartWidgetGeometry значение PinGeometries->Find((*pOutputWidget).ToSharedRef())
165 Если (TSharedPtr<SGraphPin>* pInputWidget = PinToPinWidgetMap.Find(InputPin))
167   Записывает в EndWidgetGeometry значение PinGeometries->Find((*pInputWidget).ToSharedRef())
```

<a id="sym-739000"></a>

## FRigVMEdGraphConnectionDrawingPolicy::ShouldChangeTangentForReouteControlPoint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 171 · function

```
bool FRigVMEdGraphConnectionDrawingPolicy::ShouldChangeTangentForReouteControlPoint(URigVMEdGraphNode * Node)
```

AST · строки 171–218

```
173 Объявляет — bool bPinReversed = false;
174 Объявляет — int32 InputPin = 0, OutputPin = 0;
175 Если (Node->ShouldDrawNodeAsControlPointOnly(InputPin, OutputPin))
177   Если (bool* pResult = RerouteNodeToReversedDirectionMap.Find(Node))
180     Возвращает *pResult
182   Иначе
184     Объявляет — FVector2f AverageLeftPin;
185     Объявляет — FVector2f AverageRightPin;
186     Объявляет — FVector2f CenterPin;
188     Объявляет — const TArray<UEdGraphPin*>& Pins = Node->GetAllPins();
191     Объявляет — bool bCenterValid = FindPinCenter(Pins[OutputPin], /*out*/ CenterPin);
193     Объявляет — bool bLeftValid = GetAverageConnectedPositionForPin(Pins[InputPin], AverageLeftPin);
194     Объявляет — bool bRightValid = GetAverageConnectedPositionForPin(Pins[OutputPin], AverageRightPin);
196     Если (bLeftValid && bRightValid)
198       Записывает в bPinReversed значение AverageRightPin.X < AverageLeftPin.X
200     Иначе
200       Если (bCenterValid)
202         Если (bLeftValid)
204           Записывает в bPinReversed значение CenterPin.X < AverageLeftPin.X
206         Иначе
206           Если (bRightValid)
208             Записывает в bPinReversed значение AverageRightPin.X < CenterPin.X
213     Вызывает RerouteNodeToReversedDirectionMap.Add(Node, bPinReversed)
217 Возвращает bPinReversed
```

