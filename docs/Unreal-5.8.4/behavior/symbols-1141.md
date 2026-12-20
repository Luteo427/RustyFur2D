# Записи 1140001–1141000

[По модулям](README.md) · [Предыдущий том](symbols-1140.md) · [Следующий том](symbols-1142.md)

<a id="sym-1140001"></a>

## FBlueprintEditorUtils::SetBlueprintVariableMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1160 · prototype

```
void FBlueprintEditorUtils::SetBlueprintVariableMetaData(UBlueprint * Blueprint,const FName & VarName,const UStruct * InLocalVarScope,const FName & MetaDataKey,const FString & MetaDataValue)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129244)

Комментарий исходника

```
Sets a metadata key/value on the specified variable

@param Blueprint				The Blueprint to find the variable in
@param VarName				Name of the variable
@param InLocalVarScope		Local variable's scope, if looking to modify a local variable
@param MetaDataKey			Key name for the metadata to change
@param MetaDataValue			Value to change the metadata to
```

<a id="sym-1140002"></a>

## FBlueprintEditorUtils::GetBlueprintVariableMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1171 · prototype

```
bool FBlueprintEditorUtils::GetBlueprintVariableMetaData(const UBlueprint * Blueprint,const FName & VarName,const UStruct * InLocalVarScope,const FName & MetaDataKey,FString & OutMetaDataValue)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129245)

Комментарий исходника

```
Get a metadata key/value on the specified variable, or timeline if it exists, returning false if it does not exist

@param Blueprint				The Blueprint to find the variable in
@param VarName				Name of the variable
@param InLocalVarScope		Local variable's scope, if looking to modify a local variable
@param MetaDataKey			Key name for the metadata to change
@param OutMetaDataValue		Value of the metadata
@return						TRUE if finding the metadata was successful
```

<a id="sym-1140003"></a>

## FBlueprintEditorUtils::RemoveBlueprintVariableMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1179 · prototype

```
void FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(UBlueprint * Blueprint,const FName & VarName,const UStruct * InLocalVarScope,const FName & MetaDataKey)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129246)

Комментарий исходника

```
Clear metadata key on specified variable, or timeline
@param Blueprint				The Blueprint to find the variable in
@param VarName				Name of the variable
@param InLocalVarScope		Local variable's scope, if looking to modify a local variable
@param MetaDataKey			Key name for the metadata to change
```

<a id="sym-1140004"></a>

## FBlueprintEditorUtils::SetBlueprintVariableCategory

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1190 · prototype

```
void FBlueprintEditorUtils::SetBlueprintVariableCategory(UBlueprint * Blueprint,const FName & VarName,const UStruct * InLocalVarScope,const FText & NewCategory,bool bDontRecompile=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129247)

Комментарий исходника

```
Sets the custom category on the variable with the specified name.
@note: Will not change the category for variables defined via native classes.

@param	VarName				Name of the variable
@param	InLocalVarScope		Local variable's scope, if looking to modify a local variable
@param	VarCategory			The new value of the custom category for the variable
@param	bDontRecompile		If true, the blueprint will not be marked as modified, and will not be recompiled.
```

<a id="sym-1140005"></a>

## FBlueprintEditorUtils::SetBlueprintFunctionOrMacroCategory

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1201 · prototype

```
void FBlueprintEditorUtils::SetBlueprintFunctionOrMacroCategory(UEdGraph * Graph,const FText & NewCategory,bool bDontRecompile=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129249)

Комментарий исходника

```
Sets the custom category on the function or macro
@note: Will not change the category for functions defined via native classes.

@param	Graph				Graph associated with the function or macro
@param	NewCategory			The new value of the custom category for the function
@param	bDontRecompile		If true, the blueprint will not be marked as modified, and will not be recompiled.
```

<a id="sym-1140006"></a>

## FBlueprintEditorUtils::GetAnimGraphRoot

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1209 · prototype

```
UAnimGraphNode_Root * FBlueprintEditorUtils::GetAnimGraphRoot(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129250)

Комментарий исходника

```
Helper function to grab the root node from an anim graph. 
Asserts if anything other than 1 node is found in an anim graph.
@param	InGraph		The graph to check
@return the one and only root, if this is an anim graph, or null otherwise
```

<a id="sym-1140007"></a>

## FBlueprintEditorUtils::SetAnimationGraphLayerGroup

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1218 · prototype

```
void FBlueprintEditorUtils::SetAnimationGraphLayerGroup(UEdGraph * InGraph,const FText & InGroupName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129251)

Комментарий исходника

```
Sets the layer group on the anim graph
@note: Will not change the category for functions defined via native classes.

@param	InGraph				Graph associated with the layer
@param	InGroupName			The new value of the group for the layer
```

<a id="sym-1140008"></a>

## FBlueprintEditorUtils::FindIndexOfGraphInParent

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1221 · prototype

```
int32 FBlueprintEditorUtils::FindIndexOfGraphInParent(UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129252)

Комментарий исходника

```
Finds the index of the specified graph (function or macro) in the parent (if it is not reorderable, then we will return INDEX_NONE)
```

<a id="sym-1140009"></a>

## FBlueprintEditorUtils::MoveGraphBeforeOtherGraph

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1224 · prototype

```
bool FBlueprintEditorUtils::MoveGraphBeforeOtherGraph(UEdGraph * Graph,int32 NewIndex,bool bDontRecompile)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129253)

Комментарий исходника

```
Reorders the specified graph (function or macro) to be at the new index in the parent (moving whatever was there to be after it), assuming it is reorderable and that is a valid index
```

<a id="sym-1140010"></a>

## FBlueprintEditorUtils::GetBlueprintVariableCategory

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1233 · prototype

```
FText FBlueprintEditorUtils::GetBlueprintVariableCategory(UBlueprint * Blueprint,const FName & VarName,const UStruct * InLocalVarScope)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129254)

Комментарий исходника

```
Gets the custom category on the variable with the specified name.

@param	VarName				Name of the variable
@param	InLocalVarScope		Local variable's scope, if looking to modify a local variable
@return						The custom category (None indicates the name will be the same as the blueprint)
```

<a id="sym-1140011"></a>

## FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1236 · prototype

```
uint64 * FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(UBlueprint * Blueprint,const FName & VarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129255)

Комментарий исходника

```
Gets pointer to PropertyFlags of variable
```

<a id="sym-1140012"></a>

## FBlueprintEditorUtils::GetVariableFromOnRepFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1239 · prototype

```
FBPVariableDescription * FBlueprintEditorUtils::GetVariableFromOnRepFunction(UBlueprint * Blueprint,FName FuncName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129256)

Комментарий исходника

```
Gets the variable linked to a RepNotify function, returns nullptr if not found
```

<a id="sym-1140013"></a>

## FBlueprintEditorUtils::GetBlueprintVariableRepNotifyFunc

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1242 · prototype

```
FName FBlueprintEditorUtils::GetBlueprintVariableRepNotifyFunc(UBlueprint * Blueprint,const FName & VarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129257)

Комментарий исходника

```
Get RepNotify function name of variable
```

<a id="sym-1140014"></a>

## FBlueprintEditorUtils::SetBlueprintVariableRepNotifyFunc

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1245 · prototype

```
void FBlueprintEditorUtils::SetBlueprintVariableRepNotifyFunc(UBlueprint * Blueprint,const FName & VarName,const FName & RepNotifyFunc)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129258)

Комментарий исходника

```
Set RepNotify function of variable
```

<a id="sym-1140015"></a>

## FBlueprintEditorUtils::IsVariableCreatedByBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1248 · prototype

```
bool FBlueprintEditorUtils::IsVariableCreatedByBlueprint(UBlueprint * InBlueprint,FProperty * InVariableProperty)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129223)

Комментарий исходника

```
Returns TRUE if the variable was created by the Blueprint
```

<a id="sym-1140016"></a>

## FBlueprintEditorUtils::FindNewVariableIndex

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1257 · prototype

```
int32 FBlueprintEditorUtils::FindNewVariableIndex(const UBlueprint * Blueprint,const FName & InName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129224)

Комментарий исходника

```
Find the index of a variable first declared in this blueprint. Returns INDEX_NONE if not found.

@param	InName	Name of the variable to find.

@return	The index of the variable, or INDEX_NONE if it wasn't introduced in this blueprint.
```

<a id="sym-1140017"></a>

## FBlueprintEditorUtils::FindNewVariableIndexAndBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1268 · prototype

```
int32 FBlueprintEditorUtils::FindNewVariableIndexAndBlueprint(UBlueprint * InBlueprint,FName InName,UBlueprint * & OutFoundBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129225)

Комментарий исходника

```
Find the index of a variable first declared in this blueprint or its parents. Returns INDEX_NONE if not found.

@param   InBlueprint         Blueprint to begin search in (will search parents as well)
@param	InName	            Name of the variable to find.
@param   OutFoundBlueprint   Blueprint where the variable was eventually found

@return	The index of the variable, or INDEX_NONE if it wasn't introduced in this blueprint.
```

<a id="sym-1140018"></a>

## FBlueprintEditorUtils::FindLocalVariableIndex

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1279 · prototype

```
int32 FBlueprintEditorUtils::FindLocalVariableIndex(const UBlueprint * Blueprint,UStruct * VariableScope,const FName & InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129226)

Комментарий исходника

```
Find the index of a local variable declared in this blueprint. Returns INDEX_NONE if not found.

@param	VariableScope	Struct of owning function.

@param	InVariableName	Name of the variable to find.

@return	The index of the variable, or INDEX_NONE if it wasn't introduced in this blueprint.
```

<a id="sym-1140019"></a>

## FBlueprintEditorUtils::MoveVariableBeforeVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1282 · prototype

```
bool FBlueprintEditorUtils::MoveVariableBeforeVariable(UBlueprint * Blueprint,UStruct * VariableScope,FName VarNameToMove,FName TargetVarName,bool bDontRecompile)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129228)

Комментарий исходника

```
Change the order of variables in the Blueprint by placing a variable before the target variable.
```

<a id="sym-1140020"></a>

## FBlueprintEditorUtils::MoveVariableAfterVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1285 · prototype

```
bool FBlueprintEditorUtils::MoveVariableAfterVariable(UBlueprint * Blueprint,UStruct * VariableScope,FName VarNameToMove,FName TargetVarName,bool bDontRecompile)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129229)

Комментарий исходника

```
Change the order of variables in the Blueprint by placing a variable after the target variable.
```

<a id="sym-1140021"></a>

## FBlueprintEditorUtils::FindTimelineIndex

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1294 · prototype

```
int32 FBlueprintEditorUtils::FindTimelineIndex(const UBlueprint * Blueprint,const FName & InName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129230)

Комментарий исходника

```
Find the index of a timeline first declared in this blueprint. Returns INDEX_NONE if not found.

@param	InName	Name of the variable to find.

@return	The index of the variable, or INDEX_NONE if it wasn't introduced in this blueprint.
```

<a id="sym-1140022"></a>

## FBlueprintEditorUtils::GetSCSVariableNameList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1301 · prototype

```
void FBlueprintEditorUtils::GetSCSVariableNameList(const UBlueprint * Blueprint,TSet<FName> & VariableNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129231)

Комментарий исходника

```
Gets a list of SCS node variable names for the given blueprint.

@param [in,out]	VariableNames		The list of variable names for the SCS node array.
```

<a id="sym-1140023"></a>

## FBlueprintEditorUtils::GetSCSVariableNameList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1308 · prototype

```
void FBlueprintEditorUtils::GetSCSVariableNameList(const UBlueprintGeneratedClass * BPGC,TSet<FName> & VariableNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129232)

Комментарий исходника

```
Gets a list of SCS node variable names for the given BPGC.

@param [in,out]	VariableNames		The list of variable names for the SCS node array.
```

<a id="sym-1140024"></a>

## FBlueprintEditorUtils::GetSCSVariableNameList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1315 · prototype

```
void FBlueprintEditorUtils::GetSCSVariableNameList(const USimpleConstructionScript * SCS,TSet<FName> & VariableNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129233)

Комментарий исходника

```
Gets a list of SCS node variable names for the given SCS.

@param [in,out]	VariableNames		The list of variable names for the SCS node array.
```

<a id="sym-1140025"></a>

## FBlueprintEditorUtils::GetImplementingBlueprintsFunctionNameList

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1323 · prototype

```
void FBlueprintEditorUtils::GetImplementingBlueprintsFunctionNameList(const UBlueprint * Blueprint,TSet<FName> & FunctionNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129234)

Комментарий исходника

```
Gets a list of function names in blueprints that implement the interface defined by the given blueprint.

@param [in,out]	Blueprint			The interface blueprint to check.
@param [in,out]	VariableNames		The list of function names for implementing blueprints.
```

<a id="sym-1140026"></a>

## FBlueprintEditorUtils::FindSCS_Node

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1331 · prototype

```
USCS_Node * FBlueprintEditorUtils::FindSCS_Node(const UBlueprint * Blueprint,const FName InName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129235)

Комментарий исходника

```
Finds an SCSNode by variable name

@param	InName	Name of the variable to find.
@return	The SCS Node that corresponds to the variable name or null if one is not found
```

<a id="sym-1140027"></a>

## FBlueprintEditorUtils::IsVariableComponent

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1334 · prototype

```
bool FBlueprintEditorUtils::IsVariableComponent(const FBPVariableDescription & Variable)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129303)

Комментарий исходника

```
Returns whether or not the specified member var is a component
```

<a id="sym-1140028"></a>

## FBlueprintEditorUtils::IsVariableUsed

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1337 · prototype

```
bool FBlueprintEditorUtils::IsVariableUsed(const UBlueprint * VariableBlueprint,const FName & VariableName,const UEdGraph * LocalGraphScope=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129305)

Комментарий исходника

```
Indicates if the variable is used on any graphs in this Blueprint
```

<a id="sym-1140029"></a>

## FBlueprintEditorUtils::IsFunctionUsed

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1340 · prototype

```
bool FBlueprintEditorUtils::IsFunctionUsed(const UBlueprint * FunctionBlueprint,const FName & FunctionName,const UEdGraph * LocalGraphScope=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129311)

Комментарий исходника

```
Indicates if the function is used on any graphs in this Blueprint
```

<a id="sym-1140030"></a>

## FBlueprintEditorUtils::PropertyValueFromString

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1346 · prototype

```
bool FBlueprintEditorUtils::PropertyValueFromString(const FProperty * Property,const FString & StrValue,uint8 * Container,UObject * OwningObject=nullptr,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129402)

Комментарий исходника

```
Copies the value from the passed in string into a property. ContainerMem points to the Struct or Class containing Property 
NOTE: This function does not work correctly with static arrays.
```

<a id="sym-1140031"></a>

## FBlueprintEditorUtils::PropertyValueFromString_Direct

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1352 · prototype

```
bool FBlueprintEditorUtils::PropertyValueFromString_Direct(const FProperty * Property,const FString & StrValue,uint8 * DirectValue,UObject * OwningObject=nullptr,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129403)

Комментарий исходника

```
Copies the value from the passed in string into a property. DirectValue is the raw memory address of the property value 
NOTE: This function does not work correctly with static arrays.
```

<a id="sym-1140032"></a>

## FBlueprintEditorUtils::PropertyValueToString

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1358 · prototype

```
bool FBlueprintEditorUtils::PropertyValueToString(const FProperty * Property,const uint8 * Container,FString & OutForm,UObject * OwningObject=nullptr,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129404)

Комментарий исходника

```
Copies the value from a property into the string OutForm. ContainerMem points to the Struct or Class containing Property 
NOTE: This function does not work correctly with static arrays.
```

<a id="sym-1140033"></a>

## FBlueprintEditorUtils::PropertyValueToString_Direct

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1364 · prototype

```
bool FBlueprintEditorUtils::PropertyValueToString_Direct(const FProperty * Property,const uint8 * DirectValue,FString & OutForm,UObject * OwningObject=nullptr,int32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129405)

Комментарий исходника

```
Copies the value from a property into the string OutForm. DirectValue is the raw memory address of the property value 
NOTE: This function does not work correctly with static arrays.
```

<a id="sym-1140034"></a>

## FBlueprintEditorUtils::PostEditChangeBlueprintActors

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1367 · prototype

```
void FBlueprintEditorUtils::PostEditChangeBlueprintActors(UBlueprint * Blueprint,bool bComponentEditChange=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129395)

Комментарий исходника

```
Call PostEditChange() on all Actors based on the given Blueprint
```

<a id="sym-1140035"></a>

## FBlueprintEditorUtils::IsPropertyPrivate

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1370 · prototype

```
bool FBlueprintEditorUtils::IsPropertyPrivate(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129396)

Комментарий исходника

```
@return whether a property is private or not (whether native or via BP metadata)
```

<a id="sym-1140036"></a>

## FBlueprintEditorUtils::IsPropertyWritableInBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1382 · prototype

```
EPropertyWritableState FBlueprintEditorUtils::IsPropertyWritableInBlueprint(const UBlueprint * Blueprint,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129397)

Комментарий исходника

```
Returns an enumeration indicating if the property can be written to by the given Blueprint
```

<a id="sym-1140037"></a>

## FBlueprintEditorUtils::IsPropertyReadableInBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1393 · prototype

```
EPropertyReadableState FBlueprintEditorUtils::IsPropertyReadableInBlueprint(const UBlueprint * Blueprint,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129398)

Комментарий исходника

```
Returns an enumeration indicating if the property can be read by the given Blueprint
```

<a id="sym-1140038"></a>

## FBlueprintEditorUtils::UpdateRootComponentReference

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1396 · prototype

```
void FBlueprintEditorUtils::UpdateRootComponentReference(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129359)

Комментарий исходника

```
Ensures that the CDO root component reference is valid for Actor-based Blueprints
```

<a id="sym-1140039"></a>

## FBlueprintEditorUtils::IsSCSComponentProperty

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1399 · prototype

```
bool FBlueprintEditorUtils::IsSCSComponentProperty(FObjectProperty * MemberProperty)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129360)

Комментарий исходника

```
Determines if this property is associated with a component that would be displayed in the SCS editor
```

<a id="sym-1140040"></a>

## FBlueprintEditorUtils::FindUCSComponentTemplate

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1402 · prototype

```
UActorComponent * FBlueprintEditorUtils::FindUCSComponentTemplate(const FComponentKey & ComponentKey,const FName & TemplateName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129361)

Комментарий исходника

```
Attempts to match up the FComponentKey with a ComponentTemplate from the Blueprint's UCS. Will fall back to try matching the given template name if the key cannot be used.
```

<a id="sym-1140041"></a>

## FBlueprintEditorUtils::PropagateNativizationSetting

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1406 · function

```
bool FBlueprintEditorUtils::PropagateNativizationSetting(UBlueprint * Blueprint)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1406–1406

```
1406 Возвращает false
```

<a id="sym-1140042"></a>

## FBlueprintEditorUtils::FindNativizationDependencies

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1410 · function

```
void FBlueprintEditorUtils::FindNativizationDependencies(UBlueprint * Blueprint,TArray<UClass * > & NativizeDependenciesOut)
```

AST · строки 1410–1410

```
1410 Пустое тело функции.
```

<a id="sym-1140043"></a>

## FBlueprintEditorUtils::ShouldNativizeImplicitly

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1414 · function

```
bool FBlueprintEditorUtils::ShouldNativizeImplicitly(const UBlueprint * Blueprint)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1414–1414

```
1414 Возвращает false
```

<a id="sym-1140044"></a>

## FBlueprintEditorUtils::FindInterfaceGraphGuid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1425 · prototype

```
FGuid FBlueprintEditorUtils::FindInterfaceGraphGuid(const FName & GraphName,const UClass * InterfaceClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129325)

Комментарий исходника

```
Find the interface Guid for a graph if it exists.

@param	GraphName		The graph name to find a GUID for.
@param	InterfaceClass	The interface's generated class.
```

<a id="sym-1140045"></a>

## FBlueprintEditorUtils::FindInterfaceFunctionGuid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1433 · prototype

```
FGuid FBlueprintEditorUtils::FindInterfaceFunctionGuid(const UFunction * Function,const UClass * InterfaceClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129326)

Комментарий исходника

```
Find the interface Guid for a function if it exists.

@param	Function		The function to find a graph for.
@param	InterfaceClass	The interface's generated class.
```

<a id="sym-1140046"></a>

## FBlueprintEditorUtils::ImplementNewInterface

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1437 · prototype

```
bool FBlueprintEditorUtils::ImplementNewInterface(UBlueprint * Blueprint,const FName & InterfaceClassName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129328)

Комментарий исходника

```
Add a new interface, and member function graphs to the blueprint
```

<a id="sym-1140047"></a>

## FBlueprintEditorUtils::ImplementNewInterface

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1440 · prototype

```
bool FBlueprintEditorUtils::ImplementNewInterface(UBlueprint * Blueprint,FTopLevelAssetPath InterfaceClassPathName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129327)

Комментарий исходника

```
Add a new interface, and member function graphs to the blueprint
```

<a id="sym-1140048"></a>

## FBlueprintEditorUtils::RemoveInterface

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1444 · prototype

```
void FBlueprintEditorUtils::RemoveInterface(UBlueprint * Blueprint,const FName & InterfaceClassName,bool bPreserveFunctions=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129334)

Комментарий исходника

```
Remove an implemented interface, and its associated member function graphs.  If bPreserveFunctions is true, then the interface will move its functions to be normal implemented blueprint functions
```

<a id="sym-1140049"></a>

## FBlueprintEditorUtils::RemoveInterface

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1447 · prototype

```
void FBlueprintEditorUtils::RemoveInterface(UBlueprint * Blueprint,FTopLevelAssetPath InterfaceClassPathName,bool bPreserveFunctions=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129333)

Комментарий исходника

```
Remove an implemented interface, and its associated member function graphs.  If bPreserveFunctions is true, then the interface will move its functions to be normal implemented blueprint functions
```

<a id="sym-1140050"></a>

## FBlueprintEditorUtils::RemoveInterfaceFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1455 · prototype

```
bool FBlueprintEditorUtils::RemoveInterfaceFunction(UBlueprint * Blueprint,FBPInterfaceDescription & Interface,UFunction * Function,bool bPreserveFunction)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129335)

Комментарий исходника

```
Attempt to remove a function from an interfaces list of function graphs.
Note that this will NOT remove interface events (i.e. functions with no outputs)

@return	True if the function was removed from the blueprint
```

<a id="sym-1140051"></a>

## FBlueprintEditorUtils::PromoteGraphFromInterfaceOverride

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1463 · prototype

```
void FBlueprintEditorUtils::PromoteGraphFromInterfaceOverride(UBlueprint * InBlueprint,UEdGraph * InInterfaceGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129336)

Комментарий исходника

```
Promotes a Graph from being an Interface Override to a full member function

@param InBlueprint			Blueprint the graph is contained within
@param InInterfaceGraph		The graph to promote
```

<a id="sym-1140052"></a>

## FBlueprintEditorUtils::GetInterfaceGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1467 · prototype

```
void FBlueprintEditorUtils::GetInterfaceGraphs(UBlueprint * Blueprint,const FName & InterfaceClassName,TArray<UEdGraph * > & ChildGraphs)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129330)

Комментарий исходника

```
Gets the graphs currently in the blueprint associated with the specified interface
```

<a id="sym-1140053"></a>

## FBlueprintEditorUtils::GetInterfaceGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1470 · prototype

```
void FBlueprintEditorUtils::GetInterfaceGraphs(UBlueprint * Blueprint,FTopLevelAssetPath InterfaceClassPathName,TArray<UEdGraph * > & ChildGraphs)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129329)

Комментарий исходника

```
Gets the graphs currently in the blueprint associated with the specified interface
```

<a id="sym-1140054"></a>

## FBlueprintEditorUtils::IsInterfaceFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1479 · prototype

```
bool FBlueprintEditorUtils::IsInterfaceFunction(UBlueprint * Blueprint,UFunction * Function)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129332)

Комментарий исходника

```
Checks if the given function is a part of an interface on this blueprint

@param Blueprint		The blueprint to consider
@param Function		Function to check if it is an interface or not
@return	True if the given function is implemented as part of an interface
```

<a id="sym-1140055"></a>

## FBlueprintEditorUtils::GetInterfaceFunction

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1492 · prototype

```
UFunction * FBlueprintEditorUtils::GetInterfaceFunction(UBlueprint * Blueprint,const FName FuncName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129331)

Комментарий исходника

```
Get the corresponding UFunction pointer to the name given on the blueprint.
Searches the given blueprints implemented interfaces first, and then looks 
in the parent. 

@param Blueprint		The blueprint to consider
@param FuncName		The name of the function to look for

@return	Corresponding UFunction pointer to the name given; Nullptr if not 
		part of any interfaces
```

<a id="sym-1140056"></a>

## FBlueprintEditorUtils::ConformImplementedInterfaces

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1495 · prototype

```
void FBlueprintEditorUtils::ConformImplementedInterfaces(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129351)

Комментарий исходника

```
Makes sure that all graphs for all interfaces we implement exist, and add if not
```

<a id="sym-1140057"></a>

## FBlueprintEditorUtils::ConformDelegateSignatureGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1498 · prototype

```
void FBlueprintEditorUtils::ConformDelegateSignatureGraphs(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129352)

Комментарий исходника

```
Makes sure that all delegate graphs have a corresponding variable declaration, removing the graph if not
```

<a id="sym-1140058"></a>

## FBlueprintEditorUtils::ConformAllowDeletionFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1501 · prototype

```
void FBlueprintEditorUtils::ConformAllowDeletionFlag(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129354)

Комментарий исходника

```
Makes sure that all function graphs are flagged as bAllowDeletion=true, except for construction script and animgraph:
```

<a id="sym-1140059"></a>

## FBlueprintEditorUtils::PurgeNullGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1504 · prototype

```
void FBlueprintEditorUtils::PurgeNullGraphs(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129339)

Комментарий исходника

```
Makes sure that all NULL graph references are removed from SubGraphs and top-level graph arrays
```

<a id="sym-1140060"></a>

## FBlueprintEditorUtils::RemoveInvalidStructureMemberVariableFromBlueprint

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1507 · prototype

```
void FBlueprintEditorUtils::RemoveInvalidStructureMemberVariableFromBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129340)

Комментарий исходника

```
Removes all invalid structure members from the blueprint - e.g. because they were deleted
```

<a id="sym-1140061"></a>

## FBlueprintEditorUtils::UpdateOutOfDateAnimBlueprints

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1510 · prototype

```
void FBlueprintEditorUtils::UpdateOutOfDateAnimBlueprints(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129355)

Комментарий исходника

```
Handle old AnimBlueprints (state machines in the wrong position, transition graphs with the wrong schema, etc...)
```

<a id="sym-1140062"></a>

## FBlueprintEditorUtils::UpdateOutOfDateCompositeNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1513 · prototype

```
void FBlueprintEditorUtils::UpdateOutOfDateCompositeNodes(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129356)

Комментарий исходника

```
Handle fixing up composite nodes within the blueprint
```

<a id="sym-1140063"></a>

## FBlueprintEditorUtils::UpdateOutOfDateCompositeWithOuter

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1516 · prototype

```
void FBlueprintEditorUtils::UpdateOutOfDateCompositeWithOuter(UBlueprint * Blueprint,UEdGraph * Outer)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129357)

Комментарий исходника

```
Handle fixing up composite nodes within the specified Graph of Blueprint, and correctly setting the Outer
```

<a id="sym-1140064"></a>

## FBlueprintEditorUtils::UpdateComponentTemplates

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1519 · prototype

```
void FBlueprintEditorUtils::UpdateComponentTemplates(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129358)

Комментарий исходника

```
Handle stale components and ensure correct flags are set
```

<a id="sym-1140065"></a>

## FBlueprintEditorUtils::UpdateTransactionalFlags

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1522 · prototype

```
void FBlueprintEditorUtils::UpdateTransactionalFlags(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129362)

Комментарий исходника

```
Handle stale transactional flags on blueprints
```

<a id="sym-1140066"></a>

## FBlueprintEditorUtils::UpdateStalePinWatches

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1525 · prototype

```
void FBlueprintEditorUtils::UpdateStalePinWatches(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129363)

Комментарий исходника

```
Handle stale pin watches
```

<a id="sym-1140067"></a>

## FBlueprintEditorUtils::ClearMacroCosmeticInfoCache

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1528 · prototype

```
void FBlueprintEditorUtils::ClearMacroCosmeticInfoCache(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129365)

Комментарий исходника

```
Updates the cosmetic information cache for macros
```

<a id="sym-1140068"></a>

## FBlueprintEditorUtils::GetCosmeticInfoForMacro

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1531 · prototype

```
FBlueprintMacroCosmeticInfo FBlueprintEditorUtils::GetCosmeticInfoForMacro(UEdGraph * MacroGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129366)

Комментарий исходника

```
Returns the cosmetic information for the specified macro graph, caching it if necessary
```

<a id="sym-1140069"></a>

## FBlueprintEditorUtils::FindFunctionInImplementedInterfaces

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1534 · prototype

```
UFunction * FBlueprintEditorUtils::FindFunctionInImplementedInterfaces(const UBlueprint * Blueprint,const FName & FunctionName,bool * bOutInvalidInterface=nullptr,bool bGetAllInterfaces=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129159)

Комментарий исходника

```
Return the first function from implemented interface with given name
```

<a id="sym-1140070"></a>

## FBlueprintEditorUtils::FindImplementedInterfaces

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1542 · prototype

```
void FBlueprintEditorUtils::FindImplementedInterfaces(const UBlueprint * Blueprint,bool bGetAllInterfaces,TArray<UClass * > & ImplementedInterfaces)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129160)

Комментарий исходника

```
Build a list of all interface classes either implemented by this blueprint or through inheritance
@param		Blueprint				The blueprint to find interfaces for
@param		bGetAllInterfaces		If true, get all the implemented and inherited. False, just gets the interfaces implemented directly.
@param [out]	ImplementedInterfaces	The interfaces implemented by this blueprint
```

<a id="sym-1140071"></a>

## FBlueprintEditorUtils::ImplementsInterface

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1550 · prototype

```
bool FBlueprintEditorUtils::ImplementsInterface(const UBlueprint * Blueprint,bool bIncludeInherited,UClass * SomeInterface)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129161)

Комментарий исходника

```
Returns true if the interfaces is implemented. It can be implemented directly or inherited.
@param		Blueprint				The blueprint to check interfaces for
@param		bIncludeInherited		If true, check in all the implemented and inherited interfaces. False, check in the interfaces implemented directly.
@param		SomeInterface			The interface to check.
```

<a id="sym-1140072"></a>

## FBlueprintEditorUtils::FindUniqueKismetName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1561 · prototype

```
FName FBlueprintEditorUtils::FindUniqueKismetName(const UBlueprint * InBlueprint,const FString & InBaseName,UStruct * InScope=NULL)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129368)

Комментарий исходника

```
Finds a unique name with a base of the passed in string, appending numbers as needed

@param InBlueprint		The blueprint the kismet object's name needs to be unique in
@param InBaseName		The base name to use
@param InScope			Scope, if any, of the unique kismet name to generate, used for locals

@return					A unique name that will not conflict in the Blueprint
```

<a id="sym-1140073"></a>

## FBlueprintEditorUtils::ReplaceInvalidBlueprintNameCharacters

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1569 · prototype

```
void FBlueprintEditorUtils::ReplaceInvalidBlueprintNameCharacters(FString & InBaseName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129367)

Комментарий исходника

```
Cleanses a name of invalid characters and replaces them with '_'.
See UE_BLUEPRINT_INVALID_NAME_CHARACTERS for invalid characters.

@param InBaseName The base name to assign
```

<a id="sym-1140074"></a>

## FBlueprintEditorUtils::ReplaceInvalidBlueprintNameCharactersInline

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1572 · function

```
FString FBlueprintEditorUtils::ReplaceInvalidBlueprintNameCharactersInline(FString InBaseName)
```

AST · строки 1572–1576

```
1574 Вызывает ReplaceInvalidBlueprintNameCharacters(InBaseName)
1575 Возвращает InBaseName
```

<a id="sym-1140075"></a>

## FBlueprintEditorUtils::FindUniqueCustomEventName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1579 · prototype

```
FName FBlueprintEditorUtils::FindUniqueCustomEventName(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129369)

Комментарий исходника

```
Finds a unique and valid name for a custom event
```

<a id="sym-1140076"></a>

## FBlueprintEditorUtils::FindUniqueTimelineName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1585 · prototype

```
FName FBlueprintEditorUtils::FindUniqueTimelineName(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129370)

Комментарий исходника

```
Finds a name for a timeline that is not already in use
```

<a id="sym-1140077"></a>

## FBlueprintEditorUtils::AddNewTimeline

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1588 · prototype

```
class:UTimelineTemplate * FBlueprintEditorUtils::AddNewTimeline(UBlueprint * Blueprint,const FName & TimelineVarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129371)

Комментарий исходника

```
Add a new timeline with the supplied name to the blueprint
```

<a id="sym-1140078"></a>

## FBlueprintEditorUtils::RemoveTimeline

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1596 · prototype

```
void FBlueprintEditorUtils::RemoveTimeline(UBlueprint * Blueprint,class UTimelineTemplate * Timeline,bool bDontRecompile=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129372)

Комментарий исходника

```
Remove the timeline from the blueprint 
@note Just removes the timeline from the associated timelist in the Blueprint. Does not remove the node graph
object representing the timeline itself.
@param Timeline			The timeline to remove
@param bDontRecompile	If true, the blueprint will not be marked as modified, and will not be recompiled.
```

<a id="sym-1140079"></a>

## FBlueprintEditorUtils::FindNodeForTimeline

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1599 · prototype

```
class:UK2Node_Timeline * FBlueprintEditorUtils::FindNodeForTimeline(UBlueprint * Blueprint,UTimelineTemplate * Timeline)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129373)

Комментарий исходника

```
Find the node that owns the supplied timeline template
```

<a id="sym-1140080"></a>

## FBlueprintEditorUtils::FindReferencesToActorFromLevelScript

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1605 · prototype

```
bool FBlueprintEditorUtils::FindReferencesToActorFromLevelScript(ULevelScriptBlueprint * LevelScriptBlueprint,AActor * InActor,TArray<UK2Node * > & ReferencedToActors)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129375)

Комментарий исходника

```
Find how many nodes reference the supplied actor
```

<a id="sym-1140081"></a>

## FBlueprintEditorUtils::ReplaceAllActorRefrences

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1608 · prototype

```
void FBlueprintEditorUtils::ReplaceAllActorRefrences(ULevelScriptBlueprint * InLevelScriptBlueprint,AActor * InOldActor,AActor * InNewActor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129376)

Комментарий исходника

```
Replace all references of the old actor with the new actor
```

<a id="sym-1140082"></a>

## FBlueprintEditorUtils::ModifyActorReferencedGraphNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1611 · prototype

```
void FBlueprintEditorUtils::ModifyActorReferencedGraphNodes(ULevelScriptBlueprint * LevelScriptBlueprint,const AActor * InActor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129378)

Комментарий исходника

```
Function to call modify() on all graph nodes which reference this actor
```

<a id="sym-1140083"></a>

## FBlueprintEditorUtils::FixLevelScriptActorBindings

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1619 · prototype

```
void FBlueprintEditorUtils::FixLevelScriptActorBindings(ALevelScriptActor * LevelScriptActor,const class ULevelScriptBlueprint * ScriptBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129383)

Комментарий исходника

```
Called after a level script blueprint is changed and nodes should be refreshed for it's new level script actor

@param	LevelScriptActor	The newly-created level script actor that should be (re-)bound to
@param	ScriptBlueprint		The level scripting blueprint that contains the bound events to try and bind delegates to this actor for
```

<a id="sym-1140084"></a>

## FBlueprintEditorUtils::FindActorsThatReferenceActor

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1628 · prototype

```
void FBlueprintEditorUtils::FindActorsThatReferenceActor(AActor * InActor,TArray<UClass * > & InClassesToIgnore,TArray<AActor * > & OutReferencingActors)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129379)

Комментарий исходника

```
Find how many actors reference the supplied actor

@param InActor The Actor to count references to.
@param InClassesToIgnore An array of class types to ignore, even if there is an instance of one that references the InActor
@param OutReferencingActors An array of actors found that reference the specified InActor
```

<a id="sym-1140085"></a>

## FBlueprintEditorUtils::GetActorReferenceMap

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1636 · prototype

```
void FBlueprintEditorUtils::GetActorReferenceMap(UWorld * InWorld,TArray<UClass * > & InClassesToIgnore,TMap<AActor *,TArray<AActor * >> & OutReferencingActors)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129382)

Комментарий исходника

```
Go through the world and build a map of all actors that are referenced by other actors.
@param InWorld The world to scan for Actors.
@param InClassesToIgnore  An array of class types to ignore, even if there is an instance of one that references another Actor
@param OutReferencingActors A map of Actors that are referenced by a list of other Actors.
```

<a id="sym-1140086"></a>

## FBlueprintEditorUtils::ListPackageContents

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1642 · prototype

```
void FBlueprintEditorUtils::ListPackageContents(UPackage * Package,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129384)

Комментарий исходника

```
Diagnostic use only: Lists all of the objects have a direct outer of Package
```

<a id="sym-1140087"></a>

## FBlueprintEditorUtils::KismetDiagnosticExec

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1645 · prototype

```
bool FBlueprintEditorUtils::KismetDiagnosticExec(const TCHAR * Stream,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129385)

Комментарий исходника

```
Diagnostic exec commands
```

<a id="sym-1140088"></a>

## FBlueprintEditorUtils::FindAndSetDebuggableBlueprintInstances

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1651 · prototype

```
void FBlueprintEditorUtils::FindAndSetDebuggableBlueprintInstances()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129399)

Комментарий исходника

```
Searches the world for any blueprints that are open and do not have a debug instances set and sets one if possible.
It will favor a selected instance over a non selected one
```

<a id="sym-1140089"></a>

## FBlueprintEditorUtils::AnalyticsTrackNewNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1656 · prototype

```
void FBlueprintEditorUtils::AnalyticsTrackNewNode(UEdGraphNode * NewNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129400)

Комментарий исходника

```
Records node create events for analytics
```

<a id="sym-1140090"></a>

## FBlueprintEditorUtils::GenerateUniqueGraphName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1666 · prototype

```
FName FBlueprintEditorUtils::GenerateUniqueGraphName(UObject * const InOuter,FString const & ProposedName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129406)

Комментарий исходника

```
Generates a unique graph name for the supplied blueprint (guaranteed to not 
cause a naming conflict at the time of the call).

@param  InOuter		The blueprint/object you want a unique graph name for.
@param  ProposedName		The name you want to give the graph (the result will be some permutation of this string).
@return A unique name intended for a new graph.
```

<a id="sym-1140091"></a>

## FBlueprintEditorUtils::CheckIfSelectionIsCycling

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1675 · prototype

```
bool FBlueprintEditorUtils::CheckIfSelectionIsCycling(const TSet<UEdGraphNode * > & InSelectionSet,FCompilerResultsLog & InMessageLog)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129408)

Комментарий исходника

```
Checks if the passed in selection set causes cycling on compile

@param InSelectionSet		The selection set to check for a cycle within
@param InMessageLog			Log to report cycling errors to

@return						Returns TRUE if the selection does cause cycling
```

<a id="sym-1140092"></a>

## FBlueprintEditorUtils::IsPaletteActionReadOnly

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1686 · prototype

```
bool FBlueprintEditorUtils::IsPaletteActionReadOnly(TSharedPtr<FEdGraphSchemaAction> ActionIn,TSharedPtr<class FBlueprintEditor> const BlueprintEditorIn)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129409)

Комментарий исходника

```
A utility function intended to aid the construction of a specific blueprint 
palette item. Some items can be renamed, so this method determines if that is 
allowed.

@param  ActionIn				The action associated with the palette item you're querying for.
@param  BlueprintEditorIn	The blueprint editor owning the palette item you're querying for.
@return True is the item CANNOT be renamed, false if it can.
```

<a id="sym-1140093"></a>

## FBlueprintEditorUtils::GetEntryAndResultNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1695 · prototype

```
void FBlueprintEditorUtils::GetEntryAndResultNodes(const UEdGraph * InGraph,TWeakObjectPtr<class UK2Node_EditablePinBase> & OutEntryNode,TWeakObjectPtr<class UK2Node_EditablePinBase> & OutResultNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129414)

Комментарий исходника

```
Finds the entry and result nodes for a function or macro graph

@param InGraph			The graph to search through
@param OutEntryNode		The found entry node for the graph
@param OutResultNode		The found result node for the graph
```

<a id="sym-1140094"></a>

## FBlueprintEditorUtils::GetEntryNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1704 · prototype

```
class:UK2Node_EditablePinBase * FBlueprintEditorUtils::GetEntryNode(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129413)

Комментарий исходника

```
Finds the entry node for a function or macro graph

@param InGraph			The graph to search through
@return		The found entry node for the graph
```

<a id="sym-1140095"></a>

## FBlueprintEditorUtils::GetGraphFunctionMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1712 · prototype

```
FKismetUserDeclaredFunctionMetadata * FBlueprintEditorUtils::GetGraphFunctionMetaData(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129415)

Комментарий исходника

```
Returns the function meta data block for the graph entry node.

@param InGraph			The graph to search through
@return					If valid a pointer to the user declared function meta data structure otherwise nullptr.
```

<a id="sym-1140096"></a>

## FBlueprintEditorUtils::ModifyFunctionMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1719 · prototype

```
void FBlueprintEditorUtils::ModifyFunctionMetaData(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129416)

Комментарий исходника

```
Modifies the graph entry node that contains the function metadata block, used in metadata transactions.

@param InGraph			The graph to modify
```

<a id="sym-1140097"></a>

## FBlueprintEditorUtils::GetGraphDescription

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1727 · prototype

```
FText FBlueprintEditorUtils::GetGraphDescription(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129417)

Комментарий исходника

```
Returns the description of the graph from the metadata

@param InGraph			Graph to find the description of
@return					The description of the graph
```

<a id="sym-1140098"></a>

## FBlueprintEditorUtils::CheckIfGraphHasLatentFunctions

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1730 · prototype

```
bool FBlueprintEditorUtils::CheckIfGraphHasLatentFunctions(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129418)

Комментарий исходника

```
Checks if a graph (or any sub-graphs or referenced graphs) have latent function nodes
```

<a id="sym-1140099"></a>

## FBlueprintEditorUtils::FindOrCreateFunctionResultNode

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1738 · prototype

```
class:UK2Node_FunctionResult * FBlueprintEditorUtils::FindOrCreateFunctionResultNode(class UK2Node_EditablePinBase * InFunctionEntryNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129431)

Комментарий исходника

```
Creates a function result node or returns the current one if one exists

@param InFunctionEntryNode		The function entry node to spawn the result node for
@return							Spawned result node
```

<a id="sym-1140100"></a>

## FBlueprintEditorUtils::GetIconFromPin

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1746 · prototype

```
const struct FSlateBrush * FBlueprintEditorUtils::GetIconFromPin(const FEdGraphPinType & PinType,bool bIsLarge=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129421)

Комментарий исходника

```
Determine the best icon to represent the given pin.

@param PinType		The pin get the icon for.
@param returns a brush that best represents the icon (or Kismet.VariableList.TypeIcon if none is available )
```

<a id="sym-1140101"></a>

## FBlueprintEditorUtils::GetSecondaryIconFromPin

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1751 · prototype

```
const struct FSlateBrush * FBlueprintEditorUtils::GetSecondaryIconFromPin(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129422)

Комментарий исходника

```
Determine the best secondary icon icon to represent the given pin.
```

<a id="sym-1140102"></a>

## FBlueprintEditorUtils::HasGetTypeHash

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1756 · prototype

```
bool FBlueprintEditorUtils::HasGetTypeHash(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129423)

Комментарий исходника

```
Returns true if this terminal type can be hashed (native types need GetTypeHash, script types are always hashable).
```

<a id="sym-1140103"></a>

## FBlueprintEditorUtils::PropertyHasGetTypeHash

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1761 · prototype

```
bool FBlueprintEditorUtils::PropertyHasGetTypeHash(const FProperty * PropertyType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129424)

Комментарий исходника

```
Returns true if this type of FProperty can be hashed. Matches native constructors of FNumericProperty, etc.
```

<a id="sym-1140104"></a>

## FBlueprintEditorUtils::StructHasGetTypeHash

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1766 · prototype

```
bool FBlueprintEditorUtils::StructHasGetTypeHash(const UScriptStruct * StructType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129425)

Комментарий исходника

```
Returns true if the StructType is native and has a GetTypeHash or is non-native and all of its member types are handled by UScriptStruct::GetStructTypeHash
```

<a id="sym-1140105"></a>

## FBlueprintEditorUtils::BuildComponentInstancingData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1776 · prototype

```
void FBlueprintEditorUtils::BuildComponentInstancingData(UActorComponent * ComponentTemplate,FBlueprintCookedComponentInstancingData & OutData,bool bUseTemplateArchetype=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129439)

Комментарий исходника

```
Generate component instancing data (for cooked builds).

@param ComponentTemplate		The component template to generate instancing data for.
@param OutData				The generated component instancing data.
@param bUseTemplateArchetype	Whether or not to use the template archetype or the template CDO for delta serialization (default is to use the template CDO).
@return						TRUE if component instancing data was built, FALSE otherwise.
```

<a id="sym-1140106"></a>

## FBlueprintEditorUtils::FindScriptStructsInNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1786 · prototype

```
void FBlueprintEditorUtils::FindScriptStructsInNodes(const TSet<UScriptStruct * > & Structs,FOnNodeFoundOrUpdated InOnNodeFoundOrUpdated)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129444)

Комментарий исходника

```
Search the blueprints looking for nodes that contain the given script structs
```

<a id="sym-1140107"></a>

## FBlueprintEditorUtils::FindEnumsInNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1791 · prototype

```
void FBlueprintEditorUtils::FindEnumsInNodes(const TSet<UEnum * > & UEnums,FOnNodeFoundOrUpdated InOnNodeFoundOrUpdated)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129446)

Комментарий исходника

```
Search the blueprints looking for nodes that contain the given enumerations
```

<a id="sym-1140108"></a>

## FBlueprintEditorUtils::UpdateScriptStructsInNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1796 · prototype

```
void FBlueprintEditorUtils::UpdateScriptStructsInNodes(const TMap<UScriptStruct *,UScriptStruct * > & Structs,FOnNodeFoundOrUpdated InOnNodeFoundOrUpdated)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129448)

Комментарий исходника

```
Search the blueprints looking for nodes that contain the given script structs and replace the references
```

<a id="sym-1140109"></a>

## FBlueprintEditorUtils::UpdateEnumsInNodes

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1801 · prototype

```
void FBlueprintEditorUtils::UpdateEnumsInNodes(const TMap<UEnum *,UEnum * > & Structs,FOnNodeFoundOrUpdated InOnNodeFoundOrUpdated)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129450)

Комментарий исходника

```
Search the blueprints looking for nodes that contain the given enumerations and replace the references
```

<a id="sym-1140110"></a>

## FBlueprintEditorUtils::RecombineNestedSubPins

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1806 · prototype

```
void FBlueprintEditorUtils::RecombineNestedSubPins(UK2Node * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129452)

Комментарий исходника

```
Recombine any nested subpins on this node
```

<a id="sym-1140111"></a>

## FBlueprintEditorUtils::CleanNullGraphReferencesRecursive

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1810 · prototype

```
void FBlueprintEditorUtils::CleanNullGraphReferencesRecursive(UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129337)

Комментарий исходника

```
Removes all NULL graph references from the SubGraphs array and recurses thru the non-NULL ones
```

<a id="sym-1140112"></a>

## FBlueprintEditorUtils::CleanNullGraphReferencesInArray

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1813 · prototype

```
void FBlueprintEditorUtils::CleanNullGraphReferencesInArray(UBlueprint * Blueprint,TArray<UEdGraph * > & GraphArray)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129338)

Комментарий исходника

```
Removes all NULL graph references in the specified array
```

<a id="sym-1140113"></a>

## FBlueprintEditorUtils::IsObjectADebugCandidate

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1822 · prototype

```
bool FBlueprintEditorUtils::IsObjectADebugCandidate(AActor * InActorObject,UBlueprint * InBlueprint,bool bInDisallowDerivedBlueprints)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129401)

Комментарий исходника

```
Checks that the actor type matches the blueprint type (or optionally is BASED on the same type. 

@param InActorObject						The object to check
@param InBlueprint						The blueprint to check against
@param bInDisallowDerivedBlueprints		if true will only allow exact type matches, if false derived types are allowed.
```

<a id="sym-1140114"></a>

## FBlueprintEditorUtils::ValidateAllMemberVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1825 · prototype

```
bool FBlueprintEditorUtils::ValidateAllMemberVariables(UBlueprint * InBlueprint,UBlueprint * InParentBlueprint,const FName InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129315)

Комментарий исходника

```
Validate child blueprint member variables against the given variable name
```

<a id="sym-1140115"></a>

## FBlueprintEditorUtils::ValidateAllComponentMemberVariables

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1828 · prototype

```
bool FBlueprintEditorUtils::ValidateAllComponentMemberVariables(UBlueprint * InBlueprint,UBlueprint * InParentBlueprint,const FName & InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129316)

Комментарий исходника

```
Validate child blueprint component member variables against the given variable name
```

<a id="sym-1140116"></a>

## FBlueprintEditorUtils::ValidateAllTimelines

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1831 · prototype

```
bool FBlueprintEditorUtils::ValidateAllTimelines(UBlueprint * InBlueprint,UBlueprint * InParentBlueprint,const FName & InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129317)

Комментарий исходника

```
Validates all timelines of the passed blueprint against the given variable name
```

<a id="sym-1140117"></a>

## FBlueprintEditorUtils::ValidateAllFunctionGraphs

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1834 · prototype

```
bool FBlueprintEditorUtils::ValidateAllFunctionGraphs(UBlueprint * InBlueprint,UBlueprint * InParentBlueprint,const FName & InVariableName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129318)

Комментарий исходника

```
Validates all function graphs of the passed blueprint against the given variable name
```

<a id="sym-1140118"></a>

## FBlueprintEditorUtils::CheckIfNodeConnectsToSelection

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1844 · prototype

```
bool FBlueprintEditorUtils::CheckIfNodeConnectsToSelection(UEdGraphNode * InNode,const TSet<UEdGraphNode * > & InSelectionSet)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129407)

Комментарий исходника

```
Checks if the passed node connects to the selection set

@param InNode				The node to check
@param InSelectionSet		The selection set to check for a connection to

@return						Returns TRUE if the node does connect to the selection set
```

<a id="sym-1140119"></a>

## FBlueprintEditorUtils::GetNodesForVariable

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1854 · prototype

```
TArray<UK2Node * > FBlueprintEditorUtils::GetNodesForVariable(const FName & InVarName,const UBlueprint * InBlueprint,const UStruct * InScope=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129279)

Комментарий исходника

```
Returns an array of variables Get/Set nodes of the current variable

@param InVarName		Variable to check for being in use
@param InBlueprint	Blueprint to check within
@param InScope		Option scope for local variables
@return				Array of variable nodes
```

<a id="sym-1140120"></a>

## FBlueprintEditorUtils::VerifyUserWantsVariableTypeChanged

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1862 · prototype

```
bool FBlueprintEditorUtils::VerifyUserWantsVariableTypeChanged(const FName & InVarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129280)

Комментарий исходника

```
Helper function to warn user of the results of changing var type by displaying a suppressible dialog

@param InVarName		Variable name to display in the dialog message
@return				TRUE if the user wants to change the variable type
```

<a id="sym-1140121"></a>

## FBlueprintEditorUtils::VerifyUserWantsToSearch

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1872 · prototype

```
bool FBlueprintEditorUtils::VerifyUserWantsToSearch(FText Reason,const FString & SearchString)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129281)

Комментарий исходника

```
Helper function to warn user that we are about to search for a reference, which can incur an expensive
indexing operation

@param Reason		The reason the search would be requested, logged if search is suppressed
@param SearchString	The search string that will be used if the user wants to search, logged if search is suppressed
@return				TRUE if the user wants to perform the search operation
```

<a id="sym-1140122"></a>

## FBlueprintEditorUtils::VerifyUserWantsRepNotifyVariableNameChanged

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1881 · prototype

```
bool FBlueprintEditorUtils::VerifyUserWantsRepNotifyVariableNameChanged(const FName & InVarName,const FName & InFuncName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129282)

Комментарий исходника

```
Helper function to warn user of the results of changing a RepNotify variable name by displaying a suppressible dialog

@param InVarName		Variable name to display in the dialog message
@param InFuncName	Associated OnRep function name to display in the dialog message
@return				TRUE if the user wants to change the variable name
```

<a id="sym-1140123"></a>

## FBlueprintEditorUtils::GetLoadedChildBlueprints

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1889 · prototype

```
void FBlueprintEditorUtils::GetLoadedChildBlueprints(UBlueprint * InBlueprint,TArray<UBlueprint * > & OutBlueprints)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129283)

Комментарий исходника

```
Helper function to get all loaded Blueprints that are children (or using as an interface) the passed Blueprint

@param InBlueprint		Blueprint to find children of
@param OutBlueprints		Filled out with child Blueprints
```

<a id="sym-1140124"></a>

## FBlueprintEditorUtils::PostSetupObjectPinType

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1896 · prototype

```
void FBlueprintEditorUtils::PostSetupObjectPinType(UBlueprint * InBlueprint,FBPVariableDescription & InOutVarDesc)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129420)

Комментарий исходника

```
Validates flags and settings on object pins, keeping them from being given default values and from being in invalid states

@param InOutVarDesc		The variable description to validate
```

<a id="sym-1140125"></a>

## FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1900 · prototype

```
FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_FourParams(FOnRenameVariableReferences,UBlueprint *,UClass *,const FName &,const FName &)
```

Явное объявление · строки 1900–1900

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenameVariableReferences,UBlueprint *,UClass *,const FName &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1140126"></a>

## FBlueprintEditorUtils::RenameVariableReferences

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1912 · prototype

```
void FBlueprintEditorUtils::RenameVariableReferences(UBlueprint * Blueprint,UClass * VariableClass,const FName & OldVarName,const FName & NewVarName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129088)

Комментарий исходника

```
Looks through the specified blueprint for any references to the specified 
variable, and renames them accordingly.

@param  Blueprint		The blueprint that you want to search through.
@param  VariableClass	The class that owns the variable that we're renaming
@param  OldVarName		The current name of the variable we want to replace
@param  NewVarName		The name that we wish to change all references to
```

<a id="sym-1140127"></a>

## FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1915 · prototype

```
FBlueprintEditorUtils::DECLARE_MULTICAST_DELEGATE_FourParams(FOnRenameFunctionReferences,UBlueprint *,UClass *,const FName &,const FName &)
```

Явное объявление · строки 1915–1915

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenameFunctionReferences,UBlueprint *,UClass *,const FName &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1140128"></a>

## FBlueprintEditorUtils::RenameFunctionReferences

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1927 · prototype

```
void FBlueprintEditorUtils::RenameFunctionReferences(UBlueprint * Blueprint,UClass * FunctionClass,const FName & OldFuncName,const FName & NewFuncName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129089)

Комментарий исходника

```
Looks through the specified blueprint for any references to the specified 
function, and renames them accordingly.

@param  Blueprint		The blueprint that you want to search through.
@param  FunctionClass	The class that owns the function that we're renaming
@param  OldFuncName		The current name of the function we want to replace
@param  NewFuncName		The name that we wish to change all references to
```

<a id="sym-1140129"></a>

## FBlueprintEditorUtils::GetFunctionNameFromClassByGuid

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1930 · prototype

```
FName FBlueprintEditorUtils::GetFunctionNameFromClassByGuid(const UClass * InClass,const FGuid FunctionGuid)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129411)

<a id="sym-1140130"></a>

## FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1931 · prototype

```
bool FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(const UClass * InClass,const FName FunctionName,FGuid & FunctionGuid)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129412)

<a id="sym-1140131"></a>

## FBlueprintEditorUtils::GetFriendlyClassDisplayName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1936 · prototype

```
FText FBlueprintEditorUtils::GetFriendlyClassDisplayName(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129426)

Комментарий исходника

```
Returns a friendly class display name for the specified class (removing things like _C from the end, may localize the class name).  Class can be nullptr.
```

<a id="sym-1140132"></a>

## FBlueprintEditorUtils::GetClassNameWithoutSuffix

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1941 · prototype

```
FString FBlueprintEditorUtils::GetClassNameWithoutSuffix(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129427)

Комментарий исходника

```
Returns a class name for the specified class that has no automatic suffixes, but is otherwise unmodified.  Class can be nullptr.
```

<a id="sym-1140133"></a>

## FBlueprintEditorUtils::GetDeprecatedMemberMenuItemName

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1948 · prototype

```
FText FBlueprintEditorUtils::GetDeprecatedMemberMenuItemName(const FText & MemberName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129428)

Комментарий исходника

```
Returns a formatted menu item label for a deprecated variable or function member with the given name.

@param MemberName		(Required) User-facing name of the deprecated variable or function.
```

<a id="sym-1140134"></a>

## FBlueprintEditorUtils::GetDeprecatedMemberUsageNodeWarning

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1956 · prototype

```
FText FBlueprintEditorUtils::GetDeprecatedMemberUsageNodeWarning(const FText & MemberName,const FText & DetailedMessage)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129429)

Комментарий исходника

```
Returns a formatted warning message regarding usage of a deprecated variable or function member with the given name.

@param MemberName		(Required) User-facing name of the deprecated variable or function.
@param DetailedMessage	(Optional) Instructional text or other details from the owner. If empty, a default message will be used.
```

<a id="sym-1140135"></a>

## FBlueprintEditorUtils::GetDeprecatedMessageType

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1963 · prototype

```
EEdGraphNodeDeprecationMessageType FBlueprintEditorUtils::GetDeprecatedMessageType(const FString & TypeString)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129430)

Комментарий исходника

```
Returns the severity of a deprecation warning by parsing a string loaded from metadata like DeprecatedFunction="Note"

@param TypeString		(Required) String to parse for a message type
```

<a id="sym-1140136"></a>

## FBlueprintEditorUtils::HandleDisableEditableWhenInherited

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1968 · prototype

```
void FBlueprintEditorUtils::HandleDisableEditableWhenInherited(UObject * ModifiedObject,TArray<UObject * > & ArchetypeInstances)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129432)

Комментарий исходника

```
Remove overridden component templates from instance component handlers when a parent class disables editable when inherited boolean.
```

<a id="sym-1140137"></a>

## FBlueprintEditorUtils::GetNativeParent

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1973 · prototype

```
UClass * FBlueprintEditorUtils::GetNativeParent(const UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129433)

Комментарий исходника

```
Returns the BPs most derived native parent type:
```

<a id="sym-1140138"></a>

## FBlueprintEditorUtils::GetTypeForPin

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1976 · prototype

```
UClass * FBlueprintEditorUtils::GetTypeForPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129434)

Комментарий исходника

```
Returns the UClass type for an object pin, if any
```

<a id="sym-1140139"></a>

## FBlueprintEditorUtils::ImplementsGetWorld

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1981 · prototype

```
bool FBlueprintEditorUtils::ImplementsGetWorld(const UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129435)

Комментарий исходника

```
Returns true if this BP is currently based on a type that returns true for the UObject::ImplementsGetWorld() call:
```

<a id="sym-1140140"></a>

## FBlueprintEditorUtils::ShouldShowWorldContextPin

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1986 · prototype

```
bool FBlueprintEditorUtils::ShouldShowWorldContextPin(const UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129436)

Комментарий исходника

```
Returns true if this BP needs to show world context pins, because it does not implement GetWorld or has ShowWorldContextPin set
```

<a id="sym-1140141"></a>

## FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1994 · prototype

```
bool FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129458)

Комментарий исходника

```
Checks a function for 'blueprint thread safety'. Note this is not strict thread safety and does not perform any
analysis on the function, it only inspects the metadata. Analysis is performed by the compiler for BP functions
that are marked thread safe and metadata is used both here and in the compiler for native functions that have
been validated for thread safe use in a blueprint.
```

<a id="sym-1140142"></a>

## FBlueprintEditorUtils::ShouldOpenWithDataOnlyEditor

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 1997 · prototype

```
bool FBlueprintEditorUtils::ShouldOpenWithDataOnlyEditor(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129459)

<a id="sym-1140143"></a>

## FBlueprintDuplicationScopeFlags::HasAnyFlag

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 2013 · function

```
bool FBlueprintDuplicationScopeFlags::HasAnyFlag(uint32 InFlags)
```

AST · строки 2013–2016

```
2015 Возвращает 0 != (bStaticFlags & InFlags)
```

<a id="sym-1140144"></a>

## FBlueprintDuplicationScopeFlags::FBlueprintDuplicationScopeFlags

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 2019 · function

```
FBlueprintDuplicationScopeFlags::FBlueprintDuplicationScopeFlags(uint32 InFlags)
```

AST · строки 2019–2019

```
2019 Инициализирует — : Guard(bStaticFlags, InFlags)
2019 Пустое тело функции.
```

<a id="sym-1140145"></a>

## FMakeClassSpawnableOnScope::FMakeClassSpawnableOnScope

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 2026 · function

```
FMakeClassSpawnableOnScope::FMakeClassSpawnableOnScope(UClass * InClass)
```

AST · строки 2026–2036

```
2027 Инициализирует — : Class(InClass), bIsDeprecated(false), bIsAbstract(false)
2029 Если (Class)
2031   Записывает в bIsDeprecated значение Class->HasAnyClassFlags(CLASS_Deprecated)
2032   Обновляет Class->ClassFlags операцией &= с ~CLASS_Deprecated
2033   Записывает в bIsAbstract значение Class->HasAnyClassFlags(CLASS_Abstract)
2034   Обновляет Class->ClassFlags операцией &= с ~CLASS_Abstract
```

<a id="sym-1140146"></a>

## FMakeClassSpawnableOnScope::~FMakeClassSpawnableOnScope

Source/Editor/UnrealEd/Public/Kismet2/BlueprintEditorUtils.h, строка 2037 · function

```
FMakeClassSpawnableOnScope::~FMakeClassSpawnableOnScope()
```

AST · строки 2037–2051

```
2039 Если (Class)
2041   Если (bIsAbstract)
2043     Обновляет Class->ClassFlags операцией |= с CLASS_Abstract
2046   Если (bIsDeprecated)
2048     Обновляет Class->ClassFlags операцией |= с CLASS_Deprecated
```

<a id="sym-1140147"></a>

## UBlueprint::Message_Note

Source/Editor/UnrealEd/Public/Kismet2/BlueprintImpl.h, строка 9 · function

```
void UBlueprint::Message_Note(const FString & MessageToLog,ArgTypes...Args)
```

AST · строки 9–19

```
11 Если (CurrentMessageLog)
13   Вызывает CurrentMessageLog->Note(*MessageToLog, Forward<ArgTypes>(Args)...)
15 Иначе
17   Вызывает UE_LOGF(LogBlueprint, Log, "[%ls] %ls", *GetName(), *MessageToLog)
```

<a id="sym-1140148"></a>

## UBlueprint::Message_Warn

Source/Editor/UnrealEd/Public/Kismet2/BlueprintImpl.h, строка 22 · function

```
void UBlueprint::Message_Warn(const FString & MessageToLog,ArgTypes...Args)
```

AST · строки 22–32

```
24 Если (CurrentMessageLog)
26   Вызывает CurrentMessageLog->Warning(*MessageToLog, Forward<ArgTypes>(Args)...)
28 Иначе
30   Вызывает UE_LOGF(LogBlueprint, Warning, "[%ls] %ls", *GetName(), *MessageToLog)
```

<a id="sym-1140149"></a>

## UBlueprint::Message_Error

Source/Editor/UnrealEd/Public/Kismet2/BlueprintImpl.h, строка 35 · function

```
void UBlueprint::Message_Error(const FString & MessageToLog,ArgTypes...Args)
```

AST · строки 35–45

```
37 Если (CurrentMessageLog)
39   Вызывает CurrentMessageLog->Error(*MessageToLog, Forward<ArgTypes>(Args)...)
41 Иначе
43   Вызывает UE_LOGF(LogBlueprint, Error, "[%ls] %ls", *GetName(), *MessageToLog)
```

<a id="sym-1140150"></a>

## FBlueprintBreakpoint::FBlueprintBreakpoint

Source/Editor/UnrealEd/Public/Kismet2/Breakpoint.h, строка 40 · prototype

```
FBlueprintBreakpoint::FBlueprintBreakpoint()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129460)

<a id="sym-1140151"></a>

## FBlueprintBreakpoint::GetLocation

Source/Editor/UnrealEd/Public/Kismet2/Breakpoint.h, строка 43 · function

```
UEdGraphNode * FBlueprintBreakpoint::GetLocation() const
```

Возвращает результат Node.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Node.Get()
```

<a id="sym-1140152"></a>

## FBlueprintBreakpoint::IsEnabled

Source/Editor/UnrealEd/Public/Kismet2/Breakpoint.h, строка 49 · function

```
bool FBlueprintBreakpoint::IsEnabled() const
```

AST · строки 49–52

```
51 Возвращает bEnabled
```

<a id="sym-1140153"></a>

## FBlueprintBreakpoint::IsEnabledByUser

Source/Editor/UnrealEd/Public/Kismet2/Breakpoint.h, строка 55 · function

```
bool FBlueprintBreakpoint::IsEnabledByUser() const
```

AST · строки 55–58

```
57 Возвращает bEnabled && !(bStepOnce && bStepOnce_WasPreviouslyDisabled)
```

<a id="sym-1140154"></a>

## FBlueprintBreakpoint::operator ==

Source/Editor/UnrealEd/Public/Kismet2/Breakpoint.h, строка 60 · function

```
bool FBlueprintBreakpoint::operator ==(const FBlueprintBreakpoint & Other) const
```

Результат определяет оператор == для левого операнда Node и правого операнда Other.Node.

AST · строки 60–63

```
62 Возвращает Node == Other.Node
```

<a id="sym-1140155"></a>

## FBlueprintBreakpoint::GetLocationDescription

Source/Editor/UnrealEd/Public/Kismet2/Breakpoint.h, строка 66 · prototype

```
FText FBlueprintBreakpoint::GetLocationDescription() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129461)

Комментарий исходника

```
Gets a string that describes the location
```

<a id="sym-1140156"></a>

## FChildActorComponentEditorUtils::IsChildActorNode

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 15 · prototype

```
bool FChildActorComponentEditorUtils::IsChildActorNode(TSharedPtr<const FSCSEditorTreeNode> InNodePtr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129465)

Комментарий исходника

```
Returns true if the given SCS editor tree node is a child actor node
```

<a id="sym-1140157"></a>

## FChildActorComponentEditorUtils::IsChildActorSubtreeNode

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 18 · prototype

```
bool FChildActorComponentEditorUtils::IsChildActorSubtreeNode(TSharedPtr<const FSCSEditorTreeNode> InNodePtr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129466)

Комментарий исходника

```
Returns true if the given SCS editor tree node belongs to a child actor template
```

<a id="sym-1140158"></a>

## FChildActorComponentEditorUtils::ContainsChildActorSubtreeNode

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 21 · prototype

```
bool FChildActorComponentEditorUtils::ContainsChildActorSubtreeNode(const TArray<TSharedPtr<FSCSEditorTreeNode>> & InNodePtrs)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129467)

Комментарий исходника

```
Returns true if any array element belongs to a child actor template
```

<a id="sym-1140159"></a>

## FChildActorComponentEditorUtils::GetOuterChildActorComponentNode

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 24 · prototype

```
TSharedPtr<FSCSEditorTreeNode> FChildActorComponentEditorUtils::GetOuterChildActorComponentNode(TSharedPtr<const FSCSEditorTreeNode> InNodePtr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129468)

Комментарий исходника

```
Returns the child actor component root node of a child actor subtree
```

<a id="sym-1140160"></a>

## FChildActorComponentEditorUtils::IsChildActorTreeViewExpansionEnabled

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 27 · prototype

```
bool FChildActorComponentEditorUtils::IsChildActorTreeViewExpansionEnabled()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129469)

Комментарий исходника

```
Returns whether child actor tree view expansion is enabled in project settings
```

<a id="sym-1140161"></a>

## FChildActorComponentEditorUtils::GetProjectDefaultTreeViewVisualizationMode

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 30 · prototype

```
EChildActorComponentTreeViewVisualizationMode FChildActorComponentEditorUtils::GetProjectDefaultTreeViewVisualizationMode()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129470)

Комментарий исходника

```
Returns the default visualization mode for child actors in a component tree view
```

<a id="sym-1140162"></a>

## FChildActorComponentEditorUtils::GetChildActorTreeViewVisualizationMode

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 36 · prototype

```
EChildActorComponentTreeViewVisualizationMode FChildActorComponentEditorUtils::GetChildActorTreeViewVisualizationMode(UChildActorComponent * ChildActorComponent,EChildActorComponentTreeViewVisualizationMode DefaultVisOverride=EChildActorComponentTreeViewVisualizationMode::UseDefault)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129471)

Комментарий исходника

```
Returns the component-specific visualization mode for the given child actor component
@param DefaultVisOverride If different than UseDefault, overrides the default ChildActorComponentTreeViewVisualizationMode from the project settings.
```

<a id="sym-1140163"></a>

## FChildActorComponentEditorUtils::ShouldExpandChildActorInTreeView

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 42 · prototype

```
bool FChildActorComponentEditorUtils::ShouldExpandChildActorInTreeView(UChildActorComponent * ChildActorComponent,EChildActorComponentTreeViewVisualizationMode DefaultVisOverride=EChildActorComponentTreeViewVisualizationMode::UseDefault)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129472)

Комментарий исходника

```
Whether to expand the given child actor component in a component tree view 
@param DefaultVisOverride If different than UseDefault, overrides the default ChildActorComponentTreeViewVisualizationMode from the project settings and forces child actor tree view expansion to be enabled.
```

<a id="sym-1140164"></a>

## FChildActorComponentEditorUtils::ShouldShowChildActorNodeInTreeView

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 48 · prototype

```
bool FChildActorComponentEditorUtils::ShouldShowChildActorNodeInTreeView(UChildActorComponent * ChildActorComponent,EChildActorComponentTreeViewVisualizationMode DefaultVisOverride=EChildActorComponentTreeViewVisualizationMode::UseDefault)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129473)

Комментарий исходника

```
Whether the Child Actor should be shown in a component tree view for the given component
@param DefaultVisOverride If different than UseDefault, overrides the default ChildActorComponentTreeViewVisualizationMode from the project settings and forces child actor tree view expansion to be enabled.
```

<a id="sym-1140165"></a>

## FChildActorComponentEditorUtils::FillComponentContextMenuOptions

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 51 · prototype

```
void FChildActorComponentEditorUtils::FillComponentContextMenuOptions(UToolMenu * Menu,UChildActorComponent * ChildActorComponent)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129474)

Комментарий исходника

```
Populates the given menu with options for the given Child Actor component
```

<a id="sym-1140166"></a>

## FChildActorComponentEditorUtils::FillChildActorContextMenuOptions

Source/Editor/UnrealEd/Public/Kismet2/ChildActorComponentEditorUtils.h, строка 54 · prototype

```
void FChildActorComponentEditorUtils::FillChildActorContextMenuOptions(UToolMenu * Menu,TSharedPtr<const FSCSEditorTreeNode> InNodePtr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129475)

Комментарий исходника

```
Populates the given menu with additional options if the given SCS editor tree node represents a Child Actor node
```

<a id="sym-1140167"></a>

## FBacktrackMap::NotifyIntermediateObjectCreation

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 55 · prototype

```
void FBacktrackMap::NotifyIntermediateObjectCreation(UObject * NewObject,UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129476)

Комментарий исходника

```
Update the source backtrack map to note that NewObject was most closely generated/caused by the SourceObject
```

<a id="sym-1140168"></a>

## FBacktrackMap::NotifyIntermediatePinCreation

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 58 · prototype

```
void FBacktrackMap::NotifyIntermediatePinCreation(UEdGraphPin * NewPin,UEdGraphPin * SourcePin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129477)

Комментарий исходника

```
Update the pin source backtrack map to note that NewPin was most closely generated/caused by the SourcePin
```

<a id="sym-1140169"></a>

## FBacktrackMap::FindSourceObject

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 61 · prototype

```
UObject * FBacktrackMap::FindSourceObject(UObject * PossiblyDuplicatedObject)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129478)

Комментарий исходника

```
Returns the true source object for the passed in object
```

<a id="sym-1140170"></a>

## FBacktrackMap::FindSourceObject

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 62 · prototype

```
UObject const * FBacktrackMap::FindSourceObject(UObject const * PossiblyDuplicatedObject) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129479)

<a id="sym-1140171"></a>

## FBacktrackMap::FindSourcePin

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 63 · prototype

```
UEdGraphPin * FBacktrackMap::FindSourcePin(UEdGraphPin * PossiblyDuplicatedPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129480)

<a id="sym-1140172"></a>

## FBacktrackMap::FindSourcePin

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 64 · prototype

```
UEdGraphPin const * FBacktrackMap::FindSourcePin(UEdGraphPin const * PossiblyDuplicatedPin) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129482)

<a id="sym-1140173"></a>

## FCompilerResultsLog::FCompilerEvent::FCompilerEvent

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 80 · function

```
FCompilerResultsLog::FCompilerEvent::FCompilerEvent(TSharedPtr<FCompilerEvent> InParentEventScope=nullptr)
```

AST · строки 80–87

```
81 Инициализирует — : Name(TEXT("")) , Counter(0) , StartTime(0.0) , FinishTime(0.0) , ParentEventScope(InParentEventScope)
86 Пустое тело функции.
```

<a id="sym-1140174"></a>

## FCompilerResultsLog::FCompilerEvent::Start

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 89 · function

```
void FCompilerResultsLog::FCompilerEvent::Start(const TCHAR * InName)
```

AST · строки 89–93

```
91 Записывает в Name значение InName
92 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1140175"></a>

## FCompilerResultsLog::FCompilerEvent::Finish

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 95 · function

```
void FCompilerResultsLog::FCompilerEvent::Finish()
```

AST · строки 95–98

```
97 Записывает в FinishTime значение FPlatformTime::Seconds()
```

<a id="sym-1140176"></a>

## FCompilerResultsLog::FCompilerResultsLog

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 146 · prototype

```
FCompilerResultsLog::FCompilerResultsLog(bool bIsCompatibleWithEvents=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129483)

<a id="sym-1140177"></a>

## FCompilerResultsLog::~FCompilerResultsLog

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 147 · prototype

```
FCompilerResultsLog::~FCompilerResultsLog()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129484)

<a id="sym-1140178"></a>

## FCompilerResultsLog::Register

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 150 · prototype

```
void FCompilerResultsLog::Register()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129485)

Комментарий исходника

```
Register this log with the MessageLog module
```

<a id="sym-1140179"></a>

## FCompilerResultsLog::Unregister

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 153 · prototype

```
void FCompilerResultsLog::Unregister()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129486)

Комментарий исходника

```
Unregister this log from the MessageLog module
```

<a id="sym-1140180"></a>

## FCompilerResultsLog::GetLogName

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 156 · function

```
FName FCompilerResultsLog::GetLogName()
```

AST · строки 156–156

```
156 Возвращает Name
```

<a id="sym-1140181"></a>

## FCompilerResultsLog::SetSourcePath

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 159 · function

```
void FCompilerResultsLog::SetSourcePath(const FString & InSourcePath)
```

Выполняет присваивание SourcePath из InSourcePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в SourcePath значение InSourcePath
```

<a id="sym-1140182"></a>

## FCompilerResultsLog::Error

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 169 · function

```
TSharedRef<FTokenizedMessage> FCompilerResultsLog::Error(const TCHAR * Format,ArgTypes...Args)
```

AST · строки 169–175

```
171 Операция — ++NumErrors
172 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Error);
173 Вызывает InternalLogMessage(NAME_None, Format, Line, Args...)
174 Возвращает Line
```

<a id="sym-1140183"></a>

## FCompilerResultsLog::Warning

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 182 · function

```
TSharedRef<FTokenizedMessage> FCompilerResultsLog::Warning(const TCHAR * Format,ArgTypes...Args)
```

AST · строки 182–188

```
184 Операция — ++NumWarnings
185 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Warning);
186 Вызывает InternalLogMessage(NAME_None, Format, Line, Args...)
187 Возвращает Line
```

<a id="sym-1140184"></a>

## FCompilerResultsLog::Warning

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 195 · function

```
void FCompilerResultsLog::Warning(FName ID,const TCHAR * Format,ArgTypes...Args)
```

AST · строки 195–206

```
197 Если (!IsMessageEnabled(ID))
199   Завершает вызов без значения
202 Операция — ++NumWarnings
203 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Warning);
204 Вызывает InternalLogMessage(ID, Format, Line, Args...)
205 Завершает вызов без значения
```

<a id="sym-1140185"></a>

## FCompilerResultsLog::Note

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 213 · function

```
TSharedRef<FTokenizedMessage> FCompilerResultsLog::Note(const TCHAR * Format,ArgTypes...Args)
```

AST · строки 213–218

```
215 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Info);
216 Вызывает InternalLogMessage(NAME_None, Format, Line, Args...)
217 Возвращает Line
```

<a id="sym-1140186"></a>

## FCompilerResultsLog::StorePotentialError

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 225 · function

```
TSharedRef<FTokenizedMessage> FCompilerResultsLog::StorePotentialError(const UEdGraphNode * Source,const TCHAR * Format,ArgTypes...Args)
```

AST · строки 225–232

```
227 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Error);
228 Объявляет — TArray<UEdGraphNode*> SourceNodes;
229 Вызывает Tokenize(Format, *Line, SourceNodes, Args...)
230 Вызывает PotentialMessages.FindOrAdd(Source).Add(Line)
231 Возвращает Line
```

<a id="sym-1140187"></a>

## FCompilerResultsLog::StorePotentialWarning

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 239 · function

```
TSharedRef<FTokenizedMessage> FCompilerResultsLog::StorePotentialWarning(const UEdGraphNode * Source,const TCHAR * Format,ArgTypes...Args)
```

AST · строки 239–246

```
241 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Warning);
242 Объявляет — TArray<UEdGraphNode*> SourceNodes;
243 Вызывает Tokenize(Format, *Line, SourceNodes, Args...)
244 Вызывает PotentialMessages.FindOrAdd(Source).Add(Line)
245 Возвращает Line
```

<a id="sym-1140188"></a>

## FCompilerResultsLog::StorePotentialNote

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 253 · function

```
TSharedRef<FTokenizedMessage> FCompilerResultsLog::StorePotentialNote(const UEdGraphNode * Source,const TCHAR * Format,ArgTypes...Args)
```

AST · строки 253–260

```
255 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Info);
256 Объявляет — TArray<UEdGraphNode*> SourceNodes;
257 Вызывает Tokenize(Format, *Line, SourceNodes, Args...)
258 Вызывает PotentialMessages.FindOrAdd(Source).Add(Line)
259 Возвращает Line
```

<a id="sym-1140189"></a>

## FCompilerResultsLog::AddTokenizedMessage

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 265 · function

```
void FCompilerResultsLog::AddTokenizedMessage(TSharedRef<FTokenizedMessage> InMessage)
```

AST · строки 265–279

```
267 Выбор ветви — switch (InMessage->GetSeverity())
269   Ветка EMessageSeverity::Error
270     Операция — ++NumErrors
271     Выходит из ближайшего цикла или switch — break;
272   Ветка EMessageSeverity::Warning
273   Ветка EMessageSeverity::PerformanceWarning
274     Операция — ++NumWarnings
275     Выходит из ближайшего цикла или switch — break;
278 Вызывает Messages.Add(InMessage)
```

<a id="sym-1140190"></a>

## FCompilerResultsLog::CommitPotentialMessages

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 284 · prototype

```
bool FCompilerResultsLog::CommitPotentialMessages(UEdGraphNode * Source)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129494)

Комментарий исходника

```
Commit all stored potential messages for a given node. Returns true if any messages were written.
```

<a id="sym-1140191"></a>

## FCompilerResultsLog::NotifyIntermediateObjectCreation

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 287 · prototype

```
void FCompilerResultsLog::NotifyIntermediateObjectCreation(UObject * NewObject,UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129495)

Комментарий исходника

```
Update the source backtrack map to note that NewObject was most closely generated/caused by the SourceObject
```

<a id="sym-1140192"></a>

## FCompilerResultsLog::NotifyIntermediatePinCreation

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 288 · prototype

```
void FCompilerResultsLog::NotifyIntermediatePinCreation(UEdGraphPin * NewObject,UEdGraphPin * SourceObject)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129496)

<a id="sym-1140193"></a>

## FCompilerResultsLog::NotifyIntermediateTunnelNode

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 291 · prototype

```
void FCompilerResultsLog::NotifyIntermediateTunnelNode(const UEdGraphNode * Node,const UEdGraphNode * OuterTunnelInstance)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129500)

Комментарий исходника

```
Update the expansion map to note that Node was expanded from OuterTunnelInstance, both the node and tunnel instance should be intermediate nodes
```

<a id="sym-1140194"></a>

## FCompilerResultsLog::NotifyIntermediateMacroNode

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 294 · prototype

```
void FCompilerResultsLog::NotifyIntermediateMacroNode(UEdGraphNode * SourceNode,const UEdGraphNode * IntermediateNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129501)

Комментарий исходника

```
Update the map that tracks nodes created by macro instance nodes
```

<a id="sym-1140195"></a>

## FCompilerResultsLog::FindSourceObject

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 297 · prototype

```
UObject * FCompilerResultsLog::FindSourceObject(UObject * PossiblyDuplicatedObject)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129497)

Комментарий исходника

```
Returns the true source object for the passed in object
```

<a id="sym-1140196"></a>

## FCompilerResultsLog::FindSourceObject

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 298 · prototype

```
UObject const * FCompilerResultsLog::FindSourceObject(UObject const * PossiblyDuplicatedObject) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129498)

<a id="sym-1140197"></a>

## FCompilerResultsLog::FindSourceMacroInstance

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 299 · prototype

```
UObject * FCompilerResultsLog::FindSourceMacroInstance(const UEdGraphNode * IntermediateNode) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129499)

<a id="sym-1140198"></a>

## FCompilerResultsLog::GetIntermediateTunnelInstance

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 302 · prototype

```
const UEdGraphNode * FCompilerResultsLog::GetIntermediateTunnelInstance(const UEdGraphNode * IntermediateNode) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129502)

Комментарий исходника

```
Returns the intermediate tunnel instance that generated the node
```

<a id="sym-1140199"></a>

## FCompilerResultsLog::CalculateStableIdentifierForLatentActionManager

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 305 · prototype

```
int32 FCompilerResultsLog::CalculateStableIdentifierForLatentActionManager(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129503)

Комментарий исходника

```
Returns a int32 used to uniquely identify an action for the latent action manager
```

<a id="sym-1140200"></a>

## FCompilerResultsLog::FindSourceObjectTypeChecked

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 309 · function

```
T * FCompilerResultsLog::FindSourceObjectTypeChecked(UObject * PossiblyDuplicatedObject)
```

AST · строки 309–312

```
311 Возвращает CastChecked<T>(FindSourceObject(PossiblyDuplicatedObject))
```

<a id="sym-1140201"></a>

## FCompilerResultsLog::FindSourceObjectTypeChecked

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 315 · function

```
T const * FCompilerResultsLog::FindSourceObjectTypeChecked(UObject const * PossiblyDuplicatedObject) const
```

AST · строки 315–318

```
317 Возвращает CastChecked<T const>(FindSourceObject(PossiblyDuplicatedObject))
```

<a id="sym-1140202"></a>

## FCompilerResultsLog::FindSourcePin

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 320 · prototype

```
UEdGraphPin * FCompilerResultsLog::FindSourcePin(UEdGraphPin * PossiblyDuplicatedPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129504)

<a id="sym-1140203"></a>

## FCompilerResultsLog::FindSourcePin

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 321 · prototype

```
const UEdGraphPin * FCompilerResultsLog::FindSourcePin(const UEdGraphPin * PossiblyDuplicatedPin) const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129505)

<a id="sym-1140204"></a>

## FCompilerResultsLog::Append

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 324 · prototype

```
void FCompilerResultsLog::Append(FCompilerResultsLog const & Other,bool bWriteToSystemLog=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129512)

Комментарий исходника

```
Copy errors from an existing log into this one, and optionally write out to log if it was suppressed the first time
```

<a id="sym-1140205"></a>

## FCompilerResultsLog::BeginEvent

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 327 · prototype

```
void FCompilerResultsLog::BeginEvent(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129513)

Комментарий исходника

```
Begin a new compiler event
```

<a id="sym-1140206"></a>

## FCompilerResultsLog::EndEvent

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 330 · prototype

```
void FCompilerResultsLog::EndEvent()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129514)

Комментарий исходника

```
End the current compiler event
```

<a id="sym-1140207"></a>

## FCompilerResultsLog::GetEventTarget

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 333 · function

```
FCompilerResultsLog * FCompilerResultsLog::GetEventTarget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 333–336

```
335 Возвращает nullptr
```

<a id="sym-1140208"></a>

## FCompilerResultsLog::GetBlueprintMessageLog

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 339 · prototype

```
TSharedRef<IMessageLogListing> FCompilerResultsLog::GetBlueprintMessageLog(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129518)

Комментарий исходника

```
Get the message log listing for this blueprint
```

<a id="sym-1140209"></a>

## FCompilerResultsLog::SetSilentMode

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 342 · function

```
void FCompilerResultsLog::SetSilentMode(bool bValue)
```

Выполняет присваивание bSilentMode из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–342

```
342 Записывает в bSilentMode значение bValue
```

<a id="sym-1140210"></a>

## FCompilerResultsLog::AddChildEvent

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 346 · prototype

```
void FCompilerResultsLog::AddChildEvent(TSharedPtr<FCompilerEvent> & ParentEventScope,TSharedRef<FCompilerEvent> & ChildEventScope)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129515)

Комментарий исходника

```
Helper method to add a child event to the given parent event scope
```

<a id="sym-1140211"></a>

## FCompilerResultsLog::Tokenize

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 347 · function

```
void FCompilerResultsLog::Tokenize(const TCHAR * Text,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNode)
```

AST · строки 347–350

```
349 Вызывает OutMessage.AddToken(FTextToken::Create(FText::FromString(Text)))
```

<a id="sym-1140212"></a>

## FCompilerResultsLog::Tokenize

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 353 · function

```
void FCompilerResultsLog::Tokenize(const TCHAR * Format,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNode,T First,ArgTypes...Rest)
```

AST · строки 353–372

```
356 Если (const TCHAR* DelimiterStr = FCString::Strstr(Format, TEXT("@@")))
358   Объявляет — int32 TokenLength = UE_PTRDIFF_TO_INT32(DelimiterStr - Format);
359   Вызывает OutMessage.AddToken(FTextToken::Create(FText::FromString(FString::ConstructFromPtrSize(Format, TokenLength))))
360   Вызывает FEdGraphToken::Create(First, this, OutMessage, OutSourceNode)
362   Объявляет — const TCHAR* NextChunk = DelimiterStr + FCString::Strlen(TEXT("@@"));
363   Если (*NextChunk)
365     Вызывает Tokenize(NextChunk, OutMessage, OutSourceNode, Rest...)
368 Иначе
370   Вызывает Tokenize(Format, OutMessage, OutSourceNode)
```

<a id="sym-1140213"></a>

## FCompilerResultsLog::InternalLogMessage

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 375 · function

```
void FCompilerResultsLog::InternalLogMessage(FName MessageID,const TCHAR * Format,const TSharedRef<FTokenizedMessage> & Message,ArgTypes...Args)
```

AST · строки 375–383

```
380 Объявляет — TArray<UEdGraphNode*> SourceNodes;
381 Вызывает Tokenize(Format, *Message, SourceNodes, Args...)
382 Вызывает InternalLogMessage(MessageID, Message, SourceNodes)
```

<a id="sym-1140214"></a>

## FCompilerResultsLog::AnnotateNode

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 386 · prototype

```
void FCompilerResultsLog::AnnotateNode(const TArray<UEdGraphNode * > & Nodes,TSharedRef<FTokenizedMessage> LogLine)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129507)

Комментарий исходника

```
Links the UEdGraphNode with the LogLine:
```

<a id="sym-1140215"></a>

## FCompilerResultsLog::InternalLogSummary

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 389 · prototype

```
void FCompilerResultsLog::InternalLogSummary()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129493)

Комментарий исходника

```
Internal method to append the final compiler results summary to the MessageLog
```

<a id="sym-1140216"></a>

## FCompilerResultsLog::InternalLogEvent

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 392 · prototype

```
void FCompilerResultsLog::InternalLogEvent(const FCompilerEvent & InEvent,int32 InDepth=0)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129487)

Комментарий исходника

```
Internal helper method to recursively append event details into the MessageLog
```

<a id="sym-1140217"></a>

## FCompilerResultsLog::InternalLogMessage

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 394 · prototype

```
void FCompilerResultsLog::InternalLogMessage(FName MessageID,const TSharedRef<FTokenizedMessage> & Message,const TArray<UEdGraphNode * > & SourceNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129506)

<a id="sym-1140218"></a>

## FCompilerResultsLog::FEdGraphToken_Create

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 395 · prototype

```
void FCompilerResultsLog::FEdGraphToken_Create(const UObject * InObject,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129489)

<a id="sym-1140219"></a>

## FCompilerResultsLog::FEdGraphToken_Create

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 396 · prototype

```
void FCompilerResultsLog::FEdGraphToken_Create(const UEdGraphPin * InPin,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129490)

<a id="sym-1140220"></a>

## FCompilerResultsLog::FEdGraphToken_Create

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 397 · prototype

```
void FCompilerResultsLog::FEdGraphToken_Create(const TCHAR * String,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129491)

<a id="sym-1140221"></a>

## FCompilerResultsLog::FEdGraphToken_Create

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 398 · prototype

```
void FCompilerResultsLog::FEdGraphToken_Create(const FField * InField,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129492)

<a id="sym-1140222"></a>

## FCompilerResultsLog::IncrementErrorCount

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 399 · function

```
void FCompilerResultsLog::IncrementErrorCount()
```

AST · строки 399–399

```
399 Операция — ++NumErrors
```

<a id="sym-1140223"></a>

## FCompilerResultsLog::IncrementWarningCount

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 400 · function

```
void FCompilerResultsLog::IncrementWarningCount()
```

AST · строки 400–400

```
400 Операция — ++NumWarnings
```

<a id="sym-1140224"></a>

## FCompilerResultsLog::IsMessageEnabled

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 401 · prototype

```
bool FCompilerResultsLog::IsMessageEnabled(FName ID)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129488)

<a id="sym-1140225"></a>

## FCompilerResultsLog::ParseCompilerLogDump

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 409 · prototype

```
TArray<TSharedRef<FTokenizedMessage>> FCompilerResultsLog::ParseCompilerLogDump(const FString & LogDump)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129508)

Комментарий исходника

```
Parses a compiler log dump to generate tokenized output
```

<a id="sym-1140226"></a>

## FCompilerResultsLog::OnGotoError

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 412 · prototype

```
void FCompilerResultsLog::OnGotoError(const class TSharedRef<IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129509)

Комментарий исходника

```
Goes to an error given a Message Token
```

<a id="sym-1140227"></a>

## FCompilerResultsLog::GetGlobalModuleCompilerDump

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 415 · prototype

```
void FCompilerResultsLog::GetGlobalModuleCompilerDump(const FString & LogDump,ECompilationResult::Type CompilationResult,bool bShowLog)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129510)

Комментарий исходника

```
Callback function for binding the global compiler dump to open the static compiler log
```

<a id="sym-1140228"></a>

## FCompilerResultsLog::GetNodesFromTokens

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 418 · prototype

```
void FCompilerResultsLog::GetNodesFromTokens(const TArray<TSharedRef<IMessageToken>> & MessageTokens,TArray<UEdGraphNode * > & OutOwnerNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129511)

Комментарий исходника

```
Searches a token list for referenced UEdGraphNodes, used to update the nodes when a log is committed
```

<a id="sym-1140229"></a>

## FScopedCompilerEvent::FScopedCompilerEvent

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 431 · function

```
FScopedCompilerEvent::FScopedCompilerEvent(const TCHAR * InName)
```

AST · строки 431–433

```
432 Пустое тело функции.
```

<a id="sym-1140230"></a>

## FScopedBlueprintMessageLog::FScopedBlueprintMessageLog

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 440 · prototype

```
FScopedBlueprintMessageLog::FScopedBlueprintMessageLog(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129519)

<a id="sym-1140231"></a>

## FScopedBlueprintMessageLog::~FScopedBlueprintMessageLog

Source/Editor/UnrealEd/Public/Kismet2/CompilerResultsLog.h, строка 441 · prototype

```
FScopedBlueprintMessageLog::~FScopedBlueprintMessageLog()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129520)

<a id="sym-1140232"></a>

## FComponentEditorUtils::CanEditComponentInstance

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 19 · prototype

```
bool FComponentEditorUtils::CanEditComponentInstance(const UActorComponent * ActorComp,const UActorComponent * ParentSceneComp,bool bAllowUserContructionScript)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129527)

Комментарий исходника

```
Is the instance component is editable
```

<a id="sym-1140233"></a>

## FComponentEditorUtils::GetPropertyForEditableNativeComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 26 · prototype

```
FProperty * FComponentEditorUtils::GetPropertyForEditableNativeComponent(const UActorComponent * NativeComponent)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129528)

Комментарий исходника

```
Test if the native component is editable. If it is, return a valid pointer to it's FProperty
Otherwise, return nullptr. A native component is editable if it is marked as EditAnywhere
via meta data tags or is within an editable property container
```

<a id="sym-1140234"></a>

## FComponentEditorUtils::IsValidVariableNameString

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 29 · prototype

```
bool FComponentEditorUtils::IsValidVariableNameString(const UActorComponent * InComponent,const FString & InString)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129529)

Комментарий исходника

```
Test whether or not the given string is a valid variable name string for the given component instance
```

<a id="sym-1140235"></a>

## FComponentEditorUtils::IsComponentNameAvailable

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 36 · prototype

```
bool FComponentEditorUtils::IsComponentNameAvailable(const FString & InString,UObject * ComponentOwner,const UActorComponent * ComponentToIgnore=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129530)

Комментарий исходника

```
Test whether or not the given string is already the name string of a component on the the owner
Optionally excludes an existing component from the check (ex. a component currently being renamed)
@return True if the InString is an available name for a component of ComponentOwner
```

<a id="sym-1140236"></a>

## FComponentEditorUtils::GenerateValidVariableName

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 39 · prototype

```
FString FComponentEditorUtils::GenerateValidVariableName(TSubclassOf<UActorComponent> InComponentClass,AActor * ComponentOwner)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129531)

Комментарий исходника

```
Generate a valid variable name string for the given component instance
```

<a id="sym-1140237"></a>

## FComponentEditorUtils::GenerateValidVariableNameFromAsset

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 42 · prototype

```
FString FComponentEditorUtils::GenerateValidVariableNameFromAsset(UObject * Asset,AActor * ComponentOwner)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129532)

Комментарий исходника

```
Generate a valid variable name string for the given component instance based on the name of the asset referenced by the component
```

<a id="sym-1140238"></a>

## FComponentEditorUtils::CanCopyComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 49 · prototype

```
bool FComponentEditorUtils::CanCopyComponent(const UActorComponent * ComponentToCopy)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129535)

Комментарий исходника

```
Checks whether it is valid to copy the given component
@param ComponentToCopy The component to check
@return Whether the given component can be copied
```

<a id="sym-1140239"></a>

## FComponentEditorUtils::CanCopyComponents

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 56 · prototype

```
bool FComponentEditorUtils::CanCopyComponents(const TArray<UActorComponent * > & ComponentsToCopy)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129536)

Комментарий исходника

```
Checks whether it is valid to copy the indicated components
@param ComponentsToCopy The list of components to check
@return Whether the indicated components can be copied
```

<a id="sym-1140240"></a>

## FComponentEditorUtils::CopyComponents

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 63 · prototype

```
void FComponentEditorUtils::CopyComponents(const TArray<UActorComponent * > & ComponentsToCopy,FString * DestinationData=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129537)

Комментарий исходника

```
Copies the selected components to the clipboard
@param ComponentsToCopy The list of components to copy
@param DestinationData Buffer to fill with the copied data, or null to use the clipboard
```

<a id="sym-1140241"></a>

## FComponentEditorUtils::CanPasteComponents

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 72 · prototype

```
bool FComponentEditorUtils::CanPasteComponents(const USceneComponent * RootComponent,bool bOverrideCanAttach=false,bool bPasteAsArchetypes=false,const FString * SourceData=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129538)

Комментарий исходника

```
Determines whether the current contents of the clipboard contain paste-able component information
@param RootComponent The root component of the actor being pasted on
@param bOverrideCanAttach Optional override declaring that components can be attached and a check is not needed
@param SourceData Component data to paste, or null to use the clipboard
@return Whether components can be pasted
```

<a id="sym-1140242"></a>

## FComponentEditorUtils::PasteComponents

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 81 · prototype

```
void FComponentEditorUtils::PasteComponents(TArray<UActorComponent * > & OutPastedComponents,AActor * TargetActor,USceneComponent * TargetComponent=nullptr,const FString * SourceData=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129539)

Комментарий исходника

```
Attempts to paste components from the clipboard as siblings of the target component
@param OutPastedComponents List of all the components that were pasted
@param TargetActor The actor to attach the pasted components to
@param TargetComponent The component the paste is targeting (will attempt to paste components as siblings). If null, will attach pasted components to the root.
@param SourceData Component data to paste, or null to use the clipboard
```

<a id="sym-1140243"></a>

## FComponentEditorUtils::GetComponentsFromClipboard

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 88 · prototype

```
void FComponentEditorUtils::GetComponentsFromClipboard(TMap<FName,FName> & OutParentMap,TMap<FName,UActorComponent * > & OutNewObjectMap,bool bGetComponentsAsArchetypes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129540)

Комментарий исходника

```
Gets the copied components from the clipboard without attempting to paste/apply them in any way
@param OutParentMap Contains the child->parent name relationships of the copied components
@param OutNewObjectMap Contains the name->instance object mapping of the copied components
```

<a id="sym-1140244"></a>

## FComponentEditorUtils::CanDeleteComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 95 · prototype

```
bool FComponentEditorUtils::CanDeleteComponent(const UActorComponent * ComponentToDelete)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129541)

Комментарий исходника

```
Determines whether the indicated component can be deleted
@param ComponentToDelete The component to determine can be deleted
@return Whether the indicated component can be deleted
```

<a id="sym-1140245"></a>

## FComponentEditorUtils::CanDeleteComponents

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 102 · prototype

```
bool FComponentEditorUtils::CanDeleteComponents(const TArray<UActorComponent * > & ComponentsToDelete)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129542)

Комментарий исходника

```
Determines whether the indicated components can be deleted
@param ComponentsToDelete The list of components to determine can be deleted
@return Whether the indicated components can be deleted
```

<a id="sym-1140246"></a>

## FComponentEditorUtils::DeleteComponents

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 112 · prototype

```
int32 FComponentEditorUtils::DeleteComponents(const TArray<UActorComponent * > & ComponentsToDelete,UActorComponent * & OutComponentToSelect)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129543)

Комментарий исходника

```
Deletes the indicated components and identifies the component that should be selected following the operation.
Note: Does not take care of the actual selection of a new component. It only identifies which component should be selected.

@param ComponentsToDelete The list of components to delete
@param OutComponentToSelect The component that should be selected after the deletion
@return The number of components that were actually deleted
```

<a id="sym-1140247"></a>

## FComponentEditorUtils::DuplicateComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 119 · prototype

```
UActorComponent * FComponentEditorUtils::DuplicateComponent(UActorComponent * TemplateComponent)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129544)

Комментарий исходника

```
Duplicates a component instance and takes care of attachment and registration.
@param TemplateComponent The component to duplicate
@return The created clone of the provided TemplateComponent. nullptr if the duplication failed.
```

<a id="sym-1140248"></a>

## FComponentEditorUtils::BindComponentSelectionOverride

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 128 · prototype

```
void FComponentEditorUtils::BindComponentSelectionOverride(USceneComponent * SceneComponent,bool bBind)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129546)

Комментарий исходника

```
Ensures that the selection override delegate is properly bound for the supplied component
This includes any attached editor-only primitive components (such as billboard visualizers)

@param SceneComponent The component to set the selection override for
@param bBind Whether the override should be bound
```

<a id="sym-1140249"></a>

## FComponentEditorUtils::AttemptApplyMaterialToComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 139 · prototype

```
bool FComponentEditorUtils::AttemptApplyMaterialToComponent(USceneComponent * SceneComponent,UMaterialInterface * MaterialToApply,int32 OptionalMaterialSlot=-1)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129547)

Комментарий исходника

```
Attempts to apply a material to a component at the specified slot.

@param SceneComponent The component to which we should attempt to apply the material
@param MaterialToApply The material to apply to the component
@param OptionalMaterialSlot The material slot on the component to which the material should be applied. -1 to apply to all slots on the component.

@return	True if the material was successfully applied to the component.
```

<a id="sym-1140250"></a>

## FComponentEditorUtils::AdjustComponentDelta

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 142 · prototype

```
void FComponentEditorUtils::AdjustComponentDelta(const USceneComponent * Component,FVector & Drag,FRotator & Rotation)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129545)

Комментарий исходника

```
Potentially transforms the delta to be applied to a component into the appropriate space
```

<a id="sym-1140251"></a>

## FComponentEditorUtils::PropagateDefaultValueChange

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 146 · function

```
void FComponentEditorUtils::PropagateDefaultValueChange(class USceneComponent * InSceneComponentTemplate,const class FProperty * InProperty,const T & OldDefaultValue,const T & NewDefaultValue,TSet<class USceneComponent * > & UpdatedInstances,int32 PropertyOffset=INDEX_NONE)
```

AST · строки 146–173

```
148 Объявляет — TArray<UObject*> ArchetypeInstances;
149 Если (InSceneComponentTemplate->HasAnyFlags(RF_ArchetypeObject))
151   Вызывает InSceneComponentTemplate->GetArchetypeInstances(ArchetypeInstances)
152   Цикл — for(int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
154     Объявляет — USceneComponent* InstancedSceneComponent = static_cast<USceneComponent*>(ArchetypeInstances[InstanceIndex]);
155     Если (InstancedSceneComponent != nullptr && !UpdatedInstances.Contains(InstancedSceneComponent) && ApplyDefaultValueChange(InstancedSceneComponent, InProperty, OldDefaultValue, NewDefaultValue, PropertyOffset))
157       Вызывает UpdatedInstances.Add(InstancedSceneComponent)
161 Иначе
161   Если (UObject* Outer = InSceneComponentTemplate->GetOuter())
163     Вызывает Outer->GetArchetypeInstances(ArchetypeInstances)
164     Цикл — for(int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
166       Объявляет — USceneComponent* InstancedSceneComponent = static_cast<USceneComponent*>(FindObjectWithOuter(ArchetypeInstances[InstanceIndex], InSceneComponentTemplate->GetClass(), InSceneComponentTemplate->GetFName()));
167       Если (InstancedSceneComponent != nullptr && !UpdatedInstances.Contains(InstancedSceneComponent) && ApplyDefaultValueChange(InstancedSceneComponent, InProperty, OldDefaultValue, NewDefaultValue, PropertyOffset))
169         Вызывает UpdatedInstances.Add(InstancedSceneComponent)
```

<a id="sym-1140252"></a>

## FComponentEditorUtils::ApplyDefaultValueChange

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 177 · function

```
bool FComponentEditorUtils::ApplyDefaultValueChange(class USceneComponent * InSceneComponent,const class FProperty * InProperty,const T & OldDefaultValue,const T & NewDefaultValue,int32 PropertyOffset)
```

AST · строки 177–188

```
179 Вызывает check(InProperty != nullptr)
180 Вызывает check(InSceneComponent != nullptr)
182 Вызывает ensureMsgf(CastField<FBoolProperty>(InProperty) == nullptr, TEXT("ApplyDefaultValueChange cannot be safely called on a bool property with a non-bool value, becuase of bitfields"))
184 Объявляет — T* CurrentValue = PropertyOffset == INDEX_NONE ? InProperty->ContainerPtrToValuePtr<T>(InSceneComponent) : (T*)((uint8*)InSceneComponent + PropertyOffset);
185 Вызывает check(CurrentValue)
187 Возвращает ApplyDefaultValueChange(InSceneComponent, *CurrentValue, OldDefaultValue, NewDefaultValue)
```

<a id="sym-1140253"></a>

## FComponentEditorUtils::ApplyDefaultValueChange

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 191 · function

```
bool FComponentEditorUtils::ApplyDefaultValueChange(class USceneComponent * InSceneComponent,const class FProperty * InProperty,const bool & OldDefaultValue,const bool & NewDefaultValue,int32 PropertyOffset)
```

AST · строки 191–214

```
193 Вызывает check(InProperty != nullptr)
194 Вызывает check(InSceneComponent != nullptr)
197 Объявляет — const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty);
198 Вызывает check(BoolProperty)
200 Объявляет — uint8* CurrentValue = PropertyOffset == INDEX_NONE ? InProperty->ContainerPtrToValuePtr<uint8>(InSceneComponent) : ((uint8*)InSceneComponent + PropertyOffset);
201 Вызывает check(CurrentValue)
203 Объявляет — bool CurrentBool = BoolProperty->GetPropertyValue(CurrentValue);
204 Если (ApplyDefaultValueChange(InSceneComponent, CurrentBool, OldDefaultValue, NewDefaultValue, false))
206   Вызывает BoolProperty->SetPropertyValue(CurrentValue, CurrentBool)
208   Вызывает InSceneComponent->ReregisterComponent()
210   Возвращает true
213 Возвращает false
```

<a id="sym-1140254"></a>

## FComponentEditorUtils::ApplyDefaultValueChange

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 218 · function

```
bool FComponentEditorUtils::ApplyDefaultValueChange(class USceneComponent * InSceneComponent,T & CurrentValue,const T & OldDefaultValue,const T & NewDefaultValue,bool bReregisterComponent=true)
```

AST · строки 218–260

```
220 Вызывает check(InSceneComponent != nullptr)
223 Если (NewDefaultValue != OldDefaultValue && CurrentValue == OldDefaultValue)
227   Если (!InSceneComponent->IsCreatedByConstructionScript())
229     Вызывает InSceneComponent->SetFlags(RF_Transactional)
230     Вызывает InSceneComponent->Modify()
234   Объявляет — AActor* Owner = InSceneComponent->GetOwner();
235   Если (Owner != nullptr)
237     Вызывает Owner->Modify()
241   Записывает в CurrentValue значение NewDefaultValue
243   Если (bReregisterComponent && InSceneComponent->IsRegistered())
246     Если (InSceneComponent->AllowReregistration())
248       Вызывает InSceneComponent->ReregisterComponent()
250     Иначе
252       Вызывает InSceneComponent->UpdateComponentToWorld()
256   Возвращает true
259 Возвращает false
```

<a id="sym-1140255"></a>

## FComponentEditorUtils::FindVariableNameGivenComponentInstance

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 263 · prototype

```
FName FComponentEditorUtils::FindVariableNameGivenComponentInstance(const UActorComponent * ComponentInstance)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129548)

Комментарий исходника

```
Try to find the correct variable name for a given native component template or instance (which can have a mismatch)
```

<a id="sym-1140256"></a>

## FComponentEditorUtils::FillComponentContextMenuOptions

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 270 · prototype

```
void FComponentEditorUtils::FillComponentContextMenuOptions(UToolMenu * Menu,const TArray<UActorComponent * > & SelectedComponents)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129550)

Комментарий исходника

```
Populates the given menu with basic options for operations on components in the world.
@param Menu Used to register the menu options
@param SelectedComponents The selected components to create menu options for
```

<a id="sym-1140257"></a>

## FComponentEditorUtils::FindMatchingComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 278 · prototype

```
UActorComponent * FComponentEditorUtils::FindMatchingComponent(const UActorComponent * ComponentInstance,const TInlineComponentArray<UActorComponent * > & ComponentList)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129551)

Комментарий исходника

```
Tries to find a match for ComponentInstance in the ComponentList. First by name and then if multiple Components have a matching name try to match the SceneComponent hierarchy to find the best match.
@param ComponentInstance Component we are trying to match in the ComponentList
@param ComponentList List containing possible matches
@return Valid Component pointer if match was found. nullptr otherwise.
```

<a id="sym-1140258"></a>

## FComponentEditorUtils::MakeComponentReference

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 285 · prototype

```
FComponentReference FComponentEditorUtils::MakeComponentReference(const AActor * ExpectedComponentOwner,const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129553)

Комментарий исходника

```
Make a FComponentReference from a component pointer.
@param ExpectedComponentOwner The expected component owner. Should be the same as OwningActor from FComponentReference::GetComponent().
@param Component The component we would like to initialize the FComponentReference with.
```

<a id="sym-1140259"></a>

## FComponentEditorUtils::FindClosestParentInList

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 288 · prototype

```
USceneComponent * FComponentEditorUtils::FindClosestParentInList(UActorComponent * ChildComponent,const TArray<UActorComponent * > & ComponentList)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129534)

<a id="sym-1140260"></a>

## FComponentEditorUtils::OnGoToComponentAssetInBrowser

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 290 · prototype

```
void FComponentEditorUtils::OnGoToComponentAssetInBrowser(UObject * Asset)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129554)

<a id="sym-1140261"></a>

## FComponentEditorUtils::OnOpenComponentCodeFile

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 291 · prototype

```
void FComponentEditorUtils::OnOpenComponentCodeFile(const FString CodeFileName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129555)

<a id="sym-1140262"></a>

## FComponentEditorUtils::OnEditBlueprintComponent

Source/Editor/UnrealEd/Public/Kismet2/ComponentEditorUtils.h, строка 292 · prototype

```
void FComponentEditorUtils::OnEditBlueprintComponent(UObject * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129556)

<a id="sym-1140263"></a>

## SGlobalPlayWorldActions::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 22 · function

```
SGlobalPlayWorldActions::SLATE_BEGIN_ARGS(SGlobalPlayWorldActions)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1140264"></a>

## SGlobalPlayWorldActions::SLATE_DEFAULT_SLOT

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 23 · prototype

```
SGlobalPlayWorldActions::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1140265"></a>

## SGlobalPlayWorldActions::OnKeyDown

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 29 · prototype

```
FReply SGlobalPlayWorldActions::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129561)

<a id="sym-1140266"></a>

## SGlobalPlayWorldActions::SupportsKeyboardFocus

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 31 · prototype

```
bool SGlobalPlayWorldActions::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129562)

<a id="sym-1140267"></a>

## FPlayWorldCommands::FPlayWorldCommands

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 45 · prototype

```
FPlayWorldCommands::FPlayWorldCommands()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129621)

<a id="sym-1140268"></a>

## FPlayWorldCommands::RegisterCommands

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 50 · prototype

```
void FPlayWorldCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129622)

Комментарий исходника

```
TCommands interface
```

<a id="sym-1140269"></a>

## FPlayWorldCommands::BindGlobalPlayWorldCommands

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 56 · prototype

```
void FPlayWorldCommands::BindGlobalPlayWorldCommands()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129623)

Комментарий исходника

```
Binds all global kismet commands to delegates
```

<a id="sym-1140270"></a>

## FPlayWorldCommands::BuildToolbar

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 59 · prototype

```
void FPlayWorldCommands::BuildToolbar(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129625)

Комментарий исходника

```
Populates a toolbar with the menu commands for play-world control (pause/resume/stop/possess/eject/step/show current loc)
```

<a id="sym-1140271"></a>

## FPlayWorldCommands::GetActiveGlobalPlayWorldActionsWidget

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 65 · prototype

```
TWeakPtr<SGlobalPlayWorldActions> FPlayWorldCommands::GetActiveGlobalPlayWorldActionsWidget()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129619)

Комментарий исходника

```
Return the active widget that processes play world actions for PIE
```

<a id="sym-1140272"></a>

## FPlayWorldCommands::SetActiveGlobalPlayWorldActionsWidget

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 71 · prototype

```
void FPlayWorldCommands::SetActiveGlobalPlayWorldActionsWidget(TWeakPtr<SGlobalPlayWorldActions> ActiveWidget)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129620)

Комментарий исходника

```
Set the active widget that processes play world actions for PIE
```

<a id="sym-1140273"></a>

## FPlayWorldCommands::GeneratePlayMenuContent

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 126 · prototype

```
TSharedRef<SWidget> FPlayWorldCommands::GeneratePlayMenuContent(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129629)

Комментарий исходника

```
Generates menu content for the PIE combo button drop down menu

@return	Menu content widget
```

<a id="sym-1140274"></a>

## FPlayWorldCommandCallbacks::StartPlayFromHere

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 139 · prototype

```
void FPlayWorldCommandCallbacks::StartPlayFromHere()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129635)

Комментарий исходника

```
Called from the context menu to start previewing the game at the clicked location
```

<a id="sym-1140275"></a>

## FPlayWorldCommandCallbacks::StartPlayFromHere

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 140 · prototype

```
void FPlayWorldCommandCallbacks::StartPlayFromHere(const TOptional<FVector> & Location,const TOptional<FRotator> & Rotation,const TSharedPtr<IAssetViewport> & ActiveLevelViewport)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129636)

<a id="sym-1140276"></a>

## FPlayWorldCommandCallbacks::StartPlayFromHere

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 160 · prototype

```
bool FPlayWorldCommandCallbacks::StartPlayFromHere(const FStartPlayFromHereOptions & InOptions)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129637)

<a id="sym-1140277"></a>

## FPlayWorldCommandCallbacks::ResumePlaySession_Clicked

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 162 · prototype

```
void FPlayWorldCommandCallbacks::ResumePlaySession_Clicked()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129638)

<a id="sym-1140278"></a>

## FPlayWorldCommandCallbacks::PausePlaySession_Clicked

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 163 · prototype

```
void FPlayWorldCommandCallbacks::PausePlaySession_Clicked()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129639)

<a id="sym-1140279"></a>

## FPlayWorldCommandCallbacks::SingleFrameAdvance_Clicked

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 164 · prototype

```
void FPlayWorldCommandCallbacks::SingleFrameAdvance_Clicked()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129640)

<a id="sym-1140280"></a>

## FPlayWorldCommandCallbacks::IsInSIE

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 166 · prototype

```
bool FPlayWorldCommandCallbacks::IsInSIE()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129641)

<a id="sym-1140281"></a>

## FPlayWorldCommandCallbacks::IsInPIE

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 167 · prototype

```
bool FPlayWorldCommandCallbacks::IsInPIE()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129642)

<a id="sym-1140282"></a>

## FPlayWorldCommandCallbacks::IsInSIE_AndRunning

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 169 · prototype

```
bool FPlayWorldCommandCallbacks::IsInSIE_AndRunning()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129643)

<a id="sym-1140283"></a>

## FPlayWorldCommandCallbacks::IsInPIE_AndRunning

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 170 · prototype

```
bool FPlayWorldCommandCallbacks::IsInPIE_AndRunning()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129644)

<a id="sym-1140284"></a>

## FPlayWorldCommandCallbacks::HasPlayWorld

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 172 · prototype

```
bool FPlayWorldCommandCallbacks::HasPlayWorld()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129645)

<a id="sym-1140285"></a>

## FPlayWorldCommandCallbacks::HasPlayWorldAndPaused

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 173 · prototype

```
bool FPlayWorldCommandCallbacks::HasPlayWorldAndPaused()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129646)

<a id="sym-1140286"></a>

## FPlayWorldCommandCallbacks::HasPlayWorldAndRunning

Source/Editor/UnrealEd/Public/Kismet2/DebuggerCommands.h, строка 174 · prototype

```
bool FPlayWorldCommandCallbacks::HasPlayWorldAndRunning()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129647)

<a id="sym-1140287"></a>

## FEnumEditorUtils::PrepareForChange

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 22 · prototype

```
void FEnumEditorUtils::PrepareForChange(UUserDefinedEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129715)

<a id="sym-1140288"></a>

## FEnumEditorUtils::BroadcastChanges

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 23 · prototype

```
void FEnumEditorUtils::BroadcastChanges(const UUserDefinedEnum * Enum,const TArray<TPair<FName,int64>> & OldNames,bool bResolveData=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129717)

<a id="sym-1140289"></a>

## FEnumEditorUtils::CopyEnumeratorsWithoutMax

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 26 · prototype

```
void FEnumEditorUtils::CopyEnumeratorsWithoutMax(const UEnum * Enum,TArray<TPair<FName,int64>> & OutEnumNames)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129706)

Комментарий исходника

```
copy full enumeratos names from given enum to OutEnumNames, the last '_MAX' enumerator is skipped
```

<a id="sym-1140290"></a>

## FEnumEditorUtils::FEnumEditorManager::FEnumEditorManager

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 36 · function

```
FEnumEditorUtils::FEnumEditorManager::FEnumEditorManager()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1140291"></a>

## FEnumEditorUtils::FEnumEditorManager::Get

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 38 · prototype

```
FEnumEditorManager & FEnumEditorUtils::FEnumEditorManager::Get()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129702)

<a id="sym-1140292"></a>

## FEnumEditorUtils::CreateUserDefinedEnum

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 51 · prototype

```
UEnum * FEnumEditorUtils::CreateUserDefinedEnum(UObject * InParent,FName EnumName,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129703)

Комментарий исходника

```
Creates new user defined enum in given blueprint.
```

<a id="sym-1140293"></a>

## FEnumEditorUtils::IsNameAvailebleForUserDefinedEnum

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 54 · prototype

```
bool FEnumEditorUtils::IsNameAvailebleForUserDefinedEnum(FName Name)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129704)

Комментарий исходника

```
return if an enum can be named/renamed with given name
```

<a id="sym-1140294"></a>

## FEnumEditorUtils::UpdateAfterPathChanged

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 57 · prototype

```
void FEnumEditorUtils::UpdateAfterPathChanged(UEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129705)

Комментарий исходника

```
Updates enumerators names after name or path of the Enum was changed
```

<a id="sym-1140295"></a>

## FEnumEditorUtils::AddNewEnumeratorForUserDefinedEnum

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 60 · prototype

```
void FEnumEditorUtils::AddNewEnumeratorForUserDefinedEnum(class UUserDefinedEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129707)

Комментарий исходника

```
adds new enumerator (with default unique name) for user defined enum
```

<a id="sym-1140296"></a>

## FEnumEditorUtils::RemoveEnumeratorFromUserDefinedEnum

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 63 · prototype

```
void FEnumEditorUtils::RemoveEnumeratorFromUserDefinedEnum(class UUserDefinedEnum * Enum,int32 EnumeratorIndex)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129708)

Комментарий исходника

```
Removes enumerator from enum
```

<a id="sym-1140297"></a>

## FEnumEditorUtils::MoveEnumeratorInUserDefinedEnum

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 69 · prototype

```
void FEnumEditorUtils::MoveEnumeratorInUserDefinedEnum(class UUserDefinedEnum * Enum,int32 InitialEnumeratorIndex,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129711)

Комментарий исходника

```
Reorder enumerators in enum. Moves the enumerator at the given initial index to a new target index, shifting other enumerators as needed.
E.g. with enum [A, B, C, D, E], moving index 1 to index 3 results in [A, C, D, B, E].
```

<a id="sym-1140298"></a>

## FEnumEditorUtils::IsEnumeratorBitflagsType

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 72 · prototype

```
bool FEnumEditorUtils::IsEnumeratorBitflagsType(class UUserDefinedEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129709)

Комментарий исходника

```
Check if the enumerator-as-bitflags meta data is set
```

<a id="sym-1140299"></a>

## FEnumEditorUtils::SetEnumeratorBitflagsTypeState

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 75 · prototype

```
void FEnumEditorUtils::SetEnumeratorBitflagsTypeState(class UUserDefinedEnum * Enum,bool bBitflagsType)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129710)

Комментарий исходника

```
Set the state of the enumerator-as-bitflags meta data
```

<a id="sym-1140300"></a>

## FEnumEditorUtils::IsProperNameForUserDefinedEnumerator

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 78 · prototype

```
bool FEnumEditorUtils::IsProperNameForUserDefinedEnumerator(const UEnum * Enum,FString NewName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129712)

Комментарий исходника

```
check if NewName is a short name and is acceptable as name in given enum
```

<a id="sym-1140301"></a>

## FEnumEditorUtils::PostEditUndo

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 81 · prototype

```
void FEnumEditorUtils::PostEditUndo(UUserDefinedEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129716)

Комментарий исходника

```
Handles necessary notifications when the Enum has had a transaction undone or redone on it.
```

<a id="sym-1140302"></a>

## FEnumEditorUtils::ResolveEnumerator

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 92 · prototype

```
int64 FEnumEditorUtils::ResolveEnumerator(const UEnum * Enum,FArchive & Ar,int64 EnumeratorValue)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129720)

Комментарий исходника

```
Try to update an out-of-date enum index after an enum's change

@param Enum - new version of enum
@param Ar - special archive
@param EnumeratorIndex - old enumerator index

@return new enum
```

<a id="sym-1140303"></a>

## FEnumEditorUtils::SetEnumeratorDisplayName

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 95 · prototype

```
bool FEnumEditorUtils::SetEnumeratorDisplayName(UUserDefinedEnum * Enum,int32 EnumeratorIndex,FText NewDisplayName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129721)

Комментарий исходника

```
DISPLAY NAME
```

<a id="sym-1140304"></a>

## FEnumEditorUtils::IsEnumeratorDisplayNameValid

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 96 · prototype

```
bool FEnumEditorUtils::IsEnumeratorDisplayNameValid(const UUserDefinedEnum * Enum,int32 EnumeratorIndex,FText NewDisplayName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129722)

<a id="sym-1140305"></a>

## FEnumEditorUtils::EnsureAllDisplayNamesExist

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 97 · prototype

```
void FEnumEditorUtils::EnsureAllDisplayNamesExist(class UUserDefinedEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129723)

<a id="sym-1140306"></a>

## FEnumEditorUtils::UpgradeDisplayNamesFromMetaData

Source/Editor/UnrealEd/Public/Kismet2/EnumEditorUtils.h, строка 98 · prototype

```
void FEnumEditorUtils::UpgradeDisplayNamesFromMetaData(class UUserDefinedEnum * Enum)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129724)

<a id="sym-1140307"></a>

## FNameValidatorFactory::MakeValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 21 · prototype

```
TSharedPtr<class INameValidatorInterface> FNameValidatorFactory::MakeValidator(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129829)

<a id="sym-1140308"></a>

## INameValidatorInterface::~INameValidatorInterface

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 49 · prototype

```
INameValidatorInterface::~INameValidatorInterface()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1140309"></a>

## INameValidatorInterface::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 52 · prototype

```
EValidatorResult INameValidatorInterface::IsValid(const FName & Name,bool bOriginal=false)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1140310"></a>

## INameValidatorInterface::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 55 · prototype

```
EValidatorResult INameValidatorInterface::IsValid(const FString & Name,bool bOriginal=false)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1140311"></a>

## INameValidatorInterface::GetErrorText

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 58 · prototype

```
FText INameValidatorInterface::GetErrorText(const FString & Name,EValidatorResult ErrorCode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129830)

Комментарий исходника

```
@return A text string describing the type of error in ErrorCode for Name
```

<a id="sym-1140312"></a>

## INameValidatorInterface::GetErrorString

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 61 · function

```
FString INameValidatorInterface::GetErrorString(const FString & Name,EValidatorResult ErrorCode)
```

AST · строки 61–64

```
63 Возвращает GetErrorText(Name, ErrorCode).ToString()
```

<a id="sym-1140313"></a>

## INameValidatorInterface::FindValidString

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 67 · prototype

```
EValidatorResult INameValidatorInterface::FindValidString(FString & InOutName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129831)

Комментарий исходника

```
@return Ok if was valid and doesn't require anything, AlreadyInUse if was already in use and is replaced with new one
```

<a id="sym-1140314"></a>

## INameValidatorInterface::BlueprintObjectNameIsUnique

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 78 · prototype

```
bool INameValidatorInterface::BlueprintObjectNameIsUnique(class UBlueprint * Blueprint,const FName & Name)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129832)

Комментарий исходника

```
Helper method to see if object exists with this name in the blueprint. Useful for 
testing for name conflicts with objects create with Blueprint as their outer

@param Blueprint	The blueprint to check
@param Name		The name to check for conflicts

@return True if name is not used by object in the blueprint, False otherwise
```

<a id="sym-1140315"></a>

## FKismetNameValidator::FKismetNameValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 86 · prototype

```
FKismetNameValidator::FKismetNameValidator(const class UBlueprint * Blueprint,FName InExistingName=NAME_None,const UStruct * InScope=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129833)

<a id="sym-1140316"></a>

## FKismetNameValidator::~FKismetNameValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 87 · prototype

```
FKismetNameValidator::~FKismetNameValidator()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1140317"></a>

## FKismetNameValidator::GetMaximumNameLength

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 90 · prototype

```
int32 FKismetNameValidator::GetMaximumNameLength()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129834)

Комментарий исходника

```
Return the name validator maximum string length
```

<a id="sym-1140318"></a>

## FKismetNameValidator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 93 · prototype

```
EValidatorResult FKismetNameValidator::IsValid(const FString & Name,bool bOriginal=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129835)

Комментарий исходника

```
Begin FNameValidatorInterface
```

<a id="sym-1140319"></a>

## FKismetNameValidator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 94 · prototype

```
EValidatorResult FKismetNameValidator::IsValid(const FName & Name,bool bOriginal=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129836)

<a id="sym-1140320"></a>

## FStringSetNameValidator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 114 · prototype

```
EValidatorResult FStringSetNameValidator::IsValid(const FString & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129837)

Комментарий исходника

```
Begin FNameValidatorInterface
```

<a id="sym-1140321"></a>

## FStringSetNameValidator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 115 · prototype

```
EValidatorResult FStringSetNameValidator::IsValid(const FName & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129838)

<a id="sym-1140322"></a>

## FStringSetNameValidator::FStringSetNameValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 119 · function

```
FStringSetNameValidator::FStringSetNameValidator(const FString & InExistingName)
```

AST · строки 119–122

```
120 Инициализирует — : ExistingName(InExistingName)
121 Пустое тело функции.
```

<a id="sym-1140323"></a>

## FAnimStateTransitionNodeSharedRulesNameValidator::FAnimStateTransitionNodeSharedRulesNameValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 136 · prototype

```
FAnimStateTransitionNodeSharedRulesNameValidator::FAnimStateTransitionNodeSharedRulesNameValidator(class UAnimStateTransitionNode * InStateTransitionNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129839)

<a id="sym-1140324"></a>

## FAnimStateTransitionNodeSharedCrossfadeNameValidator::FAnimStateTransitionNodeSharedCrossfadeNameValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 145 · prototype

```
FAnimStateTransitionNodeSharedCrossfadeNameValidator::FAnimStateTransitionNodeSharedCrossfadeNameValidator(class UAnimStateTransitionNode * InStateTransitionNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129840)

<a id="sym-1140325"></a>

## FDummyNameValidator::FDummyNameValidator

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 155 · function

```
FDummyNameValidator::FDummyNameValidator(EValidatorResult InReturnValue)
```

AST · строки 155–155

```
155 Инициализирует — : ReturnValue(InReturnValue)
155 Пустое тело функции.
```

<a id="sym-1140326"></a>

## FDummyNameValidator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 158 · function

```
EValidatorResult FDummyNameValidator::IsValid(const FString & Name,bool bOriginal)
```

AST · строки 158–158

```
158 Возвращает ReturnValue
```

<a id="sym-1140327"></a>

## FDummyNameValidator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/Kismet2NameValidators.h, строка 159 · function

```
EValidatorResult FDummyNameValidator::IsValid(const FName & Name,bool bOriginal)
```

AST · строки 159–159

```
159 Возвращает ReturnValue
```

<a id="sym-1140328"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlueprintDebug,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1140329"></a>

## FPropertyInstanceInfo::FPropertyInstanceInfo

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 69 · prototype

```
FPropertyInstanceInfo::FPropertyInstanceInfo(FPropertyInstance PropertyInstance,const TSharedPtr<FPropertyInstanceInfo> & Parent=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129927)

Комментарий исходника

```
Helper constructor. call FKismetDebugUtilities::GetDebugInfo or
FKismetDebugUtilities::GetDebugInfoInternal instead
```

<a id="sym-1140330"></a>

## FPropertyInstanceInfo::Make

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 74 · prototype

```
TSharedPtr<FPropertyInstanceInfo> FPropertyInstanceInfo::Make(FPropertyInstance PropertyInstance,const TSharedPtr<FPropertyInstanceInfo> & Parent)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129928)

Комментарий исходника

```
Constructs a Shared FPropertyInstanceInfo
```

<a id="sym-1140331"></a>

## FPropertyInstanceInfo::PopulateChildren

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 79 · prototype

```
void FPropertyInstanceInfo::PopulateChildren(FPropertyInstance PropertyInstance)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129929)

Комментарий исходника

```
populates a FDebugInfo::Children with sub-properties (non-recursive)
```

<a id="sym-1140332"></a>

## FPropertyInstanceInfo::ResolvePathToProperty

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 82 · prototype

```
TSharedPtr<FPropertyInstanceInfo> FPropertyInstanceInfo::ResolvePathToProperty(const TArray<FName> & InPathToProperty)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129930)

Комментарий исходника

```
Resolves the PathToProperty treating this PropertyInstance as the head of the path
```

<a id="sym-1140333"></a>

## FPropertyInstanceInfo::GetWatchText

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 85 · prototype

```
FString FPropertyInstanceInfo::GetWatchText() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129934)

Комментарий исходника

```
Returns the watch text for info popup bubbles on the graph
```

<a id="sym-1140334"></a>

## FPropertyInstanceInfo::GetChildren

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 88 · prototype

```
const TArray<TSharedPtr<FPropertyInstanceInfo>> & FPropertyInstanceInfo::GetChildren()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129936)

Комментарий исходника

```
Returns children of this node (generating them if necessary)
```

<a id="sym-1140335"></a>

## FPropertyInstanceInfo::GetPropertyInstance

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 103 · prototype

```
FPropertyInstance FPropertyInstanceInfo::GetPropertyInstance() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129937)

<a id="sym-1140336"></a>

## GetTypeHash

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 109 · function

```
uint32 GetTypeHash(const FPropertyInstanceInfo::FPropertyInstance & PropertyInstance)
```

AST · строки 109–112

```
111 Возвращает HashCombine(GetTypeHash(PropertyInstance.Property), GetTypeHash(PropertyInstance.Value))
```

<a id="sym-1140337"></a>

## operator ==

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 114 · function

```
bool operator ==(const FPropertyInstanceInfo::FPropertyInstance & A,const FPropertyInstanceInfo::FPropertyInstance & B)
```

AST · строки 114–117

```
116 Возвращает A.Property == B.Property && A.Value == B.Value
```

<a id="sym-1140338"></a>

## FObjectsBeingDebuggedIterator::FObjectsBeingDebuggedIterator

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 127 · prototype

```
FObjectsBeingDebuggedIterator::FObjectsBeingDebuggedIterator()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129733)

<a id="sym-1140339"></a>

## FObjectsBeingDebuggedIterator::operator *

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 131 · prototype

```
UObject * FObjectsBeingDebuggedIterator::operator *() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129735)

Комментарий исходника

```
@{
```

<a id="sym-1140340"></a>

## FObjectsBeingDebuggedIterator::operator ->

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 132 · prototype

```
UObject * FObjectsBeingDebuggedIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129736)

<a id="sym-1140341"></a>

## FObjectsBeingDebuggedIterator::operator ++

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 136 · prototype

```
FObjectsBeingDebuggedIterator & FObjectsBeingDebuggedIterator::operator ++()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129737)

Комментарий исходника

```
Advances iterator to the next element in the container.
```

<a id="sym-1140342"></a>

## FObjectsBeingDebuggedIterator::operator bool

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 139 · function

```
FObjectsBeingDebuggedIterator::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–142

```
141 Возвращает IsValid()
```

<a id="sym-1140343"></a>

## FObjectsBeingDebuggedIterator::operator !

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 144 · function

```
bool FObjectsBeingDebuggedIterator::operator !() const
```

AST · строки 144–147

```
146 Возвращает !(bool)*this
```

<a id="sym-1140344"></a>

## FObjectsBeingDebuggedIterator::FindNextLevelScriptActor

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 153 · prototype

```
void FObjectsBeingDebuggedIterator::FindNextLevelScriptActor()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129739)

<a id="sym-1140345"></a>

## FObjectsBeingDebuggedIterator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 154 · prototype

```
bool FObjectsBeingDebuggedIterator::IsValid() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129738)

<a id="sym-1140346"></a>

## FObjectsBeingDebuggedIterator::GetWorld

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 155 · prototype

```
UWorld * FObjectsBeingDebuggedIterator::GetWorld() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129734)

<a id="sym-1140347"></a>

## FBlueprintObjectsBeingDebuggedIterator::FBlueprintObjectsBeingDebuggedIterator

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 167 · prototype

```
FBlueprintObjectsBeingDebuggedIterator::FBlueprintObjectsBeingDebuggedIterator(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129728)

<a id="sym-1140348"></a>

## FBlueprintObjectsBeingDebuggedIterator::operator *

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 171 · prototype

```
UObject * FBlueprintObjectsBeingDebuggedIterator::operator *() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129729)

Комментарий исходника

```
@{
```

<a id="sym-1140349"></a>

## FBlueprintObjectsBeingDebuggedIterator::operator ->

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 172 · prototype

```
UObject * FBlueprintObjectsBeingDebuggedIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129730)

<a id="sym-1140350"></a>

## FBlueprintObjectsBeingDebuggedIterator::operator ++

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 176 · prototype

```
FBlueprintObjectsBeingDebuggedIterator & FBlueprintObjectsBeingDebuggedIterator::operator ++()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129731)

Комментарий исходника

```
Advances iterator to the next element in the container.
```

<a id="sym-1140351"></a>

## FBlueprintObjectsBeingDebuggedIterator::operator bool

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 179 · function

```
FBlueprintObjectsBeingDebuggedIterator::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179–182

```
181 Возвращает IsValid()
```

<a id="sym-1140352"></a>

## FBlueprintObjectsBeingDebuggedIterator::operator !

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 184 · function

```
bool FBlueprintObjectsBeingDebuggedIterator::operator !() const
```

AST · строки 184–187

```
186 Возвращает !(bool)*this
```

<a id="sym-1140353"></a>

## FBlueprintObjectsBeingDebuggedIterator::IsValid

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 192 · prototype

```
bool FBlueprintObjectsBeingDebuggedIterator::IsValid() const
```

[Разбор связанной реализации](symbols-1130.md#sym-1129732)

<a id="sym-1140354"></a>

## FKismetDebugUtilities::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 202 · prototype

```
FKismetDebugUtilities::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWatchedPinsListChanged,class UBlueprint *)
```

Явное объявление · строки 202–202

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWatchedPinsListChanged,class UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1140355"></a>

## FKismetDebugUtilities::OnScriptException

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 204 · prototype

```
void FKismetDebugUtilities::OnScriptException(const UObject * ActiveObject,const FFrame & StackFrame,const FBlueprintExceptionInfo & Info)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129848)

<a id="sym-1140356"></a>

## FKismetDebugUtilities::GetCurrentInstruction

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 207 · prototype

```
class:UEdGraphNode * FKismetDebugUtilities::GetCurrentInstruction()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129859)

Комментарий исходника

```
Returns the current instruction; if a debugging session has started; otherwise none
```

<a id="sym-1140357"></a>

## FKismetDebugUtilities::GetMostRecentBreakpointHit

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 210 · prototype

```
class:UEdGraphNode * FKismetDebugUtilities::GetMostRecentBreakpointHit()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129860)

Комментарий исходника

```
Returns the most recent hit breakpoint; if a debugging session has started; otherwise none
```

<a id="sym-1140358"></a>

## FKismetDebugUtilities::GetCurrentDebuggingWorld

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 213 · prototype

```
UWorld * FKismetDebugUtilities::GetCurrentDebuggingWorld()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129861)

Комментарий исходника

```
Returns the most recent hit breakpoint; if a debugging session has started in PIE/SIE; otherwise none
```

<a id="sym-1140359"></a>

## FKismetDebugUtilities::RequestAbortingExecution

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 216 · prototype

```
void FKismetDebugUtilities::RequestAbortingExecution()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129844)

Комментарий исходника

```
Request abort the current frame execution
```

<a id="sym-1140360"></a>

## FKismetDebugUtilities::RequestSingleStepIn

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 219 · prototype

```
void FKismetDebugUtilities::RequestSingleStepIn()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129845)

Комментарий исходника

```
Request an attempt to single-step to the next node
```

<a id="sym-1140361"></a>

## FKismetDebugUtilities::RequestStepOver

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 222 · prototype

```
void FKismetDebugUtilities::RequestStepOver()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129846)

Комментарий исходника

```
Request an attempt to step over to the next node in this graph or the calling graph
```

<a id="sym-1140362"></a>

## FKismetDebugUtilities::RequestStepOut

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 225 · prototype

```
void FKismetDebugUtilities::RequestStepOut()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129847)

Комментарий исходника

```
Request an attempt to step out of the current graph
```

<a id="sym-1140363"></a>

## FKismetDebugUtilities::EndOfScriptExecution

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 228 · prototype

```
void FKismetDebugUtilities::EndOfScriptExecution(const FBlueprintContextTracker & BlueprintContext)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129843)

Комментарий исходника

```
Called on terminatation of the current script execution so we can reset any break conditions
```

<a id="sym-1140364"></a>

## FKismetDebugUtilities::GetTraceStack

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 234 · prototype

```
const TSimpleRingBuffer<FKismetTraceSample> & FKismetDebugUtilities::GetTraceStack()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129855)

Комментарий исходника

```
Get the trace stack
```

<a id="sym-1140365"></a>

## FKismetDebugUtilities::FindSourceNodeForCodeLocation

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 237 · prototype

```
class:UEdGraphNode * FKismetDebugUtilities::FindSourceNodeForCodeLocation(const UObject * Object,const UFunction * Function,int32 DebugOpcodeOffset,bool bAllowImpreciseHit=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129856)

Комментарий исходника

```
Find the node that resulted in code at the specified location in the Object, or NULL if there was a problem (e.g., no debugging information was generated)
```

<a id="sym-1140366"></a>

## FKismetDebugUtilities::FindClassForNode

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 240 · prototype

```
const UClass * FKismetDebugUtilities::FindClassForNode(const UObject * Object,const UFunction * Function)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129854)

Комментарий исходника

```
Return proper class for breakpoint
```

<a id="sym-1140367"></a>

## FKismetDebugUtilities::NotifyDebuggerOfStartOfGameFrame

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 243 · prototype

```
void FKismetDebugUtilities::NotifyDebuggerOfStartOfGameFrame(UWorld * CurrentWorld)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129862)

Комментарий исходника

```
Notify the debugger of the start of the game frame
```

<a id="sym-1140368"></a>

## FKismetDebugUtilities::NotifyDebuggerOfEndOfGameFrame

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 246 · prototype

```
void FKismetDebugUtilities::NotifyDebuggerOfEndOfGameFrame(UWorld * CurrentWorld)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129863)

Комментарий исходника

```
Notify the debugger of the end of the game frame
```

<a id="sym-1140369"></a>

## FKismetDebugUtilities::IsSingleStepping

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 249 · prototype

```
bool FKismetDebugUtilities::IsSingleStepping()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129864)

Комментарий исходника

```
Whether or not we are single stepping
```

<a id="sym-1140370"></a>

## FKismetDebugUtilities::IsBreakpointValid

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 254 · prototype

```
bool FKismetDebugUtilities::IsBreakpointValid(const FBlueprintBreakpoint & Breakpoint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129874)

Комментарий исходника

```
Is the node a valid breakpoint target? (i.e., the node is impure and ended up generating code)
```

<a id="sym-1140371"></a>

## FKismetDebugUtilities::SetBreakpointLocation

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 257 · prototype

```
void FKismetDebugUtilities::SetBreakpointLocation(FBlueprintBreakpoint & Breakpoint,UEdGraphNode * NewNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129875)

Комментарий исходника

```
Set the node that the breakpoint should focus on
```

<a id="sym-1140372"></a>

## FKismetDebugUtilities::SetBreakpointEnabled

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 260 · prototype

```
void FKismetDebugUtilities::SetBreakpointEnabled(FBlueprintBreakpoint & Breakpoint,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129876)

Комментарий исходника

```
Set or clear the enabled flag for the breakpoint
```

<a id="sym-1140373"></a>

## FKismetDebugUtilities::SetBreakpointEnabled

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 261 · prototype

```
void FKismetDebugUtilities::SetBreakpointEnabled(const UEdGraphNode * OwnerNode,const UBlueprint * OwnerBlueprint,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129877)

<a id="sym-1140374"></a>

## FKismetDebugUtilities::SetBreakpointEnabledForSingleStep

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 264 · prototype

```
void FKismetDebugUtilities::SetBreakpointEnabledForSingleStep(FBlueprintBreakpoint & Breakpoint,bool bDeleteAfterStep)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129878)

Комментарий исходника

```
Sets this breakpoint up as a single-step breakpoint (will disable or delete itself after one go if the breakpoint wasn't already enabled)
```

<a id="sym-1140375"></a>

## FKismetDebugUtilities::ReapplyBreakpoint

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 267 · prototype

```
void FKismetDebugUtilities::ReapplyBreakpoint(FBlueprintBreakpoint & Breakpoint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129879)

Комментарий исходника

```
Reapplies the breakpoint (used after recompiling to ensure it is set if needed)
```

<a id="sym-1140376"></a>

## FKismetDebugUtilities::RemoveBreakpointFromNode

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 270 · prototype

```
void FKismetDebugUtilities::RemoveBreakpointFromNode(const UEdGraphNode * OwnerNode,const UBlueprint * OwnerBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129880)

Комментарий исходника

```
Start the process of deleting this breakpoint
```

<a id="sym-1140377"></a>

## FKismetDebugUtilities::UpdateBreakpointStateWhenHit

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 273 · prototype

```
void FKismetDebugUtilities::UpdateBreakpointStateWhenHit(const UEdGraphNode * OwnerNode,const UBlueprint * OwnerBlueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129882)

Комментарий исходника

```
Update the internal state of the breakpoint when it got hit
```

<a id="sym-1140378"></a>

## FKismetDebugUtilities::GetBreakpointInstallationSites

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 276 · prototype

```
void FKismetDebugUtilities::GetBreakpointInstallationSites(const FBlueprintBreakpoint & Breakpoint,TArray<uint8 * > & InstallSites)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129884)

Комментарий исходника

```
Returns the installation site(s); don't cache these pointers!
```

<a id="sym-1140379"></a>

## FKismetDebugUtilities::SetBreakpointInternal

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 279 · prototype

```
void FKismetDebugUtilities::SetBreakpointInternal(FBlueprintBreakpoint & Breakpoint,bool bShouldBeEnabled)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129883)

Комментарий исходника

```
Install/uninstall the breakpoint into/from the script code for the generated class that contains the node
```

<a id="sym-1140380"></a>

## FKismetDebugUtilities::GetValidBreakpointLocations

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 282 · prototype

```
void FKismetDebugUtilities::GetValidBreakpointLocations(const class UK2Node_MacroInstance * MacroInstanceNode,TArray<const UEdGraphNode * > & BreakpointLocations)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129885)

Комментарий исходника

```
Returns the set of valid macro source node breakpoint location(s) for the given macro instance node. The set may be empty.
```

<a id="sym-1140381"></a>

## FKismetDebugUtilities::CreateBreakpoint

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 285 · prototype

```
void FKismetDebugUtilities::CreateBreakpoint(const UBlueprint * Blueprint,UEdGraphNode * Node,bool bIsEnabled=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129886)

Комментарий исходника

```
Adds a breakpoint to the provided node
```

<a id="sym-1140382"></a>

## FKismetDebugUtilities::ForeachBreakpoint

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 292 · prototype

```
void FKismetDebugUtilities::ForeachBreakpoint(const UBlueprint * Blueprint,TFunctionRef<void (FBlueprintBreakpoint &)> Task)
```

Комментарий исходника

```
Performs a task on every breakpoint in the provided blueprint
@param Blueprint The owning blueprint of the breakpoints to iterate
@param Task function to be called on every element
```

<a id="sym-1140383"></a>

## FKismetDebugUtilities::RemoveBreakpointsByPredicate

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 299 · prototype

```
void FKismetDebugUtilities::RemoveBreakpointsByPredicate(const UBlueprint * Blueprint,const TFunctionRef<bool (const FBlueprintBreakpoint &)> Predicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129889)

Комментарий исходника

```
Removes any breakpoint that matches the provided predicate
@param Blueprint The owning blueprint of the breakpoints to iterate
@param Predicate function that returns true if a breakpoint should be removed
```

<a id="sym-1140384"></a>

## FKismetDebugUtilities::FindBreakpointByPredicate

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 306 · prototype

```
FBlueprintBreakpoint * FKismetDebugUtilities::FindBreakpointByPredicate(const UBlueprint * Blueprint,const TFunctionRef<bool (const FBlueprintBreakpoint &)> Predicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129890)

Комментарий исходника

```
Returns the first breakpoint that matches the provided predicate or nullptr if nothing matched
@param Blueprint The owning blueprint of the breakpoints to iterate
@param Predicate function that returns true for the found breakpoint
```

<a id="sym-1140385"></a>

## FKismetDebugUtilities::BlueprintHasBreakpoints

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 309 · prototype

```
bool FKismetDebugUtilities::BlueprintHasBreakpoints(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129900)

Комментарий исходника

```
Queries whether a blueprint has breakpoints in it
```

<a id="sym-1140386"></a>

## FKismetDebugUtilities::RestoreBreakpointsOnLoad

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 312 · prototype

```
void FKismetDebugUtilities::RestoreBreakpointsOnLoad(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129893)

Комментарий исходника

```
Handles breakpoint validation/restoration after loading the given Blueprint
```

<a id="sym-1140387"></a>

## FKismetDebugUtilities::PostDuplicateBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 317 · prototype

```
void FKismetDebugUtilities::PostDuplicateBlueprint(UBlueprint * SrcBlueprint,UBlueprint * DupBlueprint,const TArray<UEdGraphNode * > & DupNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129897)

Комментарий исходника

```
Duplicates debug data from original blueprint to new duplicated blueprint
```

<a id="sym-1140388"></a>

## FKismetDebugUtilities::FindClassPropertyForPin

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 320 · prototype

```
class:FProperty * FKismetDebugUtilities::FindClassPropertyForPin(UBlueprint * Blueprint,const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129901)

Комментарий исходника

```
Looks thru the debugging data for any class variables associated with the pin
```

<a id="sym-1140389"></a>

## FKismetDebugUtilities::FindClassPropertyForNode

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 323 · prototype

```
class:FProperty * FKismetDebugUtilities::FindClassPropertyForNode(UBlueprint * Blueprint,const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129902)

Комментарий исходника

```
Looks thru the debugging data for any class variables associated with the node (e.g., temporary variables or timelines)
```

<a id="sym-1140390"></a>

## FKismetDebugUtilities::HasDebuggingData

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 326 · prototype

```
bool FKismetDebugUtilities::HasDebuggingData(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129896)

Комментарий исходника

```
Is there debugging data available for this blueprint?
```

<a id="sym-1140391"></a>

## FKismetDebugUtilities::CanInspectPinValue

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 329 · prototype

```
bool FKismetDebugUtilities::CanInspectPinValue(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129922)

Комментарий исходника

```
Determines if the given pin's value can be inspected
```

<a id="sym-1140392"></a>

## FKismetDebugUtilities::FindBreakpointForNode

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 332 · prototype

```
FBlueprintBreakpoint * FKismetDebugUtilities::FindBreakpointForNode(const UEdGraphNode * OwnerNode,const UBlueprint * OwnerBlueprint,bool bCheckSubLocations=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129891)

Комментарий исходника

```
Returns the breakpoint associated with a node, or NULL
```

<a id="sym-1140393"></a>

## FKismetDebugUtilities::ClearBreakpoints

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 335 · prototype

```
void FKismetDebugUtilities::ClearBreakpoints(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129903)

Комментарий исходника

```
Deletes all breakpoints in this blueprint
```

<a id="sym-1140394"></a>

## FKismetDebugUtilities::ClearBreakpointsForPath

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 336 · prototype

```
void FKismetDebugUtilities::ClearBreakpointsForPath(const FString & BlueprintPath)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129904)

<a id="sym-1140395"></a>

## FKismetDebugUtilities::CanWatchPin

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 347 · prototype

```
bool FKismetDebugUtilities::CanWatchPin(const UBlueprint * Blueprint,const UEdGraphPin * Pin,const TArray<FName> & InPathToProperty=TArray<FName> ())
```

[Разбор связанной реализации](symbols-1130.md#sym-1129905)

Комментарий исходника

```
Returns whether a pin property can be watched
@param Blueprint The blueprint that owns the pin
@param Pin The Pin to check if it can be watched
@param InPathToProperty Path to the property on the pin to watch
```

<a id="sym-1140396"></a>

## FKismetDebugUtilities::IsPinBeingWatched

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 355 · prototype

```
bool FKismetDebugUtilities::IsPinBeingWatched(const UBlueprint * Blueprint,const UEdGraphPin * Pin,const TArray<FName> & InPathToProperty=TArray<FName> ())
```

[Разбор связанной реализации](symbols-1130.md#sym-1129906)

Комментарий исходника

```
Returns whether a pin property is being watched
@param Blueprint The blueprint that owns the pin
@param Pin The Pin to check if it's being watched
@param InPathToProperty Path to the property on the pin to watch
```

<a id="sym-1140397"></a>

## FKismetDebugUtilities::DoesPinHaveWatches

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 362 · prototype

```
bool FKismetDebugUtilities::DoesPinHaveWatches(const UBlueprint * Blueprint,const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129907)

Комментарий исходника

```
Returns whether there are any watched properties for a given pin 
@param Blueprint The blueprint that owns the pin
@param Pin The Pin to check if it has any watches
```

<a id="sym-1140398"></a>

## FKismetDebugUtilities::TogglePinWatch

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 369 · prototype

```
void FKismetDebugUtilities::TogglePinWatch(const UBlueprint * Blueprint,const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129911)

Комментарий исходника

```
Toggles whether a pin is being watched 
@param Blueprint The blueprint that owns the pin
@param Pin The Pin to watch
```

<a id="sym-1140399"></a>

## FKismetDebugUtilities::RemovePinWatch

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 378 · prototype

```
bool FKismetDebugUtilities::RemovePinWatch(const UBlueprint * Blueprint,const UEdGraphPin * Pin,const TArray<FName> & InPathToProperty=TArray<FName> ())
```

[Разбор связанной реализации](symbols-1130.md#sym-1129908)

Комментарий исходника

```
Removes a pin property Watch 
@param Blueprint The blueprint that owns the pin
@param Pin The Pin to stop watching
@param InPathToProperty Path to the property on the pin to stop watching
@return true if a watch was found and removed
```

<a id="sym-1140400"></a>

## FKismetDebugUtilities::AddPinWatch

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 385 · prototype

```
void FKismetDebugUtilities::AddPinWatch(const UBlueprint * Blueprint,FBlueprintWatchedPin && WatchedPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129910)

Комментарий исходника

```
Adds a pin property watch 
@param Blueprint The blueprint that owns the pin
@param WatchedPin The Pin to watch
```

<a id="sym-1140401"></a>

## FKismetDebugUtilities::ClearPinWatches

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 388 · prototype

```
void FKismetDebugUtilities::ClearPinWatches(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129912)

Комментарий исходника

```
Removes all Watched pins from a blueprint
```

<a id="sym-1140402"></a>

## FKismetDebugUtilities::BlueprintHasPinWatches

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 391 · prototype

```
bool FKismetDebugUtilities::BlueprintHasPinWatches(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129913)

Комментарий исходника

```
Returns whether any pins are watched for a Blueprint
```

<a id="sym-1140403"></a>

## FKismetDebugUtilities::ForeachPinWatch

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 398 · prototype

```
void FKismetDebugUtilities::ForeachPinWatch(const UBlueprint * Blueprint,TFunctionRef<void (UEdGraphPin *)> Task)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129914)

Комментарий исходника

```
Performs a task on every watched pin in the provided blueprint
@param Blueprint The owning blueprint of the watched pins to iterate
@param Task function to be called on every element
```

<a id="sym-1140404"></a>

## FKismetDebugUtilities::ForeachPinPropertyWatch

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 405 · prototype

```
void FKismetDebugUtilities::ForeachPinPropertyWatch(const UBlueprint * Blueprint,TFunctionRef<void (FBlueprintWatchedPin &)> Task)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129915)

Комментарий исходника

```
Performs a task on every watched pin in the provided blueprint
@param Blueprint The owning blueprint of the watched pins to iterate
@param Task function to be called on every element
```

<a id="sym-1140405"></a>

## FKismetDebugUtilities::RemovePinWatchesByPredicate

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 412 · prototype

```
bool FKismetDebugUtilities::RemovePinWatchesByPredicate(const UBlueprint * Blueprint,const TFunctionRef<bool (const UEdGraphPin *)> Predicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129916)

Комментарий исходника

```
Removes any watched pin that matches the provided predicate
@param Blueprint The owning blueprint of the watched pins to iterate
@param Predicate function that returns true if a watched pin should be removed
```

<a id="sym-1140406"></a>

## FKismetDebugUtilities::RemovePinPropertyWatchesByPredicate

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 419 · prototype

```
bool FKismetDebugUtilities::RemovePinPropertyWatchesByPredicate(const UBlueprint * Blueprint,const TFunctionRef<bool (const FBlueprintWatchedPin &)> Predicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129918)

Комментарий исходника

```
Removes any watched pin that matches the provided predicate
@param Blueprint The owning blueprint of the watched pins to iterate
@param Predicate function that returns true if a watched pin should be removed
```

<a id="sym-1140407"></a>

## FKismetDebugUtilities::FindPinWatchByPredicate

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 426 · prototype

```
UEdGraphPin * FKismetDebugUtilities::FindPinWatchByPredicate(const UBlueprint * Blueprint,const TFunctionRef<bool (const UEdGraphPin *)> Predicate)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129920)

Комментарий исходника

```
Returns the first watched pin that matches the provided predicate or nullptr if nothing matched
@param Blueprint The owning blueprint of the watched pins to iterate
@param Predicate function that returns true for the found watched pin
```

<a id="sym-1140408"></a>

## FKismetDebugUtilities::GetWatchText

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 444 · prototype

```
EWatchTextResult FKismetDebugUtilities::GetWatchText(FString & OutWatchText,UBlueprint * Blueprint,UObject * ActiveObject,const UEdGraphPin * WatchPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129921)

Комментарий исходника

```
Gets the watched tooltip for a specified site
```

<a id="sym-1140409"></a>

## FKismetDebugUtilities::GetDebugInfo

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 447 · prototype

```
EWatchTextResult FKismetDebugUtilities::GetDebugInfo(TSharedPtr<FPropertyInstanceInfo> & OutDebugInfo,UBlueprint * Blueprint,UObject * ActiveObject,const UEdGraphPin * WatchPin)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129923)

Комментарий исходника

```
Gets the debug info for a specified site
```

<a id="sym-1140410"></a>

## FKismetDebugUtilities::GetDebugInfoInternal

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 450 · prototype

```
void FKismetDebugUtilities::GetDebugInfoInternal(TSharedPtr<FPropertyInstanceInfo> & DebugInfo,const FProperty * Property,const void * PropertyValue)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129926)

Комментарий исходника

```
Retrieves Debug info from a Property and a pointer to it's associated data
```

<a id="sym-1140411"></a>

## FKismetDebugUtilities::GetAndClearLastExceptionMessage

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 454 · prototype

```
FText FKismetDebugUtilities::GetAndClearLastExceptionMessage()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129938)

Комментарий исходника

```
@TODO: Pretty lame way to handle this messaging, ideally the entire Info object gets pushed into the editor when intraframe debugging is triggered!
This doesn't work properly if there is more than one blueprint editor open at once either (one will consume it, the others will be left in the cold)
```

<a id="sym-1140412"></a>

## FKismetDebugUtilities::CheckBreakConditions

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 456 · prototype

```
void FKismetDebugUtilities::CheckBreakConditions(UEdGraphNode * NodeStoppedAt,bool bHitBreakpoint,int32 BreakpointOffset,bool & InOutBreakExecution)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129857)

<a id="sym-1140413"></a>

## FKismetDebugUtilities::AttemptToBreakExecution

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 457 · prototype

```
void FKismetDebugUtilities::AttemptToBreakExecution(UBlueprint * BlueprintObj,const UObject * ActiveObject,const FFrame & StackFrame,const FBlueprintExceptionInfo & Info,UEdGraphNode * NodeStoppedAt,int32 DebugOpcodeOffset)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129858)

<a id="sym-1140414"></a>

## FKismetDebugUtilities::GetDebugInfo_InContainer

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 459 · prototype

```
void FKismetDebugUtilities::GetDebugInfo_InContainer(int32 Index,TSharedPtr<FPropertyInstanceInfo> & DebugInfo,const FProperty * Property,const void * Data)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129925)

<a id="sym-1140415"></a>

## FKismetDebugUtilities::FindDebuggingData

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 476 · prototype

```
EWatchTextResult FKismetDebugUtilities::FindDebuggingData(UBlueprint * Blueprint,UObject * ActiveObject,const UEdGraphPin * WatchPin,const FProperty * & OutProperty,const void * & OutData,const void * & OutDelta,UObject * & OutParent,TArray<UObject * > & SeenObjects,bool * bOutIsDirectPtr=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129924)

Комментарий исходника

```
@brief	Helper function for converting between blueprint and debuggable data
		output params are only valid if the return result is EWatchTextResult::EWTR_Valid

@param 	Blueprint		Active blueprint that is being debugged
@param 	ActiveObject	Instance of the object that is being debugged
@param 	WatchPin		The pin where this debug breakpoint is from
@param 	OutProperty		Property of interest
@param 	OutData			Populated with the property address of interest
@param 	OutDelta		Populated with the same thing as OutData
@param 	OutParent		Populated with the active object
@param 	SeenObjects		Used to track what objects have been traversed to find the OutProperty address
@param 	bOutIsDirectPtr	True if OutData/OutDelta point directly at the property rather than its base address
@return	EWTR_Valid if the debug data could be found, otherwise an appropriate error code
```

<a id="sym-1140416"></a>

## FKismetDebugUtilities::GetPerBlueprintSettings

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 480 · prototype

```
struct:FPerBlueprintSettings * FKismetDebugUtilities::GetPerBlueprintSettings(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129865)

Комментарий исходника

```
Retrieve the user settings associated with a blueprint.
returns null if the blueprint has default settings (no breakpoints and no watches)
```

<a id="sym-1140417"></a>

## FKismetDebugUtilities::GetBreakpoints

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 484 · prototype

```
TArray<FBlueprintBreakpoint> * FKismetDebugUtilities::GetBreakpoints(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129866)

Комментарий исходника

```
Retrieve the Array of breakpoints associated with a blueprint.
returns null if there are no breakpoints associated with this blueprint
```

<a id="sym-1140418"></a>

## FKismetDebugUtilities::GetWatchedPins

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 488 · prototype

```
TArray<FBlueprintWatchedPin> * FKismetDebugUtilities::GetWatchedPins(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129867)

Комментарий исходника

```
Retrieve the Array of watched pins associated with a blueprint.
returns null if there are no watched pins associated with this blueprint
```

<a id="sym-1140419"></a>

## FKismetDebugUtilities::SaveBlueprintEditorSettings

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 491 · prototype

```
void FKismetDebugUtilities::SaveBlueprintEditorSettings()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129868)

Комментарий исходника

```
Save any modifications made to breakpoints
```

<a id="sym-1140420"></a>

## FKismetDebugUtilities::CleanupBreakpoints

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 493 · prototype

```
void FKismetDebugUtilities::CleanupBreakpoints(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129869)

<a id="sym-1140421"></a>

## FKismetDebugUtilities::CleanupWatches

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 494 · prototype

```
void FKismetDebugUtilities::CleanupWatches(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129871)

<a id="sym-1140422"></a>

## FKismetDebugUtilities::RemoveEmptySettings

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 495 · prototype

```
void FKismetDebugUtilities::RemoveEmptySettings(const FString & BlueprintPath)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129873)

<a id="sym-1140423"></a>

## FKismetDebugUtilities::TracepointBreakAllowedOnOwningWorld

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 498 · prototype

```
bool FKismetDebugUtilities::TracepointBreakAllowedOnOwningWorld(const UObject * ObjOuter)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129853)

Комментарий исходника

```
Looks along the outer chain to find the owning world and disallowing breaking on tracepoints for editor preview and inactive worlds.
```

<a id="sym-1140424"></a>

## FKismetDebugUtilities::FKismetDebugUtilities

Source/Editor/UnrealEd/Public/Kismet2/KismetDebugUtilities.h, строка 501 · function

```
FKismetDebugUtilities::FKismetDebugUtilities()
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1140425"></a>

## FKismetEditorUtilities::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 76 · prototype

```
FKismetEditorUtilities::DECLARE_DELEGATE_OneParam(FOnBlueprintCreated,UBlueprint *)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlueprintCreated,UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1140426"></a>

## FKismetEditorUtilities::CreateBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 110 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprint(UClass * ParentClass,UObject * Outer,const FName NewBPName,enum EBlueprintType BlueprintType,FName CallingContext=NAME_None)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129747)

Комментарий исходника

```
Create a new Blueprint and initialize it to a valid state.

@param ParentClass					the parent class of the new blueprint
@param Outer							the outer object of the new blueprint
@param NewBPName						the name of the new blueprint
@param BlueprintType					the type of the new blueprint (normal, const, etc)
@param CallingContext				the name of the calling method or module used to identify creation methods to engine analytics/usage stats (default None will be ignored)
@return								the new blueprint
```

<a id="sym-1140427"></a>

## FKismetEditorUtilities::CreateBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 124 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprint(UClass * ParentClass,UObject * Outer,const FName NewBPName,enum EBlueprintType BlueprintType,TSubclassOf<UBlueprint> BlueprintClassType,TSubclassOf<UBlueprintGeneratedClass> BlueprintGeneratedClassType,FName CallingContext=NAME_None)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129748)

Комментарий исходника

```
Create a new Blueprint and initialize it to a valid state.

@param ParentClass					the parent class of the new blueprint
@param Outer							the outer object of the new blueprint
@param NewBPName						the name of the new blueprint
@param BlueprintType					the type of the new blueprint (normal, const, etc)
@param BlueprintClassType			the actual class of the blueprint asset (UBlueprint or a derived type)
@param BlueprintGeneratedClassType	the actual generated class of the blueprint asset (UBlueprintGeneratedClass or a derived type)
@param CallingContext				the name of the calling method or module used to identify creation methods to engine analytics/usage stats (default None will be ignored)
@return								the new blueprint
```

<a id="sym-1140428"></a>

## FKismetEditorUtilities::CreateUserConstructionScript

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 132 · prototype

```
UEdGraph * FKismetEditorUtilities::CreateUserConstructionScript(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129749)

Комментарий исходника

```
Creates a user construction script graph for the blueprint.

@param Blueprint					the blueprint
@return							the new UCS Graph, does not register it.
```

<a id="sym-1140429"></a>

## FKismetEditorUtilities::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 138 · prototype

```
FKismetEditorUtilities::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBlueprintUnloaded,UBlueprint *)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlueprintUnloaded,UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1140430"></a>

## FKismetEditorUtilities::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 142 · prototype

```
FKismetEditorUtilities::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBlueprintGeneratedClassUnloaded,UBlueprintGeneratedClass *)
```

Явное объявление · строки 142–142

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlueprintGeneratedClassUnloaded,UBlueprintGeneratedClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1140431"></a>

## FKismetEditorUtilities::ReplaceBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 154 · prototype

```
UBlueprint * FKismetEditorUtilities::ReplaceBlueprint(UBlueprint * Target,UBlueprint const * Replacement)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129754)

Комментарий исходника

```
Unloads the specified Blueprint (marking it pending-kill, and removing it 
from its outer package). Then proceeds to replace all references with a
copy of the one passed.

@param  Target		The Blueprint you want to unload and replace.
@param  Replacement	The Blueprint you cloned and used to replace Target.
@return The duplicated replacement Blueprint.
```

<a id="sym-1140432"></a>

## FKismetEditorUtilities::IsReferencedByUndoBuffer

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 163 · prototype

```
bool FKismetEditorUtilities::IsReferencedByUndoBuffer(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129755)

Комментарий исходника

```
Determines if the specified blueprint is referenced currently in the undo 
buffer.

@param  Blueprint	The Blueprint you want to query about.
@return True if the Blueprint is saved in the undo buffer, false if not.
```

<a id="sym-1140433"></a>

## FKismetEditorUtilities::CreateDefaultEventGraphs

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 166 · prototype

```
void FKismetEditorUtilities::CreateDefaultEventGraphs(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129746)

Комментарий исходника

```
Create the correct event graphs for this blueprint
```

<a id="sym-1140434"></a>

## FKismetEditorUtilities::CompileBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 169 · prototype

```
void FKismetEditorUtilities::CompileBlueprint(UBlueprint * BlueprintObj,EBlueprintCompileOptions CompileFlags=EBlueprintCompileOptions::None,class FCompilerResultsLog * pResults=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129756)

Комментарий исходника

```
Tries to compile a blueprint, updating any actors in the editor who are using the old class, etc...
```

<a id="sym-1140435"></a>

## FKismetEditorUtilities::GenerateBlueprintSkeleton

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 172 · prototype

```
bool FKismetEditorUtilities::GenerateBlueprintSkeleton(UBlueprint * BlueprintObj,bool bForceRegeneration=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129757)

Комментарий исходника

```
Generates a blueprint skeleton only.  Minimal compile, no notifications will be sent, no GC, etc.  Only successful if there isn't already a skeleton generated
```

<a id="sym-1140436"></a>

## FKismetEditorUtilities::ConformBlueprintFlagsAndComponents

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 175 · prototype

```
void FKismetEditorUtilities::ConformBlueprintFlagsAndComponents(UBlueprint * BlueprintObj)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129765)

Комментарий исходника

```
Tries to make sure that a data-only blueprint is conformed to its native parent, in case any native class flags have changed
```

<a id="sym-1140437"></a>

## FKismetEditorUtilities::CanCreateBlueprintOfClass

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 178 · prototype

```
bool FKismetEditorUtilities::CanCreateBlueprintOfClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129766)

Комментарий исходника

```
@return true is it's possible to create a blueprint from the specified class
```

<a id="sym-1140438"></a>

## FKismetEditorUtilities::IdentifyRootActors

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 186 · prototype

```
void FKismetEditorUtilities::IdentifyRootActors(const TArray<AActor * > & Actors,TArray<AActor * > & RootActors,TMap<AActor *,TArray<AActor * >> * AttachmentMap=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129778)

Комментарий исходника

```
Given an array of Actors, identifies which of those Actors are roots of attachment hierarchies (and implicitly which are attached to another actor in the array)
Optionally will also populate an attachment map that indicates which actors in the array are attached to each other actor (potentially indirectly)
For example if A is attached to B is attached to C and E is attached to D, and A, C, and E are in the Actors array, C and E will be in the RootActors, 
and the AttachmentMap will indicate that C has A as an attachment
```

<a id="sym-1140439"></a>

## FKismetEditorUtilities::FAddComponentsToBlueprintParams::FAddComponentsToBlueprintParams

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 203 · function

```
FKismetEditorUtilities::FAddComponentsToBlueprintParams::FAddComponentsToBlueprintParams()
```

AST · строки 203–209

```
204 Инициализирует — : HarvestMode(EAddComponentToBPHarvestMode::None) , bKeepMobility(false) , OptionalNewRootNode(nullptr) , OutNodes(nullptr)
208 Пустое тело функции.
```

<a id="sym-1140440"></a>

## FKismetEditorUtilities::AddComponentsToBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 225 · prototype

```
void FKismetEditorUtilities::AddComponentsToBlueprint(UBlueprint * Blueprint,const TArray<UActorComponent * > & Components,const FAddComponentsToBlueprintParams & Params=FAddComponentsToBlueprintParams ())
```

Комментарий исходника

```
Take a list of components that belong to a single Actor and add them to a blueprint as SCSNodes
```

<a id="sym-1140441"></a>

## FKismetEditorUtilities::FAddActorsToBlueprintParams::FAddActorsToBlueprintParams

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 230 · function

```
FKismetEditorUtilities::FAddActorsToBlueprintParams::FAddActorsToBlueprintParams()
```

AST · строки 230–236

```
231 Инициализирует — : bReplaceActors(true) , bDeferCompilation(false) , AttachNode(nullptr) , RelativeToInstance(nullptr)
235 Пустое тело функции.
```

<a id="sym-1140442"></a>

## FKismetEditorUtilities::AddActorsToBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 258 · prototype

```
void FKismetEditorUtilities::AddActorsToBlueprint(UBlueprint * Blueprint,const TArray<AActor * > & Actors,const FAddActorsToBlueprintParams & Params=FAddActorsToBlueprintParams ())
```

Комментарий исходника

```
Take a list of actors and add them to a blueprint as Child Actor Components
```

<a id="sym-1140443"></a>

## FKismetEditorUtilities::FCreateBlueprintFromActorParams::FCreateBlueprintFromActorParams

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 263 · function

```
FKismetEditorUtilities::FCreateBlueprintFromActorParams::FCreateBlueprintFromActorParams()
```

AST · строки 263–270

```
264 Инициализирует — : bReplaceActor(true) , bKeepMobility(false) , bDeferCompilation(false) , bOpenBlueprint(true) , ParentClassOverride(nullptr)
269 Пустое тело функции.
```

<a id="sym-1140444"></a>

## FKismetEditorUtilities::CreateBlueprintFromActor

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 295 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprintFromActor(const FString & Path,AActor * Actor,const FCreateBlueprintFromActorParams & Params=FCreateBlueprintFromActorParams ())
```

Комментарий исходника

```
Take an Actor and generate a blueprint based on it. Uses the Actors type as the parent class.
@param Path					The path to use when creating the package for the new blueprint
@param Actor					The actor to use as the template for the blueprint
@param Params				The parameter struct of additional behaviors
@return The blueprint created from the actor
```

<a id="sym-1140445"></a>

## FKismetEditorUtilities::CreateBlueprintFromActor

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 305 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprintFromActor(const FName BlueprintName,UObject * Outer,AActor * Actor,const FCreateBlueprintFromActorParams & Params=FCreateBlueprintFromActorParams ())
```

Комментарий исходника

```
Take an Actor and generate a blueprint based on it. Uses the Actors type as the parent class. 
@param BlueprintName			The name to use for the Blueprint
@param Outer					The outer object to create the blueprint within
@param Actor					The actor to use as the template for the blueprint
@param Params				The parameter struct of additional behaviors
@return The blueprint created from the actor
```

<a id="sym-1140446"></a>

## FKismetEditorUtilities::FCreateBlueprintFromActorsParams::FCreateBlueprintFromActorsParams

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 310 · function

```
FKismetEditorUtilities::FCreateBlueprintFromActorsParams::FCreateBlueprintFromActorsParams(const TArray<AActor * > & Actors)
```

AST · строки 310–318

```
311 Инициализирует — : RootActor(nullptr) , AdditionalActors(Actors) , bReplaceActors(true) , bDeferCompilation(false) , bOpenBlueprint(true) , ParentClass(AActor::StaticClass())
317 Пустое тело функции.
```

<a id="sym-1140447"></a>

## FKismetEditorUtilities::FCreateBlueprintFromActorsParams::FCreateBlueprintFromActorsParams

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 320 · function

```
FKismetEditorUtilities::FCreateBlueprintFromActorsParams::FCreateBlueprintFromActorsParams(AActor * RootActor,const TArray<AActor * > & ChildActors)
```

AST · строки 320–328

```
321 Инициализирует — : RootActor(RootActor) , AdditionalActors(ChildActors) , bReplaceActors(true) , bDeferCompilation(false) , bOpenBlueprint(true) , ParentClass(RootActor->GetClass())
327 Пустое тело функции.
```

<a id="sym-1140448"></a>

## FKismetEditorUtilities::CreateBlueprintFromActors

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 355 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprintFromActors(const FString & Path,const FCreateBlueprintFromActorsParams & Params)
```

Комментарий исходника

```
Take a collection of Actors and generate a blueprint based on it
@param Path					The path to use when creating the package for the new blueprint
@param Params				The parameter struct containing actors and additional behavior definitions
@return The blueprint created from the actor
```

<a id="sym-1140449"></a>

## FKismetEditorUtilities::CreateBlueprintFromActors

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 364 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprintFromActors(const FName BlueprintName,UPackage * Package,const FCreateBlueprintFromActorsParams & Params)
```

Комментарий исходника

```
Take a collection of Actors and generate a blueprint based on it
@param BlueprintName			The name to use for the Blueprint
@param Package				The package to create the blueprint within
@param Params				The parameter struct containing actors and additional behavior definitions
@return The blueprint created from the actor
```

<a id="sym-1140450"></a>

## FKismetEditorUtilities::FHarvestBlueprintFromActorsParams::FHarvestBlueprintFromActorsParams

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 369 · function

```
FKismetEditorUtilities::FHarvestBlueprintFromActorsParams::FHarvestBlueprintFromActorsParams()
```

AST · строки 369–374

```
370 Инициализирует — : bReplaceActors(true) , bOpenBlueprint(true) , ParentClass(AActor::StaticClass())
373 Пустое тело функции.
```

<a id="sym-1140451"></a>

## FKismetEditorUtilities::HarvestBlueprintFromActors

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 393 · prototype

```
UBlueprint * FKismetEditorUtilities::HarvestBlueprintFromActors(const FString & Path,const TArray<AActor * > & Actors,const FHarvestBlueprintFromActorsParams & Params=FHarvestBlueprintFromActorsParams ())
```

Комментарий исходника

```
Take a list of Actors and generate a blueprint by harvesting the components they have. 
@param Path					The path to use when creating the package for the new blueprint
@param Actors				The actor list to use as the template for the new blueprint, typically this is the currently selected actors
@param Params				The parameter struct containing actors and additional behavior definitions
@return The blueprint created from the actors
```

<a id="sym-1140452"></a>

## FKismetEditorUtilities::HarvestBlueprintFromActors

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 403 · prototype

```
UBlueprint * FKismetEditorUtilities::HarvestBlueprintFromActors(const FName BlueprintName,UPackage * Package,const TArray<AActor * > & Actors,const FHarvestBlueprintFromActorsParams & Params=FHarvestBlueprintFromActorsParams ())
```

Комментарий исходника

```
Take a list of Actors and generate a blueprint by harvesting the components they have.
@param BlueprintName			The name to use for the Blueprint
@param Parackage				The package to create the blueprint within
@param Actors				The actor list to use as the template for the new blueprint, typically this is the currently selected actors
@param Params				The parameter struct containing actors and additional behavior definitions
@return The blueprint created from the actors
```

<a id="sym-1140453"></a>

## FKismetEditorUtilities::UpdateExistingBlueprintFromActors

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 412 · prototype

```
UBlueprint * FKismetEditorUtilities::UpdateExistingBlueprintFromActors(const FString & Path,const TArray<AActor * > & Actors)
```

Комментарий исходника

```
Take a list of Actors and update an existing Blueprint by harvesting the components they have. Essentially HarvestBlueprintFromActors, but 
updates an existing Blueprint rather than creating a new one.
@param Path					The path to the existing Blueprint
@param Actors				The actor list to use as the template for the blueprint.
@return The updated blueprint, or null if it failed somehow
```

<a id="sym-1140454"></a>

## FKismetEditorUtilities::ApplyInstanceChangesToBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 418 · prototype

```
int32 FKismetEditorUtilities::ApplyInstanceChangesToBlueprint(AActor * Actor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129793)

Комментарий исходника

```
Updates this Actor's blueprint based on the actor itself. 
@return The number of properties that changes in the blueprint.
```

<a id="sym-1140455"></a>

## FKismetEditorUtilities::CreateBlueprintInstanceFromSelection

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 428 · prototype

```
AActor * FKismetEditorUtilities::CreateBlueprintInstanceFromSelection(class UBlueprint * Blueprint,const TArray<AActor * > & SelectedActors,const FVector & Location,const FRotator & Rotator,AActor * AttachParent=nullptr)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129794)

Комментарий исходника

```
Creates a new blueprint instance and replaces the provided actor list with the new actor
@param Blueprint             The blueprint class to create an actor instance from
@param SelectedActors        The list of currently selected actors in the editor
@param Location              The location of the newly created actor
@param Rotator               The rotation of the newly created actor
@param AttachParent          The actor the newly created instance should be attached to if any
```

<a id="sym-1140456"></a>

## FKismetEditorUtilities::CreateBlueprintFromClass

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 436 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprintFromClass(FText InWindowTitle,UClass * InParentClass,FString NewNameSuggestion=TEXT (""))
```

[Разбор связанной реализации](symbols-1130.md#sym-1129795)

Комментарий исходника

```
Create a new Blueprint from the supplied base class. Pops up window to let user select location and name.

@param InWindowTitle			The window title
@param InParentClass			The class to create a Blueprint based on
```

<a id="sym-1140457"></a>

## FKismetEditorUtilities::CreateBlueprintUsingAsset

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 439 · prototype

```
UBlueprint * FKismetEditorUtilities::CreateBlueprintUsingAsset(UObject * Asset,bool bOpenInEditor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129796)

Комментарий исходника

```
Create a new Actor Blueprint and add the supplied asset to it.
```

<a id="sym-1140458"></a>

## FKismetEditorUtilities::BringKismetToFocusAttentionOnObject

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 442 · prototype

```
void FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(const UObject * ObjectToFocusOn,bool bRequestRename=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129803)

Комментарий исходника

```
Open a Kismet window, focusing on the specified object (either a node, or a graph).  Prefers existing windows, but will open a new application if required.
```

<a id="sym-1140459"></a>

## FKismetEditorUtilities::BringKismetToFocusAttentionOnPin

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 445 · prototype

```
void FKismetEditorUtilities::BringKismetToFocusAttentionOnPin(const UEdGraphPin * PinToFocusOn)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129804)

Комментарий исходника

```
Open a Kismet window, focusing on the specified pin.  Prefers existing windows, but will open a new application if required.
```

<a id="sym-1140460"></a>

## FKismetEditorUtilities::ShowActorReferencesInLevelScript

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 448 · prototype

```
void FKismetEditorUtilities::ShowActorReferencesInLevelScript(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129805)

Комментарий исходника

```
Open level script kismet window and show any references to the selected actor
```

<a id="sym-1140461"></a>

## FKismetEditorUtilities::UpgradeCosmeticallyStaleBlueprint

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 452 · prototype

```
void FKismetEditorUtilities::UpgradeCosmeticallyStaleBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129806)

Комментарий исходника

```
Upgrade any cosmetically stale information in a blueprint (done when edited instead of PostLoad to make certain operations easier)
@returns True if blueprint modified, False otherwise
```

<a id="sym-1140462"></a>

## FKismetEditorUtilities::CreateNewBoundEventForActor

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 455 · prototype

```
void FKismetEditorUtilities::CreateNewBoundEventForActor(AActor * Actor,FName EventName,bool bShouldJumpToNode=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129807)

Комментарий исходника

```
Create a new event node in the level script blueprint, for the supplied Actor and event (multicast delegate property) name
```

<a id="sym-1140463"></a>

## FKismetEditorUtilities::CreateNewBoundEventForComponent

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 458 · prototype

```
void FKismetEditorUtilities::CreateNewBoundEventForComponent(UObject * Component,FName EventName,UBlueprint * Blueprint,FObjectProperty * ComponentProperty,bool bShouldJumpToNode=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129809)

Комментарий исходника

```
Create a new event node in the  blueprint, for the supplied component, event name and blueprint
```

<a id="sym-1140464"></a>

## FKismetEditorUtilities::CreateNewBoundEventForClass

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 461 · prototype

```
void FKismetEditorUtilities::CreateNewBoundEventForClass(UClass * Class,FName EventName,UBlueprint * Blueprint,FObjectProperty * ComponentProperty,bool bShouldJumpToNode=true)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129810)

Комментарий исходника

```
Create a new event node in the  blueprint, for the supplied class, event name and blueprint
```

<a id="sym-1140465"></a>

## FKismetEditorUtilities::CanPasteNodes

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 464 · prototype

```
bool FKismetEditorUtilities::CanPasteNodes(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129800)

Комментарий исходника

```
Can we paste to this graph?
```

<a id="sym-1140466"></a>

## FKismetEditorUtilities::PasteNodesHere

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 467 · prototype

```
void FKismetEditorUtilities::PasteNodesHere(class UEdGraph * Graph,const UE::Slate::FDeprecateVector2DParameter & Location)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129799)

Комментарий исходника

```
Perform paste on graph, at location
```

<a id="sym-1140467"></a>

## FKismetEditorUtilities::GetBoundsForSelectedNodes

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 471 · prototype

```
bool FKismetEditorUtilities::GetBoundsForSelectedNodes(const class UBlueprint * Blueprint,class FSlateRect & Rect,float Padding=0.0f)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129801)

Комментарий исходника

```
Attempt to get the bounds for currently selected nodes
@returns false if no nodes are selected
```

<a id="sym-1140468"></a>

## FKismetEditorUtilities::GetNumberOfSelectedNodes

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 473 · prototype

```
int32 FKismetEditorUtilities::GetNumberOfSelectedNodes(const class UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129802)

<a id="sym-1140469"></a>

## FKismetEditorUtilities::FindBoundEventForActor

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 476 · prototype

```
const class UK2Node_ActorBoundEvent * FKismetEditorUtilities::FindBoundEventForActor(AActor const * Actor,FName EventName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129812)

Комментарий исходника

```
Find the event node for this actor with the given event name
```

<a id="sym-1140470"></a>

## FKismetEditorUtilities::FindBoundEventForComponent

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 479 · prototype

```
const class UK2Node_ComponentBoundEvent * FKismetEditorUtilities::FindBoundEventForComponent(const UBlueprint * Blueprint,FName EventName,FName PropertyName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129813)

Комментарий исходника

```
Find the event node for the component property with the given event name
```

<a id="sym-1140471"></a>

## FKismetEditorUtilities::FindAllBoundEventsForComponent

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 482 · prototype

```
void FKismetEditorUtilities::FindAllBoundEventsForComponent(const UBlueprint * Blueprint,FName PropertyName,TArray<UK2Node_ComponentBoundEvent * > & OutNodes)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129814)

Комментарий исходника

```
Finds all bound component nodes for the given property on this blueprint
```

<a id="sym-1140472"></a>

## FKismetEditorUtilities::PropertyHasBoundEvents

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 485 · prototype

```
bool FKismetEditorUtilities::PropertyHasBoundEvents(const UBlueprint * Blueprint,FName PropertyName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129815)

Комментарий исходника

```
Returns true if the given property name has any bound component events in any blueprint graphs
```

<a id="sym-1140473"></a>

## FKismetEditorUtilities::IsClassABlueprintInterface

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 488 · prototype

```
bool FKismetEditorUtilities::IsClassABlueprintInterface(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129816)

Комментарий исходника

```
Checks to see if the class is an interface class of any type, including native interfaces that are blueprint accessible
```

<a id="sym-1140474"></a>

## FKismetEditorUtilities::IsClassABlueprintImplementableInterface

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 491 · prototype

```
bool FKismetEditorUtilities::IsClassABlueprintImplementableInterface(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129817)

Комментарий исходника

```
Checks to see if a given class is implementable by any blueprints, if false a native class needs to implement it
```

<a id="sym-1140475"></a>

## FKismetEditorUtilities::CanBlueprintImplementInterface

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 494 · prototype

```
bool FKismetEditorUtilities::CanBlueprintImplementInterface(UBlueprint const * Blueprint,UClass const * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129818)

Комментарий исходника

```
Checks to see if a blueprint can implement the specified class as an interface
```

<a id="sym-1140476"></a>

## FKismetEditorUtilities::IsClassABlueprintSkeleton

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 497 · prototype

```
bool FKismetEditorUtilities::IsClassABlueprintSkeleton(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129820)

Комментарий исходника

```
Check to see if a given class is blueprint skeleton class.
```

<a id="sym-1140477"></a>

## FKismetEditorUtilities::IsClassABlueprintSpawnableComponent

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 500 · prototype

```
bool FKismetEditorUtilities::IsClassABlueprintSpawnableComponent(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129819)

Комментарий исходника

```
Check to see if a given class is blueprint spawnable component class.
```

<a id="sym-1140478"></a>

## FKismetEditorUtilities::IsClassABlueprintMacroLibrary

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 503 · prototype

```
bool FKismetEditorUtilities::IsClassABlueprintMacroLibrary(const UClass * Class)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129821)

Комментарий исходника

```
Check to see if a given class is a blueprint macro library
```

<a id="sym-1140479"></a>

## FKismetEditorUtilities::StripExternalComponents

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 506 · prototype

```
void FKismetEditorUtilities::StripExternalComponents(class UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129822)

Комментарий исходника

```
Run over the components in the blueprint, and then remove any that fall outside this blueprint's scope (e.g. components brought over after reparenting from another class)
```

<a id="sym-1140480"></a>

## FKismetEditorUtilities::IsActorValidForLevelScript

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 509 · prototype

```
bool FKismetEditorUtilities::IsActorValidForLevelScript(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129824)

Комментарий исходника

```
Whether or not the specified actor is a valid target for bound events
```

<a id="sym-1140481"></a>

## FKismetEditorUtilities::AnyBoundLevelScriptEventForActor

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 515 · prototype

```
bool FKismetEditorUtilities::AnyBoundLevelScriptEventForActor(AActor * Actor,bool bCouldAddAny)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129825)

Комментарий исходника

```
if bCouldAddAny is true it returns if any event can be bound in LevelScript for given Actor
else it returns if there exists any event in level script bound with the actor
```

<a id="sym-1140482"></a>

## FKismetEditorUtilities::AddLevelScriptEventOptionsForActor

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 518 · prototype

```
void FKismetEditorUtilities::AddLevelScriptEventOptionsForActor(UToolMenu * Menu,TWeakObjectPtr<AActor> ActorPtr,bool bExistingEvents,bool bNewEvents,bool bOnlyEventName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129826)

Комментарий исходника

```
It lists bounded LevelScriptEvents for given actor
```

<a id="sym-1140483"></a>

## FKismetEditorUtilities::GetInformationOnMacro

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 521 · prototype

```
void FKismetEditorUtilities::GetInformationOnMacro(UEdGraph * MacroGraph,class UK2Node_Tunnel * & EntryNode,class UK2Node_Tunnel * & ExitNode,bool & bIsPure)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129828)

Комментарий исходника

```
Return information about the given macro graph
```

<a id="sym-1140484"></a>

## FKismetEditorUtilities::AddInterfaceTags

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 529 · prototype

```
void FKismetEditorUtilities::AddInterfaceTags(const UBlueprint * Blueprint,TArray<UObject::FAssetRegistryTag> & OutTags)
```

Комментарий исходника

```
Add information about any interfaces that have been implemented to the OutTags array

@param	Blueprint		Blueprint to harvest interface data from
@param	OutTags			Array to add tags to
```

<a id="sym-1140485"></a>

## FKismetEditorUtilities::AddDefaultEventNode

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 542 · prototype

```
class:UK2Node_Event * FKismetEditorUtilities::AddDefaultEventNode(UBlueprint * InBlueprint,UEdGraph * InGraph,FName InEventName,UClass * InEventClass,int32 & InOutNodePosY)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129753)

Комментарий исходника

```
Add a default event node to the graph, this node will also be in a disabled state and will spawn
with a call to it's parent if available

@param InBlueprint		Blueprint this event will be a part of
@param InGraph			The graph to spawn the event node in
@param InEventName		The name of the event function
@param InEventClass		The class this event can be found in
@param InOutNodePosY		Position to spawn the node at, will return with an offset more suitable to offset the next node
@return					The K2Node_Event will be returned
```

<a id="sym-1140486"></a>

## FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 551 · prototype

```
void FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(void * InOwner,UClass * InTargetClass,FName InEventName)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129750)

Комментарий исходника

```
Will add an event to the list of default event nodes to be auto-generated for the class or a child of the class

@param InOwner			Method of look-up so these registrations can later be removed when unregistering the Owner.
@param InTargetClass		If a new Blueprint is a child of the target class, the event will attempt to be placed in the main event graph
@param InEventName		Name of event to place
```

<a id="sym-1140487"></a>

## FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 560 · prototype

```
void FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback(void * InOwner,UClass * InTargetClass,FOnBlueprintCreated InOnBlueprintCreatedCallback)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129751)

Комментарий исходника

```
Will add an event to a list of callbacks to occur post Blueprint creation if the Blueprint is a child of the class

@param InOwner							Method of look-up so these registrations can later be removed when unregistering the Owner.
@param InTargetClass						If a new Blueprint is a child of the target class, the event will attempt to be placed in the main event graph
@param InOnBlueprintCreatedCallback		Callback to call when the Blueprint is created
```

<a id="sym-1140488"></a>

## FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 563 · prototype

```
void FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(void * InOwner)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129752)

Комментарий исходника

```
Unregisters a class from having AutoGeneratedDefaultEvent nodes or callbacks for OnBlueprintCreated
```

<a id="sym-1140489"></a>

## FKismetEditorUtilities::AddToSelection

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 566 · prototype

```
void FKismetEditorUtilities::AddToSelection(const class UEdGraph * Graph,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129797)

Комментарий исходника

```
Add InNode to selection of editor
```

<a id="sym-1140490"></a>

## FKismetEditorUtilities::GetIBlueprintEditorForObject

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 569 · prototype

```
TSharedPtr<class IBlueprintEditor> FKismetEditorUtilities::GetIBlueprintEditorForObject(const UObject * ObjectToFocusOn,bool bOpenEditor)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129798)

Комментарий исходника

```
Get IBlueprintEditor for given object, if it exists
```

<a id="sym-1140491"></a>

## FKismetEditorUtilities::IsTrackedBlueprintParent

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 591 · prototype

```
bool FKismetEditorUtilities::IsTrackedBlueprintParent(const UClass * ParentClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129823)

Комментарий исходника

```
Attempts to decide whether a blueprint's parent class is suitable for tracking via analytics.

@param ParentClass	The parent class to check

@return	True if the parent class is one we wish to track by reporting creation of children to analytics, otherwise false
```

<a id="sym-1140492"></a>

## FKismetEditorUtilities::FKismetEditorUtilities

Source/Editor/UnrealEd/Public/Kismet2/KismetEditorUtilities.h, строка 593 · function

```
FKismetEditorUtilities::FKismetEditorUtilities()
```

AST · строки 593–593

```
593 Пустое тело функции.
```

<a id="sym-1140493"></a>

## FReplaceInstancesOfClassParameters::FReplaceInstancesOfClassParameters

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 34 · prototype

```
FReplaceInstancesOfClassParameters FReplaceInstancesOfClassParameters::FReplaceInstancesOfClassParameters()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1140494"></a>

## FReplaceInstancesOfClassParameters::FReplaceInstancesOfClassParameters

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 37 · function

```
FReplaceInstancesOfClassParameters::FReplaceInstancesOfClassParameters(UClass * InOldClass,UClass * InNewClass)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1140495"></a>

## FBlueprintCompileReinstancer::AddReferencedObjects

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 173 · prototype

```
void FBlueprintCompileReinstancer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129960)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-1140496"></a>

## FBlueprintCompileReinstancer::GetReferencerName

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 174 · function

```
FString FBlueprintCompileReinstancer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBlueprintCompileReinstancer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает TEXT("FBlueprintCompileReinstancer")
```

<a id="sym-1140497"></a>

## FBlueprintCompileReinstancer::OptionallyRefreshNodes

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 180 · prototype

```
void FBlueprintCompileReinstancer::OptionallyRefreshNodes(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129961)

<a id="sym-1140498"></a>

## FBlueprintCompileReinstancer::BlueprintWasRecompiled

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 182 · prototype

```
void FBlueprintCompileReinstancer::BlueprintWasRecompiled(UBlueprint * BP,bool bBytecodeOnly)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129969)

<a id="sym-1140499"></a>

## FBlueprintCompileReinstancer::Create

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 184 · function

```
TSharedPtr<FBlueprintCompileReinstancer> FBlueprintCompileReinstancer::Create(UClass * InClassToReinstance,EBlueprintCompileReinstancerFlags Flags=EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile)
```

AST · строки 184–187

```
186 Возвращает MakeShareable(new FBlueprintCompileReinstancer(InClassToReinstance, Flags))
```

<a id="sym-1140500"></a>

## FBlueprintCompileReinstancer::~FBlueprintCompileReinstancer

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 189 · prototype

```
FBlueprintCompileReinstancer::~FBlueprintCompileReinstancer()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129962)

<a id="sym-1140501"></a>

## FBlueprintCompileReinstancer::SaveClassFieldMapping

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 192 · prototype

```
void FBlueprintCompileReinstancer::SaveClassFieldMapping(UClass * InClassToReinstance)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129958)

Комментарий исходника

```
Saves a mapping of field names to their UField equivalents, so we can remap any bytecode that references them later
```

<a id="sym-1140502"></a>

## FBlueprintCompileReinstancer::GenerateFieldMappings

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 195 · prototype

```
void FBlueprintCompileReinstancer::GenerateFieldMappings(TMap<FFieldVariant,FFieldVariant> & FieldMapping)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129959)

Комментарий исходника

```
Helper to gather mappings from the old class's fields to the new class's version
```

<a id="sym-1140503"></a>

## FBlueprintCompileReinstancer::ReinstanceObjects

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 198 · prototype

```
void FBlueprintCompileReinstancer::ReinstanceObjects(bool bForceAlwaysReinstance=false)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129970)

Комментарий исходника

```
Reinstances all objects in the ObjectReinstancingMap
```

<a id="sym-1140504"></a>

## FBlueprintCompileReinstancer::UpdateBytecodeReferences

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 201 · prototype

```
void FBlueprintCompileReinstancer::UpdateBytecodeReferences(TSet<UBlueprint * > & OutDependentBlueprints,TMap<FFieldVariant,FFieldVariant> & OutFieldMapping)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129977)

Комментарий исходника

```
Updates references to properties and functions of the class that has in the bytecode of dependent blueprints
```

<a id="sym-1140505"></a>

## FBlueprintCompileReinstancer::SaveSparseClassData

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 204 · prototype

```
void FBlueprintCompileReinstancer::SaveSparseClassData(const UClass * ForClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129978)

Комментарий исходника

```
Populates SCDSnapshot, for use via PropagateSparseClassDataToNewClass
```

<a id="sym-1140506"></a>

## FBlueprintCompileReinstancer::TakeOwnershipOfSparseClassData

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 207 · prototype

```
void FBlueprintCompileReinstancer::TakeOwnershipOfSparseClassData(UClass * ForClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129979)

Комментарий исходника

```
Instructs the reinstancer to take ownership of the sparse class data - doing so will make it difficult to identify archetype data
```

<a id="sym-1140507"></a>

## FBlueprintCompileReinstancer::PropagateSparseClassDataToNewClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 210 · prototype

```
void FBlueprintCompileReinstancer::PropagateSparseClassDataToNewClass(UClass * NewClass)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129980)

Комментарий исходника

```
Copies an owned sparse class data instance to a new class and frees any owned SCD
```

<a id="sym-1140508"></a>

## FBlueprintCompileReinstancer::FinishUpdateBytecodeReferences

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 213 · prototype

```
void FBlueprintCompileReinstancer::FinishUpdateBytecodeReferences(const TSet<UBlueprint * > & DependentBPs,const TMap<FFieldVariant,FFieldVariant> & FieldMappings)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129981)

Комментарий исходника

```
Consumes the set and map populated by calls to UpdateBytecodeReferences
```

<a id="sym-1140509"></a>

## FBlueprintCompileReinstancer::ReplaceInstancesOfClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 217 · prototype

```
void FBlueprintCompileReinstancer::ReplaceInstancesOfClass(UClass * OldClass,UClass * NewClass,UObject * OriginalCDO=nullptr,TSet<UObject * > * ObjectsThatShouldUseOldStuff=nullptr,bool bClassObjectReplaced=false,bool bPreserveRootComponent=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130008)

Комментарий исходника

```
@todo_deprecated - To be removed in a future release.
```

<a id="sym-1140510"></a>

## FBlueprintCompileReinstancer::ReplaceInstancesOfClassEx

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 219 · prototype

```
void FBlueprintCompileReinstancer::ReplaceInstancesOfClassEx(const FReplaceInstancesOfClassParameters & Parameters)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130009)

<a id="sym-1140511"></a>

## FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 221 · prototype

```
void FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass(TMap<UClass *,UClass * > & InOldToNewClassMap,PRAGMA_DISABLE_DEPRECATION_WARNINGS const FBatchReplaceInstancesOfClassParameters & BatchParams=FBatchReplaceInstancesOfClassParameters ()PRAGMA_ENABLE_DEPRECATION_WARNINGS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1300](symbols-1126.md#sym-1125816)

<a id="sym-1140512"></a>

## FBlueprintCompileReinstancer::ReplaceInstancesOfClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 228 · prototype

```
void FBlueprintCompileReinstancer::ReplaceInstancesOfClass(UClass * OldClass,UClass * NewClass,const FReplaceInstancesOfClassParameters & Params)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130011)

Комментарий исходника

```
Replace all instances of OldClass with a new instance of NewClass
```

<a id="sym-1140513"></a>

## FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 231 · prototype

```
void FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass(const TMap<UClass *,UClass * > & InOldToNewClassMap,const FReplaceInstancesOfClassParameters & Params)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130012)

Комментарий исходника

```
Batch replaces a mapping of one or more classes to their new class
```

<a id="sym-1140514"></a>

## FBlueprintCompileReinstancer::MoveCDOToNewClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 234 · prototype

```
UClass * FBlueprintCompileReinstancer::MoveCDOToNewClass(UClass * OwnerClass,const TMap<UClass *,UClass * > & OldToNewMap,bool bAvoidCDODuplication)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130017)

Комментарий исходника

```
Function used to safely discard a CDO, so that the class can have its layout changed, callers must move parent CDOs aside before moving child CDOs aside:
```

<a id="sym-1140515"></a>

## FBlueprintCompileReinstancer::MoveDependentSkelToReinst

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 242 · prototype

```
void FBlueprintCompileReinstancer::MoveDependentSkelToReinst(UClass * OwnerClass,TMap<UClass *,UClass * > & OldToNewMap)
```

Комментарий исходника

```
Moves CDOs aside to immutable versions of classes(`REINST`) so that the CDO's can safely be GC'd.
These `REINST` classes will be re-parented to a native parent that we know will not be churning
through this function again later, so we avoid O(N^2) processing of REINST classes.
Maps each given `SKEL` class to its appropriate `REINST` version of itself
```

<a id="sym-1140516"></a>

## FBlueprintCompileReinstancer::GetSortedClassHierarchy

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 245 · prototype

```
void FBlueprintCompileReinstancer::GetSortedClassHierarchy(UClass * ClassToSearch,TArray<UClass * > & OutHierarchy,UClass ** OutNativeParent)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130014)

Комментарий исходника

```
Gathers the full class Hierarchy of the ClassToSearch, sorted top down (0 index being UObject, n being the subclasses)
```

<a id="sym-1140517"></a>

## FBlueprintCompileReinstancer::IsReinstClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 248 · prototype

```
bool FBlueprintCompileReinstancer::IsReinstClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130018)

Комментарий исходника

```
Returns true if the given class is a REINST class (starts with the 'REINST_' prefix)
```

<a id="sym-1140518"></a>

## FBlueprintCompileReinstancer::ReconstructOwnerInstances

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 257 · prototype

```
void FBlueprintCompileReinstancer::ReconstructOwnerInstances(TSubclassOf<UActorComponent> ComponentClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130028)

Комментарий исходника

```
When re-instancing a component, we have to make sure all instance owners' 
construction scripts are re-ran (in-case modifying the component alters 
the construction of the actor).

@param  ComponentClass    Identifies the component that was altered (used to find all its instances, and thusly all instance owners).
```

<a id="sym-1140519"></a>

## FBlueprintCompileReinstancer::VerifyReplacement

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 260 · prototype

```
void FBlueprintCompileReinstancer::VerifyReplacement()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130029)

Комментарий исходника

```
Verify that all instances of the duplicated class have been replaced and collected
```

<a id="sym-1140520"></a>

## FBlueprintCompileReinstancer::IsClassObjectReplaced

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 262 · function

```
bool FBlueprintCompileReinstancer::IsClassObjectReplaced() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–262

```
262 Возвращает false
```

<a id="sym-1140521"></a>

## FBlueprintCompileReinstancer::FinalizeFastReinstancing

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 264 · prototype

```
void FBlueprintCompileReinstancer::FinalizeFastReinstancing(TArray<UObject * > & ObjectsToReplace)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129966)

<a id="sym-1140522"></a>

## FBlueprintCompileReinstancer::ReinstanceInner

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 267 · prototype

```
TSharedPtr<FReinstanceFinalizer> FBlueprintCompileReinstancer::ReinstanceInner(bool bForceAlwaysReinstance)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129968)

<a id="sym-1140523"></a>

## FBlueprintCompileReinstancer::ReinstanceFast

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 269 · prototype

```
TSharedPtr<FReinstanceFinalizer> FBlueprintCompileReinstancer::ReinstanceFast()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129965)

<a id="sym-1140524"></a>

## FBlueprintCompileReinstancer::CompileChildren

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 271 · prototype

```
void FBlueprintCompileReinstancer::CompileChildren()
```

[Разбор связанной реализации](symbols-1130.md#sym-1129967)

<a id="sym-1140525"></a>

## FBlueprintCompileReinstancer::IsReinstancingSkeleton

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 273 · function

```
bool FBlueprintCompileReinstancer::IsReinstancingSkeleton() const
```

AST · строки 273–273

```
273 Возвращает (ReinstClassType == RCT_BpSkeleton)
```

<a id="sym-1140526"></a>

## FBlueprintCompileReinstancer::FBlueprintCompileReinstancer

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 276 · function

```
FBlueprintCompileReinstancer::FBlueprintCompileReinstancer()
```

AST · строки 276–284

```
277 Инициализирует — : ClassToReinstance(NULL) , DuplicatedClass(nullptr) , OriginalCDO(nullptr) , bHasReinstanced(false) , ReinstClassType(RCT_Unknown) , ClassToReinstanceDefaultValuesCRC(0) , bIsRootReinstancer(false)
284 Пустое тело функции.
```

<a id="sym-1140527"></a>

## FBlueprintCompileReinstancer::FBlueprintCompileReinstancer

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 294 · prototype

```
FBlueprintCompileReinstancer::FBlueprintCompileReinstancer(UClass * InClassToReinstance,EBlueprintCompileReinstancerFlags Flags=EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile)
```

[Разбор связанной реализации](symbols-1130.md#sym-1129957)

Комментарий исходника

```
Sets the reinstancer up to work on every object of the specified class

@param InClassToReinstance		Class being reinstanced
@param bIsBytecodeOnly			TRUE if only the bytecode is being recompiled
@param bSkipGC					TRUE if garbage collection should be skipped
@param bAutoInferSaveOnCompile	TRUE if the reinstancer should infer whether or not save on compile should occur, FALSE if it should never save on compile
```

<a id="sym-1140528"></a>

## FBlueprintCompileReinstancer::ReparentChild

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 297 · prototype

```
void FBlueprintCompileReinstancer::ReparentChild(UBlueprint * ChildBP)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130030)

Комментарий исходника

```
Reparents the specified blueprint or class to be the duplicated class in order to allow properties to be copied from the previous CDO to the new one
```

<a id="sym-1140529"></a>

## FBlueprintCompileReinstancer::ReparentChild

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 298 · prototype

```
void FBlueprintCompileReinstancer::ReparentChild(UClass * ChildClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130031)

<a id="sym-1140530"></a>

## FBlueprintCompileReinstancer::ShouldPreserveRootComponentOfReinstancedActor

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 301 · function

```
bool FBlueprintCompileReinstancer::ShouldPreserveRootComponentOfReinstancedActor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–301

```
301 Возвращает true
```

<a id="sym-1140531"></a>

## FBlueprintCompileReinstancer::CopyPropertiesForUnrelatedObjects

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 316 · prototype

```
void FBlueprintCompileReinstancer::CopyPropertiesForUnrelatedObjects(UObject * OldObject,UObject * NewObject,bool bClearExternalReferences,bool bForceDeltaSerialization=false,bool bOnlyHandleDirectSubObjects=false,TMap<UObject *,UObject * > * OldToNewInstanceMap=nullptr,const TMap<UClass *,UClass * > * OldToNewClassMap=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130032)

Комментарий исходника

```
Attempts to copy as many properties as possible from the old object to the new. 
Use during BP compilation to copy properties from the old CDO to the new one.

@param OldObject						The old object to copy properties from
@param NewObject						The new Object to copy properties to
@param bClearExternalReferences		If true then attempt to replace references to old classes and instances on this object with the corresponding new ones
@param bForceDeltaSerialization		If true the delta serialization will be used when copying
@param bOnlyHandleDirectSubObjects	If true will only copy/handle immediate subobjects
@param OldToNewInstanceMap			If != null it will be used to replace any references found in this object
@param OldToNewClassMap				if != null it will be used to replace any class references found in this object
```

<a id="sym-1140532"></a>

## FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 330 · prototype

```
void FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation(const TMap<UClass *,UClass * > & OldToNewClassMap,UObject * OldObject,UObject * NewUObject,TMap<UObject *,UObject * > & CreatedInstanceMap,const TMap<UObject *,UObject * > * OldToNewInstanceMap=nullptr,TArray<TTuple<UObject *,UObject * >> * OrderedListOfObjectToCopy=nullptr,const TSet<UObject * > * InstancesThatShouldUseOldClass=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130033)

Комментарий исходника

```
This method will pre-create all non-default sub object needed for a re-instantiation, what is left is to CopyPropertiesForUnrelatedObjects on the created instances map to finish the re-instancing
If the re-instancing is done in a big batch and part to the sub object might already be re-instantiated, you will need to provide those via the OldToNewInstanceMap

@param OldToNewClassMap in case there are subobject that will need new class type
@param OldObject to pre-create its non-default sub objects
@param NewUObject where to store those pre-created sub objects
@param CreatedInstanceMap in/out of the result of all of the pre-created objects
@param OldToNewInstanceMap optional parameter of the possible re-instanced sub objects if any
@param OrderedListOfObjectToCopy List of object to copy in order
@param InstancesThatShouldUseOldClass Subobjects that should keep their old class during reinstantiation, even if a new one is provided by OldToNewClassMap. This shouldn't be used for simple reinstantiation as the old class would be dead. One use-case would be changing the class of an object.
```

<a id="sym-1140533"></a>

## FBlueprintCompileReinstancer::ReplaceObjectHelper

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 354 · prototype

```
void FBlueprintCompileReinstancer::ReplaceObjectHelper(const FReinstancingState & State,UObject * & OldObject,UClass * OldClass,UObject * & NewUObject,UClass * NewClass,int32 OldObjIndex,TArray<UObject * > & ObjectsToReplace,TFunctionRef<TArray<TObjectPtr<USceneComponent>> & (USceneComponent *)> GetAttachChildrenArray,bool bIsComponent,bool bArchetypesAreUpToDate,const TSet<UObject * > * InstancesThatShouldUseOldClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130019)

Комментарий исходника

```
Helper to replace an instance of an object
```

<a id="sym-1140534"></a>

## FBlueprintCompileReinstancer::PrePopulateInstancingGraphForArchetype

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 366 · prototype

```
bool FBlueprintCompileReinstancer::PrePopulateInstancingGraphForArchetype(TMap<UObject *,FObjectInstancingGraph> & GraphCache,FObjectInstancingGraph & InstancingGraph,TNotNull<UObject * > OldInstance,UObject * InArchetype,TMap<UObject *,UObject * > * OldToNewInstanceMap=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130034)

Комментарий исходника

```
Pre-populate instancing graph for a specified instance if needed

@param GraphCache Cache of precomputed instance graphs for each top level object
@param InstancingGraph The instancing graph to populate
@param OldInstance Object that is about to be reallocated
@param InArchetype Archetype of ObjectInstance
@param OldToNewInstanceMap Possible instance mapping of instances
@return false if the instancing graph is not needed
```

<a id="sym-1140535"></a>

## FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation_Inner

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 370 · prototype

```
void FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation_Inner(const TSet<UObject * > * OldInstancedSubObjects,const TMap<UClass *,UClass * > & OldToNewClassMap,UObject * OldObject,UObject * NewUObject,TMap<UObject *,UObject * > & CreatedInstanceMap,const TMap<UObject *,UObject * > * OldToNewInstanceMap,TArray<TTuple<UObject *,UObject * >> * OrderedListOfObjectToCopy,const TSet<UObject * > * InstancesThatShouldUseOldClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130040)

Комментарий исходника

```
Handles the sub object pre-creation recursively
```

<a id="sym-1140536"></a>

## FBlueprintCompileReinstancer::ReplaceInstancesOfClass_Inner

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 373 · prototype

```
void FBlueprintCompileReinstancer::ReplaceInstancesOfClass_Inner(const TMap<UClass *,UClass * > & InOldToNewClassMap,const FReplaceInstancesOfClassParameters & Params)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130023)

Комментарий исходника

```
Handles the work of ReplaceInstancesOfClass, handling both normal replacement of instances and batch
```

<a id="sym-1140537"></a>

## FBlueprintCompileReinstancer::ReinstancerOrderingFunction

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 376 · prototype

```
bool FBlueprintCompileReinstancer::ReinstancerOrderingFunction(UClass * A,UClass * B)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130013)

Комментарий исходника

```
Returns true if A is higher up the class hierarchy
```

<a id="sym-1140538"></a>

## FBlueprintCompileReinstancer::CacheArchetypes

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 379 · prototype

```
void FBlueprintCompileReinstancer::CacheArchetypes(const TArray<UObject * > & ObjectsToReplace,FEditorCacheArchetypeManager & CacheManager,TSet<UObject * > & CachedArchetypeObjects)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130043)

Комментарий исходника

```
Helper for caching archetypes before objects are reconstructed
```

<a id="sym-1140539"></a>

## FBlueprintCompileReinstancer::CalculateConstructionHash

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 384 · prototype

```
FBlake3Hash FBlueprintCompileReinstancer::CalculateConstructionHash(const UClass * ForClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130046)

Комментарий исходника

```
Returns a hash identifying the result of constructing an instance of the provided Class
```

<a id="sym-1140540"></a>

## FBlueprintCompileReinstancer::CalculateConstructionHashIfNecessary

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 386 · prototype

```
FBlake3Hash FBlueprintCompileReinstancer::CalculateConstructionHashIfNecessary(const UClass * ForClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130045)

Комментарий исходника

```
Returns the above, but only if there are instances of the class that would require reinstancing
```

<a id="sym-1140541"></a>

## FBlueprintCompileReinstancer::ReinstanceWithVersioningData

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 388 · prototype

```
void FBlueprintCompileReinstancer::ReinstanceWithVersioningData(const FReinstancingState & ReinstancingState,const TSet<UObject * > * InstancesThatShouldUseOldClass)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130049)

<a id="sym-1140542"></a>

## FBlueprintCompileReinstancer::CategorizeClassesAndInstances

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 389 · prototype

```
void FBlueprintCompileReinstancer::CategorizeClassesAndInstances(const TMap<UClass *,UClass * > & InOldToNewClassMap,TMap<UClass *,UClass * > & UnchangedClasses,TMap<UClass *,UClass * > & NormalReinstancingClasses,TMap<UClass *,UClass * > & ActiveActorReinstancingClasses,const FReinstancingState & ReinstancingState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3776](symbols-1131.md#sym-1130049)

<a id="sym-1140543"></a>

## FBlueprintCompileReinstancer::RestoreClass

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 395 · prototype

```
void FBlueprintCompileReinstancer::RestoreClass(TMap<UClass *,UClass * > & OldToNewClassMap,const FReinstancingState & ReinstancingState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3782](symbols-1131.md#sym-1130049)

<a id="sym-1140544"></a>

## FBlueprintCompileReinstancer::ReinstanceNormalObjects

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 396 · prototype

```
void FBlueprintCompileReinstancer::ReinstanceNormalObjects(TMap<UClass *,UClass * > & OldToNewClassMap,const FReinstancingState & ReinstancingState,const TSet<UObject * > * InstancesThatShouldUseOldClass)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3783](symbols-1131.md#sym-1130049)

<a id="sym-1140545"></a>

## FBlueprintCompileReinstancer::ReinstanceActors

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 397 · prototype

```
void FBlueprintCompileReinstancer::ReinstanceActors(TMap<UClass *,UClass * > & OldToNewClassMap,const FReinstancingState & ReinstancingState,const TSet<UObject * > * InstancesThatShouldUseOldClass)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3784](symbols-1131.md#sym-1130049)

<a id="sym-1140546"></a>

## FBlueprintCompileReinstancer::GetObjectsToReinstance

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 398 · prototype

```
void FBlueprintCompileReinstancer::GetObjectsToReinstance(const UClass * OldClass,TArray<UObject * > & ObjectsToReplace)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130055)

<a id="sym-1140547"></a>

## FBlueprintCompileReinstancer::UpdateObjectBeingDebugged

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 399 · prototype

```
void FBlueprintCompileReinstancer::UpdateObjectBeingDebugged(UObject * InOldObject,UObject * InNewObject)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130056)

<a id="sym-1140548"></a>

## FBlueprintCompileReinstancer::CheckAndSaveOuterPackageToCleanList

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 400 · prototype

```
void FBlueprintCompileReinstancer::CheckAndSaveOuterPackageToCleanList(TSet<UPackage * > & CleanPackageList,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130057)

<a id="sym-1140549"></a>

## FBlueprintCompileReinstancer::CheckAndSaveAttachedActorsOuterPackageToCleanList

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 401 · prototype

```
void FBlueprintCompileReinstancer::CheckAndSaveAttachedActorsOuterPackageToCleanList(TSet<UPackage * > & CleanPackageList,const AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130058)

<a id="sym-1140550"></a>

## FBlueprintCompileReinstancer::ShouldReinstanceObject

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 402 · prototype

```
bool FBlueprintCompileReinstancer::ShouldReinstanceObject(const UObject * OldObject,const TMap<UClass *,UClass * > & InOldToNewClassMap,const bool bIsComponent)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130059)

<a id="sym-1140551"></a>

## FBlueprintCompileReinstancer::ShouldReinstanceActor

Source/Editor/UnrealEd/Public/Kismet2/KismetReinstanceUtilities.h, строка 404 · prototype

```
bool FBlueprintCompileReinstancer::ShouldReinstanceActor(const AActor * OldActor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130060)

<a id="sym-1140552"></a>

## INotifyOnChanged::PreChange

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 11 · prototype

```
void INotifyOnChanged::PreChange(const TType * Changed,TChangeInfo ChangedType)
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1140553"></a>

## INotifyOnChanged::PostChange

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 12 · prototype

```
void INotifyOnChanged::PostChange(const TType * Changed,TChangeInfo ChangedType)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1140554"></a>

## FListenerManager::InnerListenerType::InnerListenerType

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 25 · function

```
FListenerManager::InnerListenerType::InnerListenerType()
```

AST · строки 25–28

```
27 Вызывает TManagerType::Get().AddListener(this)
```

<a id="sym-1140555"></a>

## FListenerManager::InnerListenerType::~InnerListenerType

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 29 · function

```
FListenerManager::InnerListenerType::~InnerListenerType()
```

AST · строки 29–32

```
31 Вызывает TManagerType::Get().RemoveListener(this)
```

<a id="sym-1140556"></a>

## FListenerManager::AddListener

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 39 · function

```
void FListenerManager::AddListener(BaseNotifyOnChanged * Listener)
```

AST · строки 39–45

```
41 Если (Listener)
43   Вызывает Listeners.Add(Listener)
```

<a id="sym-1140557"></a>

## FListenerManager::RemoveListener

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 47 · function

```
void FListenerManager::RemoveListener(BaseNotifyOnChanged * Listener)
```

Передаёт управление Listeners.Remove с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Listeners.Remove(Listener)
```

<a id="sym-1140558"></a>

## FListenerManager::PreChange

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 52 · function

```
void FListenerManager::PreChange(const TType * Changed,TChangeInfo Info)
```

AST · строки 52–59

```
55 Цикл — for (auto ListenerIt = Listeners.CreateConstIterator(); ListenerIt; ++ListenerIt)
57   Вызывает (*ListenerIt)->PreChange(Changed, Info)
```

<a id="sym-1140559"></a>

## FListenerManager::PostChange

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 61 · function

```
void FListenerManager::PostChange(const TType * Changed,TChangeInfo Info)
```

AST · строки 61–68

```
64 Цикл — for (auto ListenerIt = Listeners.CreateConstIterator(); ListenerIt; ++ListenerIt)
66   Вызывает (*ListenerIt)->PostChange(Changed, Info)
```

<a id="sym-1140560"></a>

## FListenerManager::GetListeners

Source/Editor/UnrealEd/Public/Kismet2/ListenerManager.h, строка 70 · function

```
const TSet<BaseNotifyOnChanged * > & FListenerManager::GetListeners() const
```

Границы Ctags · строки 70–73

```
72 Возвращает Listeners
```

<a id="sym-1140561"></a>

## FReload::FNativeFuncPtrMapKeyFuncs::GetKeyHash

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 20 · function

```
uint32 FReload::FNativeFuncPtrMapKeyFuncs::GetKeyHash(FNativeFuncPtr Key)
```

AST · строки 20–23

```
22 Возвращает *(uint32*)&Key
```

<a id="sym-1140562"></a>

## FReload::FReload

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 30 · prototype

```
FReload::FReload(EActiveReloadType InType,const TCHAR * InPrefix,const TArray<UPackage * > & InPackages,FOutputDevice & InAr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130108)

<a id="sym-1140563"></a>

## FReload::FReload

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 31 · prototype

```
FReload::FReload(EActiveReloadType InType,const TCHAR * InPrefix,FOutputDevice & InAr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130109)

<a id="sym-1140564"></a>

## FReload::~FReload

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 33 · prototype

```
FReload::~FReload()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130110)

<a id="sym-1140565"></a>

## FReload::GetType

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 36 · function

```
EActiveReloadType FReload::GetType() const
```

AST · строки 36–36

```
36 Возвращает Type
```

<a id="sym-1140566"></a>

## FReload::GetPrefix

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 37 · function

```
const TCHAR * FReload::GetPrefix() const
```

AST · строки 37–37

```
37 Возвращает Prefix
```

<a id="sym-1140567"></a>

## FReload::GetEnableReinstancing

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 38 · prototype

```
bool FReload::GetEnableReinstancing(bool bHasChanged) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130111)

<a id="sym-1140568"></a>

## FReload::NotifyFunctionRemap

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 39 · prototype

```
void FReload::NotifyFunctionRemap(FNativeFuncPtr NewFunctionPointer,FNativeFuncPtr OldFunctionPointer)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130116)

<a id="sym-1140569"></a>

## FReload::NotifyChange

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 40 · prototype

```
void FReload::NotifyChange(UClass * New,UClass * Old)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130117)

<a id="sym-1140570"></a>

## FReload::NotifyChange

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 41 · prototype

```
void FReload::NotifyChange(UEnum * New,UEnum * Old)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130118)

<a id="sym-1140571"></a>

## FReload::NotifyChange

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 42 · prototype

```
void FReload::NotifyChange(UScriptStruct * New,UScriptStruct * Old)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130119)

<a id="sym-1140572"></a>

## FReload::NotifyChange

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 43 · prototype

```
void FReload::NotifyChange(UPackage * New,UPackage * Old)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130120)

<a id="sym-1140573"></a>

## FReload::Reinstance

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 44 · prototype

```
void FReload::Reinstance()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130122)

<a id="sym-1140574"></a>

## FReload::GetReinstancedCDO

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 45 · prototype

```
UObject * FReload::GetReinstancedCDO(UObject * CDO)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130124)

<a id="sym-1140575"></a>

## FReload::GetReinstancedCDO

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 46 · prototype

```
const UObject * FReload::GetReinstancedCDO(const UObject * CDO)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130125)

<a id="sym-1140576"></a>

## FReload::GetReinstancedClasses

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 48 · function

```
const TMap<UClass *,UClass * > & FReload::GetReinstancedClasses()
```

Границы Ctags · строки 48–51

```
50 Возвращает ReinstancedClasses
```

<a id="sym-1140577"></a>

## FReload::GetNewClasses

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 53 · function

```
const TArray<UClass * > & FReload::GetNewClasses()
```

Границы Ctags · строки 53–56

```
55 Возвращает NewClasses
```

<a id="sym-1140578"></a>

## FReload::Reset

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 61 · prototype

```
void FReload::Reset()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130112)

Комментарий исходника

```
If you wish to reuse the same reload object, invoke this method to reset the state
```

<a id="sym-1140579"></a>

## FReload::Finalize

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 66 · prototype

```
void FReload::Finalize(bool bRunGC=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130126)

Комментарий исходника

```
Perform any finalize processing for reloading.
```

<a id="sym-1140580"></a>

## FReload::SetSendReloadCompleteNotification

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 71 · function

```
void FReload::SetSendReloadCompleteNotification(bool bSend)
```

Выполняет присваивание bSendReloadComplete из bSend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в bSendReloadComplete значение bSend
```

<a id="sym-1140581"></a>

## FReload::SetEnableReinstancing

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 79 · function

```
void FReload::SetEnableReinstancing(bool bInEnableReinstancing)
```

Выполняет присваивание bEnableReinstancing из bInEnableReinstancing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в bEnableReinstancing значение bInEnableReinstancing
```

<a id="sym-1140582"></a>

## FReload::HasReinstancingOccurred

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 87 · function

```
bool FReload::HasReinstancingOccurred() const
```

AST · строки 87–90

```
89 Возвращает bHasReinstancingOccurred
```

<a id="sym-1140583"></a>

## FReload::FReinstanceStats::HasValues

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 100 · function

```
bool FReload::FReinstanceStats::HasValues() const
```

AST · строки 100–103

```
102 Возвращает New + Changed + Unchanged != 0
```

<a id="sym-1140584"></a>

## FReload::FReinstanceStats::HasReinstancingOccurred

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 105 · function

```
bool FReload::FReinstanceStats::HasReinstancingOccurred() const
```

AST · строки 105–108

```
107 Возвращает New + Changed != 0
```

<a id="sym-1140585"></a>

## FReload::ReplaceReferencesToReconstructedCDOs

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 121 · prototype

```
void FReload::ReplaceReferencesToReconstructedCDOs()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130127)

Комментарий исходника

```
Finds all references to old CDOs and replaces them with the new ones.
Skipping UBlueprintGeneratedClass::OverridenArchetypeForCDO as it's the
only one needed.
```

<a id="sym-1140586"></a>

## FReload::UpdateStats

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 126 · prototype

```
void FReload::UpdateStats(FReinstanceStats & Stats,void * New,void * Old)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130113)

Комментарий исходника

```
Based on the pointers, update the given stat
```

<a id="sym-1140587"></a>

## FReload::FormatStats

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 131 · prototype

```
void FReload::FormatStats(FStringBuilderBase & Out,const TCHAR * Singular,const TCHAR * Plural,const FReinstanceStats & Stats)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130114)

Комментарий исходника

```
Helper method to format all the stats
```

<a id="sym-1140588"></a>

## FReload::FormatStat

Source/Editor/UnrealEd/Public/Kismet2/ReloadUtilities.h, строка 136 · prototype

```
void FReload::FormatStat(FStringBuilderBase & Out,const TCHAR * Singular,const TCHAR * Plural,const TCHAR * What,int32 Value)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130115)

Комментарий исходника

```
Helper method to format a specific stat
```

<a id="sym-1140589"></a>

## SClassPickerDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 24 · function

```
SClassPickerDialog::SLATE_BEGIN_ARGS(SClassPickerDialog)
```

AST · строки 24–26

```
25 Инициализирует — : _AssetType(NULL)
26 Пустое тело функции.
```

<a id="sym-1140590"></a>

## SClassPickerDialog::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 28 · prototype

```
SClassPickerDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1140591"></a>

## SClassPickerDialog::PickClass

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 37 · prototype

```
bool SClassPickerDialog::PickClass(const FText & TitleText,const FClassViewerInitializationOptions & ClassViewerOptions,UClass * & OutChosenClass,UClass * AssetType)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132028)

<a id="sym-1140592"></a>

## SClassPickerDialog::OnClassPicked

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 41 · prototype

```
void SClassPickerDialog::OnClassPicked(UClass * InChosenClass)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132029)

Комментарий исходника

```
Handler for when a class is picked in the class picker
```

<a id="sym-1140593"></a>

## SClassPickerDialog::GenerateListRow

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 44 · prototype

```
TSharedRef<ITableRow> SClassPickerDialog::GenerateListRow(TSharedPtr<FClassPickerDefaults> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132030)

Комментарий исходника

```
Creates the default class widgets
```

<a id="sym-1140594"></a>

## SClassPickerDialog::OnDefaultClassPicked

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 47 · prototype

```
FReply SClassPickerDialog::OnDefaultClassPicked(UClass * InChosenClass)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132031)

Комментарий исходника

```
Handler for when any of the default buttons are pressed *
```

<a id="sym-1140595"></a>

## SClassPickerDialog::OnClassPickerConfirmed

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 50 · prototype

```
FReply SClassPickerDialog::OnClassPickerConfirmed()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132032)

Комментарий исходника

```
Handler for when "Ok" we selected in the class viewer
```

<a id="sym-1140596"></a>

## SClassPickerDialog::OnClassPickerCanceled

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 53 · prototype

```
FReply SClassPickerDialog::OnClassPickerCanceled()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132033)

Комментарий исходника

```
Handler for when "Cancel" we selected in the class viewer
```

<a id="sym-1140597"></a>

## SClassPickerDialog::OnDefaultAreaExpansionChanged

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 56 · prototype

```
void SClassPickerDialog::OnDefaultAreaExpansionChanged(bool bExpanded)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132034)

Комментарий исходника

```
Handler for the custom button to hide/unhide the default class viewer
```

<a id="sym-1140598"></a>

## SClassPickerDialog::OnCustomAreaExpansionChanged

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 59 · prototype

```
void SClassPickerDialog::OnCustomAreaExpansionChanged(bool bExpanded)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132035)

Комментарий исходника

```
Handler for the custom button to hide/unhide the class viewer
```

<a id="sym-1140599"></a>

## SClassPickerDialog::GetSelectButtonVisibility

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 62 · prototype

```
EVisibility SClassPickerDialog::GetSelectButtonVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132036)

Комментарий исходника

```
select button visibility delegate
```

<a id="sym-1140600"></a>

## SClassPickerDialog::OnKeyDown

Source/Editor/UnrealEd/Public/Kismet2/SClassPickerDialog.h, строка 65 · prototype

```
FReply SClassPickerDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132037)

Комментарий исходника

```
Overridden from SWidget: Called when a key is pressed down - capturing copy
```

<a id="sym-1140601"></a>

## FStructureEditorUtils::FStructEditorManager::FStructEditorManager

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 30 · prototype

```
FStructureEditorUtils::FStructEditorManager::FStructEditorManager()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130138)

<a id="sym-1140602"></a>

## FStructureEditorUtils::FStructEditorManager::Get

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 32 · prototype

```
FStructEditorManager & FStructureEditorUtils::FStructEditorManager::Get()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130140)

<a id="sym-1140603"></a>

## FStructureEditorUtils::FFindByNameHelper::FFindByNameHelper

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 49 · function

```
FStructureEditorUtils::FFindByNameHelper::FFindByNameHelper(FName InName)
```

AST · строки 49–49

```
49 Инициализирует — : Name(InName)
49 Пустое тело функции.
```

<a id="sym-1140604"></a>

## FStructureEditorUtils::FFindByNameHelper::operator () 

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 51 · function

```
bool FStructureEditorUtils::FFindByNameHelper::operator () (const TElement & Element) const
```

AST · строки 51–54

```
53 Возвращает (Name == Element.VarName)
```

<a id="sym-1140605"></a>

## FStructureEditorUtils::FFindByGuidHelper::FFindByGuidHelper

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 62 · function

```
FStructureEditorUtils::FFindByGuidHelper::FFindByGuidHelper(FGuid InGuid)
```

AST · строки 62–62

```
62 Инициализирует — : Guid(InGuid)
62 Пустое тело функции.
```

<a id="sym-1140606"></a>

## FStructureEditorUtils::FFindByGuidHelper::operator () 

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 64 · function

```
bool FStructureEditorUtils::FFindByGuidHelper::operator () (const TElement & Element) const
```

AST · строки 64–67

```
66 Возвращает (Guid == Element.VarGuid)
```

<a id="sym-1140607"></a>

## FStructureEditorUtils::CreateUserDefinedStruct

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 71 · prototype

```
UUserDefinedStruct * FStructureEditorUtils::CreateUserDefinedStruct(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130141)

Комментарий исходника

```
STRUCTURE
```

<a id="sym-1140608"></a>

## FStructureEditorUtils::CompileStructure

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 73 · prototype

```
void FStructureEditorUtils::CompileStructure(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130161)

<a id="sym-1140609"></a>

## FStructureEditorUtils::GetTooltip

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 75 · prototype

```
FString FStructureEditorUtils::GetTooltip(const UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130170)

<a id="sym-1140610"></a>

## FStructureEditorUtils::ChangeTooltip

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 77 · prototype

```
bool FStructureEditorUtils::ChangeTooltip(UUserDefinedStruct * Struct,const FString & InTooltip)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130171)

<a id="sym-1140611"></a>

## FStructureEditorUtils::AddVariable

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 80 · prototype

```
bool FStructureEditorUtils::AddVariable(UUserDefinedStruct * Struct,const FEdGraphPinType & VarType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130147)

Комментарий исходника

```
VARIABLE
```

<a id="sym-1140612"></a>

## FStructureEditorUtils::RemoveVariable

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 82 · prototype

```
bool FStructureEditorUtils::RemoveVariable(UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130148)

<a id="sym-1140613"></a>

## FStructureEditorUtils::RenameVariable

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 84 · prototype

```
bool FStructureEditorUtils::RenameVariable(UUserDefinedStruct * Struct,FGuid VarGuid,const FString & NewDisplayNameStr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130149)

<a id="sym-1140614"></a>

## FStructureEditorUtils::RenameVariable

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 86 · prototype

```
bool FStructureEditorUtils::RenameVariable(UUserDefinedStruct * Struct,const FString & OldDisplayNameStr,const FString & NewDisplayNameStr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130150)

<a id="sym-1140615"></a>

## FStructureEditorUtils::ChangeVariableType

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 88 · prototype

```
bool FStructureEditorUtils::ChangeVariableType(UUserDefinedStruct * Struct,FGuid VarGuid,const FEdGraphPinType & NewType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130152)

<a id="sym-1140616"></a>

## FStructureEditorUtils::ChangeVariableDefaultValue

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 90 · prototype

```
bool FStructureEditorUtils::ChangeVariableDefaultValue(UUserDefinedStruct * Struct,FGuid VarGuid,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130153)

<a id="sym-1140617"></a>

## FStructureEditorUtils::IsUniqueVariableFriendlyName

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 92 · prototype

```
bool FStructureEditorUtils::IsUniqueVariableFriendlyName(const UUserDefinedStruct * Struct,const FString & DisplayName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130155)

<a id="sym-1140618"></a>

## FStructureEditorUtils::GetVariableFriendlyName

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 94 · prototype

```
FString FStructureEditorUtils::GetVariableFriendlyName(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130156)

<a id="sym-1140619"></a>

## FStructureEditorUtils::GetVariableFriendlyNameForProperty

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 96 · prototype

```
FString FStructureEditorUtils::GetVariableFriendlyNameForProperty(const UUserDefinedStruct * Struct,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130157)

<a id="sym-1140620"></a>

## FStructureEditorUtils::GetPropertyByFriendlyName

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 98 · prototype

```
FProperty * FStructureEditorUtils::GetPropertyByFriendlyName(const UUserDefinedStruct * Struct,FString DisplayName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130158)

<a id="sym-1140621"></a>

## FStructureEditorUtils::GetVariableTooltip

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 100 · prototype

```
FString FStructureEditorUtils::GetVariableTooltip(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130172)

<a id="sym-1140622"></a>

## FStructureEditorUtils::ChangeVariableTooltip

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 102 · prototype

```
bool FStructureEditorUtils::ChangeVariableTooltip(UUserDefinedStruct * Struct,FGuid VarGuid,const FString & InTooltip)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130173)

<a id="sym-1140623"></a>

## FStructureEditorUtils::ChangeEditableOnBPInstance

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 104 · prototype

```
bool FStructureEditorUtils::ChangeEditableOnBPInstance(UUserDefinedStruct * Struct,FGuid VarGuid,bool bInIsEditable)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130174)

<a id="sym-1140624"></a>

## FStructureEditorUtils::ChangeSaveGameEnabled

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 106 · prototype

```
bool FStructureEditorUtils::ChangeSaveGameEnabled(UUserDefinedStruct * Struct,FGuid VarGuid,bool bInSaveGame)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130175)

<a id="sym-1140625"></a>

## FStructureEditorUtils::MoveVariable

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 124 · prototype

```
bool FStructureEditorUtils::MoveVariable(UUserDefinedStruct * Struct,FGuid MoveVarGuid,FGuid RelativeToGuid,EMovePosition Position)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130179)

Комментарий исходника

```
Move the variable with the given guid in the struct to be immediately above or below another variable.

@param Struct         The struct containing the variable to move.
@param MoveVarGuid    The guid of the variable being moved.
@param RelativeToGuid The guid of the variable above/below which MoveVarGuid is being moved.
@param Position       Whether to put MoveVarGuid above or below RelativeToGuid.

@return Whether the variable was actually moved.
```

<a id="sym-1140626"></a>

## FStructureEditorUtils::CanMoveVariable

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 127 · prototype

```
bool FStructureEditorUtils::CanMoveVariable(UUserDefinedStruct * Struct,FGuid MoveVarGuid,FGuid RelativeToGuid,EMovePosition Position)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130180)

Комментарий исходника

```
Checks whether MoveVariable can actually move the variable with the given guid.
```

<a id="sym-1140627"></a>

## FStructureEditorUtils::CanEnableMultiLineText

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 130 · prototype

```
bool FStructureEditorUtils::CanEnableMultiLineText(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130182)

Комментарий исходника

```
Multi-line text
```

<a id="sym-1140628"></a>

## FStructureEditorUtils::ChangeMultiLineTextEnabled

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 132 · prototype

```
bool FStructureEditorUtils::ChangeMultiLineTextEnabled(UUserDefinedStruct * Struct,FGuid VarGuid,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130183)

<a id="sym-1140629"></a>

## FStructureEditorUtils::IsMultiLineTextEnabled

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 134 · prototype

```
bool FStructureEditorUtils::IsMultiLineTextEnabled(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130184)

<a id="sym-1140630"></a>

## FStructureEditorUtils::CanEnable3dWidget

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 137 · prototype

```
bool FStructureEditorUtils::CanEnable3dWidget(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130185)

Комментарий исходника

```
3D Widget
```

<a id="sym-1140631"></a>

## FStructureEditorUtils::Change3dWidgetEnabled

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 139 · prototype

```
bool FStructureEditorUtils::Change3dWidgetEnabled(UUserDefinedStruct * Struct,FGuid VarGuid,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130186)

<a id="sym-1140632"></a>

## FStructureEditorUtils::Is3dWidgetEnabled

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 141 · prototype

```
bool FStructureEditorUtils::Is3dWidgetEnabled(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130187)

<a id="sym-1140633"></a>

## FStructureEditorUtils::CanEditValueRange

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 144 · prototype

```
bool FStructureEditorUtils::CanEditValueRange(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130188)

Комментарий исходника

```
Value Range
```

<a id="sym-1140634"></a>

## FStructureEditorUtils::SetMetaData

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 147 · prototype

```
bool FStructureEditorUtils::SetMetaData(UUserDefinedStruct * Struct,FGuid VarGuid,FName Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130189)

Комментарий исходника

```
META DATA
```

<a id="sym-1140635"></a>

## FStructureEditorUtils::GetMetaData

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 148 · prototype

```
const FString * FStructureEditorUtils::GetMetaData(const UUserDefinedStruct * Struct,FGuid VarGuid,FName Key)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130190)

<a id="sym-1140636"></a>

## FStructureEditorUtils::GetVarDesc

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 151 · prototype

```
TArray<FStructVariableDescription> & FStructureEditorUtils::GetVarDesc(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130164)

Комментарий исходника

```
GUID AND VAR DESC
```

<a id="sym-1140637"></a>

## FStructureEditorUtils::GetVarDesc

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 153 · prototype

```
const TArray<FStructVariableDescription> & FStructureEditorUtils::GetVarDesc(const UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130165)

<a id="sym-1140638"></a>

## FStructureEditorUtils::GetVarDescPtr

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 155 · prototype

```
TArray<FStructVariableDescription> * FStructureEditorUtils::GetVarDescPtr(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130166)

<a id="sym-1140639"></a>

## FStructureEditorUtils::GetVarDescPtr

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 157 · prototype

```
const TArray<FStructVariableDescription> * FStructureEditorUtils::GetVarDescPtr(const UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130167)

<a id="sym-1140640"></a>

## FStructureEditorUtils::GetVarDescByGuid

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 159 · prototype

```
FStructVariableDescription * FStructureEditorUtils::GetVarDescByGuid(UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130168)

<a id="sym-1140641"></a>

## FStructureEditorUtils::GetVarDescByGuid

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 161 · prototype

```
const FStructVariableDescription * FStructureEditorUtils::GetVarDescByGuid(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130169)

<a id="sym-1140642"></a>

## FStructureEditorUtils::GetGuidForProperty

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 163 · prototype

```
FGuid FStructureEditorUtils::GetGuidForProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130191)

<a id="sym-1140643"></a>

## FStructureEditorUtils::GetPropertyByGuid

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 165 · prototype

```
FProperty * FStructureEditorUtils::GetPropertyByGuid(const UUserDefinedStruct * Struct,FGuid VarGuid)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130192)

<a id="sym-1140644"></a>

## FStructureEditorUtils::GetGuidFromPropertyName

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 167 · prototype

```
FGuid FStructureEditorUtils::GetGuidFromPropertyName(FName Name)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130193)

<a id="sym-1140645"></a>

## FStructureEditorUtils::ModifyStructData

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 170 · prototype

```
void FStructureEditorUtils::ModifyStructData(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130181)

Комментарий исходника

```
MISC
```

<a id="sym-1140646"></a>

## FStructureEditorUtils::UserDefinedStructEnabled

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 172 · prototype

```
bool FStructureEditorUtils::UserDefinedStructEnabled()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130159)

<a id="sym-1140647"></a>

## FStructureEditorUtils::RemoveInvalidStructureMemberVariableFromBlueprint

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 174 · prototype

```
void FStructureEditorUtils::RemoveInvalidStructureMemberVariableFromBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130163)

<a id="sym-1140648"></a>

## FStructureEditorUtils::RecreateDefaultInstanceInEditorData

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 177 · prototype

```
void FStructureEditorUtils::RecreateDefaultInstanceInEditorData(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130160)

Комментарий исходника

```
DEFAULT VALUE
```

<a id="sym-1140649"></a>

## FStructureEditorUtils::CanHaveAMemberVariableOfType

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 180 · prototype

```
bool FStructureEditorUtils::CanHaveAMemberVariableOfType(const UUserDefinedStruct * Struct,const FEdGraphPinType & VarType,FString * OutMsg=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130144)

Комментарий исходника

```
VALIDATION
```

<a id="sym-1140650"></a>

## FStructureEditorUtils::IsStructureValid

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 194 · prototype

```
EStructureError FStructureEditorUtils::IsStructureValid(const UScriptStruct * Struct,const UStruct * RecursionParent=NULL,FString * OutMsg=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130143)

Комментарий исходника

```
Can the structure be a member variable for a BPGClass or BPGStruct
```

<a id="sym-1140651"></a>

## FStructureEditorUtils::OnStructureChanged

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 197 · prototype

```
void FStructureEditorUtils::OnStructureChanged(UUserDefinedStruct * Struct,EStructureEditorChangeInfo ChangeReason=EStructureEditorChangeInfo::Unknown)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130162)

Комментарий исходника

```
called after UDS was changed by editor
```

<a id="sym-1140652"></a>

## FStructureEditorUtils::BroadcastPreChange

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 199 · prototype

```
void FStructureEditorUtils::BroadcastPreChange(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130195)

<a id="sym-1140653"></a>

## FStructureEditorUtils::BroadcastPostChange

Source/Editor/UnrealEd/Public/Kismet2/StructureEditorUtils.h, строка 200 · prototype

```
void FStructureEditorUtils::BroadcastPostChange(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130196)

<a id="sym-1140654"></a>

## FBlueprintWatchedPin::FBlueprintWatchedPin

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 26 · prototype

```
FBlueprintWatchedPin::FBlueprintWatchedPin()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130197)

<a id="sym-1140655"></a>

## FBlueprintWatchedPin::FBlueprintWatchedPin

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 27 · prototype

```
FBlueprintWatchedPin::FBlueprintWatchedPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130198)

<a id="sym-1140656"></a>

## FBlueprintWatchedPin::FBlueprintWatchedPin

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 28 · prototype

```
FBlueprintWatchedPin::FBlueprintWatchedPin(const UEdGraphPin * Pin,TArray<FName> && InPathToProperty)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130199)

<a id="sym-1140657"></a>

## FBlueprintWatchedPin::Get

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 31 · prototype

```
UEdGraphPin * FBlueprintWatchedPin::Get() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130200)

Комментарий исходника

```
Returns a reference to the underlying graph pin
```

<a id="sym-1140658"></a>

## FBlueprintWatchedPin::GetPathToProperty

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 34 · function

```
const TArray<FName> & FBlueprintWatchedPin::GetPathToProperty() const
```

Границы Ctags · строки 34–34

```
34 Возвращает PathToProperty
```

<a id="sym-1140659"></a>

## FBlueprintWatchedPin::SetFromPin

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 37 · prototype

```
void FBlueprintWatchedPin::SetFromPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130202)

Комментарий исходника

```
Resets the pin watch to the given graph pin
```

<a id="sym-1140660"></a>

## FBlueprintWatchedPin::SetFromWatchedPin

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 40 · prototype

```
void FBlueprintWatchedPin::SetFromWatchedPin(FBlueprintWatchedPin && Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130203)

Комментарий исходника

```
Move another watched pin struct into this one
```

<a id="sym-1140661"></a>

## FBlueprintWatchedPin::operator ==

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 42 · function

```
bool FBlueprintWatchedPin::operator ==(const FBlueprintWatchedPin & Other) const
```

AST · строки 42–45

```
44 Возвращает PinId == Other.PinId && OwningNode == Other.OwningNode && PathToProperty == Other.PathToProperty
```

<a id="sym-1140662"></a>

## GetTypeHash

Source/Editor/UnrealEd/Public/Kismet2/WatchedPin.h, строка 74 · function

```
uint32 GetTypeHash(const FBlueprintWatchedPin & WatchedPin)
```

AST · строки 74–83

```
76 Объявляет — uint32 PathHash = 0;
77 Перебор — for (FName PathName : WatchedPin.PathToProperty)
79   Записывает в PathHash значение HashCombine(PathHash, GetTypeHash(PathName))
82 Возвращает HashCombine(GetTypeHash(WatchedPin.PinId), PathHash)
```

<a id="sym-1140663"></a>

## FWildcardNodeUtils::GetDefaultWildcardPinType

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 22 · prototype

```
FEdGraphPinType FWildcardNodeUtils::GetDefaultWildcardPinType()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130204)

Комментарий исходника

```
Gets the default wildcard pin type. Useful for doing comparisons on other pin types 
and checks during compilation of nodes.
```

<a id="sym-1140664"></a>

## FWildcardNodeUtils::HasAnyWildcards

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 29 · prototype

```
bool FWildcardNodeUtils::HasAnyWildcards(const UEdGraphPin * Pin)
```

Комментарий исходника

```
Checks if the pin has any wildcard components in its type. IsWildcardPin( const UEdGraphPin*) 
will return false for pins that have only wildcard TMap Values, this will not.
This function or IsWildcardPin(const FEdGraphTerminalType&) should be preferred.
```

<a id="sym-1140665"></a>

## FWildcardNodeUtils::HasAnyNonWildcards

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 34 · prototype

```
bool FWildcardNodeUtils::HasAnyNonWildcards(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130208)

Комментарий исходника

```
Returns true if the pin has any non wild cards (primary or secondary type)
```

<a id="sym-1140666"></a>

## FWildcardNodeUtils::FindInferrableLinkedPin

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 40 · prototype

```
const UEdGraphPin * FWildcardNodeUtils::FindInferrableLinkedPin(const UEdGraphPin * ForPin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130209)

Комментарий исходника

```
Returns a non wildcard pin from ForPin's LinkedTo list. Preferring pins
with no wildcards to pins with some wildcards.
```

<a id="sym-1140667"></a>

## FWildcardNodeUtils::IsWildcardPin

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 48 · prototype

```
bool FWildcardNodeUtils::IsWildcardPin(const UEdGraphPin * const Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130205)

Комментарий исходника

```
Checks if the given pin is in a wildcard state

@param	Pin		The pin the consider
@return	True if the given pin is a Wildcard pin
```

<a id="sym-1140668"></a>

## FWildcardNodeUtils::IsWildcardPin

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 49 · prototype

```
bool FWildcardNodeUtils::IsWildcardPin(const FEdGraphTerminalType & Terminal)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130206)

<a id="sym-1140669"></a>

## FWildcardNodeUtils::IsLinkedToWildcard

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 56 · prototype

```
bool FWildcardNodeUtils::IsLinkedToWildcard(const UEdGraphPin * const Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130212)

Комментарий исходника

```
Checks if the given pin is linked to any wildcard pins

@return	True if the given pin is linked to any wildcard pins
```

<a id="sym-1140670"></a>

## FWildcardNodeUtils::CreateWildcardPin

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 67 · prototype

```
UEdGraphPin * FWildcardNodeUtils::CreateWildcardPin(UEdGraphNode * Node,const FName PinName,const EEdGraphPinDirection Direction,const EPinContainerType ContainerType=EPinContainerType::None)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130213)

Комментарий исходника

```
Add a default wildcard pin to the given node

@param Node				The node to add this pin to
@param PinName			Name of the given wildcard pin
@param Direction			
@param ContainerType		
@return	The newly created pin or nullptr if failed
```

<a id="sym-1140671"></a>

## FWildcardNodeUtils::NodeHasAnyWildcards

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 74 · prototype

```
bool FWildcardNodeUtils::NodeHasAnyWildcards(const UEdGraphNode * const Node)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130214)

Комментарий исходника

```
Check this node for any wildcard pins

@return	True if the given node has any wildcard pins on it
```

<a id="sym-1140672"></a>

## FWildcardNodeUtils::InferType

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 81 · prototype

```
void FWildcardNodeUtils::InferType(UEdGraphPin * ToPin,const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130215)

Комментарий исходника

```
Utility functions for overwriting a wildcard type with an inferred type. 
These will leave the pin's container information unchanged - e.g. so that
a macro node can take in an 'array of wildcards'.
```

<a id="sym-1140673"></a>

## FWildcardNodeUtils::InferType

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 82 · prototype

```
void FWildcardNodeUtils::InferType(FEdGraphPinType & ToType,const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130216)

<a id="sym-1140674"></a>

## FWildcardNodeUtils::InferType

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 83 · prototype

```
void FWildcardNodeUtils::InferType(FEdGraphPinType & ToType,const FEdGraphTerminalType & Type)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130217)

<a id="sym-1140675"></a>

## FWildcardNodeUtils::ResetToWildcard

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 86 · prototype

```
void FWildcardNodeUtils::ResetToWildcard(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130218)

Комментарий исходника

```
Utility functions for resetting a pin to wildcard, again, leaving container information unchanged
```

<a id="sym-1140676"></a>

## FWildcardNodeUtils::ResetToWildcard

Source/Editor/UnrealEd/Public/Kismet2/WildcardNodeUtils.h, строка 87 · prototype

```
void FWildcardNodeUtils::ResetToWildcard(FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130219)

<a id="sym-1140677"></a>

## FLODCluster::FLODCluster

Source/Editor/UnrealEd/Public/LODCluster.h, строка 26 · prototype

```
FLODCluster::FLODCluster(const FLODCluster & Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130222)

Комментарий исходника

```
constructors
```

<a id="sym-1140678"></a>

## FLODCluster::FLODCluster

Source/Editor/UnrealEd/Public/LODCluster.h, строка 27 · prototype

```
FLODCluster::FLODCluster(FLODCluster && Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130223)

<a id="sym-1140679"></a>

## FLODCluster::FLODCluster

Source/Editor/UnrealEd/Public/LODCluster.h, строка 29 · prototype

```
FLODCluster::FLODCluster(AActor * Actor1)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130224)

<a id="sym-1140680"></a>

## FLODCluster::FLODCluster

Source/Editor/UnrealEd/Public/LODCluster.h, строка 30 · prototype

```
FLODCluster::FLODCluster(AActor * Actor1,AActor * Actor2)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130225)

<a id="sym-1140681"></a>

## FLODCluster::FLODCluster

Source/Editor/UnrealEd/Public/LODCluster.h, строка 31 · prototype

```
FLODCluster::FLODCluster()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130226)

<a id="sym-1140682"></a>

## FLODCluster::operator +

Source/Editor/UnrealEd/Public/LODCluster.h, строка 34 · prototype

```
FLODCluster FLODCluster::operator +(const FLODCluster & Other) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130228)

Комментарий исходника

```
Cluster operators
```

<a id="sym-1140683"></a>

## FLODCluster::operator +=

Source/Editor/UnrealEd/Public/LODCluster.h, строка 35 · prototype

```
FLODCluster & FLODCluster::operator +=(const FLODCluster & Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130229)

<a id="sym-1140684"></a>

## FLODCluster::operator -

Source/Editor/UnrealEd/Public/LODCluster.h, строка 36 · prototype

```
FLODCluster FLODCluster::operator -(const FLODCluster & Other) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130230)

<a id="sym-1140685"></a>

## FLODCluster::operator -=

Source/Editor/UnrealEd/Public/LODCluster.h, строка 37 · prototype

```
FLODCluster & FLODCluster::operator -=(const FLODCluster & Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130231)

<a id="sym-1140686"></a>

## FLODCluster::operator =

Source/Editor/UnrealEd/Public/LODCluster.h, строка 38 · prototype

```
FLODCluster & FLODCluster::operator =(const FLODCluster & Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130232)

<a id="sym-1140687"></a>

## FLODCluster::operator =

Source/Editor/UnrealEd/Public/LODCluster.h, строка 39 · prototype

```
FLODCluster & FLODCluster::operator =(FLODCluster && Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130233)

<a id="sym-1140688"></a>

## FLODCluster::operator ==

Source/Editor/UnrealEd/Public/LODCluster.h, строка 41 · prototype

```
bool FLODCluster::operator ==(const FLODCluster & Other) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130234)

<a id="sym-1140689"></a>

## FLODCluster::Invalidate

Source/Editor/UnrealEd/Public/LODCluster.h, строка 44 · function

```
void FLODCluster::Invalidate()
```

Выполняет присваивание bValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bValid значение false
```

<a id="sym-1140690"></a>

## FLODCluster::IsValid

Source/Editor/UnrealEd/Public/LODCluster.h, строка 47 · function

```
bool FLODCluster::IsValid() const
```

AST · строки 47–47

```
47 Возвращает bValid
```

<a id="sym-1140691"></a>

## FLODCluster::GetCost

Source/Editor/UnrealEd/Public/LODCluster.h, строка 50 · function

```
double FLODCluster::GetCost() const
```

AST · строки 50–53

```
52 Возвращает ClusterCost
```

<a id="sym-1140692"></a>

## FLODCluster::GetMergedCost

Source/Editor/UnrealEd/Public/LODCluster.h, строка 56 · prototype

```
double FLODCluster::GetMergedCost(const FLODCluster & Other) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130235)

Комментарий исходника

```
Return cost of the union of this cluster & the other cluster, lower is better
```

<a id="sym-1140693"></a>

## FLODCluster::Contains

Source/Editor/UnrealEd/Public/LODCluster.h, строка 59 · prototype

```
bool FLODCluster::Contains(FLODCluster & Other) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130238)

Комментарий исходника

```
Compare clusters and returns true when this contains any of Other's actors
```

<a id="sym-1140694"></a>

## FLODCluster::ToString

Source/Editor/UnrealEd/Public/LODCluster.h, строка 62 · prototype

```
FString FLODCluster::ToString() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130239)

Комментарий исходника

```
Returns data/info for this Cluster as a string
```

<a id="sym-1140695"></a>

## FLODCluster::MergeClusters

Source/Editor/UnrealEd/Public/LODCluster.h, строка 80 · prototype

```
void FLODCluster::MergeClusters(const FLODCluster & Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130236)

Комментарий исходника

```
Merges this cluster with Other by combining the actor arrays and updating the bounds, filling factor and cluster cost

@param Other - Other Cluster to merge with
```

<a id="sym-1140696"></a>

## FLODCluster::SubtractCluster

Source/Editor/UnrealEd/Public/LODCluster.h, строка 88 · prototype

```
void FLODCluster::SubtractCluster(const FLODCluster & Other)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130237)

Комментарий исходника

```
Subtracts the Other cluster from this cluster by removing Others actors and updating the bounds, filling factor and cluster cost
This will invalidate the cluster if Actors.Num result to be 0

@param Other - Other cluster to subtract
```

<a id="sym-1140697"></a>

## FLODCluster::AddActor

Source/Editor/UnrealEd/Public/LODCluster.h, строка 95 · prototype

```
FSphere FLODCluster::AddActor(AActor * NewActor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130227)

Комментарий исходника

```
Adds a new actor to this cluster and updates the bounds accordingly, the filling factor is NOT updated

@param NewActor - Actor to be added to the cluster
```

<a id="sym-1140698"></a>

## ULayersSubsystem::Initialize

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 56 · prototype

```
void ULayersSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130264)

Комментарий исходника

```
Prepares for use
```

<a id="sym-1140699"></a>

## ULayersSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 61 · prototype

```
void ULayersSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130266)

Комментарий исходника

```
Internal cleanup
```

<a id="sym-1140700"></a>

## ULayersSubsystem::~ULayersSubsystem

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 66 · prototype

```
ULayersSubsystem::~ULayersSubsystem()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130267)

Комментарий исходника

```
Destructor
```

<a id="sym-1140701"></a>

## ULayersSubsystem::DECLARE_EVENT_ThreeParams

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 69 · prototype

```
ULayersSubsystem::DECLARE_EVENT_ThreeParams(ULayersSubsystem,FOnLayersChanged,const ELayersAction::Type,const TWeakObjectPtr<ULayer> &,const FName &)
```

Явное объявление · строки 69–69

```
Объявляет событие. Аргументы объявления — (ULayersSubsystem,FOnLayersChanged,const ELayersAction::Type,const TWeakObjectPtr<ULayer> &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1140702"></a>

## ULayersSubsystem::OnLayersChanged

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 70 · function

```
FOnLayersChanged & ULayersSubsystem::OnLayersChanged()
```

Границы Ctags · строки 70–70

```
70 Возвращает LayersChanged
```

<a id="sym-1140703"></a>

## ULayersSubsystem::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 73 · prototype

```
ULayersSubsystem::DECLARE_EVENT_OneParam(ULayersSubsystem,FOnActorsLayersChanged,const TWeakObjectPtr<AActor> &)
```

Явное объявление · строки 73–73

```
Объявляет событие. Аргументы объявления — (ULayersSubsystem,FOnActorsLayersChanged,const TWeakObjectPtr<AActor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1140704"></a>

## ULayersSubsystem::OnActorsLayersChanged

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 74 · function

```
FOnActorsLayersChanged & ULayersSubsystem::OnActorsLayersChanged()
```

Границы Ctags · строки 74–74

```
74 Возвращает ActorsLayersChanged
```

<a id="sym-1140705"></a>

## ULayersSubsystem::AddLevelLayerInformation

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 85 · prototype

```
void ULayersSubsystem::AddLevelLayerInformation(ULevel * Level)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130271)

Комментарий исходника

```
Aggregates any information regarding layers associated with the level and it contents

@param	Level	The process
```

<a id="sym-1140706"></a>

## ULayersSubsystem::RemoveLevelLayerInformation

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 92 · prototype

```
void ULayersSubsystem::RemoveLevelLayerInformation(ULevel * Level)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130272)

Комментарий исходника

```
Purges any information regarding layers associated with the level and it contents

@param	Level	The process
```

<a id="sym-1140707"></a>

## ULayersSubsystem::IsActorValidForLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 103 · prototype

```
bool ULayersSubsystem::IsActorValidForLayer(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130273)

Комментарий исходника

```
Checks to see if the specified actor is in an appropriate state to interact with layers

@param	Actor	The actor to validate
```

<a id="sym-1140708"></a>

## ULayersSubsystem::InitializeNewActorLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 110 · prototype

```
bool ULayersSubsystem::InitializeNewActorLayers(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130274)

Комментарий исходника

```
Synchronizes an newly created Actor's layers with the layer system

@param	Actor	The actor to initialize
```

<a id="sym-1140709"></a>

## ULayersSubsystem::DisassociateActorFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 117 · prototype

```
bool ULayersSubsystem::DisassociateActorFromLayers(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130275)

Комментарий исходника

```
Disassociates an Actor's layers from the layer system, general used before deleting the Actor

@param	Actor	The actor to disassociate from the layer system
```

<a id="sym-1140710"></a>

## ULayersSubsystem::AddActorToLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 127 · prototype

```
bool ULayersSubsystem::AddActorToLayer(AActor * Actor,const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130277)

Комментарий исходника

```
Adds the actor to the named layer.

@param	Actor		The actor to add to the named layer
@param	LayerName	The name of the layer to add the actor to
@return				true if the actor was added.  false is returned if the actor already belongs to the layer.
```

<a id="sym-1140711"></a>

## ULayersSubsystem::AddActorToLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 136 · prototype

```
bool ULayersSubsystem::AddActorToLayers(AActor * Actor,const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130278)

Комментарий исходника

```
Adds the provided actor to the named layers.

@param	Actor		The actor to add to the provided layers
@param	LayerNames	A valid list of layer names.
@return				true if the actor was added to at least one of the provided layers.
```

<a id="sym-1140712"></a>

## ULayersSubsystem::RemoveActorFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 146 · prototype

```
bool ULayersSubsystem::RemoveActorFromLayer(AActor * Actor,const FName & LayerToRemove,const bool bUpdateStats=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130284)

Комментарий исходника

```
Removes an actor from the specified layer.

@param	Actor			The actor to remove from the provided layer
@param	LayerToRemove	The name of the layer to remove the actor from
@return					true if the actor was removed from the layer.  false is returned if the actor already belonged to the layer.
```

<a id="sym-1140713"></a>

## ULayersSubsystem::RemoveActorFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 155 · prototype

```
bool ULayersSubsystem::RemoveActorFromLayers(AActor * Actor,const TArray<FName> & LayerNames,const bool bUpdateStats=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130285)

Комментарий исходника

```
Removes the provided actor from the named layers.

@param	Actor		The actor to remove from the provided layers
@param	LayerNames	A valid list of layer names.
@return				true if the actor was removed from at least one of the provided layers.
```

<a id="sym-1140714"></a>

## ULayersSubsystem::AddActorsToLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 169 · prototype

```
bool ULayersSubsystem::AddActorsToLayer(const TArray<AActor * > & Actors,const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130279)

Комментарий исходника

```
Add the actors to the named layer

@param	Actors		The actors to add to the named layer
@param	LayerName	The name of the layer to add to
@return				true if at least one actor was added to the layer.  false is returned if all the actors already belonged to the layer.
```

<a id="sym-1140715"></a>

## ULayersSubsystem::AddActorsToLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 177 · prototype

```
bool ULayersSubsystem::AddActorsToLayer(const TArray<TWeakObjectPtr<AActor>> & Actors,const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130280)

Комментарий исходника

```
Add the actors to the named layer

@param	Actors		The actors to add to the named layer
@param	LayerName	The name of the layer to add to
@return				true if at least one actor was added to the layer.  false is returned if all the actors already belonged to the layer.
```

<a id="sym-1140716"></a>

## ULayersSubsystem::AddActorsToLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 186 · prototype

```
bool ULayersSubsystem::AddActorsToLayers(const TArray<AActor * > & Actors,const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130281)

Комментарий исходника

```
Add the actors to the named layers

@param	Actors		The actors to add to the named layers
@param	LayerNames	A valid list of layer names.
@return				true if at least one actor was added to at least one layer.  false is returned if all the actors already belonged to all specified layers.
```

<a id="sym-1140717"></a>

## ULayersSubsystem::AddActorsToLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 194 · prototype

```
bool ULayersSubsystem::AddActorsToLayers(const TArray<TWeakObjectPtr<AActor>> & Actors,const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130282)

Комментарий исходника

```
Add the actors to the named layers

@param	Actors		The actors to add to the named layers
@param	LayerNames	A valid list of layer names.
@return				true if at least one actor was added to at least one layer.  false is returned if all the actors already belonged to all specified layers.
```

<a id="sym-1140718"></a>

## ULayersSubsystem::DisassociateActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 202 · prototype

```
bool ULayersSubsystem::DisassociateActorsFromLayers(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130283)

Комментарий исходника

```
Disassociates actors from the layer system, generally used before deleting the Actors

@param	Actors	The actors to disassociate from the layer system
```

<a id="sym-1140719"></a>

## ULayersSubsystem::RemoveActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 212 · prototype

```
bool ULayersSubsystem::RemoveActorsFromLayer(const TArray<AActor * > & Actors,const FName & LayerName,const bool bUpdateStats=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130286)

Комментарий исходника

```
Removes the actors from the specified layer.

@param	Actors			The actors to remove from the provided layer
@param	LayerToRemove	The name of the layer to remove the actors from
@return					true if at least one actor was removed from the layer.  false is returned if all the actors already belonged to the layer.
```

<a id="sym-1140720"></a>

## ULayersSubsystem::RemoveActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 220 · prototype

```
bool ULayersSubsystem::RemoveActorsFromLayer(const TArray<TWeakObjectPtr<AActor>> & Actors,const FName & LayerName,const bool bUpdateStats=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130287)

Комментарий исходника

```
Removes the actors from the specified layer.

@param	Actors			The actors to remove from the provided layer
@param	LayerToRemove	The name of the layer to remove the actors from
@return					true if at least one actor was removed from the layer.  false is returned if all the actors already belonged to the layer.
```

<a id="sym-1140721"></a>

## ULayersSubsystem::RemoveActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 229 · prototype

```
bool ULayersSubsystem::RemoveActorsFromLayers(const TArray<AActor * > & Actors,const TArray<FName> & LayerNames,const bool bUpdateStats=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130288)

Комментарий исходника

```
Remove the actors to the named layers

@param	Actors		The actors to remove to the named layers
@param	LayerNames	A valid list of layer names.
@return				true if at least one actor was removed from at least one layer.  false is returned if none of the actors belonged to any of the specified layers.
```

<a id="sym-1140722"></a>

## ULayersSubsystem::RemoveActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 237 · prototype

```
bool ULayersSubsystem::RemoveActorsFromLayers(const TArray<TWeakObjectPtr<AActor>> & Actors,const TArray<FName> & LayerNames,const bool bUpdateStats=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130289)

Комментарий исходника

```
Remove the actors to the named layers

@param	Actors		The actors to remove to the named layers
@param	LayerNames	A valid list of layer names.
@return				true if at least one actor was removed from at least one layer.  false is returned if none of the actors belonged to any of the specified layers.
```

<a id="sym-1140723"></a>

## ULayersSubsystem::GetSelectedActors

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 249 · prototype

```
TArray<AActor * > ULayersSubsystem::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130290)

Комментарий исходника

```
Find and return the selected actors.

@return				The selected AActor's as a TArray.
```

<a id="sym-1140724"></a>

## ULayersSubsystem::AddSelectedActorsToLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 259 · prototype

```
bool ULayersSubsystem::AddSelectedActorsToLayer(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130291)

Комментарий исходника

```
Adds selected actors to the named layer.

@param	LayerName	A layer name.
@return				true if at least one actor was added.  false is returned if all selected actors already belong to the named layer.
```

<a id="sym-1140725"></a>

## ULayersSubsystem::AddSelectedActorsToLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 267 · prototype

```
bool ULayersSubsystem::AddSelectedActorsToLayers(const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130293)

Комментарий исходника

```
Adds selected actors to the named layers.

@param	LayerNames	A valid list of layer names.
@return				true if at least one actor was added.  false is returned if all selected actors already belong to the named layers.
```

<a id="sym-1140726"></a>

## ULayersSubsystem::RemoveSelectedActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 276 · prototype

```
bool ULayersSubsystem::RemoveSelectedActorsFromLayer(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130292)

Комментарий исходника

```
Removes the selected actors from the named layer.

@param	LayerName	A layer name.
@return				true if at least one actor was added.  false is returned if all selected actors already belong to the named layer.
```

<a id="sym-1140727"></a>

## ULayersSubsystem::RemoveSelectedActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 284 · prototype

```
bool ULayersSubsystem::RemoveSelectedActorsFromLayers(const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130294)

Комментарий исходника

```
Removes selected actors from the named layers.

@param	LayerNames	A valid list of layer names.
@return				true if at least one actor was removed.
```

<a id="sym-1140728"></a>

## ULayersSubsystem::SelectActorsInLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 300 · prototype

```
bool ULayersSubsystem::SelectActorsInLayer(const FName & LayerName,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130295)

Комментарий исходника

```
Selects/de-selects actors belonging to the named layer.

@param	LayerName						A valid layer name.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified.
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1140729"></a>

## ULayersSubsystem::SelectActorsInLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 311 · prototype

```
bool ULayersSubsystem::SelectActorsInLayer(const FName & LayerName,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden,const TSharedPtr<ActorFilter> & Filter)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130296)

Комментарий исходника

```
Selects/de-selects actors belonging to the named layer.

@param	LayerName						A valid layer name.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified.
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@param	Filter	[optional]				Actor that don't pass the specified filter restrictions won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1140730"></a>

## ULayersSubsystem::SelectActorsInLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 322 · prototype

```
bool ULayersSubsystem::SelectActorsInLayers(const TArray<FName> & LayerNames,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130297)

Комментарий исходника

```
Selects/de-selects actors belonging to the named layers.

@param	LayerNames						A valid list of layer names.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1140731"></a>

## ULayersSubsystem::SelectActorsInLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 333 · prototype

```
bool ULayersSubsystem::SelectActorsInLayers(const TArray<FName> & LayerNames,const bool bSelect,const bool bNotify,const bool bSelectEvenIfHidden,const TSharedPtr<ActorFilter> & Filter)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130298)

Комментарий исходника

```
Selects/de-selects actors belonging to the named layers.

@param	LayerNames						A valid list of layer names.
@param	bSelect							If true actors are selected; if false, actors are deselected.
@param	bNotify							If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bSelectEvenIfHidden	[optional]	If true even hidden actors will be selected; if false, hidden actors won't be selected.
@param	Filter	[optional]				Actor that don't pass the specified filter restrictions won't be selected.
@return									true if at least one actor was selected/deselected.
```

<a id="sym-1140732"></a>

## ULayersSubsystem::UpdateAllViewVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 345 · prototype

```
void ULayersSubsystem::UpdateAllViewVisibility(const FName & LayerThatChanged)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130300)

Комментарий исходника

```
Updates the visibility for all actors for all views.

@param LayerThatChanged  If one layer was changed (toggled in view pop-up, etc), then we only need to modify actors that use that layer.
```

<a id="sym-1140733"></a>

## ULayersSubsystem::UpdatePerViewVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 352 · prototype

```
void ULayersSubsystem::UpdatePerViewVisibility(FLevelEditorViewportClient * ViewportClient,const FName & LayerThatChanged=NAME_Skip)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130299)

Комментарий исходника

```
Updates the per-view visibility for all actors for the given view

@param ViewportClient				The viewport client to update visibility on
@param LayerThatChanged [optional]	If one layer was changed (toggled in view pop-up, etc), then we only need to modify actors that use that layer
```

<a id="sym-1140734"></a>

## ULayersSubsystem::UpdateActorViewVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 361 · prototype

```
void ULayersSubsystem::UpdateActorViewVisibility(FLevelEditorViewportClient * ViewportClient,AActor * Actor,const bool bReregisterIfDirty=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130301)

Комментарий исходника

```
Updates per-view visibility for the given actor in the given view

@param ViewportClient				The viewport client to update visibility on
@param Actor								Actor to update
@param bReregisterIfDirty [optional]		If true, the actor will reregister itself to give the rendering thread updated information
```

<a id="sym-1140735"></a>

## ULayersSubsystem::UpdateActorAllViewsVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 368 · prototype

```
void ULayersSubsystem::UpdateActorAllViewsVisibility(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130302)

Комментарий исходника

```
Updates per-view visibility for the given actor for all views

@param Actor		Actor to update
```

<a id="sym-1140736"></a>

## ULayersSubsystem::RemoveViewFromActorViewVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 375 · prototype

```
void ULayersSubsystem::RemoveViewFromActorViewVisibility(FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130303)

Комментарий исходника

```
Removes the corresponding visibility bit from all actors (slides the later bits down 1)

@param ViewportClient	The viewport client to update visibility on
```

<a id="sym-1140737"></a>

## ULayersSubsystem::UpdateActorVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 387 · prototype

```
bool ULayersSubsystem::UpdateActorVisibility(AActor * Actor,bool & bOutSelectionChanged,bool & bOutActorModified,const bool bNotifySelectionChange,const bool bRedrawViewports)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130305)

Комментарий исходника

```
Updates the provided actors visibility in the viewports

@param	Actor						Actor to update
@param	bOutSelectionChanged [OUT]	Whether the Editors selection changed
@param	bOutActorModified [OUT]		Whether the actor was modified
@param	bNotifySelectionChange		If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bRedrawViewports			If true the viewports will be redrawn; if false, they will not
```

<a id="sym-1140738"></a>

## ULayersSubsystem::UpdateAllActorsVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 395 · prototype

```
bool ULayersSubsystem::UpdateAllActorsVisibility(const bool bNotifySelectionChange,const bool bRedrawViewports)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130306)

Комментарий исходника

```
Updates the visibility of all actors in the viewports

@param	bNotifySelectionChange		If true the Editor is notified of the selection change; if false, the Editor will not be notified
@param	bRedrawViewports			If true the viewports will be redrawn; if false, they will not
```

<a id="sym-1140739"></a>

## ULayersSubsystem::AppendActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 408 · prototype

```
void ULayersSubsystem::AppendActorsFromLayer(const FName & LayerName,TArray<AActor * > & InOutActors) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130307)

Комментарий исходника

```
Appends all the actors associated with the specified layer.

@param	LayerName			The layer to find actors for.
@param	InOutActors			The list to append the found actors to.
```

<a id="sym-1140740"></a>

## ULayersSubsystem::AppendActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 416 · prototype

```
void ULayersSubsystem::AppendActorsFromLayer(const FName & LayerName,TArray<AActor * > & InOutActors,const TSharedPtr<ActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130308)

Комментарий исходника

```
Appends all the actors associated with the specified layer.

@param	LayerName			The layer to find actors for.
@param	InOutActors			The list to append the found actors to.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
```

<a id="sym-1140741"></a>

## ULayersSubsystem::AppendActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 424 · prototype

```
void ULayersSubsystem::AppendActorsFromLayer(const FName & LayerName,TArray<TWeakObjectPtr<AActor>> & InOutActors,const TSharedPtr<ActorFilter> & Filter=TSharedPtr<ActorFilter> (nullptr)) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130309)

Комментарий исходника

```
Appends all the actors associated with the specified layer.

@param	LayerName			The layer to find actors for.
@param	InOutActors			The list to append the found actors to.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
```

<a id="sym-1140742"></a>

## ULayersSubsystem::AppendActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 432 · prototype

```
void ULayersSubsystem::AppendActorsFromLayers(const TArray<FName> & LayerNames,TArray<AActor * > & InOutActors) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130310)

Комментарий исходника

```
Appends all the actors associated with ANY of the specified layers.

@param	LayerNames			The layers to find actors for.
@param	InOutActors			The list to append the found actors to.
```

<a id="sym-1140743"></a>

## ULayersSubsystem::AppendActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 440 · prototype

```
void ULayersSubsystem::AppendActorsFromLayers(const TArray<FName> & LayerNames,TArray<AActor * > & InOutActors,const TSharedPtr<ActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130311)

Комментарий исходника

```
Appends all the actors associated with ANY of the specified layers.

@param	LayerNames			The layers to find actors for.
@param	InOutActors			The list to append the found actors to.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
```

<a id="sym-1140744"></a>

## ULayersSubsystem::AppendActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 448 · prototype

```
void ULayersSubsystem::AppendActorsFromLayers(const TArray<FName> & LayerNames,TArray<TWeakObjectPtr<AActor>> & InOutActors,const TSharedPtr<ActorFilter> & Filter=TSharedPtr<ActorFilter> (nullptr)) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130312)

Комментарий исходника

```
Appends all the actors associated with ANY of the specified layers.

@param	LayerNames			The layers to find actors for.
@param	InOutActors			The list to append the found actors to.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
```

<a id="sym-1140745"></a>

## ULayersSubsystem::GetActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 457 · prototype

```
TArray<AActor * > ULayersSubsystem::GetActorsFromLayer(const FName & LayerName) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130313)

Комментарий исходника

```
Gets all the actors associated with the specified layer. Analog to AppendActorsFromLayer but it returns rather than appends the actors.

@param	LayerName			The layer to find actors for.
@return						The list to assign the found actors to.
```

<a id="sym-1140746"></a>

## ULayersSubsystem::GetActorsFromLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 465 · prototype

```
TArray<AActor * > ULayersSubsystem::GetActorsFromLayer(const FName & LayerName,const TSharedPtr<ActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130314)

Комментарий исходника

```
Gets all the actors associated with the specified layer. Analog to AppendActorsFromLayer but it returns rather than appends the actors.

@param	LayerName			The layer to find actors for.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
@return						The list to assign the found actors to.
```

<a id="sym-1140747"></a>

## ULayersSubsystem::GetActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 473 · prototype

```
TArray<AActor * > ULayersSubsystem::GetActorsFromLayers(const TArray<FName> & LayerNames) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130315)

Комментарий исходника

```
Gets all the actors associated with ANY of the specified layers. Analog to AppendActorsFromLayers but it returns rather than appends the actors.

@param	LayerNames			The layers to find actors for.
@return						The list to assign the found actors to.
```

<a id="sym-1140748"></a>

## ULayersSubsystem::GetActorsFromLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 481 · prototype

```
TArray<AActor * > ULayersSubsystem::GetActorsFromLayers(const TArray<FName> & LayerNames,const TSharedPtr<ActorFilter> & Filter) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130316)

Комментарий исходника

```
Gets all the actors associated with ANY of the specified layers. Analog to AppendActorsFromLayers but it returns rather than appends the actors.

@param	LayerNames			The layers to find actors for.
 @param	Filter	[optional]	Actor that don't pass the specified filter restrictions won't be selected.
@return						The list to assign the found actors to.
```

<a id="sym-1140749"></a>

## ULayersSubsystem::SetLayerVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 490 · prototype

```
void ULayersSubsystem::SetLayerVisibility(const FName & LayerName,const bool bIsVisible)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130317)

Комментарий исходника

```
Changes the named layer's visibility to the provided state

@param	LayerName	The name of the layer to affect.
@param	bIsVisible	If true the layer will be visible; if false, the layer will not be visible.
```

<a id="sym-1140750"></a>

## ULayersSubsystem::SetLayersVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 498 · prototype

```
void ULayersSubsystem::SetLayersVisibility(const TArray<FName> & LayerNames,const bool bIsVisible)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130318)

Комментарий исходника

```
Changes visibility of the named layers to the provided state

@param	LayerNames	The names of the layers to affect
@param	bIsVisible	If true the layers will be visible; if false, the layers will not be visible
```

<a id="sym-1140751"></a>

## ULayersSubsystem::ToggleLayerVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 506 · prototype

```
void ULayersSubsystem::ToggleLayerVisibility(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130319)

Комментарий исходника

```
Toggles the named layer's visibility

@param LayerName	The name of the layer to affect
```

<a id="sym-1140752"></a>

## ULayersSubsystem::ToggleLayersVisibility

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 513 · prototype

```
void ULayersSubsystem::ToggleLayersVisibility(const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130320)

Комментарий исходника

```
Toggles the visibility of all of the named layers

@param	LayerNames	The names of the layers to affect
```

<a id="sym-1140753"></a>

## ULayersSubsystem::MakeAllLayersVisible

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 519 · prototype

```
void ULayersSubsystem::MakeAllLayersVisible()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130321)

Комментарий исходника

```
Set the visibility of all layers to true
```

<a id="sym-1140754"></a>

## ULayersSubsystem::GetLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 528 · prototype

```
ULayer * ULayersSubsystem::GetLayer(const FName & LayerName) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130322)

Комментарий исходника

```
Gets the ULayer Object of the named layer

@param	LayerName	The name of the layer whose ULayer Object is returned
@return				The ULayer Object of the provided layer name
```

<a id="sym-1140755"></a>

## ULayersSubsystem::IsLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 536 · prototype

```
bool ULayersSubsystem::IsLayer(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130323)

Комментарий исходника

```
Checks whether the ULayer Object of the provided layer name exists.

@param	LayerName		The name of the layer whose ULayer Object to retrieve
@return					If true a valid ULayer Object was found; if false, a valid ULayer object was not found
```

<a id="sym-1140756"></a>

## ULayersSubsystem::TryGetLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 545 · prototype

```
bool ULayersSubsystem::TryGetLayer(const FName & LayerName,ULayer * & OutLayer)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130324)

Комментарий исходника

```
Attempts to get the ULayer Object of the provided layer name.

@param	LayerName		The name of the layer whose ULayer Object to retrieve
@param	OutLayer[OUT] 	Set to the ULayer Object of the named layer. Set to Invalid if no ULayer Object exists.
@return					If true a valid ULayer Object was found and set to OutLayer; if false, a valid ULayer object was not found and invalid set to OutLayer
```

<a id="sym-1140757"></a>

## ULayersSubsystem::AddAllLayerNamesTo

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 553 · prototype

```
void ULayersSubsystem::AddAllLayerNamesTo(TArray<FName> & OutLayerNames) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130325)

Комментарий исходника

```
Gets all known layers and appends their names to the provide array

@param OutLayers[OUT] Output array to store all known layers
```

<a id="sym-1140758"></a>

## ULayersSubsystem::AddAllLayersTo

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 560 · prototype

```
void ULayersSubsystem::AddAllLayersTo(TArray<ULayer * > & OutLayers) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130326)

Комментарий исходника

```
Gets all known layers and appends them to the provided array

@param OutLayers[OUT] Output array to store all known layers
```

<a id="sym-1140759"></a>

## ULayersSubsystem::AddAllLayersTo

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 566 · prototype

```
void ULayersSubsystem::AddAllLayersTo(TArray<TWeakObjectPtr<ULayer>> & OutLayers) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130327)

Комментарий исходника

```
Gets all known layers and appends them to the provided array

@param OutLayers[OUT] Output array to store all known layers
```

<a id="sym-1140760"></a>

## ULayersSubsystem::CreateLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 575 · prototype

```
ULayer * ULayersSubsystem::CreateLayer(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130328)

Комментарий исходника

```
Creates a ULayer Object for the named layer

@param	LayerName	The name of the layer to create
@return				The newly created ULayer Object for the named layer
```

<a id="sym-1140761"></a>

## ULayersSubsystem::DeleteLayers

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 583 · prototype

```
void ULayersSubsystem::DeleteLayers(const TArray<FName> & LayersToDelete)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130329)

Комментарий исходника

```
Deletes all of the provided layers, disassociating all actors from them

@param LayersToDelete	A valid list of layer names.
```

<a id="sym-1140762"></a>

## ULayersSubsystem::DeleteLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 590 · prototype

```
void ULayersSubsystem::DeleteLayer(const FName & LayerToDelete)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130330)

Комментарий исходника

```
Deletes the provided layer, disassociating all actors from them

@param LayerToDelete		A valid layer name
```

<a id="sym-1140763"></a>

## ULayersSubsystem::RenameLayer

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 599 · prototype

```
bool ULayersSubsystem::RenameLayer(const FName & OriginalLayerName,const FName & NewLayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130331)

Комментарий исходника

```
Renames the provided originally named layer to the provided new name

@param	OriginalLayerName	The name of the layer to be renamed
@param	NewLayerName		The new name for the layer to be renamed
```

<a id="sym-1140764"></a>

## ULayersSubsystem::GetWorld

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 607 · prototype

```
UWorld * ULayersSubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130276)

Комментарий исходника

```
Get the current UWorld object.

@return						The UWorld* object
```

<a id="sym-1140765"></a>

## ULayersSubsystem::EditorMapChange

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 613 · prototype

```
void ULayersSubsystem::EditorMapChange()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130268)

Комментарий исходника

```
Delegate handler for FEditorDelegates::MapChange. It internally calls LayersChanged.Broadcast.
```

<a id="sym-1140766"></a>

## ULayersSubsystem::EditorRefreshLayerBrowser

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 618 · prototype

```
void ULayersSubsystem::EditorRefreshLayerBrowser()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130269)

Комментарий исходника

```
Delegate handler for FEditorDelegates::RefreshLayerBrowser. It internally calls UpdateAllActorsVisibility to refresh the actors of each layer.
```

<a id="sym-1140767"></a>

## ULayersSubsystem::PostUndoRedo

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 622 · prototype

```
void ULayersSubsystem::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130270)

Комментарий исходника

```
Delegate handler for FEditorDelegates::PostUndoRedo. It internally calls LayersChanged.Broadcast and UpdateAllActorsVisibility to refresh the actors of each layer.
```

<a id="sym-1140768"></a>

## ULayersSubsystem::AddActorToStats

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 625 · prototype

```
void ULayersSubsystem::AddActorToStats(ULayer * Layer,AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130332)

<a id="sym-1140769"></a>

## ULayersSubsystem::RemoveActorFromStats

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 626 · prototype

```
void ULayersSubsystem::RemoveActorFromStats(ULayer * Layer,AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130333)

<a id="sym-1140770"></a>

## ULayersSubsystem::AddActorToLayerInTeds

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 629 · prototype

```
void ULayersSubsystem::AddActorToLayerInTeds(ULayer * Layer,AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130334)

Комментарий исходника

```
Update the layers column on the given actor's row in TEDS
```

<a id="sym-1140771"></a>

## ULayersSubsystem::RemoveActorFromLayerInTeds

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 630 · prototype

```
void ULayersSubsystem::RemoveActorFromLayerInTeds(ULayer * Layer,AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130335)

<a id="sym-1140772"></a>

## ULayersSubsystem::UpdateAllActorsVisibility_Internal

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 635 · prototype

```
bool ULayersSubsystem::UpdateAllActorsVisibility_Internal(const bool bNotifySelectionChange,const bool bRedrawViewports,bool bUpdateTedsState=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130336)

Комментарий исходника

```
Internal function to update all actors visibility and also optionally update the TEDS state. This is only needed in specific
situations and not every time UpdateAllActorsVisibility is called, but we also don't want to iterate all actors twice so the internal function
can be called manually after things like undo/redo when TEDS needs to be updated
```

<a id="sym-1140773"></a>

## ULayersSubsystem::SyncActorLayersToTeds

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 638 · prototype

```
void ULayersSubsystem::SyncActorLayersToTeds(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130337)

Комментарий исходника

```
Force sync the layers state for the given actor from the world to TEDS (stomping the old state in TEDS)
```

<a id="sym-1140774"></a>

## ULayersSubsystem::EnsureLayerExists

Source/Editor/UnrealEd/Public/Layers/LayersSubsystem.h, строка 647 · prototype

```
ULayer * ULayersSubsystem::EnsureLayerExists(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130338)

Комментарий исходника

```
Checks to see if the named layer exists, and if it doesn't creates it.

@param	LayerName	A valid layer name
@return				The ULayer Object of the named layer
```

<a id="sym-1140775"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::FLevelEditorDragDropWorldSurrogateReferencingObject

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 16 · function

```
FLevelEditorDragDropWorldSurrogateReferencingObject::FLevelEditorDragDropWorldSurrogateReferencingObject(const UObject * InSurrogateObject)
```

Выполняет присваивание SurrogateObject из InSurrogateObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–16

```
16 Записывает в SurrogateObject значение InSurrogateObject
```

<a id="sym-1140776"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::IsValid

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 17 · function

```
bool FLevelEditorDragDropWorldSurrogateReferencingObject::IsValid() const
```

AST · строки 17–17

```
17 Возвращает GetValue() != nullptr
```

<a id="sym-1140777"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::GetValue

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 18 · function

```
const UObject * FLevelEditorDragDropWorldSurrogateReferencingObject::GetValue() const
```

AST · строки 18–18

```
18 Возвращает SurrogateObject
```

<a id="sym-1140778"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::OnPreDropObjects

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 19 · function

```
bool FLevelEditorDragDropWorldSurrogateReferencingObject::OnPreDropObjects(UWorld * World,const TArray<UObject * > & DroppedObjects)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1140779"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::OnPostDropObjects

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 20 · function

```
bool FLevelEditorDragDropWorldSurrogateReferencingObject::OnPostDropObjects(UWorld * World,const TArray<UObject * > & DroppedObjects)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1140780"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::AddReferencedObjects

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 23 · function

```
void FLevelEditorDragDropWorldSurrogateReferencingObject::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SurrogateObject. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Collector.AddReferencedObject(SurrogateObject)
```

<a id="sym-1140781"></a>

## FLevelEditorDragDropWorldSurrogateReferencingObject::GetReferencerName

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 24 · function

```
FString FLevelEditorDragDropWorldSurrogateReferencingObject::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLevelEditorDragDropWorldSurrogateReferencingObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("FLevelEditorDragDropWorldSurrogateReferencingObject")
```

<a id="sym-1140782"></a>

## ULevelEditorDragDropHandler::ULevelEditorDragDropHandler

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 38 · prototype

```
ULevelEditorDragDropHandler::ULevelEditorDragDropHandler()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130349)

<a id="sym-1140783"></a>

## ULevelEditorDragDropHandler::PreviewDropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 40 · prototype

```
bool ULevelEditorDragDropHandler::PreviewDropObjectsAtCoordinates(int32 MouseX,int32 MouseY,UWorld * World,FViewport * Viewport,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130352)

<a id="sym-1140784"></a>

## ULevelEditorDragDropHandler::PreDropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 41 · prototype

```
bool ULevelEditorDragDropHandler::PreDropObjectsAtCoordinates(int32 MouseX,int32 MouseY,UWorld * World,FViewport * Viewport,const TArray<UObject * > & DroppedObjects,TArray<AActor * > & OutNewActors)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130353)

<a id="sym-1140785"></a>

## ULevelEditorDragDropHandler::PostDropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 42 · prototype

```
bool ULevelEditorDragDropHandler::PostDropObjectsAtCoordinates(int32 MouseX,int32 MouseY,UWorld * World,FViewport * Viewport,const TArray<UObject * > & DroppedObjects)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130355)

<a id="sym-1140786"></a>

## ULevelEditorDragDropHandler::GetCanDrop

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 44 · function

```
bool ULevelEditorDragDropHandler::GetCanDrop() const
```

AST · строки 44–44

```
44 Возвращает bCanDrop
```

<a id="sym-1140787"></a>

## ULevelEditorDragDropHandler::GetPreviewDropHintText

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 45 · function

```
FText ULevelEditorDragDropHandler::GetPreviewDropHintText() const
```

AST · строки 45–45

```
45 Возвращает HintText
```

<a id="sym-1140788"></a>

## ULevelEditorDragDropHandler::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 47 · prototype

```
ULevelEditorDragDropHandler::DECLARE_DELEGATE_RetVal_TwoParams(TUniquePtr<FLevelEditorDragDropWorldSurrogateReferencingObject>,FOnLevelEditorDragDropWorldSurrogateReferencingObject,UWorld *,const FSoftObjectPath &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (TUniquePtr<FLevelEditorDragDropWorldSurrogateReferencingObject>,FOnLevelEditorDragDropWorldSurrogateReferencingObject,UWorld *,const FSoftObjectPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1140789"></a>

## ULevelEditorDragDropHandler::OnLevelEditorDragDropWorldSurrogateReferencingObject

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 48 · function

```
FOnLevelEditorDragDropWorldSurrogateReferencingObject & ULevelEditorDragDropHandler::OnLevelEditorDragDropWorldSurrogateReferencingObject()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnLevelEditorDragDropWorldSurrogateReferencingObjectDelegate
```

<a id="sym-1140790"></a>

## ULevelEditorDragDropHandler::PassesFilter

Source/Editor/UnrealEd/Public/LevelEditorDragDropHandler.h, строка 51 · prototype

```
bool ULevelEditorDragDropHandler::PassesFilter(UWorld * World,const FAssetData & AssetData,TUniquePtr<FLevelEditorDragDropWorldSurrogateReferencingObject> * OutWorldSurrogateReferencingObject=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130350)

<a id="sym-1140791"></a>

## FViewportHoverTarget::FViewportHoverTarget

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 46 · function

```
FViewportHoverTarget::FViewportHoverTarget(AActor * InActor)
```

AST · строки 46–51

```
47 Инициализирует — : HoveredActor( InActor ), HoveredModel( nullptr ), ModelSurfaceIndex( INDEX_NONE )
50 Пустое тело функции.
```

<a id="sym-1140792"></a>

## FViewportHoverTarget::FViewportHoverTarget

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 54 · function

```
FViewportHoverTarget::FViewportHoverTarget(UModel * InModel,int32 InSurfaceIndex)
```

AST · строки 54–59

```
55 Инициализирует — : HoveredActor( nullptr ), HoveredModel( InModel ), ModelSurfaceIndex( InSurfaceIndex )
58 Пустое тело функции.
```

<a id="sym-1140793"></a>

## FViewportHoverTarget::operator ==

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 62 · function

```
bool FViewportHoverTarget::operator ==(const FViewportHoverTarget & RHS) const
```

AST · строки 62–67

```
64 Возвращает RHS.HoveredActor == HoveredActor && RHS.HoveredModel == HoveredModel && RHS.ModelSurfaceIndex == ModelSurfaceIndex
```

<a id="sym-1140794"></a>

## GetTypeHash

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 69 · function

```
uint32 GetTypeHash(const FViewportHoverTarget & Key)
```

AST · строки 69–72

```
71 Возвращает Key.HoveredActor ? GetTypeHash(Key.HoveredActor) : GetTypeHash(Key.HoveredModel)+Key.ModelSurfaceIndex
```

<a id="sym-1140795"></a>

## FTrackingTransaction::FTrackingTransaction

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 88 · prototype

```
FTrackingTransaction::FTrackingTransaction()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130413)

<a id="sym-1140796"></a>

## FTrackingTransaction::~FTrackingTransaction

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 89 · prototype

```
FTrackingTransaction::~FTrackingTransaction()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130414)

<a id="sym-1140797"></a>

## FTrackingTransaction::Begin

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 94 · prototype

```
void FTrackingTransaction::Begin(const FText & Description,AActor * AdditionalActor=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130415)

Комментарий исходника

```
Initiates a transaction.
```

<a id="sym-1140798"></a>

## FTrackingTransaction::End

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 96 · prototype

```
void FTrackingTransaction::End()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130418)

<a id="sym-1140799"></a>

## FTrackingTransaction::Cancel

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 98 · prototype

```
void FTrackingTransaction::Cancel()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130419)

<a id="sym-1140800"></a>

## FTrackingTransaction::BeginPending

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 101 · prototype

```
void FTrackingTransaction::BeginPending(const FText & Description)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130420)

Комментарий исходника

```
Begin a pending transaction, which won't become a real transaction until PromotePendingToActive is called
```

<a id="sym-1140801"></a>

## FTrackingTransaction::PromotePendingToActive

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 104 · prototype

```
void FTrackingTransaction::PromotePendingToActive()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130421)

Комментарий исходника

```
Promote a pending transaction (if any) to an active transaction
```

<a id="sym-1140802"></a>

## FTrackingTransaction::IsActive

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 106 · function

```
bool FTrackingTransaction::IsActive() const
```

Результат определяет оператор == для левого операнда TrackingTransactionState и правого операнда ETransactionState::Active.

AST · строки 106–106

```
106 Возвращает TrackingTransactionState == ETransactionState::Active
```

<a id="sym-1140803"></a>

## FTrackingTransaction::IsPending

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 108 · function

```
bool FTrackingTransaction::IsPending() const
```

Результат определяет оператор == для левого операнда TrackingTransactionState и правого операнда ETransactionState::Pending.

AST · строки 108–108

```
108 Возвращает TrackingTransactionState == ETransactionState::Pending
```

<a id="sym-1140804"></a>

## FTrackingTransaction::GetSelectionSet

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 114 · prototype

```
const UTypedElementSelectionSet * FTrackingTransaction::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130422)

<a id="sym-1140805"></a>

## FTrackingTransaction::GetMutableSelectionSet

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 115 · prototype

```
UTypedElementSelectionSet * FTrackingTransaction::GetMutableSelectionSet() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130423)

<a id="sym-1140806"></a>

## FTrackingTransaction::OnEditorSelectionChanged

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 118 · prototype

```
void FTrackingTransaction::OnEditorSelectionChanged(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130424)

Комментарий исходника

```
Editor selection changed delegate handler
```

<a id="sym-1140807"></a>

## FLevelViewportActorLock::FLevelViewportActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 141 · function

```
FLevelViewportActorLock::FLevelViewportActorLock()
```

AST · строки 141–142

```
142 Инициализирует — : LockedActor(nullptr)
142 Пустое тело функции.
```

<a id="sym-1140808"></a>

## FLevelViewportActorLock::FLevelViewportActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 145 · function

```
FLevelViewportActorLock::FLevelViewportActorLock(AActor * InActor)
```

AST · строки 145–146

```
146 Инициализирует — : LockedActor(InActor)
146 Пустое тело функции.
```

<a id="sym-1140809"></a>

## FLevelViewportActorLock::FLevelViewportActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 149 · function

```
FLevelViewportActorLock::FLevelViewportActorLock(AActor * InActor,TOptional<EAspectRatioAxisConstraint> InAspectRatioAxisConstraint)
```

AST · строки 149–150

```
150 Инициализирует — : LockedActor(InActor), AspectRatioAxisConstraint(InAspectRatioAxisConstraint)
150 Пустое тело функции.
```

<a id="sym-1140810"></a>

## FLevelViewportActorLock::HasValidLockedActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 153 · function

```
bool FLevelViewportActorLock::HasValidLockedActor() const
```

Возвращает результат LockedActor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает LockedActor.IsValid()
```

<a id="sym-1140811"></a>

## FLevelViewportActorLock::GetLockedActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 156 · function

```
AActor * FLevelViewportActorLock::GetLockedActor() const
```

Возвращает результат LockedActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает LockedActor.Get()
```

<a id="sym-1140812"></a>

## FLevelEditorViewportClient::GetDropPreviewActors

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 175 · function

```
const TArray<TWeakObjectPtr<AActor>> & FLevelEditorViewportClient::GetDropPreviewActors()
```

Границы Ctags · строки 175–178

```
177 Возвращает DropPreviewActors
```

<a id="sym-1140813"></a>

## FLevelEditorViewportClient::GetDropPreviewElements

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 181 · function

```
const TSharedPtr<FTypedElementList> & FLevelEditorViewportClient::GetDropPreviewElements() const
```

Границы Ctags · строки 181–184

```
183 Возвращает DropPreviewElements
```

<a id="sym-1140814"></a>

## FLevelEditorViewportClient::GetDropPreviewLocation

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 186 · function

```
FVector2D FLevelEditorViewportClient::GetDropPreviewLocation() const
```

Возвращает результат FVector2D с аргументами  DropPreviewMouseX, DropPreviewMouseY . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает FVector2D( DropPreviewMouseX, DropPreviewMouseY )
```

<a id="sym-1140815"></a>

## FLevelEditorViewportClient::FLevelEditorViewportClient

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 191 · prototype

```
FLevelEditorViewportClient::FLevelEditorViewportClient(const TSharedPtr<class SLevelViewport> & InLevelViewport)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130426)

Комментарий исходника

```
Constructor
```

<a id="sym-1140816"></a>

## FLevelEditorViewportClient::~FLevelEditorViewportClient

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 196 · prototype

```
FLevelEditorViewportClient::~FLevelEditorViewportClient()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130427)

Комментарий исходника

```
Destructor
```

<a id="sym-1140817"></a>

## FLevelEditorViewportClient::Draw

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 200 · prototype

```
void FLevelEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130529)

Комментарий исходника

```

FViewElementDrawer interface
```

<a id="sym-1140818"></a>

## FLevelEditorViewportClient::CalcSceneView

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 203 · prototype

```
FSceneView * FLevelEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130430)

<a id="sym-1140819"></a>

## FLevelEditorViewportClient::DrawCanvas

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 207 · prototype

```
void FLevelEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130535)

Комментарий исходника

```

FEditorViewportClient interface
```

<a id="sym-1140820"></a>

## FLevelEditorViewportClient::InputKey

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 208 · prototype

```
bool FLevelEditorViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130464)

<a id="sym-1140821"></a>

## FLevelEditorViewportClient::InputAxis

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 209 · prototype

```
bool FLevelEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130481)

<a id="sym-1140822"></a>

## FLevelEditorViewportClient::GetCursor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 210 · prototype

```
EMouseCursor::Type FLevelEditorViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130522)

<a id="sym-1140823"></a>

## FLevelEditorViewportClient::CapturedMouseMove

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 211 · prototype

```
void FLevelEditorViewportClient::CapturedMouseMove(FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130524)

<a id="sym-1140824"></a>

## FLevelEditorViewportClient::MouseMove

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 212 · prototype

```
void FLevelEditorViewportClient::MouseMove(FViewport * InViewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130523)

<a id="sym-1140825"></a>

## FLevelEditorViewportClient::Tick

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 213 · prototype

```
void FLevelEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130450)

<a id="sym-1140826"></a>

## FLevelEditorViewportClient::InputWidgetDelta

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 214 · prototype

```
bool FLevelEditorViewportClient::InputWidgetDelta(FViewport * Viewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130457)

<a id="sym-1140827"></a>

## FLevelEditorViewportClient::MakeDragTool

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 215 · prototype

```
TSharedPtr<FDragTool> FLevelEditorViewportClient::MakeDragTool(EDragTool::Type DragToolType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130460)

<a id="sym-1140828"></a>

## FLevelEditorViewportClient::IsLevelEditorClient

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 216 · function

```
bool FLevelEditorViewportClient::IsLevelEditorClient() const
```

Возвращает результат ParentLevelEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает ParentLevelEditor.IsValid()
```

<a id="sym-1140829"></a>

## FLevelEditorViewportClient::TrackingStarted

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 217 · prototype

```
void FLevelEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130467)

<a id="sym-1140830"></a>

## FLevelEditorViewportClient::TrackingStopped

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 218 · prototype

```
void FLevelEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130470)

<a id="sym-1140831"></a>

## FLevelEditorViewportClient::AbortTracking

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 219 · prototype

```
void FLevelEditorViewportClient::AbortTracking()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130472)

<a id="sym-1140832"></a>

## FLevelEditorViewportClient::GetWidgetMode

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 220 · prototype

```
UE::Widget::EWidgetMode FLevelEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130486)

<a id="sym-1140833"></a>

## FLevelEditorViewportClient::GetWidgetLocation

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 221 · prototype

```
FVector FLevelEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130487)

<a id="sym-1140834"></a>

## FLevelEditorViewportClient::GetWidgetCoordSystem

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 222 · prototype

```
FMatrix FLevelEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130488)

<a id="sym-1140835"></a>

## FLevelEditorViewportClient::SetupViewForRendering

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 223 · prototype

```
void FLevelEditorViewportClient::SetupViewForRendering(FSceneViewFamily & ViewFamily,FSceneView & View)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130534)

<a id="sym-1140836"></a>

## FLevelEditorViewportClient::GetBackgroundColor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 224 · prototype

```
FLinearColor FLevelEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130542)

<a id="sym-1140837"></a>

## FLevelEditorViewportClient::GetCameraSpeedSettings

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 225 · prototype

```
const FEditorViewportCameraSpeedSettings & FLevelEditorViewportClient::GetCameraSpeedSettings() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130543)

<a id="sym-1140838"></a>

## FLevelEditorViewportClient::SetCameraSpeedSettings

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 226 · prototype

```
void FLevelEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130544)

<a id="sym-1140839"></a>

## FLevelEditorViewportClient::ReceivedFocus

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 227 · prototype

```
void FLevelEditorViewportClient::ReceivedFocus(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130445)

<a id="sym-1140840"></a>

## FLevelEditorViewportClient::LostFocus

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 228 · prototype

```
void FLevelEditorViewportClient::LostFocus(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130447)

<a id="sym-1140841"></a>

## FLevelEditorViewportClient::ProcessClick

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 229 · prototype

```
void FLevelEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130448)

<a id="sym-1140842"></a>

## FLevelEditorViewportClient::SummonContextMenu

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 230 · prototype

```
void FLevelEditorViewportClient::SummonContextMenu(const FTypedElementHandle & HitProxyElement=FTypedElementHandle ())
```

[Разбор связанной реализации](symbols-1131.md#sym-1130449)

<a id="sym-1140843"></a>

## FLevelEditorViewportClient::GetWorld

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 231 · prototype

```
UWorld * FLevelEditorViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130563)

<a id="sym-1140844"></a>

## FLevelEditorViewportClient::BeginCameraMovement

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 232 · prototype

```
void FLevelEditorViewportClient::BeginCameraMovement(bool bHasMovement)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130437)

<a id="sym-1140845"></a>

## FLevelEditorViewportClient::EndCameraMovement

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 233 · prototype

```
void FLevelEditorViewportClient::EndCameraMovement()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130439)

<a id="sym-1140846"></a>

## FLevelEditorViewportClient::SetVREditView

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 234 · prototype

```
void FLevelEditorViewportClient::SetVREditView(bool bGameViewEnable)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130485)

<a id="sym-1140847"></a>

## FLevelEditorViewportClient::GetPivotForOrbit

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 235 · prototype

```
bool FLevelEditorViewportClient::GetPivotForOrbit(FVector & Pivot) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130567)

<a id="sym-1140848"></a>

## FLevelEditorViewportClient::ShouldScaleCameraSpeedByDistance

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 236 · prototype

```
bool FLevelEditorViewportClient::ShouldScaleCameraSpeedByDistance() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130459)

<a id="sym-1140849"></a>

## FLevelEditorViewportClient::OverrideHighResScreenshotCaptureRegion

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 238 · prototype

```
bool FLevelEditorViewportClient::OverrideHighResScreenshotCaptureRegion(FIntRect & OutCaptureRegion)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130545)

<a id="sym-1140850"></a>

## FLevelEditorViewportClient::BeginTransform

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 240 · prototype

```
bool FLevelEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130546)

<a id="sym-1140851"></a>

## FLevelEditorViewportClient::EndTransform

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 241 · prototype

```
bool FLevelEditorViewportClient::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130548)

<a id="sym-1140852"></a>

## FLevelEditorViewportClient::OnTransformCanceled

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 242 · prototype

```
bool FLevelEditorViewportClient::OnTransformCanceled(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130551)

<a id="sym-1140853"></a>

## FLevelEditorViewportClient::SetIsCameraCut

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 246 · function

```
void FLevelEditorViewportClient::SetIsCameraCut()
```

AST · строки 246–250

```
248 Записывает в bEditorCameraCut значение true
249 Записывает в bWasEditorCameraCut значение false
```

<a id="sym-1140854"></a>

## FLevelEditorViewportClient::GetIsCameraCut

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 251 · function

```
bool FLevelEditorViewportClient::GetIsCameraCut() const
```

AST · строки 251–254

```
253 Возвращает bEditorCameraCut
```

<a id="sym-1140855"></a>

## FLevelEditorViewportClient::InitializeVisibilityFlags

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 259 · prototype

```
void FLevelEditorViewportClient::InitializeVisibilityFlags()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130428)

Комментарий исходника

```
Initialize visibility flags
```

<a id="sym-1140856"></a>

## FLevelEditorViewportClient::InitializeViewportInteraction

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 264 · prototype

```
void FLevelEditorViewportClient::InitializeViewportInteraction()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130429)

Комментарий исходника

```
Initialize viewport interaction
```

<a id="sym-1140857"></a>

## FLevelEditorViewportClient::ResetCamera

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 269 · prototype

```
void FLevelEditorViewportClient::ResetCamera()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130441)

Комментарий исходника

```
Reset the camera position and rotation.  Used when creating a new level.
```

<a id="sym-1140858"></a>

## FLevelEditorViewportClient::ResetViewForNewMap

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 274 · prototype

```
void FLevelEditorViewportClient::ResetViewForNewMap()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130442)

Комментарий исходника

```
Reset the view for a new map
```

<a id="sym-1140859"></a>

## FLevelEditorViewportClient::PrepareCameraForPIE

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 279 · prototype

```
void FLevelEditorViewportClient::PrepareCameraForPIE()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130443)

Комментарий исходника

```
Stores camera settings that may be adversely affected by PIE, so that they may be restored later
```

<a id="sym-1140860"></a>

## FLevelEditorViewportClient::RestoreCameraFromPIE

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 284 · prototype

```
void FLevelEditorViewportClient::RestoreCameraFromPIE()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130444)

Комментарий исходника

```
Restores camera settings that may be adversely affected by PIE
```

<a id="sym-1140861"></a>

## FLevelEditorViewportClient::UpdateAudioListener

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 292 · prototype

```
void FLevelEditorViewportClient::UpdateAudioListener(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130531)

Комментарий исходника

```
Updates the audio listener for this viewport 

@param View	The scene view to use when calculate the listener position
```

<a id="sym-1140862"></a>

## FLevelEditorViewportClient::UpdateAudioListener

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 297 · prototype

```
void FLevelEditorViewportClient::UpdateAudioListener()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130532)

Комментарий исходника

```
Updates the audio listener for this viewport.
```

<a id="sym-1140863"></a>

## FLevelEditorViewportClient::ShouldUseMoveCanvasMovement

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 300 · prototype

```
bool FLevelEditorViewportClient::ShouldUseMoveCanvasMovement(void)
```

Комментарий исходника

```
Determines if the new MoveCanvas movement should be used
```

<a id="sym-1140864"></a>

## FLevelEditorViewportClient::IsVolumeVisibleInViewport

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 307 · prototype

```
bool FLevelEditorViewportClient::IsVolumeVisibleInViewport(const AActor & VolumeActor) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130483)

Комментарий исходника

```
Returns true if the passed in volume is visible in the viewport (due to volume actor visibility flags)

@param VolumeActor	The volume to check
```

<a id="sym-1140865"></a>

## FLevelEditorViewportClient::UpdateViewForLockedActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 312 · prototype

```
void FLevelEditorViewportClient::UpdateViewForLockedActor(float DeltaTime=0.f)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130451)

Комментарий исходника

```
Updates or resets view properties such as aspect ratio, FOV, location etc to match that of any actor we are locked to
```

<a id="sym-1140866"></a>

## FLevelEditorViewportClient::GetHorizAxis

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 317 · prototype

```
EAxisList::Type FLevelEditorViewportClient::GetHorizAxis() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130477)

Комментарий исходника

```
Returns the horizontal axis for this viewport.
```

<a id="sym-1140867"></a>

## FLevelEditorViewportClient::GetVertAxis

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 322 · prototype

```
EAxisList::Type FLevelEditorViewportClient::GetVertAxis() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130478)

Комментарий исходника

```
Returns the vertical axis for this viewport.
```

<a id="sym-1140868"></a>

## FLevelEditorViewportClient::NudgeSelectedObjects

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 324 · prototype

```
void FLevelEditorViewportClient::NudgeSelectedObjects(const struct FInputEventState & InputState)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130476)

<a id="sym-1140869"></a>

## FLevelEditorViewportClient::MoveCameraToLockedActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 330 · prototype

```
void FLevelEditorViewportClient::MoveCameraToLockedActor(const bool bInvalidateHitProxies=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130498)

Комментарий исходника

```
Moves the viewport camera according to the locked actors location and rotation
@param bInvalidateHitProxies Whether to invalidate hit proxies when refreshing the viewport. Set to false during mouse-look to avoid unnecessary rebuilds.
```

<a id="sym-1140870"></a>

## FLevelEditorViewportClient::IsActorLocked

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 335 · prototype

```
bool FLevelEditorViewportClient::IsActorLocked(const TWeakObjectPtr<const AActor> InActor) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130506)

Комментарий исходника

```
Check to see if this actor is locked by the viewport
```

<a id="sym-1140871"></a>

## FLevelEditorViewportClient::IsAnyActorLocked

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 340 · prototype

```
bool FLevelEditorViewportClient::IsAnyActorLocked() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130507)

Комментарий исходника

```
Check to see if any actor is locked by the viewport
```

<a id="sym-1140872"></a>

## FLevelEditorViewportClient::ApplyDeltaToActors

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 342 · prototype

```
void FLevelEditorViewportClient::ApplyDeltaToActors(const FVector & InDrag,const FRotator & InRot,const FVector & InScale)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130510)

<a id="sym-1140873"></a>

## FLevelEditorViewportClient::ApplyDeltaToActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 343 · prototype

```
void FLevelEditorViewportClient::ApplyDeltaToActor(AActor * InActor,const FVector & InDeltaDrag,const FRotator & InDeltaRot,const FVector & InDeltaScale)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130511)

<a id="sym-1140874"></a>

## FLevelEditorViewportClient::ApplyDeltaToComponent

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 344 · prototype

```
void FLevelEditorViewportClient::ApplyDeltaToComponent(USceneComponent * InComponent,const FVector & InDeltaDrag,const FRotator & InDeltaRot,const FVector & InDeltaScale)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130512)

<a id="sym-1140875"></a>

## FLevelEditorViewportClient::ApplyDeltaToSelectedElements

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 346 · prototype

```
void FLevelEditorViewportClient::ApplyDeltaToSelectedElements(const FTransform & InDeltaTransform)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130513)

<a id="sym-1140876"></a>

## FLevelEditorViewportClient::ApplyDeltaToElement

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 347 · prototype

```
void FLevelEditorViewportClient::ApplyDeltaToElement(const FTypedElementHandle & InElementHandle,const FTransform & InDeltaTransform)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130515)

<a id="sym-1140877"></a>

## FLevelEditorViewportClient::MirrorSelectedActors

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 349 · prototype

```
void FLevelEditorViewportClient::MirrorSelectedActors(const FVector & InMirrorScale)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130516)

<a id="sym-1140878"></a>

## FLevelEditorViewportClient::MirrorSelectedElements

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 350 · prototype

```
void FLevelEditorViewportClient::MirrorSelectedElements(const FVector & InMirrorScale)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130518)

<a id="sym-1140879"></a>

## FLevelEditorViewportClient::GetFocusBounds

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 352 · prototype

```
bool FLevelEditorViewportClient::GetFocusBounds(FTypedElementListConstRef InElements,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130520)

<a id="sym-1140880"></a>

## FLevelEditorViewportClient::GetElementsToManipulate

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 357 · prototype

```
FTypedElementListConstRef FLevelEditorViewportClient::GetElementsToManipulate(const bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130491)

Комментарий исходника

```
Get the elements (from the current selection set) that this viewport can manipulate (eg, via the transform gizmo).
```

<a id="sym-1140881"></a>

## FLevelEditorViewportClient::SetIsSimulateInEditorViewport

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 359 · prototype

```
void FLevelEditorViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130566)

<a id="sym-1140882"></a>

## FLevelEditorViewportClient::DrawTextureStreamingBounds

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 364 · prototype

```
void FLevelEditorViewportClient::DrawTextureStreamingBounds(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130536)

Комментарий исходника

```
Draw the texture streaming bounds.
```

<a id="sym-1140883"></a>

## FLevelEditorViewportClient::AddReferencedObjects

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 367 · prototype

```
void FLevelEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130537)

Комментарий исходника

```
GC references.
```

<a id="sym-1140884"></a>

## FLevelEditorViewportClient::CopyLayoutFromViewport

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 374 · prototype

```
void FLevelEditorViewportClient::CopyLayoutFromViewport(const FLevelEditorViewportClient & InViewport)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130538)

Комментарий исходника

```
Copies layout and camera settings from the specified viewport

@param InViewport The viewport to copy settings from
```

<a id="sym-1140885"></a>

## FLevelEditorViewportClient::GetSpriteCategoryVisibility

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 383 · prototype

```
bool FLevelEditorViewportClient::GetSpriteCategoryVisibility(const FName & InSpriteCategory) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130558)

Комментарий исходника

```
Returns whether the provided unlocalized sprite category is visible in the viewport or not

@param	InSpriteCategory	Sprite category to get the index of

@return	true if the specified category is visible in the viewport; false if it is not
```

<a id="sym-1140886"></a>

## FLevelEditorViewportClient::GetSpriteCategoryVisibility

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 392 · prototype

```
bool FLevelEditorViewportClient::GetSpriteCategoryVisibility(int32 Index) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130559)

Комментарий исходника

```
Returns whether the sprite category specified by the provided index is visible in the viewport or not

@param	Index	Index of the sprite category to check

@return	true if the category specified by the index is visible in the viewport; false if it is not
```

<a id="sym-1140887"></a>

## FLevelEditorViewportClient::SetSpriteCategoryVisibility

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 400 · prototype

```
void FLevelEditorViewportClient::SetSpriteCategoryVisibility(const FName & InSpriteCategory,bool bVisible)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130560)

Комментарий исходника

```
Sets the visibility of the provided unlocalized category to the provided value

@param	InSpriteCategory	Sprite category to get the index of
@param	bVisible			true if the category should be made visible, false if it should be hidden
```

<a id="sym-1140888"></a>

## FLevelEditorViewportClient::SetSpriteCategoryVisibility

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 408 · prototype

```
void FLevelEditorViewportClient::SetSpriteCategoryVisibility(int32 Index,bool bVisible)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130561)

Комментарий исходника

```
Sets the visibility of the category specified by the provided index to the provided value

@param	Index		Index of the sprite category to set the visibility of
@param	bVisible	true if the category should be made visible, false if it should be hidden
```

<a id="sym-1140889"></a>

## FLevelEditorViewportClient::SetAllSpriteCategoryVisibility

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 415 · prototype

```
void FLevelEditorViewportClient::SetAllSpriteCategoryVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130562)

Комментарий исходника

```
Sets the visibility of all sprite categories to the provided value

@param	bVisible	true if all the categories should be made visible, false if they should be hidden
```

<a id="sym-1140890"></a>

## FLevelEditorViewportClient::SetReferenceToWorldContext

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 417 · prototype

```
void FLevelEditorViewportClient::SetReferenceToWorldContext(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130564)

<a id="sym-1140891"></a>

## FLevelEditorViewportClient::RemoveReferenceToWorldContext

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 419 · prototype

```
void FLevelEditorViewportClient::RemoveReferenceToWorldContext(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130565)

<a id="sym-1140892"></a>

## FLevelEditorViewportClient::HasDropPreviewActors

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 423 · prototype

```
bool FLevelEditorViewportClient::HasDropPreviewActors() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130389)

Комментарий исходника

```
Returns true if a placement dragging actor exists
```

<a id="sym-1140893"></a>

## FLevelEditorViewportClient::UpdateDropPreviewActors

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 436 · prototype

```
bool FLevelEditorViewportClient::UpdateDropPreviewActors(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,bool & out_bDroppedObjectsVisible,class UActorFactory * FactoryToUse=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130392)

Комментарий исходника

```
If dragging an actor for placement, this function updates its position.

@param MouseX						The position of the mouse's X coordinate
@param MouseY						The position of the mouse's Y coordinate
@param DroppedObjects				The Objects that were used to create preview objects
@param out_bDroppedObjectsVisible	Output, returns if preview objects are visible or not

Returns true if preview actors were updated
```

<a id="sym-1140894"></a>

## FLevelEditorViewportClient::DestroyDropPreviewActors

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 442 · prototype

```
void FLevelEditorViewportClient::DestroyDropPreviewActors()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130393)

Комментарий исходника

```
If dragging an actor for placement, this function destroys the actor.
```

<a id="sym-1140895"></a>

## FLevelEditorViewportClient::HasDropPreviewElements

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 444 · prototype

```
bool FLevelEditorViewportClient::HasDropPreviewElements() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130394)

<a id="sym-1140896"></a>

## FLevelEditorViewportClient::UpdateDropPreviewElements

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 445 · prototype

```
bool FLevelEditorViewportClient::UpdateDropPreviewElements(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,bool & out_bDroppedObjectsVisible,TScriptInterface<IAssetFactoryInterface> Factory=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130395)

<a id="sym-1140897"></a>

## FLevelEditorViewportClient::DestroyDropPreviewElements

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 448 · prototype

```
void FLevelEditorViewportClient::DestroyDropPreviewElements()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130400)

<a id="sym-1140898"></a>

## FLevelEditorViewportClient::CanDropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 457 · prototype

```
FDropQuery FLevelEditorViewportClient::CanDropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const FAssetData & AssetInfo)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130403)

Комментарий исходника

```
Checks the viewport to see if the given object can be dropped using the given mouse coordinates local to this viewport

@param MouseX			The position of the mouse's X coordinate
@param MouseY			The position of the mouse's Y coordinate
@param AssetInfo			Asset in question to be dropped
```

<a id="sym-1140899"></a>

## FLevelEditorViewportClient::DropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 468 · prototype

```
bool FLevelEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<FTypedElementHandle> & OutNewItems,const FDropObjectOptions & Options=FDropObjectOptions ())
```

[Разбор связанной реализации](symbols-1131.md#sym-1130404)

Комментарий исходника

```
Attempts to intelligently drop the given objects in the viewport, using the given mouse coordinates local to this viewport

@param MouseX			The position of the mouse's X coordinate
@param MouseY			The position of the mouse's Y coordinate
@param DroppedObjects	The asset objects to be placed into the editor via this viewport
@param OutNewItems		The new items that were created
@param Options			Additional options
```

<a id="sym-1140900"></a>

## FLevelEditorViewportClient::DropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 472 · prototype

```
bool FLevelEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<AActor * > & OutNewActors,bool bOnlyDropOnTarget=false,bool bCreateDropPreview=false,bool bSelectActors=true,UActorFactory * FactoryToUse=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130410)

Комментарий исходника

```
~ TODO: UE_DEPRECATED(5.4, "Use the overload that uses FDropObjectOptions instead.")
```

<a id="sym-1140901"></a>

## FLevelEditorViewportClient::ConditionalSetWorld

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 480 · prototype

```
UWorld * FLevelEditorViewportClient::ConditionalSetWorld()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130539)

Комментарий исходника

```
Sets GWorld to the appropriate world for this client

@return the previous GWorld
```

<a id="sym-1140902"></a>

## FLevelEditorViewportClient::ConditionalRestoreWorld

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 487 · prototype

```
void FLevelEditorViewportClient::ConditionalRestoreWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130540)

Комментарий исходника

```
Restores GWorld to InWorld

@param InWorld	The world to restore
```

<a id="sym-1140903"></a>

## FLevelEditorViewportClient::CanApplyMaterialToHitProxy

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 492 · prototype

```
bool FLevelEditorViewportClient::CanApplyMaterialToHitProxy(const HHitProxy * HitProxy) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130412)

Комментарий исходника

```
Called to check if a material can be applied to an object, given the hit proxy
```

<a id="sym-1140904"></a>

## FLevelEditorViewportClient::AddHoverEffect

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 499 · prototype

```
void FLevelEditorViewportClient::AddHoverEffect(const struct FViewportHoverTarget & InHoverTarget)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130552)

Комментарий исходника

```
Static: Adds a hover effect to the specified object

@param	InHoverTarget	The hoverable object to add the effect to
```

<a id="sym-1140905"></a>

## FLevelEditorViewportClient::RemoveHoverEffect

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 506 · prototype

```
void FLevelEditorViewportClient::RemoveHoverEffect(const struct FViewportHoverTarget & InHoverTarget)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130553)

Комментарий исходника

```
Static: Removes a hover effect to the specified object

@param	InHoverTarget	The hoverable object to remove the effect from
```

<a id="sym-1140906"></a>

## FLevelEditorViewportClient::ClearHoverFromObjects

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 511 · prototype

```
void FLevelEditorViewportClient::ClearHoverFromObjects()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130554)

Комментарий исходника

```
Static: Clears viewport hover effects from any objects that currently have that
```

<a id="sym-1140907"></a>

## FLevelEditorViewportClient::SetCurrentViewport

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 514 · prototype

```
void FLevelEditorViewportClient::SetCurrentViewport()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130462)

Комментарий исходника

```
Set the global ptr to the current viewport
```

<a id="sym-1140908"></a>

## FLevelEditorViewportClient::SetLastKeyViewport

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 517 · prototype

```
void FLevelEditorViewportClient::SetLastKeyViewport()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130463)

Комментарий исходника

```
Set the global ptr to the last viewport to receive a key press
```

<a id="sym-1140909"></a>

## FLevelEditorViewportClient::GetActiveActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 528 · function

```
TWeakObjectPtr<AActor> FLevelEditorViewportClient::GetActiveActorLock() const
```

AST · строки 528–535

```
530 Если (ActorLocks.CinematicActorLock.HasValidLockedActor())
532   Возвращает TWeakObjectPtr<AActor>()
534 Возвращает ActorLocks.ActorLock.LockedActor
```

<a id="sym-1140910"></a>

## FLevelEditorViewportClient::FindViewComponentForActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 541 · prototype

```
UActorComponent * FLevelEditorViewportClient::FindViewComponentForActor(AActor const * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130499)

Комментарий исходника

```
Find a view component to use for the specified actor. Prioritizes selected 
components first, followed by camera components (then falls through to the first component that implements GetEditorPreviewInfo)
```

<a id="sym-1140911"></a>

## FLevelEditorViewportClient::GetCameraComponentForView

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 550 · function

```
UCameraComponent * FLevelEditorViewportClient::GetCameraComponentForView() const
```

AST · строки 550–554

```
552 Объявляет — const FLevelViewportActorLock& ActorLock = ActorLocks.GetLock(bLockedCameraView);
553 Возвращает Cast<UCameraComponent>(FindViewComponentForActor(ActorLock.GetLockedActor()))
```

<a id="sym-1140912"></a>

## FLevelEditorViewportClient::GetActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 559 · function

```
const FLevelViewportActorLock & FLevelEditorViewportClient::GetActorLock() const
```

Границы Ctags · строки 559–562

```
561 Возвращает ActorLocks.ActorLock
```

<a id="sym-1140913"></a>

## FLevelEditorViewportClient::GetActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 567 · function

```
FLevelViewportActorLock & FLevelEditorViewportClient::GetActorLock()
```

Границы Ctags · строки 567–570

```
569 Возвращает ActorLocks.ActorLock
```

<a id="sym-1140914"></a>

## FLevelEditorViewportClient::SetActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 575 · prototype

```
void FLevelEditorViewportClient::SetActorLock(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130502)

Комментарий исходника

```
Set the actor lock. This is the actor locked to the viewport via the viewport menus.
```

<a id="sym-1140915"></a>

## FLevelEditorViewportClient::SetActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 580 · prototype

```
void FLevelEditorViewportClient::SetActorLock(const FLevelViewportActorLock & InActorLock)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130503)

Комментарий исходника

```
Set the actor lock. This is the actor locked to the viewport via the viewport menus.
```

<a id="sym-1140916"></a>

## FLevelEditorViewportClient::GetCinematicActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 585 · function

```
const FLevelViewportActorLock & FLevelEditorViewportClient::GetCinematicActorLock() const
```

Границы Ctags · строки 585–588

```
587 Возвращает ActorLocks.CinematicActorLock
```

<a id="sym-1140917"></a>

## FLevelEditorViewportClient::GetCinematicActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 593 · function

```
FLevelViewportActorLock & FLevelEditorViewportClient::GetCinematicActorLock()
```

Границы Ctags · строки 593–596

```
595 Возвращает ActorLocks.CinematicActorLock
```

<a id="sym-1140918"></a>

## FLevelEditorViewportClient::SetCinematicActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 601 · prototype

```
void FLevelEditorViewportClient::SetCinematicActorLock(AActor * Actor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130504)

Комментарий исходника

```
Set the actor locked to the viewport by cinematic tools like Sequencer.
```

<a id="sym-1140919"></a>

## FLevelEditorViewportClient::SetCinematicActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 606 · prototype

```
void FLevelEditorViewportClient::SetCinematicActorLock(const FLevelViewportActorLock & InActorLock)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130505)

Комментарий исходника

```
Set the actor locked to the viewport by cinematic tools like Sequencer.
```

<a id="sym-1140920"></a>

## FLevelEditorViewportClient::GetPreviousActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 611 · function

```
const FLevelViewportActorLock & FLevelEditorViewportClient::GetPreviousActorLock() const
```

Границы Ctags · строки 611–614

```
613 Возвращает PreviousActorLocks.ActorLock
```

<a id="sym-1140921"></a>

## FLevelEditorViewportClient::GetPreviousCinematicActorLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 619 · function

```
const FLevelViewportActorLock & FLevelEditorViewportClient::GetPreviousCinematicActorLock() const
```

Границы Ctags · строки 619–622

```
621 Возвращает PreviousActorLocks.CinematicActorLock
```

<a id="sym-1140922"></a>

## FLevelEditorViewportClient::IsLockedToActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 627 · function

```
bool FLevelEditorViewportClient::IsLockedToActor(AActor * Actor) const
```

Возвращает результат ActorLocks.HasActorLocked с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает ActorLocks.HasActorLocked(Actor)
```

<a id="sym-1140923"></a>

## FLevelEditorViewportClient::IsLockedToCinematic

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 635 · function

```
bool FLevelEditorViewportClient::IsLockedToCinematic() const
```

Возвращает результат ActorLocks.CinematicActorLock.HasValidLockedActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает ActorLocks.CinematicActorLock.HasValidLockedActor()
```

<a id="sym-1140924"></a>

## FLevelEditorViewportClient::UpdateHoveredObjects

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 640 · prototype

```
void FLevelEditorViewportClient::UpdateHoveredObjects(const TSet<FViewportHoverTarget> & NewHoveredObjects)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130526)

<a id="sym-1140925"></a>

## FLevelEditorViewportClient::SetViewportTypeFromTool

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 646 · prototype

```
void FLevelEditorViewportClient::SetViewportTypeFromTool(ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130432)

Комментарий исходника

```
Calling SetViewportType from Dragtool_ViewportChange
```

<a id="sym-1140926"></a>

## FLevelEditorViewportClient::TryPlacingAssetObject

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 652 · prototype

```
TArray<FTypedElementHandle> FLevelEditorViewportClient::TryPlacingAssetObject(ULevel * InLevel,UObject * AssetObject,const UE::AssetPlacementUtil::FExtraPlaceAssetOptions & AdditionalParams,const FViewportCursorLocation * CursorInformation=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130363)

Комментарий исходника

```
Static: Attempts to place the specified asset object in the level, returning one or more 
newly-created objects by their FTypedElementHandles if successful.
```

<a id="sym-1140927"></a>

## FLevelEditorViewportClient::TryPlacingActorFromObject

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 671 · prototype

```
TArray<AActor * > FLevelEditorViewportClient::TryPlacingActorFromObject(ULevel * InLevel,UObject * ObjToUse,bool bSelectActors,EObjectFlags ObjectFlags,UActorFactory * FactoryToUse,const FName Name=NAME_None,const FViewportCursorLocation * Cursor=nullptr)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130367)

Комментарий исходника

```
Static: Attempts to place the specified object in the level, returning one or more newly-created actors if successful.
IMPORTANT: The placed actor's location must be first set using GEditor->ClickLocation and GEditor->ClickPlane.

@param	InLevel			Level in which to drop actor
@param	ObjToUse		Asset to attempt to use for an actor to place
@param	CursorLocation	Location of the cursor while dropping
@param	bSelectActors	If true, select the newly dropped actors (defaults: true)
@param	ObjectFlags		The flags to place on the actor when it is spawned
@param	FactoryToUse	The preferred actor factory to use (optional)
@param	Cursor			Optional pre-calculated cursor location

@return	true if the object was successfully used to place an actor; false otherwise
```

<a id="sym-1140928"></a>

## FLevelEditorViewportClient::IsDroppingPreviewActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 678 · function

```
bool FLevelEditorViewportClient::IsDroppingPreviewActor()
```

AST · строки 678–681

```
680 Возвращает bIsDroppingPreviewActor
```

<a id="sym-1140929"></a>

## FLevelEditorViewportClient::GetOrCreateMaterialFromTexture

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 691 · prototype

```
UObject * FLevelEditorViewportClient::GetOrCreateMaterialFromTexture(UTexture * UnrealTexture)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130372)

Комментарий исходника

```
Static: Given a texture, returns a material for that texture, creating a new asset if necessary.  This is used
for dragging and dropping assets into the scene

@param	UnrealTexture	Texture that we need a material for

@return	The material that uses this texture, or null if we couldn't find or create one
```

<a id="sym-1140930"></a>

## FLevelEditorViewportClient::UseAppTime

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 693 · function

```
bool FLevelEditorViewportClient::UseAppTime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 693–693

```
693 Возвращает false
```

<a id="sym-1140931"></a>

## FLevelEditorViewportClient::SetEditingThroughMovementWidget

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 699 · prototype

```
void FLevelEditorViewportClient::SetEditingThroughMovementWidget()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130568)

Комментарий исходника

```
Informs the renderer that the view is being interactively edited. (ex. rotation/translation gizmo).
This state is reset on tick.
```

<a id="sym-1140932"></a>

## FLevelEditorViewportClient::DuplicateSelection

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 708 · prototype

```
void FLevelEditorViewportClient::DuplicateSelection(bool bInSelectNewElements)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130569)

Комментарий исходника

```
Duplicates the current Level Editor selection. Newly created elements can be selected after creation or not.
E.g. Alt + Gizmo Drag creates a copy and then selects it, while pressing Alt while Gizmo Drag is being performed
"stamps" a duplicate of the dragged selection, without selecting it.

@param bInSelectNewElements whether the duplicates should be selected or not
```

<a id="sym-1140933"></a>

## FLevelEditorViewportClient::SetIsDroppingPreviewActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 714 · function

```
void FLevelEditorViewportClient::SetIsDroppingPreviewActor(bool bNewIsDroppingPreviewActor)
```

Выполняет присваивание bIsDroppingPreviewActor из bNewIsDroppingPreviewActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 714–717

```
716 Записывает в bIsDroppingPreviewActor значение bNewIsDroppingPreviewActor
```

<a id="sym-1140934"></a>

## FLevelEditorViewportClient::CanDropBlueprintAsset

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 726 · prototype

```
bool FLevelEditorViewportClient::CanDropBlueprintAsset(const struct FSelectedAssetInfo &)
```

Комментарий исходника

```
Checks the viewport to see if the given blueprint asset can be dropped on the viewport.
@param AssetInfo		The blueprint Asset in question to be dropped

@return true if asset can be dropped, false otherwise
```

<a id="sym-1140935"></a>

## FLevelEditorViewportClient::OnWidgetModeChanged

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 729 · prototype

```
void FLevelEditorViewportClient::OnWidgetModeChanged(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130555)

Комментарий исходника

```
Called when the widget mode changes.
```

<a id="sym-1140936"></a>

## FLevelEditorViewportClient::OnEditorCleanse

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 732 · prototype

```
void FLevelEditorViewportClient::OnEditorCleanse()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130556)

Комментарий исходника

```
Called when editor cleanse event is triggered
```

<a id="sym-1140937"></a>

## FLevelEditorViewportClient::OnPreBeginPIE

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 735 · prototype

```
void FLevelEditorViewportClient::OnPreBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130557)

Комментарий исходника

```
Called before the editor tries to begin PIE
```

<a id="sym-1140938"></a>

## FLevelEditorViewportClient::HandleViewportSettingChanged

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 738 · prototype

```
void FLevelEditorViewportClient::HandleViewportSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130473)

Комментарий исходника

```
Callback for when an editor user setting has changed
```

<a id="sym-1140939"></a>

## FLevelEditorViewportClient::OnMapChanged

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 741 · prototype

```
void FLevelEditorViewportClient::OnMapChanged(UWorld * InWorld,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130474)

Комментарий исходника

```
Callback for when a map is created or destroyed
```

<a id="sym-1140940"></a>

## FLevelEditorViewportClient::OnActorMoved

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 744 · prototype

```
void FLevelEditorViewportClient::OnActorMoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130475)

Комментарий исходника

```
Delegate handler for ActorMoved events
```

<a id="sym-1140941"></a>

## FLevelEditorViewportClient::UpdateLinkedOrthoViewports

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 748 · prototype

```
void FLevelEditorViewportClient::UpdateLinkedOrthoViewports(bool bInvalidate=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130541)

Комментарий исходника

```
FEditorViewportClient Interface
```

<a id="sym-1140942"></a>

## FLevelEditorViewportClient::GetViewportType

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 749 · prototype

```
ELevelViewportType FLevelEditorViewportClient::GetViewportType() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130431)

<a id="sym-1140943"></a>

## FLevelEditorViewportClient::SetViewportType

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 750 · prototype

```
void FLevelEditorViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130433)

<a id="sym-1140944"></a>

## FLevelEditorViewportClient::RotateViewportType

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 751 · prototype

```
void FLevelEditorViewportClient::RotateViewportType()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130434)

<a id="sym-1140945"></a>

## FLevelEditorViewportClient::OverridePostProcessSettings

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 752 · prototype

```
void FLevelEditorViewportClient::OverridePostProcessSettings(FSceneView & View)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130435)

<a id="sym-1140946"></a>

## FLevelEditorViewportClient::ShouldLockPitch

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 753 · prototype

```
bool FLevelEditorViewportClient::ShouldLockPitch() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130436)

<a id="sym-1140947"></a>

## FLevelEditorViewportClient::CheckHoveredHitProxy

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 754 · prototype

```
void FLevelEditorViewportClient::CheckHoveredHitProxy(HHitProxy * HoveredHitProxy)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130525)

<a id="sym-1140948"></a>

## FLevelEditorViewportClient::PerspectiveCameraMoved

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 758 · prototype

```
void FLevelEditorViewportClient::PerspectiveCameraMoved()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130440)

<a id="sym-1140949"></a>

## FLevelEditorViewportClient::GetActiveSafeFrame

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 759 · prototype

```
bool FLevelEditorViewportClient::GetActiveSafeFrame(float & OutAspectRatio) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130527)

<a id="sym-1140950"></a>

## FLevelEditorViewportClient::RedrawAllViewportsIntoThisScene

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 760 · prototype

```
void FLevelEditorViewportClient::RedrawAllViewportsIntoThisScene()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130484)

<a id="sym-1140951"></a>

## FLevelEditorViewportClient::GetPreDragActorTransform

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 765 · prototype

```
FTransform FLevelEditorViewportClient::GetPreDragActorTransform(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130521)

Комментарий исходника

```
Currently used by a couple friended classes
TODO: Should probably either rewrite those to not use it, or make some element-based version public
```

<a id="sym-1140952"></a>

## FLevelEditorViewportClient::UpdateLockedActorViewports

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 773 · prototype

```
void FLevelEditorViewportClient::UpdateLockedActorViewports(const AActor * InActor,const bool bCheckRealtime,const bool bInvalidateHitProxies=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130508)

Комментарий исходника

```
Checks to see the viewports locked actor need updating
@param InActor The actor to check against each viewport's locked actor.
@param bCheckRealtime If true, only update viewports that have realtime enabled.
@param bInvalidateHitProxies Whether to invalidate hit proxies when refreshing the viewport. Set to false during mouse-look to avoid unnecessary rebuilds.
```

<a id="sym-1140953"></a>

## FLevelEditorViewportClient::UpdateLockedActorViewport

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 781 · prototype

```
void FLevelEditorViewportClient::UpdateLockedActorViewport(const AActor * InActor,const bool bCheckRealtime,const bool bInvalidateHitProxies=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130509)

Комментарий исходника

```
Checks to see the viewports locked actor need updating
@param InActor The actor to check against this viewport's locked actor.
@param bCheckRealtime If true, only update this viewport if realtime is enabled.
@param bInvalidateHitProxies Whether to invalidate hit proxies when refreshing the viewport. Set to false during mouse-look to avoid unnecessary rebuilds.
```

<a id="sym-1140954"></a>

## FLevelEditorViewportClient::MoveLockedActorToCamera

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 786 · prototype

```
void FLevelEditorViewportClient::MoveLockedActorToCamera()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130489)

Комментарий исходника

```
Moves the locked actor according to the viewport cameras location and rotation
```

<a id="sym-1140955"></a>

## FLevelEditorViewportClient::HaveSelectedObjectsBeenChanged

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 789 · prototype

```
bool FLevelEditorViewportClient::HaveSelectedObjectsBeenChanged() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130490)

Комментарий исходника

```
@return	Returns true if the delta tracker was used to modify any selected actors or BSP.  Must be called before EndTracking().
```

<a id="sym-1140956"></a>

## FLevelEditorViewportClient::CacheElementsToManipulate

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 792 · prototype

```
void FLevelEditorViewportClient::CacheElementsToManipulate(const bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130492)

Комментарий исходника

```
Cache the list of elements to manipulate based on the current selection set.
```

<a id="sym-1140957"></a>

## FLevelEditorViewportClient::ResetElementsToManipulate

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 795 · prototype

```
void FLevelEditorViewportClient::ResetElementsToManipulate(const bool bClearList=true)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130493)

Комментарий исходника

```
Reset the list of elements to manipulate
```

<a id="sym-1140958"></a>

## FLevelEditorViewportClient::ResetElementsToManipulateFromSelectionChange

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 798 · prototype

```
void FLevelEditorViewportClient::ResetElementsToManipulateFromSelectionChange(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130494)

Комментарий исходника

```
Reset the list of elements to manipulate, because the selection set they were cached from has changed
```

<a id="sym-1140959"></a>

## FLevelEditorViewportClient::ResetElementsToManipulateFromProcessingDeferredElementsToDestroy

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 801 · prototype

```
void FLevelEditorViewportClient::ResetElementsToManipulateFromProcessingDeferredElementsToDestroy()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130495)

Комментарий исходника

```
Reset the list of elements to manipulate, because the typed element registry is about to process deferred deletion
```

<a id="sym-1140960"></a>

## FLevelEditorViewportClient::GetSelectionSet

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 804 · prototype

```
const UTypedElementSelectionSet * FLevelEditorViewportClient::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130496)

Комментарий исходника

```
Get the selection set that associated with our level editor.
```

<a id="sym-1140961"></a>

## FLevelEditorViewportClient::GetMutableSelectionSet

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 805 · prototype

```
UTypedElementSelectionSet * FLevelEditorViewportClient::GetMutableSelectionSet() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130497)

<a id="sym-1140962"></a>

## FLevelEditorViewportClient::AttemptApplyObjAsMaterialToSurface

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 816 · prototype

```
bool FLevelEditorViewportClient::AttemptApplyObjAsMaterialToSurface(UObject * ObjToUse,class HModel * ModelHitProxy,FViewportCursorLocation & Cursor)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130376)

Комментарий исходника

```
Called when to attempt to apply an object to a BSP surface

@param	ObjToUse			The object to attempt to apply
@param	ModelHitProxy		The hitproxy of the BSP model whose surface the user is clicking on
@param	Cursor				Mouse cursor location

@return	true if the object was applied to the object
```

<a id="sym-1140963"></a>

## FLevelEditorViewportClient::DropObjectsOnBackground

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 829 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnBackground(struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,EObjectFlags ObjectFlags,TArray<FTypedElementHandle> & OutNewItems,const FDropObjectOptions & Options)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130379)

Комментарий исходника

```
Called when an asset is dropped onto the blank area of a viewport.

@param	Cursor			Mouse cursor location
@param	DroppedObjects	Array of objects dropped into the viewport
@param	ObjectFlags		The object flags to place on the actors that this function spawns.
@param	OutNewItems		The list of actors created while dropping
@param	Options			Additional options

@return	true if the drop operation was successfully handled; false otherwise
```

<a id="sym-1140964"></a>

## FLevelEditorViewportClient::DropObjectsOnBackground

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 833 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnBackground(struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,EObjectFlags ObjectFlags,TArray<AActor * > & OutNewActors,bool bCreateDropPreview=false,bool bSelectActors=true,class UActorFactory * FactoryToUse=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130380)

Комментарий исходника

```
~ TODO: UE_DEPRECATED(5.4, "Use the overload that uses FDropObjectOptions instead.")
```

<a id="sym-1140965"></a>

## FLevelEditorViewportClient::DropObjectsOnActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 848 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnActor(struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,AActor * DroppedUponActor,int32 DroppedUponSlot,EObjectFlags ObjectFlags,TArray<FTypedElementHandle> & OutNewItems,const FDropObjectOptions & Options)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130382)

Комментарий исходника

```
Called when an asset is dropped upon an existing actor.

@param	Cursor				Mouse cursor location
@param	DroppedObjects		Array of objects dropped into the viewport
@param	DroppedUponActor	The actor that we are dropping upon
@param    DroppedUponSlot     The material slot/submesh that was identified as the drop location.  If unknown use -1.
@param	ObjectFlags			The object flags to place on the actors that this function spawns.
@param	OutNewItems			The list of items created while dropping
@param	Options				Additional options. Note that bOnlyDropOnTarget is ignored, since this function only drops on the actor

@return	true if the drop operation was successfully handled; false otherwise
```

<a id="sym-1140966"></a>

## FLevelEditorViewportClient::DropObjectsOnActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 853 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnActor(struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,AActor * DroppedUponActor,int32 DroppedUponSlot,EObjectFlags ObjectFlags,TArray<AActor * > & OutNewActors,bool bCreateDropPreview=false,bool bSelectActors=true,class UActorFactory * FactoryToUse=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130383)

Комментарий исходника

```
~ TODO: UE_DEPRECATED(5.4, "Use the overload that uses FDropObjectOptions instead.")
```

<a id="sym-1140967"></a>

## FLevelEditorViewportClient::DropObjectsOnBSPSurface

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 873 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnBSPSurface(FSceneView * View,struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,HModel * TargetProxy,EObjectFlags ObjectFlags,TArray<FTypedElementHandle> & OutNewItems,const FDropObjectOptions & Options)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130385)

Комментарий исходника

```
Called when an asset is dropped upon a BSP surface.

@param	View				The SceneView for the dropped-in viewport
@param	Cursor				Mouse cursor location
@param	DroppedObjects		Array of objects dropped into the viewport
@param	TargetProxy			Hit proxy representing the dropped upon model
@param	ObjectFlags			The object flags to place on the actors that this function spawns.
@param	OutNewActors		The list of actors created while dropping
@param	bCreateDropPreview	If true, the actor being dropped is a preview actor (defaults: false)
@param	bSelectActors		If true, select the newly dropped actors (defaults: true)
@param	FactoryToUse		The preferred actor factory to use (optional)

@return	true if the drop operation was successfully handled; false otherwise
```

<a id="sym-1140968"></a>

## FLevelEditorViewportClient::DropObjectsOnBSPSurface

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 878 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnBSPSurface(FSceneView * View,struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,HModel * TargetProxy,EObjectFlags ObjectFlags,TArray<AActor * > & OutNewActors,bool bCreateDropPreview=false,bool bSelectActors=true,UActorFactory * FactoryToUse=NULL)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130386)

Комментарий исходника

```
UE_DEPRECATED(5.4, "Use the overload that uses FDropObjectOptions instead.")
```

<a id="sym-1140969"></a>

## FLevelEditorViewportClient::DropObjectsOnWidget

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 890 · prototype

```
bool FLevelEditorViewportClient::DropObjectsOnWidget(FSceneView * View,struct FViewportCursorLocation & Cursor,const TArray<UObject * > & DroppedObjects,bool bCreateDropPreview=false)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130388)

Комментарий исходника

```
Called when an asset is dropped upon a manipulation widget.

@param	View				The SceneView for the dropped-in viewport
@param	Cursor				Mouse cursor location
@param	DroppedObjects		Array of objects dropped into the viewport
@param	bCreateDropPreview	If true, the actor being dropped is a preview actor (defaults: false)

@return	true if the drop operation was successfully handled; false otherwise
```

<a id="sym-1140970"></a>

## FLevelEditorViewportClient::ProjectSelectedElementsIntoWorld

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 893 · prototype

```
void FLevelEditorViewportClient::ProjectSelectedElementsIntoWorld(FViewport * Viewport,const FVector & Drag,const FRotator & Rot)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130454)

Комментарий исходника

```
Project the specified elements into the world according to the current drag parameters
```

<a id="sym-1140971"></a>

## FLevelEditorViewportClient::DrawBrushDetails

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 896 · prototype

```
void FLevelEditorViewportClient::DrawBrushDetails(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130530)

Комментарий исходника

```
Draw additional details for brushes in the world
```

<a id="sym-1140972"></a>

## FLevelEditorViewportClient::FindViewComponentForActor

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 899 · prototype

```
UActorComponent * FLevelEditorViewportClient::FindViewComponentForActor(AActor const * Actor,TSet<AActor const * > & CheckedActors)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130500)

Комментарий исходника

```
Internal function for public FindViewComponentForActor, which finds a view component to use for the specified actor.
```

<a id="sym-1140973"></a>

## FLevelEditorViewportClient::FActorLockStack::GetLock

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 1022 · function

```
const FLevelViewportActorLock & FLevelEditorViewportClient::FActorLockStack::GetLock(bool bAllowActorLock=true) const
```

Границы Ctags · строки 1022–1029

```
1024 Если (CinematicActorLock.LockedActor.IsValid())
1026   Возвращает CinematicActorLock
1028 Возвращает bAllowActorLock ? ActorLock : FLevelViewportActorLock::None
```

<a id="sym-1140974"></a>

## FLevelEditorViewportClient::FActorLockStack::HasActorLocked

Source/Editor/UnrealEd/Public/LevelEditorViewport.h, строка 1032 · function

```
bool FLevelEditorViewportClient::FActorLockStack::HasActorLocked(const AActor * InActor) const
```

AST · строки 1032–1035

```
1034 Возвращает CinematicActorLock.LockedActor.Get() == InActor || ActorLock.LockedActor.Get() == InActor
```

<a id="sym-1140975"></a>

## FLocalizedAssetSCCUtil::SaveAssetWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 21 · prototype

```
bool FLocalizedAssetSCCUtil::SaveAssetWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,UObject * InAsset)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130916)

<a id="sym-1140976"></a>

## FLocalizedAssetSCCUtil::SaveAssetWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 22 · prototype

```
bool FLocalizedAssetSCCUtil::SaveAssetWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,UObject * InAsset,const FString & InFilename)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130917)

<a id="sym-1140977"></a>

## FLocalizedAssetSCCUtil::SavePackageWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 24 · prototype

```
bool FLocalizedAssetSCCUtil::SavePackageWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130918)

<a id="sym-1140978"></a>

## FLocalizedAssetSCCUtil::SavePackageWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 25 · prototype

```
bool FLocalizedAssetSCCUtil::SavePackageWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,UPackage * InPackage,const FString & InFilename)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130919)

<a id="sym-1140979"></a>

## FLocalizedAssetSCCUtil::DeleteAssetWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 27 · prototype

```
bool FLocalizedAssetSCCUtil::DeleteAssetWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,UObject * InAsset)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130920)

<a id="sym-1140980"></a>

## FLocalizedAssetSCCUtil::DeletePackageWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 29 · prototype

```
bool FLocalizedAssetSCCUtil::DeletePackageWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130921)

<a id="sym-1140981"></a>

## FLocalizedAssetSCCUtil::SaveFileWithSCC

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 32 · prototype

```
bool FLocalizedAssetSCCUtil::SaveFileWithSCC(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo,const FString & InFilename,const FSaveFileCallback & InSaveFileCallback)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130922)

<a id="sym-1140982"></a>

## FLocalizedAssetUtil::GetAssetsByPathAndClass

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 37 · prototype

```
bool FLocalizedAssetUtil::GetAssetsByPathAndClass(IAssetRegistry & InAssetRegistry,const FName InPackagePath,const FTopLevelAssetPath & InClassName,const bool bIncludeLocalizedAssets,TArray<FAssetData> & OutAssets)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130923)

<a id="sym-1140983"></a>

## FLocalizedAssetUtil::GetAssetsByPathAndClass

Source/Editor/UnrealEd/Public/LocalizedAssetUtil.h, строка 38 · prototype

```
bool FLocalizedAssetUtil::GetAssetsByPathAndClass(IAssetRegistry & InAssetRegistry,const TArray<FName> & InPackagePaths,const FTopLevelAssetPath & InClassName,const bool bIncludeLocalizedAssets,TArray<FAssetData> & OutAssets)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130924)

<a id="sym-1140984"></a>

## FMainMRUFavoritesList::FMainMRUFavoritesList

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 22 · prototype

```
FMainMRUFavoritesList::FMainMRUFavoritesList()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130926)

Комментарий исходника

```
Constructor
```

<a id="sym-1140985"></a>

## FMainMRUFavoritesList::FMainMRUFavoritesList

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 25 · prototype

```
FMainMRUFavoritesList::FMainMRUFavoritesList(const FString & IniSectionOverride,const int32 InitMaxItems=12)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130927)

<a id="sym-1140986"></a>

## FMainMRUFavoritesList::FMainMRUFavoritesList

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 27 · prototype

```
FMainMRUFavoritesList::FMainMRUFavoritesList(const FString & IniSectionOverride,const FString & IniFavoritesSectionOverride,const int32 InitMaxItems=12)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130928)

<a id="sym-1140987"></a>

## FMainMRUFavoritesList::~FMainMRUFavoritesList

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 30 · prototype

```
FMainMRUFavoritesList::~FMainMRUFavoritesList()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130929)

Комментарий исходника

```
Destructor
```

<a id="sym-1140988"></a>

## FMainMRUFavoritesList::ReadFromINI

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 33 · prototype

```
void FMainMRUFavoritesList::ReadFromINI()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130930)

Комментарий исходника

```
Populate MRU/Favorites list by reading saved values from the relevant INI file
```

<a id="sym-1140989"></a>

## FMainMRUFavoritesList::WriteToINI

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 36 · prototype

```
void FMainMRUFavoritesList::WriteToINI() const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130931)

Комментарий исходника

```
Save off the state of the MRU and favorites lists to the relevant INI file
```

<a id="sym-1140990"></a>

## FMainMRUFavoritesList::GetNumFavorites

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 43 · function

```
int32 FMainMRUFavoritesList::GetNumFavorites() const
```

Возвращает результат FavoriteItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FavoriteItems.Num()
```

<a id="sym-1140991"></a>

## FMainMRUFavoritesList::AddFavoritesItem

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 53 · prototype

```
void FMainMRUFavoritesList::AddFavoritesItem(const FString & Item)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130932)

Комментарий исходника

```
Add a new file item to the favorites list

@param	Item	Filename of the item to add to the favorites list
```

<a id="sym-1140992"></a>

## FMainMRUFavoritesList::RemoveFavoritesItem

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 60 · prototype

```
void FMainMRUFavoritesList::RemoveFavoritesItem(const FString & Item)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130933)

Комментарий исходника

```
Remove a file from the favorites list

@param	Item	Filename of the item to remove from the favorites list
```

<a id="sym-1140993"></a>

## FMainMRUFavoritesList::ContainsFavoritesItem

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 69 · prototype

```
bool FMainMRUFavoritesList::ContainsFavoritesItem(const FString & Item) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130935)

Комментарий исходника

```
Returns whether a filename is favorited or not

@param	Item	Filename of the item to check

@return	true if the provided item is in the favorite's list; false if it is not
```

<a id="sym-1140994"></a>

## FMainMRUFavoritesList::GetFavoritesItem

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 78 · prototype

```
FString FMainMRUFavoritesList::GetFavoritesItem(int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130936)

Комментарий исходника

```
Return the favorites item specified by the provided index

@param	ItemIndex	Index of the favorites item to return

@return	The favorites item specified by the provided index
```

<a id="sym-1140995"></a>

## FMainMRUFavoritesList::VerifyFavoritesFile

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 88 · prototype

```
bool FMainMRUFavoritesList::VerifyFavoritesFile(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130937)

Комментарий исходника

```
Verifies that the favorites item specified by the provided index still exists. If it does not, the item
is removed from the favorites list and the user is notified.

@param	ItemIndex	Index of the favorites item to check

@return	true if the item specified by the index was verified and still exists; false if it does not
```

<a id="sym-1140996"></a>

## FMainMRUFavoritesList::MoveFavoritesItemToHead

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 95 · prototype

```
void FMainMRUFavoritesList::MoveFavoritesItemToHead(const FString & Item)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130934)

Комментарий исходника

```
Moves the specified favorites item to the head of the list

@param	Item	Filename of the item to move
```

<a id="sym-1140997"></a>

## FMainMRUFavoritesList::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 97 · prototype

```
FMainMRUFavoritesList::DECLARE_DELEGATE_RetVal_OneParam(bool,FDoesMRUFavoritesItemPassFilter,const FString & MRUFavoritesItem)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FDoesMRUFavoritesItemPassFilter,const FString & MRUFavoritesItem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1140998"></a>

## FMainMRUFavoritesList::RegisterDoesMRUFavoritesItemPassFilterDelegate

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 104 · prototype

```
void FMainMRUFavoritesList::RegisterDoesMRUFavoritesItemPassFilterDelegate(FDoesMRUFavoritesItemPassFilter DoesMRUFavoritesItemPassFilterDelegate)
```

[Разбор связанной реализации](symbols-1131.md#sym-1130938)

Комментарий исходника

```
Supplies an optional delegate that can be used to filter a given MRUFavorites item
Useful for dynamically verifying which items should be utilized at a given time

@param DoesMRUFavoritesItemPassFilterDelegate The delegate to use
```

<a id="sym-1140999"></a>

## FMainMRUFavoritesList::UnregisterDoesMRUFavoritesItemPassFilterDelegate

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 109 · prototype

```
void FMainMRUFavoritesList::UnregisterDoesMRUFavoritesItemPassFilterDelegate()
```

[Разбор связанной реализации](symbols-1131.md#sym-1130939)

Комментарий исходника

```
Unregisters the optional filter delegate
```

<a id="sym-1141000"></a>

## FMainMRUFavoritesList::FavoritesItemPassesCurrentFilter

Source/Editor/UnrealEd/Public/MRUFavoritesList.h, строка 118 · prototype

```
bool FMainMRUFavoritesList::FavoritesItemPassesCurrentFilter(int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1131.md#sym-1130940)

Комментарий исходника

```
Checks the favorites item specified by the provided index against the optional 'DoesMRUFavoritesItemPassFilterDelegate'.

@param ItemIndex Index of the favorites item to check

@return true if the item specified by the index passes the filter or if no filter has been provided; false if it does not pass the filter
```

