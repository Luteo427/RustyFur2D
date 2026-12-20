# Записи 1060001–1061000

[По модулям](README.md) · [Предыдущий том](symbols-1060.md) · [Следующий том](symbols-1062.md)

<a id="sym-1060001"></a>

## IMaterialEditor::OnRegisterTabSpawners

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 154 · function

```
FRegisterTabSpawnersEvent & IMaterialEditor::OnRegisterTabSpawners()
```

Границы Ctags · строки 154–154

```
154 Возвращает RegisterTabSpawnersEvent
```

<a id="sym-1060002"></a>

## IMaterialEditor::DECLARE_EVENT_OneParam

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 157 · prototype

```
IMaterialEditor::DECLARE_EVENT_OneParam(IMaterialEditorModule,FUnregisterTabSpawnersEvent,const TSharedRef<class FTabManager> &)
```

Явное объявление · строки 157–157

```
Объявляет событие. Аргументы объявления — (IMaterialEditorModule,FUnregisterTabSpawnersEvent,const TSharedRef<class FTabManager> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1060003"></a>

## IMaterialEditor::OnUnregisterTabSpawners

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 158 · function

```
FUnregisterTabSpawnersEvent & IMaterialEditor::OnUnregisterTabSpawners()
```

Границы Ctags · строки 158–158

```
158 Возвращает UnregisterTabSpawnersEvent
```

<a id="sym-1060004"></a>

## IMaterialEditor::DECLARE_EVENT

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 161 · prototype

```
IMaterialEditor::DECLARE_EVENT(IMaterialEditorModule,FMaterialEditorClosedEvent)
```

Явное объявление · строки 161–161

```
Объявляет событие. Аргументы объявления — (IMaterialEditorModule,FMaterialEditorClosedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1060005"></a>

## IMaterialEditor::OnMaterialEditorClosed

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 162 · function

```
FMaterialEditorClosedEvent & IMaterialEditor::OnMaterialEditorClosed()
```

Границы Ctags · строки 162–162

```
162 Возвращает MaterialEditorClosedEvent
```

<a id="sym-1060006"></a>

## IMaterialEditor::NotifyExternalMaterialChange

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 165 · function

```
void IMaterialEditor::NotifyExternalMaterialChange()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1060007"></a>

## IMaterialEditor::RefreshGraphFromOriginal

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 168 · function

```
void IMaterialEditor::RefreshGraphFromOriginal()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1060008"></a>

## IMaterialEditor::GenerateInheritanceMenu

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 171 · function

```
void IMaterialEditor::GenerateInheritanceMenu(class UToolMenu * Menu)
```

Границы Ctags · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1060009"></a>

## IMaterialEditor::RefreshStatsMaterials

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 174 · function

```
void IMaterialEditor::RefreshStatsMaterials()
```

Границы Ctags · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1060010"></a>

## IMaterialEditor::PreviewNode

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 177 · function

```
void IMaterialEditor::PreviewNode(UMaterialGraphNode * InGraphNode)
```

Границы Ctags · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1060011"></a>

## IMaterialEditor::SetCustomPrimitiveData

Source/Editor/MaterialEditor/Public/IMaterialEditor.h, строка 180 · function

```
void IMaterialEditor::SetCustomPrimitiveData(TConstArrayView<float> CustomFloats)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1060012"></a>

## UMaterialEditingLibrary::CreateMaterialExpressionEx

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 92 · prototype

```
UE_API UMaterialExpression * UMaterialEditingLibrary::CreateMaterialExpressionEx(UMaterial * Material,UMaterialFunction * MaterialFunction,TSubclassOf<UMaterialExpression> ExpressionClass,UObject * SelectedAsset=nullptr,int32 NodePosX=0,int32 NodePosY=0,bool bAllowMarkingPackageDirty=true)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057431)

Комментарий исходника

```
Create a new material expression node within the supplied material, optionally specifying asset to use
@note	If a MaterialFunction and Material are specified, expression is added to Material and not MaterialFunction, assuming Material is a preview that will be copied to Function later by user.
@param	Material					Material asset to add an expression to
@param	MaterialFunction			Specified if adding an expression to a MaterialFunction, used as Outer for new expression object
@param	SelectedAsset				If specified, new node will attempt to use this asset, if of the appropriate type (e.g. Texture for a TextureSampler)
@param	ExpressionClass				Class of expression to add
@param	NodePosX					X position of new expression node
@param	NodePosY					Y position of new expression node
@param	bAllowMarkingPackageDirty	Packages can't be marked dirty outside of the game thread. If this is false, package will need to be dirtied through other means.
```

<a id="sym-1060013"></a>

## UMaterialEditingLibrary::RebuildMaterialInstanceEditors

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 99 · prototype

```
UE_API void UMaterialEditingLibrary::RebuildMaterialInstanceEditors(UMaterial * BaseMaterial)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057416)

Комментарий исходника

```
Rebuilds dependent Material Instance Editors
@param	BaseMaterial	Material that MaterialInstance must be based on for Material Instance Editor to be rebuilt
```

<a id="sym-1060014"></a>

## UMaterialEditingLibrary::RebuildMaterialInstanceEditors

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 105 · prototype

```
UE_API void UMaterialEditingLibrary::RebuildMaterialInstanceEditors(UMaterialFunction * BaseFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057420)

Комментарий исходника

```
Rebuilds dependent Material Instance Editors
@param	BaseMaterial	Material that MaterialInstance must be based on for Material Instance Editor to be rebuilt
```

<a id="sym-1060015"></a>

## UMaterialEditingLibrary::RefreshMaterialEditor

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 114 · prototype

```
UE_API void UMaterialEditingLibrary::RefreshMaterialEditor(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057417)

Комментарий исходника

```
Refresh an open Material Editor's preview from its source asset. Call after script-driven edits
so the editor reflects the change. No-op if no editor is open for the asset. Discards any
in-editor edits not yet applied back to the asset.
@param	Material	Material whose open editor should be refreshed.
```

<a id="sym-1060016"></a>

## UMaterialEditingLibrary::RefreshMaterialFunctionEditor

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 122 · prototype

```
UE_API void UMaterialEditingLibrary::RefreshMaterialFunctionEditor(UMaterialFunction * MaterialFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057418)

Комментарий исходника

```
Refresh an open Material Function Editor's preview from its source asset. Same semantics as
RefreshMaterialEditor.
@param	MaterialFunction	MaterialFunction whose open editor should be refreshed.
```

<a id="sym-1060017"></a>

## UMaterialEditingLibrary::RefreshMaterialInstanceEditor

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 131 · prototype

```
UE_API void UMaterialEditingLibrary::RefreshMaterialInstanceEditor(UMaterialInstanceConstant * Instance)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057419)

Комментарий исходника

```
Refresh an open Material Instance Editor's parameter and inheritance views. Call after
script-driven edits so the editor reflects the change. No-op if no editor is open for
the instance.
@param	Instance	Material Instance whose open editor should be refreshed.
```

<a id="sym-1060018"></a>

## UMaterialEditingLibrary::GetMaterialFunctionExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 137 · prototype

```
UE_API TArray<UMaterialExpression * > UMaterialEditingLibrary::GetMaterialFunctionExpressions(const UMaterialFunction * MaterialFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057421)

Комментарий исходника

```
returns the Expressions contained in this Material Function. Does not include nested Expressions.
```

<a id="sym-1060019"></a>

## UMaterialEditingLibrary::GetMaterialExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 141 · prototype

```
UE_API TArray<UMaterialExpression * > UMaterialEditingLibrary::GetMaterialExpressions(const UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057422)

Комментарий исходника

```
returns the Expressions contained in this Material. Does not include nested Expressions.
```

<a id="sym-1060020"></a>

## UMaterialEditingLibrary::GetNumMaterialExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 145 · prototype

```
UE_API int32 UMaterialEditingLibrary::GetNumMaterialExpressions(const UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057423)

Комментарий исходника

```
Returns number of material expressions in the supplied material
```

<a id="sym-1060021"></a>

## UMaterialEditingLibrary::DeleteAllMaterialExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 150 · prototype

```
UE_API void UMaterialEditingLibrary::DeleteAllMaterialExpressions(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057424)

Комментарий исходника

```
Delete all material expressions in the supplied material
```

<a id="sym-1060022"></a>

## UMaterialEditingLibrary::DeleteMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 154 · prototype

```
UE_API void UMaterialEditingLibrary::DeleteMaterialExpression(UMaterial * Material,UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057426)

Комментарий исходника

```
Delete a specific expression from a material. Will disconnect from other expressions.
```

<a id="sym-1060023"></a>

## UMaterialEditingLibrary::DeleteUnusedExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 158 · prototype

```
UE_API void UMaterialEditingLibrary::DeleteUnusedExpressions(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057427)

Комментарий исходника

```
Delete all expressions not reachable from any material output. Call recompile afterwards.
```

<a id="sym-1060024"></a>

## UMaterialEditingLibrary::CreateMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 168 · prototype

```
UE_API UMaterialExpression * UMaterialEditingLibrary::CreateMaterialExpression(UMaterial * Material,TSubclassOf<UMaterialExpression> ExpressionClass,int32 NodePosX=0,int32 NodePosY=0)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057428)

Комментарий исходника

```
Create a new material expression node within the supplied material 
@param	Material			Material asset to add an expression to
@param	ExpressionClass		Class of expression to add
@param	NodePosX			X position of new expression node
@param	NodePosY			Y position of new expression node
```

<a id="sym-1060025"></a>

## UMaterialEditingLibrary::DuplicateMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 179 · prototype

```
UE_API UMaterialExpression * UMaterialEditingLibrary::DuplicateMaterialExpression(UMaterial * Material,UMaterialFunction * MaterialFunction,UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057429)

Комментарий исходника

```
Duplicates the provided material expression adding it to the same material / material function, and copying parameters.
 Note: Does not duplicate transient properties (Ex: GraphNode).

@param	Material			Material asset to add an expression to
@param	MaterialFunction	Specified if adding an expression to a MaterialFunction, used as Outer for new expression object
@param	SourceExpression	Expression to be duplicated
```

<a id="sym-1060026"></a>

## UMaterialEditingLibrary::SetMaterialUsage

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 188 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialUsage(UMaterial * Material,EMaterialUsage Usage,bool & bNeedsRecompile)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057432)

Комментарий исходника

```
Enable a particular usage for the supplied material (e.g. SkeletalMesh, ParticleSprite etc)
@param	Material			Material to change usage for
@param	Usage				New usage type to enable for this material
@param	bNeedsRecompile		Returned to indicate if material needs recompiling after this change
```

<a id="sym-1060027"></a>

## UMaterialEditingLibrary::HasMaterialUsage

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 196 · prototype

```
UE_API bool UMaterialEditingLibrary::HasMaterialUsage(UMaterialInterface * Material,EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057433)

Комментарий исходника

```
Check if a particular usage is enabled for the supplied material (e.g. SkeletalMesh, ParticleSprite etc)
@param	Material			Material to check usage for
@param	Usage				Usage type to check for this material
```

<a id="sym-1060028"></a>

## UMaterialEditingLibrary::SetBaseMaterialUsage

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 205 · prototype

```
UE_API void UMaterialEditingLibrary::SetBaseMaterialUsage(UMaterial * Material,EMaterialUsage Usage,bool bValue=true)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057434)

Комментарий исходника

```
Enable or disable a particular usage for the supplied material
@param	Material			Material to change usage for
@param	Usage				Usage type
@param	bValue				Whether to enable the usage
```

<a id="sym-1060029"></a>

## UMaterialEditingLibrary::HasMaterialUsageOverride

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 213 · prototype

```
bool UMaterialEditingLibrary::HasMaterialUsageOverride(UMaterialInstanceConstant * MaterialInstance,EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057435)

Комментарий исходника

```
Check if a if the supplied material instance has an override for the particular usage
@param	MaterialInstance	Material instance to check override for
@param	Usage				Usage type to check for this material
```

<a id="sym-1060030"></a>

## UMaterialEditingLibrary::SetMaterialUsageOverride

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 223 · prototype

```
UE_API void UMaterialEditingLibrary::SetMaterialUsageOverride(UMaterialInstanceConstant * MaterialInstance,EMaterialUsage Usage,bool bOverride=true,bool bValue=true)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057436)

Комментарий исходника

```
Set the material usage override for the supplied material instance
@param	MaterialInstance	Material instance to change usage for
@param	Usage				Usage type
@param	bOverride			Whether to enable the override (set to false to default to Parent setting)
@param	bValue				Whether to enable the usage (only if bOverride is true)
```

<a id="sym-1060031"></a>

## UMaterialEditingLibrary::ConnectMaterialProperty

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 232 · prototype

```
UE_API bool UMaterialEditingLibrary::ConnectMaterialProperty(UMaterialExpression * FromExpression,FString FromOutputName,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057437)

Комментарий исходника

```
Connect a material expression output to one of the material property inputs (e.g. diffuse color, opacity etc)
@param	FromExpression		Expression to make connection from
@param	FromOutputName		Name of output of FromExpression to make connection from
@param	Property			Property input on material to make connection to
```

<a id="sym-1060032"></a>

## UMaterialEditingLibrary::ConnectMaterialExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 242 · prototype

```
UE_API bool UMaterialEditingLibrary::ConnectMaterialExpressions(UMaterialExpression * FromExpression,FString FromOutputName,UMaterialExpression * ToExpression,FString ToInputName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057438)

Комментарий исходника

```
Create connection between two material expressions
@param	FromExpression		Expression to make connection from
@param	FromOutputName		Name of output of FromExpression to make connection from. Leave empty to use first output.
@param	ToExpression		Expression to make connection to
@param	ToInputName			Name of input of ToExpression to make connection to. Leave empty to use first input.
```

<a id="sym-1060033"></a>

## UMaterialEditingLibrary::DisconnectMaterialExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 251 · prototype

```
UE_API bool UMaterialEditingLibrary::DisconnectMaterialExpressions(UMaterialExpression * ToExpression,FString ToInputName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057439)

Комментарий исходника

```
Disconnect the input pin of a material expression, removing whatever is currently connected to it.
@param	ToExpression	Expression whose input pin should be disconnected
@param	ToInputName		Name of the input pin to disconnect.
@return	true if a connection was broken, false if the pin was already disconnected or not found
```

<a id="sym-1060034"></a>

## UMaterialEditingLibrary::DisconnectMaterialProperty

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 260 · prototype

```
UE_API bool UMaterialEditingLibrary::DisconnectMaterialProperty(UMaterial * Material,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057440)

Комментарий исходника

```
Disconnect the expression node currently connected to a material property input (e.g. base color, roughness).
@param	Material	Material asset to modify
@param	Property	Property input on material to disconnect
@return	true if a connection was broken, false if the input was already disconnected
```

<a id="sym-1060035"></a>

## UMaterialEditingLibrary::RecompileMaterial

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 267 · prototype

```
UE_API TArray<FString> UMaterialEditingLibrary::RecompileMaterial(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057442)

Комментарий исходника

```
Trigger a recompile of a material. Must be performed after making changes to the graph to have changes reflected.
 @return Any compiler error messages produced during compilation. Empty if compilation succeeded.
```

<a id="sym-1060036"></a>

## UMaterialEditingLibrary::DECLARE_DELEGATE

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 270 · prototype

```
UMaterialEditingLibrary::DECLARE_DELEGATE(FOnItemComplete)
```

Явное объявление · строки 270–270

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1060037"></a>

## UMaterialEditingLibrary::GetShaderInfoFromTypeInfo

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 286 · prototype

```
UE_API TArray<FDebugShaderInfo> UMaterialEditingLibrary::GetShaderInfoFromTypeInfo(const TArray<FDebugShaderTypeInfo> & InShaderTypeInfos)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057504)

Комментарий исходника

```
Flattens shader type info into a flat list of individual shader entries,
stripping the per-type grouping from FDebugShaderTypeInfo.

@param InShaderTypeInfos  Grouped shader type information (e.g., from GetDebugShaderTypeInfo)
@return Flat array of all individual FDebugShaderInfo across all types
```

<a id="sym-1060038"></a>

## UMaterialEditingLibrary::LayoutMaterialExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 292 · prototype

```
UE_API void UMaterialEditingLibrary::LayoutMaterialExpressions(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057444)

Комментарий исходника

```
Layouts the expressions in a grid pattern
```

<a id="sym-1060039"></a>

## UMaterialEditingLibrary::GetMaterialDefaultScalarParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 296 · prototype

```
UE_API float UMaterialEditingLibrary::GetMaterialDefaultScalarParameterValue(UMaterial * Material,FName ParameterName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057445)

Комментарий исходника

```
Get the default scalar (float) parameter value from a Material
```

<a id="sym-1060040"></a>

## UMaterialEditingLibrary::GetMaterialDefaultTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 301 · prototype

```
UE_API UTexture * UMaterialEditingLibrary::GetMaterialDefaultTextureParameterValue(UMaterial * Material,FName ParameterName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057446)

Комментарий исходника

```
Get the default texture parameter value from a Material
```

<a id="sym-1060041"></a>

## UMaterialEditingLibrary::GetMaterialDefaultVectorParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 305 · prototype

```
UE_API FLinearColor UMaterialEditingLibrary::GetMaterialDefaultVectorParameterValue(UMaterial * Material,FName ParameterName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057447)

Комментарий исходника

```
Get the default vector parameter value from a Material
```

<a id="sym-1060042"></a>

## UMaterialEditingLibrary::GetMaterialDefaultStaticSwitchParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 309 · prototype

```
UE_API bool UMaterialEditingLibrary::GetMaterialDefaultStaticSwitchParameterValue(UMaterial * Material,FName ParameterName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057448)

Комментарий исходника

```
Get the default static switch parameter value from a Material
```

<a id="sym-1060043"></a>

## UMaterialEditingLibrary::GetMaterialSelectedNodes

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 313 · prototype

```
UE_API TSet<UObject * > UMaterialEditingLibrary::GetMaterialSelectedNodes(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057449)

Комментарий исходника

```
Get the set of selected nodes from an active material editor
```

<a id="sym-1060044"></a>

## UMaterialEditingLibrary::GetMaterialPropertyInputNode

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 317 · prototype

```
UE_API UMaterialExpression * UMaterialEditingLibrary::GetMaterialPropertyInputNode(UMaterial * Material,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057450)

Комментарий исходника

```
Get the node providing the output for a given material property from an active material editor
```

<a id="sym-1060045"></a>

## UMaterialEditingLibrary::GetMaterialPropertyInputNodeOutputName

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 321 · prototype

```
UE_API FString UMaterialEditingLibrary::GetMaterialPropertyInputNodeOutputName(UMaterial * Material,EMaterialProperty Property)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057452)

Комментарий исходника

```
Get the node output name providing the output for a given material property from an active material editor
```

<a id="sym-1060046"></a>

## UMaterialEditingLibrary::GetMaterialExpressionInputNames

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 325 · prototype

```
UE_API TArray<FString> UMaterialEditingLibrary::GetMaterialExpressionInputNames(UMaterialExpression * MaterialExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057453)

Комментарий исходника

```
Get the array of input pin names for a material expression
```

<a id="sym-1060047"></a>

## UMaterialEditingLibrary::GetMaterialExpressionInputTypes

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 329 · prototype

```
UE_API TArray<int32> UMaterialEditingLibrary::GetMaterialExpressionInputTypes(UMaterialExpression * MaterialExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057454)

Комментарий исходника

```
Get the array of input pin types for a material expression
```

<a id="sym-1060048"></a>

## UMaterialEditingLibrary::GetMaterialExpressionOutputNames

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 333 · prototype

```
UE_API TArray<FString> UMaterialEditingLibrary::GetMaterialExpressionOutputNames(UMaterialExpression * MaterialExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057455)

Комментарий исходника

```
Get the array of output pin names for a material expression
```

<a id="sym-1060049"></a>

## UMaterialEditingLibrary::GetInputsForMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 337 · prototype

```
UE_API TArray<UMaterialExpression * > UMaterialEditingLibrary::GetInputsForMaterialExpression(UMaterial * Material,UMaterialExpression * MaterialExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057456)

Комментарий исходника

```
Get the set of nodes acting as inputs to a node from an active material editor
```

<a id="sym-1060050"></a>

## UMaterialEditingLibrary::GetInputsForMaterialFunctionExpression

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 341 · prototype

```
UE_API TArray<UMaterialExpression * > UMaterialEditingLibrary::GetInputsForMaterialFunctionExpression(UMaterialFunction * MaterialFunction,UMaterialExpression * MaterialExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057457)

Комментарий исходника

```
Get the set of nodes acting as inputs to a node in a material function graph
```

<a id="sym-1060051"></a>

## UMaterialEditingLibrary::GetInputNodeOutputNameForMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 345 · prototype

```
UE_API bool UMaterialEditingLibrary::GetInputNodeOutputNameForMaterialExpression(UMaterialExpression * MaterialExpression,UMaterialExpression * InputNode,FString & OutputName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057458)

Комментарий исходника

```
Get the output name of input node connected to MaterialExpression from an active material editor
```

<a id="sym-1060052"></a>

## UMaterialEditingLibrary::GetMaterialExpressionNodePosition

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 349 · prototype

```
UE_API void UMaterialEditingLibrary::GetMaterialExpressionNodePosition(UMaterialExpression * MaterialExpression,int32 & NodePosX,int32 & NodePosY)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057459)

Комментарий исходника

```
Get the position of the MaterialExpression node.
```

<a id="sym-1060053"></a>

## UMaterialEditingLibrary::GetUsedTextures

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 353 · prototype

```
UE_API TArray<UTexture * > UMaterialEditingLibrary::GetUsedTextures(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057460)

Комментарий исходника

```
Get the list of textures used by a material
```

<a id="sym-1060054"></a>

## UMaterialEditingLibrary::GetMaterialUsedTextures

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 357 · prototype

```
UE_API TArray<UTexture * > UMaterialEditingLibrary::GetMaterialUsedTextures(UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057461)

Комментарий исходника

```
Get the list of textures used by a material
```

<a id="sym-1060055"></a>

## UMaterialEditingLibrary::GetNumMaterialExpressionsInFunction

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 363 · prototype

```
UE_API int32 UMaterialEditingLibrary::GetNumMaterialExpressionsInFunction(const UMaterialFunction * MaterialFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057462)

Комментарий исходника

```
Returns number of material expressions in the supplied material
```

<a id="sym-1060056"></a>

## UMaterialEditingLibrary::CreateMaterialExpressionInFunction

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 373 · prototype

```
UE_API UMaterialExpression * UMaterialEditingLibrary::CreateMaterialExpressionInFunction(UMaterialFunction * MaterialFunction,TSubclassOf<UMaterialExpression> ExpressionClass,int32 NodePosX=0,int32 NodePosY=0)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057430)

Комментарий исходника

```
Create a new material expression node within the supplied material function
@param	MaterialFunction	Material function asset to add an expression to
@param	ExpressionClass		Class of expression to add
@param	NodePosX			X position of new expression node
@param	NodePosY			Y position of new expression node
```

<a id="sym-1060057"></a>

## UMaterialEditingLibrary::DeleteAllMaterialExpressionsInFunction

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 377 · prototype

```
UE_API void UMaterialEditingLibrary::DeleteAllMaterialExpressionsInFunction(UMaterialFunction * MaterialFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057463)

Комментарий исходника

```
Delete all material expressions in the supplied material function
```

<a id="sym-1060058"></a>

## UMaterialEditingLibrary::DeleteMaterialExpressionInFunction

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 381 · prototype

```
UE_API void UMaterialEditingLibrary::DeleteMaterialExpressionInFunction(UMaterialFunction * MaterialFunction,UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057464)

Комментарий исходника

```
Delete a specific expression from a material function. Will disconnect from other expressions.
```

<a id="sym-1060059"></a>

## UMaterialEditingLibrary::UpdateMaterialFunction

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 388 · prototype

```
UE_API void UMaterialEditingLibrary::UpdateMaterialFunction(UMaterialFunctionInterface * MaterialFunction,UMaterial * PreviewMaterial=nullptr)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057466)

Комментарий исходника

```
Update a Material Function after edits have been made.
Will recompile any Materials that use the supplied Material Function.
```

<a id="sym-1060060"></a>

## UMaterialEditingLibrary::UpdateMaterialFunctions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 396 · prototype

```
UE_API void UMaterialEditingLibrary::UpdateMaterialFunctions(TArray<UMaterialFunctionInterface * > & MaterialFunctions,FOnItemComplete const & OnItemComplete)
```

Комментарий исходника

```
Update an array of Material Functions after edits have been made.
Will recompile any Materials that use the supplied Material Function.
 Faster than individual calls to UpdateMaterialFunction().
 Calls OnItemComplete after each material function is processed.
```

<a id="sym-1060061"></a>

## UMaterialEditingLibrary::LayoutMaterialFunctionExpressions

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 402 · prototype

```
UE_API void UMaterialEditingLibrary::LayoutMaterialFunctionExpressions(UMaterialFunction * MaterialFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057468)

Комментарий исходника

```
Layouts the expressions in a grid pattern
```

<a id="sym-1060062"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParent

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 408 · prototype

```
UE_API void UMaterialEditingLibrary::SetMaterialInstanceParent(UMaterialInstanceConstant * Instance,UMaterialInterface * NewParent)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057469)

Комментарий исходника

```
Set the parent Material or Material Instance to use for this Material Instance
```

<a id="sym-1060063"></a>

## UMaterialEditingLibrary::ClearAllMaterialInstanceParameters

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 412 · prototype

```
UE_API void UMaterialEditingLibrary::ClearAllMaterialInstanceParameters(UMaterialInstanceConstant * Instance)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057470)

Комментарий исходника

```
Clears all material parameters set by this Material Instance
```

<a id="sym-1060064"></a>

## UMaterialEditingLibrary::GetMaterialInstanceScalarParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 417 · prototype

```
UE_API float UMaterialEditingLibrary::GetMaterialInstanceScalarParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057471)

Комментарий исходника

```
Get the current scalar (float) parameter value from a Material Instance
```

<a id="sym-1060065"></a>

## UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 421 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,float Value,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057472)

Комментарий исходника

```
Set the scalar (float) parameter value for a Material Instance
```

<a id="sym-1060066"></a>

## UMaterialEditingLibrary::GetMaterialInstanceTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 426 · prototype

```
UE_API UTexture * UMaterialEditingLibrary::GetMaterialInstanceTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057473)

Комментарий исходника

```
Get the current texture parameter value from a Material Instance
```

<a id="sym-1060067"></a>

## UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 430 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,UTexture * Value,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057474)

Комментарий исходника

```
Set the texture parameter value for a Material Instance
```

<a id="sym-1060068"></a>

## UMaterialEditingLibrary::GetMaterialInstanceRuntimeVirtualTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 435 · prototype

```
UE_API URuntimeVirtualTexture * UMaterialEditingLibrary::GetMaterialInstanceRuntimeVirtualTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057475)

Комментарий исходника

```
Get the current texture parameter value from a Material Instance
```

<a id="sym-1060069"></a>

## UMaterialEditingLibrary::SetMaterialInstanceRuntimeVirtualTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 439 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceRuntimeVirtualTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,URuntimeVirtualTexture * Value,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057476)

Комментарий исходника

```
Set the texture parameter value for a Material Instance
```

<a id="sym-1060070"></a>

## UMaterialEditingLibrary::GetMaterialInstanceSparseVolumeTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 444 · prototype

```
UE_API USparseVolumeTexture * UMaterialEditingLibrary::GetMaterialInstanceSparseVolumeTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057477)

Комментарий исходника

```
Get the current texture parameter value from a Material Instance
```

<a id="sym-1060071"></a>

## UMaterialEditingLibrary::SetMaterialInstanceSparseVolumeTextureParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 448 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceSparseVolumeTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,USparseVolumeTexture * Value,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057478)

Комментарий исходника

```
Set the texture parameter value for a Material Instance
```

<a id="sym-1060072"></a>

## UMaterialEditingLibrary::GetMaterialInstanceVectorParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 453 · prototype

```
UE_API FLinearColor UMaterialEditingLibrary::GetMaterialInstanceVectorParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057479)

Комментарий исходника

```
Get the current vector parameter value from a Material Instance
```

<a id="sym-1060073"></a>

## UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 457 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,FLinearColor Value,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057480)

Комментарий исходника

```
Set the vector parameter value for a Material Instance
```

<a id="sym-1060074"></a>

## UMaterialEditingLibrary::GetMaterialInstanceStaticSwitchParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 461 · prototype

```
UE_API bool UMaterialEditingLibrary::GetMaterialInstanceStaticSwitchParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057481)

Комментарий исходника

```
Get the current static switch parameter value from a Material Instance
```

<a id="sym-1060075"></a>

## UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 465 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,bool Value,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter,bool bUpdateMaterialInstance=true)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057482)

Комментарий исходника

```
Set the static switch parameter value for a Material Instance
```

<a id="sym-1060076"></a>

## UMaterialEditingLibrary::IsMaterialInstanceParameterOverridden

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 475 · prototype

```
UE_API bool UMaterialEditingLibrary::IsMaterialInstanceParameterOverridden(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057483)

Комментарий исходника

```
Check whether a parameter is overridden in this Material Instance.
@param	Instance		Material Instance to query
@param	ParameterName	Name of the parameter
@param	Association		Parameter association type
@return Whether the parameter is overridden in this instance
```

<a id="sym-1060077"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParameterOverride

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 486 · prototype

```
UE_API bool UMaterialEditingLibrary::SetMaterialInstanceParameterOverride(UMaterialInstanceConstant * Instance,FName ParameterName,bool bOverride,EMaterialParameterAssociation Association=EMaterialParameterAssociation::GlobalParameter)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057484)

Комментарий исходника

```
Set whether a parameter override is enabled in this Material Instance.
@param	Instance		Material Instance to modify
@param	ParameterName	Name of the parameter
@param	bOverride		Whether the parameter should be overridden
@param	Association		Parameter association type
@return Whether the operation succeeded (false if Instance is null or the parameter was not found)
```

<a id="sym-1060078"></a>

## UMaterialEditingLibrary::UpdateMaterialInstance

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 490 · prototype

```
UE_API void UMaterialEditingLibrary::UpdateMaterialInstance(UMaterialInstanceConstant * Instance)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057488)

Комментарий исходника

```
Called after making modifications to a Material Instance to recompile shaders etc.
```

<a id="sym-1060079"></a>

## UMaterialEditingLibrary::GetChildInstances

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 494 · prototype

```
UE_API void UMaterialEditingLibrary::GetChildInstances(UMaterialInterface * Parent,TArray<FAssetData> & ChildInstances)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057489)

Комментарий исходника

```
Gets all direct child mat instances
```

<a id="sym-1060080"></a>

## UMaterialEditingLibrary::GetMaterialsReferencingFunction

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 498 · prototype

```
UE_API void UMaterialEditingLibrary::GetMaterialsReferencingFunction(UMaterialFunction * InFunction,TArray<FAssetData> & OutMaterials)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057490)

Комментарий исходника

```
Gets all materials that use a material function
```

<a id="sym-1060081"></a>

## UMaterialEditingLibrary::GetScalarParameterNames

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 502 · prototype

```
UE_API void UMaterialEditingLibrary::GetScalarParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057491)

Комментарий исходника

```
Gets all scalar parameter names
```

<a id="sym-1060082"></a>

## UMaterialEditingLibrary::GetVectorParameterNames

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 506 · prototype

```
UE_API void UMaterialEditingLibrary::GetVectorParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057492)

Комментарий исходника

```
Gets all vector parameter names
```

<a id="sym-1060083"></a>

## UMaterialEditingLibrary::GetTextureParameterNames

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 510 · prototype

```
UE_API void UMaterialEditingLibrary::GetTextureParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057493)

Комментарий исходника

```
Gets all texture parameter names
```

<a id="sym-1060084"></a>

## UMaterialEditingLibrary::GetStaticSwitchParameterNames

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 514 · prototype

```
UE_API void UMaterialEditingLibrary::GetStaticSwitchParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057494)

Комментарий исходника

```
Gets all static switch parameter names
```

<a id="sym-1060085"></a>

## UMaterialEditingLibrary::GetScalarParameterSource

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 524 · prototype

```
UE_API bool UMaterialEditingLibrary::GetScalarParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057496)

Комментарий исходника

```
Returns the path of the asset where the parameter originated, as well as true/false if it was found
@param	Material	The material or material instance you want to look up a parameter from
@param	ParameterName		The parameter name
@param	ParameterSource		The soft object path of the asset the parameter originates in 
@return	Whether or not the parameter was found in this material
```

<a id="sym-1060086"></a>

## UMaterialEditingLibrary::GetVectorParameterSource

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 534 · prototype

```
UE_API bool UMaterialEditingLibrary::GetVectorParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057497)

Комментарий исходника

```
Returns the path of the asset where the parameter originated, as well as true/false if it was found
@param	Material	The material or material instance you want to look up a parameter from
@param	ParameterName		The parameter name
@param	ParameterSource		The soft object path of the asset the parameter originates in
@return	Whether or not the parameter was found in this material
```

<a id="sym-1060087"></a>

## UMaterialEditingLibrary::GetTextureParameterSource

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 544 · prototype

```
UE_API bool UMaterialEditingLibrary::GetTextureParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057498)

Комментарий исходника

```
Returns the path of the asset where the parameter originated, as well as true/false if it was found
@param	Material	The material or material instance you want to look up a parameter from
@param	ParameterName		The parameter name
@param	ParameterSource		The soft object path of the asset the parameter originates in
@return	Whether or not the parameter was found in this material
```

<a id="sym-1060088"></a>

## UMaterialEditingLibrary::RenameMaterialParameterGroup

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 566 · prototype

```
UE_API bool UMaterialEditingLibrary::RenameMaterialParameterGroup(UMaterial * Material,const FName OldGroupName,const FName NewGroupName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057500)

Комментарий исходника

```
Renames a material parameter group within the specified material.

This function allows you to rename an existing parameter group in a material.
It iterates all parameters within the material, finds all the one belonging
to the `OldGroupName` group and switches those parameters to be in the `NewGroupName`
group.  This function only affects parameters that belong to the specified group.   
To remove the groups from the parameters the new group name can be 'None'.  If the 
OldGroupName does not exist in the material, the function will return false.   If 
the NewGroupName already exists, the parameters will be "merged" into the existing group.

@param Material       The material asset in which the parameter group resides.
@param OldGroupName   The current name of the parameter group to rename.
@param NewGroupName   The new name to assign to the parameter group.

@return true if the rename operation was successful; false otherwise.

@see RenameMaterialFunctionParameterGroup
```

<a id="sym-1060089"></a>

## UMaterialEditingLibrary::RenameMaterialFunctionParameterGroup

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 588 · prototype

```
UE_API bool UMaterialEditingLibrary::RenameMaterialFunctionParameterGroup(UMaterialFunctionInterface * MaterialFunction,const FName OldGroupName,const FName NewGroupName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057501)

Комментарий исходника

```
Renames a material parameter group within the specified material function.

This function allows you to rename an existing parameter group in a material function.
It iterates all parameters within the material function, finds all the one belonging
to the `OldGroupName` group and switches those parameters to be in the `NewGroupName`
group.  This function only affects parameters that belong to the specified group.
To remove the groups from the parameters the new group name can be 'None'.  If the 
OldGroupName does not exist in the material, the function will return false.   If the 
NewGroupName already exists, the parameters will be "merged" into the existing group.

@param MaterialFunction	The material function asset in which the parameter group resides.
@param OldGroupName		The current name of the parameter group to rename.
@param NewGroupName		The new name to assign to the parameter group.

@return true if the rename operation was successful; false otherwise.

@see RenameMaterialParameterGroup
```

<a id="sym-1060090"></a>

## UMaterialEditingLibrary::GetStaticSwitchParameterSource

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 598 · prototype

```
UE_API bool UMaterialEditingLibrary::GetStaticSwitchParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057502)

Комментарий исходника

```
Returns the path of the asset where the parameter originated, as well as true/false if it was found
@param	Material	The material or material instance you want to look up a parameter from
@param	ParameterName		The parameter name
@param	ParameterSource		The soft object path of the asset the parameter originates in
@return	Whether or not the parameter was found in this material
```

<a id="sym-1060091"></a>

## UMaterialEditingLibrary::GetNumShaderTypes

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 602 · prototype

```
UE_API int32 UMaterialEditingLibrary::GetNumShaderTypes(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057503)

Комментарий исходника

```
Returns the number of shader types (including pipeline shader types) for the given material.
```

<a id="sym-1060092"></a>

## UMaterialEditingLibrary::ListShaders

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 606 · prototype

```
UE_API TArray<FDebugShaderInfo> UMaterialEditingLibrary::ListShaders(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057505)

Комментарий исходника

```
Returns a list of all the shaders contained in this material.
```

<a id="sym-1060093"></a>

## UMaterialEditingLibrary::GetStatistics

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 610 · prototype

```
UE_API FMaterialStatistics UMaterialEditingLibrary::GetStatistics(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057506)

Комментарий исходника

```
Returns statistics about the given material
```

<a id="sym-1060094"></a>

## UMaterialEditingLibrary::GetNaniteOverrideMaterial

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 614 · prototype

```
UE_API UMaterialInterface * UMaterialEditingLibrary::GetNaniteOverrideMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057507)

Комментарий исходника

```
Returns any nanite override material for the given material
```

<a id="sym-1060095"></a>

## UMaterialEditingLibrary::RecompileMaterialInternal

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 617 · prototype

```
void UMaterialEditingLibrary::RecompileMaterialInternal(const TArray<UMaterial * > & Material,const FOnItemComplete * OnItemComplete)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057441)

<a id="sym-1060096"></a>

## UMaterialEditingLibrary::UpdateMaterialFunctionInternal

Source/Editor/MaterialEditor/Public/MaterialEditingLibrary.h, строка 618 · prototype

```
void UMaterialEditingLibrary::UpdateMaterialFunctionInternal(FMaterialUpdateContext & UpdateContext,UMaterialFunctionInterface * MaterialFunction,UMaterial * PreviewMaterial)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057465)

<a id="sym-1060097"></a>

## FPreviewViewport::FPreviewViewport

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 36 · prototype

```
FPreviewViewport::FPreviewViewport(class UMaterialGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058641)

<a id="sym-1060098"></a>

## FPreviewViewport::~FPreviewViewport

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 37 · prototype

```
FPreviewViewport::~FPreviewViewport()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058642)

<a id="sym-1060099"></a>

## FPreviewViewport::Paint

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 40 · prototype

```
TUniquePtr<UE::Slate::FPaintScope> FPreviewViewport::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058644)

Комментарий исходника

```
ISlateViewport interface
```

<a id="sym-1060100"></a>

## FPreviewViewport::GetSize

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 41 · prototype

```
FIntPoint FPreviewViewport::GetSize() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058645)

<a id="sym-1060101"></a>

## FPreviewViewport::GetViewportRenderTargetTexture

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 42 · function

```
class:FSlateShaderResource * FPreviewViewport::GetViewportRenderTargetTexture() const
```

AST · строки 42–42

```
42 Возвращает NULL
```

<a id="sym-1060102"></a>

## FPreviewViewport::RequiresVsync

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 43 · function

```
bool FPreviewViewport::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1060103"></a>

## FPreviewViewport::OnMouseMove

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 44 · prototype

```
FReply FPreviewViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058646)

<a id="sym-1060104"></a>

## FPreviewViewport::OnMouseEnter

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 45 · prototype

```
void FPreviewViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058647)

<a id="sym-1060105"></a>

## FPreviewViewport::OnMouseLeave

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 46 · prototype

```
void FPreviewViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058648)

<a id="sym-1060106"></a>

## FPreviewViewport::UpdatePreviewNodeRenderProxy

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 58 · prototype

```
void FPreviewViewport::UpdatePreviewNodeRenderProxy()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058649)

Комментарий исходника

```
Updates the expression preview render proxy from a graph node
```

<a id="sym-1060107"></a>

## FPreviewElement::FPreviewElement

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 64 · prototype

```
FPreviewElement::FPreviewElement()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058650)

<a id="sym-1060108"></a>

## FPreviewElement::~FPreviewElement

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 65 · prototype

```
FPreviewElement::~FPreviewElement()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058651)

<a id="sym-1060109"></a>

## FPreviewElement::BeginRenderingCanvas

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 78 · prototype

```
bool FPreviewElement::BeginRenderingCanvas(const FIntRect & InCanvasRect,const FIntRect & InClippingRect,UMaterialGraphNode * InGraphNode,bool bInIsRealtime,bool bInShouldReadback)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058653)

Комментарий исходника

```
Sets up the canvas for rendering

@param	InCanvasRect			Size of the canvas tile
@param	InClippingRect			How to clip the canvas tile
@param	InGraphNode				The graph node for the material preview
@param	bInIsRealtime			Whether preview is using realtime values
@param	bInShouldReadback		Whether we should readback the render target data or not

@return	Whether there is anything to render
```

<a id="sym-1060110"></a>

## FPreviewElement::UpdateExpressionPreview

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 83 · prototype

```
void FPreviewElement::UpdateExpressionPreview(UMaterialGraphNode * PreviewNode)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058655)

Комментарий исходника

```
Updates the expression preview render proxy from a graph node on the render thread
```

<a id="sym-1060111"></a>

## FPreviewElement::GetReadbackValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 88 · prototype

```
TOptional<FLinearColor> FPreviewElement::GetReadbackValue(const FVector2D & UV) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058657)

Комментарий исходника

```
Returns the readback value at the provided coordinated, unset if no readback data existss.
```

<a id="sym-1060112"></a>

## FPreviewElement::ClearReadback

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 93 · prototype

```
void FPreviewElement::ClearReadback()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058658)

Комментарий исходника

```
Clear any pending readbacks that may be in flight to ensure we don't read stale data later.
```

<a id="sym-1060113"></a>

## FPreviewElement::Draw_RenderThread

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 99 · prototype

```
void FPreviewElement::Draw_RenderThread(FRDGBuilder & GraphBuilder,const FDrawPassInputs & Inputs)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058660)

Комментарий исходника

```
ICustomSlateElement interface
```

<a id="sym-1060114"></a>

## FPreviewElement::Readback_RenderThread

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 101 · prototype

```
void FPreviewElement::Readback_RenderThread(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058661)

<a id="sym-1060115"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 129 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-1060116"></a>

## SGraphNodeMaterialBase::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 135 · function

```
SGraphNodeMaterialBase::SLATE_BEGIN_ARGS(SGraphNodeMaterialBase)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1060117"></a>

## SGraphNodeMaterialBase::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 136 · prototype

```
SGraphNodeMaterialBase::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060118"></a>

## SGraphNodeMaterialBase::CreatePinWidgets

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 141 · prototype

```
UE_API void SGraphNodeMaterialBase::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058663)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1060119"></a>

## SGraphNodeMaterialBase::MoveTo

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 145 · prototype

```
UE_API void SGraphNodeMaterialBase::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058664)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1060120"></a>

## SGraphNodeMaterialBase::GetMaterialGraphNode

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 148 · function

```
UMaterialGraphNode * SGraphNodeMaterialBase::GetMaterialGraphNode() const
```

AST · строки 148–148

```
148 Возвращает MaterialNode
```

<a id="sym-1060121"></a>

## SGraphNodeMaterialBase::PopulateMetaTag

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 151 · prototype

```
UE_API void SGraphNodeMaterialBase::PopulateMetaTag(class FGraphNodeMetaData * TagMeta) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058678)

Комментарий исходника

```
Populate a meta data tag with information about this graph node
```

<a id="sym-1060122"></a>

## SGraphNodeMaterialBase::AddPin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 155 · prototype

```
UE_API void SGraphNodeMaterialBase::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058665)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1060123"></a>

## SGraphNodeMaterialBase::CreateBelowPinControls

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 156 · prototype

```
UE_API void SGraphNodeMaterialBase::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058666)

<a id="sym-1060124"></a>

## SGraphNodeMaterialBase::CreateTitleRightWidget

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 157 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeMaterialBase::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058667)

<a id="sym-1060125"></a>

## SGraphNodeMaterialBase::CreateNodeContentArea

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 159 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeMaterialBase::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058668)

<a id="sym-1060126"></a>

## SGraphNodeMaterialBase::OnAdvancedViewChanged

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 160 · prototype

```
UE_API void SGraphNodeMaterialBase::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058669)

<a id="sym-1060127"></a>

## SGraphNodeMaterialBase::CreatePreviewWidget

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 164 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeMaterialBase::CreatePreviewWidget()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058670)

Комментарий исходника

```
Creates a preview viewport if necessary
```

<a id="sym-1060128"></a>

## SGraphNodeMaterialBase::ExpressionPreviewVisibility

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 167 · prototype

```
UE_API EVisibility SGraphNodeMaterialBase::ExpressionPreviewVisibility() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058673)

Комментарий исходника

```
Returns visibility of Expression Preview viewport
```

<a id="sym-1060129"></a>

## SGraphNodeMaterialBase::ExpressionPreviewOverlayText

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 170 · prototype

```
UE_API FText SGraphNodeMaterialBase::ExpressionPreviewOverlayText() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058671)

Комментарий исходника

```
Returns text to over lay over the expression preview viewport
```

<a id="sym-1060130"></a>

## SGraphNodeMaterialBase::ExpressionPreviewValueText

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 173 · prototype

```
UE_API FText SGraphNodeMaterialBase::ExpressionPreviewValueText() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058672)

Комментарий исходника

```
Returns text to over lay as the tooltip value text
```

<a id="sym-1060131"></a>

## SGraphNodeMaterialBase::OnTogglePreviewClicked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 176 · prototype

```
UE_API FReply SGraphNodeMaterialBase::OnTogglePreviewClicked()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058674)

Комментарий исходника

```
Called when we click to preview node button
```

<a id="sym-1060132"></a>

## SGraphNodeMaterialBase::OnExpressionPreviewChanged

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 179 · prototype

```
UE_API void SGraphNodeMaterialBase::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058675)

Комментарий исходника

```
Show/hide Expression Preview
```

<a id="sym-1060133"></a>

## SGraphNodeMaterialBase::IsExpressionPreviewChecked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 182 · prototype

```
UE_API ECheckBoxState SGraphNodeMaterialBase::IsExpressionPreviewChecked() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058676)

Комментарий исходника

```
hidden == unchecked, shown == checked
```

<a id="sym-1060134"></a>

## SGraphNodeMaterialBase::GetExpressionPreviewArrow

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialBase.h, строка 185 · prototype

```
UE_API const FSlateBrush * SGraphNodeMaterialBase::GetExpressionPreviewArrow() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058677)

Комментарий исходника

```
Up when shown, down when hidden
```

<a id="sym-1060135"></a>

## SGraphNodeMaterialComposite::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 23 · function

```
SGraphNodeMaterialComposite::SLATE_BEGIN_ARGS(SGraphNodeMaterialComposite)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1060136"></a>

## SGraphNodeMaterialComposite::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 24 · prototype

```
SGraphNodeMaterialComposite::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060137"></a>

## SGraphNodeMaterialComposite::UpdateGraphNode

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 29 · prototype

```
UE_API void SGraphNodeMaterialComposite::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058683)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1060138"></a>

## SGraphNodeMaterialComposite::GetComplexTooltip

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 30 · prototype

```
UE_API TSharedPtr<SToolTip> SGraphNodeMaterialComposite::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058685)

<a id="sym-1060139"></a>

## SGraphNodeMaterialComposite::MoveTo

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 34 · prototype

```
UE_API void SGraphNodeMaterialComposite::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058682)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1060140"></a>

## SGraphNodeMaterialComposite::GetInnerGraph

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 37 · prototype

```
UE_API UEdGraph * SGraphNodeMaterialComposite::GetInnerGraph() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058684)

<a id="sym-1060141"></a>

## SGraphNodeMaterialComposite::GetPreviewCornerText

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 40 · prototype

```
UE_API FText SGraphNodeMaterialComposite::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058687)

<a id="sym-1060142"></a>

## SGraphNodeMaterialComposite::GetTooltipTextForNode

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 41 · prototype

```
UE_API FText SGraphNodeMaterialComposite::GetTooltipTextForNode() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058688)

<a id="sym-1060143"></a>

## SGraphNodeMaterialComposite::CreateNodeBody

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialComposite.h, строка 43 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeMaterialComposite::CreateNodeBody()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058689)

<a id="sym-1060144"></a>

## FConvertDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 26 · prototype

```
FConvertDragDropOp::DRAG_DROP_OPERATOR_TYPE(FConvertDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1060145"></a>

## FConvertDragDropOp::OnDrop

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 31 · prototype

```
void FConvertDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058691)

Комментарий исходника

```
~ Begin FDragDropOperation interface
```

<a id="sym-1060146"></a>

## FConvertDragDropOp::OnDragged

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 32 · prototype

```
void FConvertDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058692)

<a id="sym-1060147"></a>

## FConvertDragDropOp::GetSourcePin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 35 · prototype

```
TSharedPtr<SConvertInnerPin> FConvertDragDropOp::GetSourcePin() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058693)

<a id="sym-1060148"></a>

## FConvertDragDropOp::GetScreenPosition

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 36 · prototype

```
UE::Slate::FDeprecateVector2DResult FConvertDragDropOp::GetScreenPosition() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058694)

<a id="sym-1060149"></a>

## SMaterialExpressionConvertGraphPin::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 50 · function

```
SMaterialExpressionConvertGraphPin::SLATE_BEGIN_ARGS(SMaterialExpressionConvertGraphPin)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1060150"></a>

## SMaterialExpressionConvertGraphPin::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 51 · prototype

```
SMaterialExpressionConvertGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060151"></a>

## SMaterialExpressionConvertGraphPin::CreateInnerPins

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 55 · prototype

```
void SMaterialExpressionConvertGraphPin::CreateInnerPins(TSharedRef<SGraphNodeMaterialConvert> InOwningGraphNodeWidget)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058696)

<a id="sym-1060152"></a>

## SMaterialExpressionConvertGraphPin::GetInnerPins

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 57 · function

```
const TArray<TSharedRef<SConvertInnerPin>> & SMaterialExpressionConvertGraphPin::GetInnerPins() const
```

Границы Ctags · строки 57–57

```
57 Возвращает InnerPins
```

<a id="sym-1060153"></a>

## SMaterialExpressionConvertGraphPin::IsHoveredOverPrimaryPin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 59 · prototype

```
bool SMaterialExpressionConvertGraphPin::IsHoveredOverPrimaryPin() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058697)

<a id="sym-1060154"></a>

## SConvertInnerPin::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 74 · function

```
SConvertInnerPin::SLATE_BEGIN_ARGS(SConvertInnerPin)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1060155"></a>

## SConvertInnerPin::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 75 · prototype

```
SConvertInnerPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060156"></a>

## SConvertInnerPin::OnPaint

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 87 · prototype

```
int32 SConvertInnerPin::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058699)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-1060157"></a>

## SConvertInnerPin::OnMouseButtonDown

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 96 · prototype

```
FReply SConvertInnerPin::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058700)

<a id="sym-1060158"></a>

## SConvertInnerPin::OnMouseButtonUp

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 97 · prototype

```
FReply SConvertInnerPin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058701)

<a id="sym-1060159"></a>

## SConvertInnerPin::OnDragDetected

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 98 · prototype

```
FReply SConvertInnerPin::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058702)

<a id="sym-1060160"></a>

## SConvertInnerPin::OnDrop

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 99 · prototype

```
FReply SConvertInnerPin::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058703)

<a id="sym-1060161"></a>

## SConvertInnerPin::GetPinBrush

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 102 · prototype

```
const FSlateBrush * SConvertInnerPin::GetPinBrush() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058704)

<a id="sym-1060162"></a>

## SConvertInnerPin::CancelDragDrop

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 103 · prototype

```
void SConvertInnerPin::CancelDragDrop()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058705)

<a id="sym-1060163"></a>

## SConvertInnerPin::GetPinCenterAbsolute

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 104 · prototype

```
UE::Slate::FDeprecateVector2DResult SConvertInnerPin::GetPinCenterAbsolute() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058706)

<a id="sym-1060164"></a>

## SConvertInnerPin::AddConnection

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 107 · prototype

```
void SConvertInnerPin::AddConnection(TSharedPtr<SConvertInnerPin> InOtherPin)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058707)

Комментарий исходника

```
Adds a connection to WeakConnectedPins
```

<a id="sym-1060165"></a>

## SConvertInnerPin::RemoveConnection

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 110 · prototype

```
void SConvertInnerPin::RemoveConnection(TSharedPtr<SConvertInnerPin> InOtherPin)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058708)

Комментарий исходника

```
Removes a connection from WeakConnectedPins
```

<a id="sym-1060166"></a>

## SConvertInnerPin::RemoveAllConnections

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 113 · prototype

```
void SConvertInnerPin::RemoveAllConnections()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058709)

Комментарий исходника

```
Clears WeakConnectedPins
```

<a id="sym-1060167"></a>

## SConvertInnerPin::BreakConnections

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 116 · prototype

```
void SConvertInnerPin::BreakConnections()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058710)

Комментарий исходника

```
Calls into the owning node to break connections and refresh the material node
```

<a id="sym-1060168"></a>

## SConvertInnerPin::GetDefaultValueVisibility

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 118 · prototype

```
EVisibility SConvertInnerPin::GetDefaultValueVisibility() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058711)

<a id="sym-1060169"></a>

## SConvertInnerPin::GetDefaultValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 119 · prototype

```
TOptional<float> SConvertInnerPin::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058712)

<a id="sym-1060170"></a>

## SConvertInnerPin::SetDefaultValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 120 · prototype

```
void SConvertInnerPin::SetDefaultValue(float InDefaultValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058713)

<a id="sym-1060171"></a>

## SConvertInnerPin::GetPinNameVisibility

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 122 · prototype

```
EVisibility SConvertInnerPin::GetPinNameVisibility() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058714)

<a id="sym-1060172"></a>

## SConvertInnerPin::GetPinName

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 123 · prototype

```
FText SConvertInnerPin::GetPinName() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058715)

<a id="sym-1060173"></a>

## SConvertInnerPin::IsInputPin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 125 · function

```
bool SConvertInnerPin::IsInputPin() const
```

AST · строки 125–125

```
125 Возвращает bIsInputPin
```

<a id="sym-1060174"></a>

## SConvertInnerPin::GetPinIndex

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 126 · function

```
int32 SConvertInnerPin::GetPinIndex() const
```

AST · строки 126–126

```
126 Возвращает PinIndex
```

<a id="sym-1060175"></a>

## SConvertInnerPin::GetComponentIndex

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 127 · function

```
int32 SConvertInnerPin::GetComponentIndex() const
```

AST · строки 127–127

```
127 Возвращает ComponentIndex
```

<a id="sym-1060176"></a>

## SGraphNodeMaterialConvert::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 149 · function

```
SGraphNodeMaterialConvert::SLATE_BEGIN_ARGS(SGraphNodeMaterialConvert)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1060177"></a>

## SGraphNodeMaterialConvert::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 150 · prototype

```
SGraphNodeMaterialConvert::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060178"></a>

## SGraphNodeMaterialConvert::CreatePinWidgets

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 155 · prototype

```
UE_API void SGraphNodeMaterialConvert::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058717)

Комментарий исходника

```
Begin SGraphNode interface
```

<a id="sym-1060179"></a>

## SGraphNodeMaterialConvert::CreatePinWidget

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 156 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNodeMaterialConvert::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058718)

<a id="sym-1060180"></a>

## SGraphNodeMaterialConvert::AddPin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 157 · prototype

```
UE_API void SGraphNodeMaterialConvert::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058719)

<a id="sym-1060181"></a>

## SGraphNodeMaterialConvert::CreateInputSideAddButton

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 159 · prototype

```
UE_API void SGraphNodeMaterialConvert::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058720)

<a id="sym-1060182"></a>

## SGraphNodeMaterialConvert::CreateOutputSideAddButton

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 160 · prototype

```
UE_API void SGraphNodeMaterialConvert::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058721)

<a id="sym-1060183"></a>

## SGraphNodeMaterialConvert::IsAddPinButtonVisible

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 161 · prototype

```
UE_API EVisibility SGraphNodeMaterialConvert::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058722)

<a id="sym-1060184"></a>

## SGraphNodeMaterialConvert::OnAddInputPinClicked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 164 · prototype

```
UE_API FReply SGraphNodeMaterialConvert::OnAddInputPinClicked()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058723)

<a id="sym-1060185"></a>

## SGraphNodeMaterialConvert::OnAddOutputPinClicked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 165 · prototype

```
UE_API FReply SGraphNodeMaterialConvert::OnAddOutputPinClicked()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058724)

<a id="sym-1060186"></a>

## SGraphNodeMaterialConvert::CreateAddPinContextMenu

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 167 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeMaterialConvert::CreateAddPinContextMenu(bool bInputPin)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058725)

<a id="sym-1060187"></a>

## SGraphNodeMaterialConvert::AddNewPin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 168 · prototype

```
UE_API void SGraphNodeMaterialConvert::AddNewPin(bool bInputPin,EMaterialExpressionConvertType ConvertType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058726)

<a id="sym-1060188"></a>

## SGraphNodeMaterialConvert::OnPaint

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 171 · prototype

```
UE_API int32 SGraphNodeMaterialConvert::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058727)

Комментарий исходника

```
Begin SWidget Interface
```

<a id="sym-1060189"></a>

## SGraphNodeMaterialConvert::FormConnection

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 182 · prototype

```
UE_API void SGraphNodeMaterialConvert::FormConnection(TSharedPtr<SConvertInnerPin> InnerPinA,TSharedPtr<SConvertInnerPin> InnerPinB)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058728)

<a id="sym-1060190"></a>

## SGraphNodeMaterialConvert::BreakConnections

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 183 · prototype

```
UE_API void SGraphNodeMaterialConvert::BreakConnections(TSharedPtr<SConvertInnerPin> InnerPin)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058730)

<a id="sym-1060191"></a>

## SGraphNodeMaterialConvert::GetDefaultValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 185 · prototype

```
UE_API TOptional<float> SGraphNodeMaterialConvert::GetDefaultValue(TSharedPtr<const SConvertInnerPin> InnerPin) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058732)

<a id="sym-1060192"></a>

## SGraphNodeMaterialConvert::SetDefaultValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 186 · prototype

```
UE_API void SGraphNodeMaterialConvert::SetDefaultValue(TSharedPtr<SConvertInnerPin> InnerPin,const float InDefaultValue)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058733)

<a id="sym-1060193"></a>

## SGraphNodeMaterialConvert::SetCurrentDragDropOp

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 188 · function

```
void SGraphNodeMaterialConvert::SetCurrentDragDropOp(TSharedPtr<FConvertDragDropOp> InDragDropOp)
```

Выполняет присваивание CurrentDragDropOp из InDragDropOp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в CurrentDragDropOp значение InDragDropOp
```

<a id="sym-1060194"></a>

## SGraphNodeMaterialConvert::GetCurrentDragDropOp

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 189 · function

```
TSharedPtr<FConvertDragDropOp> SGraphNodeMaterialConvert::GetCurrentDragDropOp() const
```

AST · строки 189–189

```
189 Возвращает CurrentDragDropOp
```

<a id="sym-1060195"></a>

## SGraphNodeMaterialConvert::GetInnerPin

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 192 · prototype

```
UE_API TSharedPtr<SConvertInnerPin> SGraphNodeMaterialConvert::GetInnerPin(bool bInputPin,const int32 InPinIndex,const int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058734)

<a id="sym-1060196"></a>

## SGraphNodeMaterialConvert::MakeConnectionCurve

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialConvert.h, строка 193 · prototype

```
UE_API void SGraphNodeMaterialConvert::MakeConnectionCurve(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,const FVector2f & InCurveStart,const FVector2f & InCurveEnd) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058735)

<a id="sym-1060197"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 17 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1060198"></a>

## SGraphNodeMaterialCustom::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 23 · function

```
SGraphNodeMaterialCustom::SLATE_BEGIN_ARGS(SGraphNodeMaterialCustom)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1060199"></a>

## SGraphNodeMaterialCustom::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 24 · prototype

```
SGraphNodeMaterialCustom::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060200"></a>

## SGraphNodeMaterialCustom::GetMaterialGraphNode

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 28 · function

```
UMaterialGraphNode * SGraphNodeMaterialCustom::GetMaterialGraphNode() const
```

AST · строки 28–28

```
28 Возвращает MaterialNode
```

<a id="sym-1060201"></a>

## SGraphNodeMaterialCustom::GetHlslText

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 30 · prototype

```
UE_API FText SGraphNodeMaterialCustom::GetHlslText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1060202"></a>

## SGraphNodeMaterialCustom::OnCustomHlslTextCommited

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 31 · prototype

```
UE_API void SGraphNodeMaterialCustom::OnCustomHlslTextCommited(const FText & InText,ETextCommit::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1060203"></a>

## SGraphNodeMaterialCustom::CreateBelowPinControls

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 35 · prototype

```
UE_API void SGraphNodeMaterialCustom::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058737)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1060204"></a>

## SGraphNodeMaterialCustom::CreateAdvancedViewArrow

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 36 · prototype

```
UE_API void SGraphNodeMaterialCustom::CreateAdvancedViewArrow(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058740)

<a id="sym-1060205"></a>

## SGraphNodeMaterialCustom::AdvancedViewArrowVisibility

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 37 · prototype

```
UE_API EVisibility SGraphNodeMaterialCustom::AdvancedViewArrowVisibility() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058741)

<a id="sym-1060206"></a>

## SGraphNodeMaterialCustom::OnAdvancedViewChanged

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 38 · prototype

```
UE_API void SGraphNodeMaterialCustom::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058742)

<a id="sym-1060207"></a>

## SGraphNodeMaterialCustom::IsAdvancedViewChecked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 39 · prototype

```
UE_API ECheckBoxState SGraphNodeMaterialCustom::IsAdvancedViewChecked() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058743)

<a id="sym-1060208"></a>

## SGraphNodeMaterialCustom::GetAdvancedViewArrow

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 40 · prototype

```
UE_API const FSlateBrush * SGraphNodeMaterialCustom::GetAdvancedViewArrow() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058744)

<a id="sym-1060209"></a>

## SGraphNodeMaterialCustom::CodeVisibility

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 44 · prototype

```
UE_API EVisibility SGraphNodeMaterialCustom::CodeVisibility() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058738)

<a id="sym-1060210"></a>

## SGraphNodeMaterialCustom::PixelDiscardVisibility

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialCustom.h, строка 45 · prototype

```
UE_API EVisibility SGraphNodeMaterialCustom::PixelDiscardVisibility() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058739)

<a id="sym-1060211"></a>

## SMaterialExpressionOperatorGraphPin::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 18 · function

```
SMaterialExpressionOperatorGraphPin::SLATE_BEGIN_ARGS(SMaterialExpressionOperatorGraphPin)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1060212"></a>

## SMaterialExpressionOperatorGraphPin::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 19 · prototype

```
SMaterialExpressionOperatorGraphPin::SLATE_ARGUMENT(int32,ArrayIndex)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1060213"></a>

## SMaterialExpressionOperatorGraphPin::GetDefaultValueWidget

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 26 · prototype

```
TSharedRef<SWidget> SMaterialExpressionOperatorGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058746)

<a id="sym-1060214"></a>

## SMaterialExpressionOperatorGraphPin::GetNumericValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 27 · prototype

```
TOptional<NumericType> SMaterialExpressionOperatorGraphPin::GetNumericValue() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058747)

<a id="sym-1060215"></a>

## SMaterialExpressionOperatorGraphPin::SetNumericValue

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 28 · prototype

```
void SMaterialExpressionOperatorGraphPin::SetNumericValue(NumericType NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058748)

<a id="sym-1060216"></a>

## SGraphNodeMaterialOperator::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 39 · function

```
SGraphNodeMaterialOperator::SLATE_BEGIN_ARGS(SGraphNodeMaterialOperator)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1060217"></a>

## SGraphNodeMaterialOperator::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 40 · prototype

```
SGraphNodeMaterialOperator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060218"></a>

## SGraphNodeMaterialOperator::CreateBelowPinControls

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 46 · prototype

```
UE_API void SGraphNodeMaterialOperator::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058751)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1060219"></a>

## SGraphNodeMaterialOperator::CreatePinWidget

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 47 · prototype

```
UE_API TSharedPtr<SGraphPin> SGraphNodeMaterialOperator::CreatePinWidget(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058752)

<a id="sym-1060220"></a>

## SGraphNodeMaterialOperator::SetDefaultTitleAreaWidget

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 48 · prototype

```
UE_API void SGraphNodeMaterialOperator::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058753)

<a id="sym-1060221"></a>

## SGraphNodeMaterialOperator::GetMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 53 · prototype

```
UE_API UMaterialExpressionOperator * SGraphNodeMaterialOperator::GetMaterialExpression() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058750)

Комментарий исходника

```
Get the Material Expression
```

<a id="sym-1060222"></a>

## SGraphNodeMaterialOperator::OnAddPinClicked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 56 · prototype

```
UE_API FReply SGraphNodeMaterialOperator::OnAddPinClicked()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058754)

Комментарий исходника

```
Event for adding a pin
```

<a id="sym-1060223"></a>

## SGraphNodeMaterialOperator::OnOperatorMenuClicked

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 62 · prototype

```
UE_API FReply SGraphNodeMaterialOperator::OnOperatorMenuClicked()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058756)

Комментарий исходника

```
Event for Operator Selection Menu
```

<a id="sym-1060224"></a>

## SGraphNodeMaterialOperator::BuildOperatorMenu

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 65 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeMaterialOperator::BuildOperatorMenu()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058755)

Комментарий исходника

```
Create Operator Selection Menu
```

<a id="sym-1060225"></a>

## SGraphNodeMaterialOperator::OnOperatorMenuSelected

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 68 · prototype

```
UE_API void SGraphNodeMaterialOperator::OnOperatorMenuSelected(EMaterialExpressionOperatorKind NewKind)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058757)

Комментарий исходника

```
Event for selecting operator
```

<a id="sym-1060226"></a>

## SGraphNodeMaterialOperator::GetOperatorDisplayName

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialOperator.h, строка 71 · prototype

```
UE_API FText SGraphNodeMaterialOperator::GetOperatorDisplayName() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058758)

Комментарий исходника

```
Get Operator Display Name
```

<a id="sym-1060227"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialResult.h, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1060228"></a>

## SGraphNodeMaterialResult::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialResult.h, строка 24 · function

```
SGraphNodeMaterialResult::SLATE_BEGIN_ARGS(SGraphNodeMaterialResult)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1060229"></a>

## SGraphNodeMaterialResult::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialResult.h, строка 25 · prototype

```
SGraphNodeMaterialResult::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060230"></a>

## SGraphNodeMaterialResult::CreatePinWidgets

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialResult.h, строка 30 · prototype

```
UE_API void SGraphNodeMaterialResult::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058760)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1060231"></a>

## SGraphNodeMaterialResult::PopulateMetaTag

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialResult.h, строка 31 · prototype

```
UE_API void SGraphNodeMaterialResult::PopulateMetaTag(FGraphNodeMetaData * TagMeta) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058762)

<a id="sym-1060232"></a>

## SGraphNodeMaterialResult::MoveTo

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialNodes/SGraphNodeMaterialResult.h, строка 35 · prototype

```
UE_API void SGraphNodeMaterialResult::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058761)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1060233"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialPins/SGraphPinMaterialInput.h, строка 17 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1060234"></a>

## SGraphPinMaterialInput::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialPins/SGraphPinMaterialInput.h, строка 23 · function

```
SGraphPinMaterialInput::SLATE_BEGIN_ARGS(SGraphPinMaterialInput)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1060235"></a>

## SGraphPinMaterialInput::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialPins/SGraphPinMaterialInput.h, строка 24 · prototype

```
SGraphPinMaterialInput::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060236"></a>

## SGraphPinMaterialInput::GetPinColor

Source/Editor/MaterialEditor/Public/MaterialEditor/MaterialPins/SGraphPinMaterialInput.h, строка 30 · prototype

```
UE_API FSlateColor SGraphPinMaterialInput::GetPinColor() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058776)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1060237"></a>

## FSubstrateWidget::ProcessOperator

Source/Editor/MaterialEditor/Public/MaterialEditor/SGraphSubstrateMaterial.h, строка 16 · prototype

```
UE_API const TSharedRef<SWidget> FSubstrateWidget::ProcessOperator(const FSubstrateMaterialCompilationOutput & CompilationOutput)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058772)

<a id="sym-1060238"></a>

## FSubstrateWidget::ProcessOperator

Source/Editor/MaterialEditor/Public/MaterialEditor/SGraphSubstrateMaterial.h, строка 17 · prototype

```
UE_API const TSharedRef<SWidget> FSubstrateWidget::ProcessOperator(const FSubstrateMaterialCompilationOutput & CompilationOutput,const TArray<FGuid> & InGuid)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058773)

<a id="sym-1060239"></a>

## FSubstrateWidget::GetPinColor

Source/Editor/MaterialEditor/Public/MaterialEditor/SGraphSubstrateMaterial.h, строка 18 · prototype

```
UE_API void FSubstrateWidget::GetPinColor(TSharedPtr<SGraphPin> & Out,const UMaterialGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058774)

<a id="sym-1060240"></a>

## FSubstrateWidget::GetConnectionColor

Source/Editor/MaterialEditor/Public/MaterialEditor/SGraphSubstrateMaterial.h, строка 19 · prototype

```
UE_API FLinearColor FSubstrateWidget::GetConnectionColor()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058765)

<a id="sym-1060241"></a>

## FSubstrateWidget::HasInputSubstrateType

Source/Editor/MaterialEditor/Public/MaterialEditor/SGraphSubstrateMaterial.h, строка 20 · prototype

```
UE_API bool FSubstrateWidget::HasInputSubstrateType(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058766)

<a id="sym-1060242"></a>

## FSubstrateWidget::HasOutputSubstrateType

Source/Editor/MaterialEditor/Public/MaterialEditor/SGraphSubstrateMaterial.h, строка 21 · prototype

```
UE_API bool FSubstrateWidget::HasOutputSubstrateType(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058767)

<a id="sym-1060243"></a>

## FMaterialEditorCommands::FMaterialEditorCommands

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 34 · function

```
FMaterialEditorCommands::FMaterialEditorCommands()
```

AST · строки 34–41

```
34 Инициализирует — : TCommands<FMaterialEditorCommands> ( "MaterialEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "MaterialEditor", "Material Editor"), // Localized context name for displaying NAME_None, FAppStyle::GetAppStyleSetName() )
40 Пустое тело функции.
```

<a id="sym-1060244"></a>

## FMaterialEditorCommands::RegisterCommands

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 243 · prototype

```
void FMaterialEditorCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands
```

<a id="sym-1060245"></a>

## FExpressionSpawnInfo::FExpressionSpawnInfo

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 255 · function

```
FExpressionSpawnInfo::FExpressionSpawnInfo(UClass * InMaterialExpressionClass)
```

AST · строки 255–255

```
255 Инициализирует — : MaterialExpressionClass(InMaterialExpressionClass)
255 Пустое тело функции.
```

<a id="sym-1060246"></a>

## FExpressionSpawnInfo::GetAction

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 267 · prototype

```
TSharedPtr<FEdGraphSchemaAction> FExpressionSpawnInfo::GetAction(UEdGraph * InDestGraph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058116)

Комментарий исходника

```
Creates an action to be used for placing a node into the graph

@param	InDestGraph		The graph the action should be created for

@return					A fully prepared action containing the information to spawn the node
```

<a id="sym-1060247"></a>

## FExpressionSpawnInfo::GetClass

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 269 · function

```
UClass * FExpressionSpawnInfo::GetClass()
```

AST · строки 269–269

```
269 Возвращает MaterialExpressionClass
```

<a id="sym-1060248"></a>

## FMaterialEditorSpawnNodeCommands::FMaterialEditorSpawnNodeCommands

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 284 · function

```
FMaterialEditorSpawnNodeCommands::FMaterialEditorSpawnNodeCommands()
```

AST · строки 284–287

```
285 Инициализирует — : TCommands<FMaterialEditorSpawnNodeCommands>( TEXT("MaterialEditorSpawnNodes"), NSLOCTEXT("Contexts", "MaterialEditor_SpawnNodes", "Material Editor - Spawn Nodes"), NAME_None, FAppStyle::GetAppStyleSetName() )
286 Пустое тело функции.
```

<a id="sym-1060249"></a>

## FMaterialEditorSpawnNodeCommands::RegisterCommands

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 290 · prototype

```
void FMaterialEditorSpawnNodeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058117)

Комментарий исходника

```
TCommands interface
```

<a id="sym-1060250"></a>

## FMaterialEditorSpawnNodeCommands::GetGraphActionByChord

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 298 · prototype

```
TSharedPtr<FEdGraphSchemaAction> FMaterialEditorSpawnNodeCommands::GetGraphActionByChord(FInputChord & InChord,UEdGraph * InDestGraph) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058118)

Комментарий исходника

```
Returns a graph action assigned to the passed in chord

@param InChord		The chord to use for lookup
@param InDestGraph	The graph to create the graph action for, used for validation purposes and to link any important node data to the graph
```

<a id="sym-1060251"></a>

## FMaterialEditorSpawnNodeCommands::GetChordByClass

Source/Editor/MaterialEditor/Public/MaterialEditorActions.h, строка 300 · prototype

```
const TSharedPtr<const FInputChord> FMaterialEditorSpawnNodeCommands::GetChordByClass(UClass * MaterialExpressionClass) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058119)

<a id="sym-1060252"></a>

## FMaterialEditorGraphPanelPinFactory::CreatePin

Source/Editor/MaterialEditor/Public/MaterialEditorGraphPanelPinFactory.h, строка 14 · prototype

```
TSharedPtr<class SGraphPin> FMaterialEditorGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058215)

Комментарий исходника

```
FGraphPanelPinFactory interface
```

<a id="sym-1060253"></a>

## FMaterialEditorApplicationModes::GetLocalizedMode

Source/Editor/MaterialEditor/Public/MaterialEditorModes.h, строка 16 · function

```
FText FMaterialEditorApplicationModes::GetLocalizedMode(const FName InMode)
```

AST · строки 16–29

```
18 Объявляет — static TMap< FName, FText > LocModes;
20 Если (LocModes.Num() == 0)
22   Вызывает LocModes.Add(StandardMaterialEditorMode, NSLOCTEXT("MaterialEditor", "StandardMaterialEditorMode", "Graph"))
25 Вызывает check(InMode != NAME_None)
26 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
27 Вызывает check(OutDesc)
28 Возвращает *OutDesc
```

<a id="sym-1060254"></a>

## FMaterialEditorApplicationModes::GetDefaultEditorLayout

Source/Editor/MaterialEditor/Public/MaterialEditorModes.h, строка 30 · prototype

```
UE_API TSharedPtr<FTabManager::FLayout> FMaterialEditorApplicationModes::GetDefaultEditorLayout(TSharedPtr<class FMaterialEditor> InMaterialEditor)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058333)

<a id="sym-1060255"></a>

## FMaterialEditorApplicationModes::FMaterialEditorApplicationModes

Source/Editor/MaterialEditor/Public/MaterialEditorModes.h, строка 32 · function

```
FMaterialEditorApplicationModes::FMaterialEditorApplicationModes()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1060256"></a>

## FMaterialEditorApplicationMode::FMaterialEditorApplicationMode

Source/Editor/MaterialEditor/Public/MaterialEditorModes.h, строка 39 · prototype

```
UE_API FMaterialEditorApplicationMode::FMaterialEditorApplicationMode(TSharedPtr<class FMaterialEditor> InMaterialEditor)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058334)

<a id="sym-1060257"></a>

## FMaterialEditorApplicationMode::RegisterTabFactories

Source/Editor/MaterialEditor/Public/MaterialEditorModes.h, строка 41 · prototype

```
UE_API void FMaterialEditorApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058335)

<a id="sym-1060258"></a>

## IMaterialEditorModule::CreateMaterialEditor

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 33 · prototype

```
TSharedRef<IMaterialEditor> IMaterialEditorModule::CreateMaterialEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterial * Material)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060259"></a>

## IMaterialEditorModule::CreateMaterialEditor

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 34 · prototype

```
TSharedRef<IMaterialEditor> IMaterialEditorModule::CreateMaterialEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterialFunction * MaterialFunction)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060260"></a>

## IMaterialEditorModule::CreateMaterialInstanceEditor

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 35 · prototype

```
TSharedRef<IMaterialEditor> IMaterialEditorModule::CreateMaterialInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterialInstance * MaterialInstance)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060261"></a>

## IMaterialEditorModule::CreateMaterialInstanceEditor

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 36 · prototype

```
TSharedRef<IMaterialEditor> IMaterialEditorModule::CreateMaterialInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterialFunctionInstance * MaterialFunction)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060262"></a>

## IMaterialEditorModule::GetVisibleMaterialParameters

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 45 · prototype

```
void IMaterialEditorModule::GetVisibleMaterialParameters(const class UMaterial * Material,class UMaterialInstance * MaterialInstance,TArray<FMaterialParameterInfo> & VisibleExpressions)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060263"></a>

## IMaterialEditorModule::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 48 · prototype

```
IMaterialEditorModule::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FExtender>,FMaterialMenuExtender,const TSharedRef<FUICommandList>)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FMaterialMenuExtender,const TSharedRef<FUICommandList>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1060264"></a>

## IMaterialEditorModule::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 49 · prototype

```
IMaterialEditorModule::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FExtender>,FMaterialMenuExtender_MaterialInterface,const UMaterialInterface *)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FMaterialMenuExtender_MaterialInterface,const UMaterialInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1060265"></a>

## IMaterialEditorModule::GetAllMaterialCanvasMenuExtenders

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 50 · function

```
TArray<FMaterialMenuExtender> & IMaterialEditorModule::GetAllMaterialCanvasMenuExtenders()
```

Границы Ctags · строки 50–50

```
50 Возвращает MaterialCanvasMenuExtenders
```

<a id="sym-1060266"></a>

## IMaterialEditorModule::GetAllMaterialDragDropContextMenuExtenders

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 51 · function

```
TArray<FMaterialMenuExtender_MaterialInterface> & IMaterialEditorModule::GetAllMaterialDragDropContextMenuExtenders()
```

Границы Ctags · строки 51–51

```
51 Возвращает MaterialInheritanceMenuExtenders
```

<a id="sym-1060267"></a>

## IMaterialEditorModule::DECLARE_EVENT_OneParam

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 54 · prototype

```
IMaterialEditorModule::DECLARE_EVENT_OneParam(IMaterialEditorModule,FMaterialEditorOpenedEvent,TWeakPtr<IMaterialEditor>)
```

Явное объявление · строки 54–54

```
Объявляет событие. Аргументы объявления — (IMaterialEditorModule,FMaterialEditorOpenedEvent,TWeakPtr<IMaterialEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1060268"></a>

## IMaterialEditorModule::OnMaterialEditorOpened

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 55 · function

```
FMaterialEditorOpenedEvent & IMaterialEditorModule::OnMaterialEditorOpened()
```

Границы Ctags · строки 55–55

```
55 Возвращает MaterialEditorOpenedEvent
```

<a id="sym-1060269"></a>

## IMaterialEditorModule::DECLARE_EVENT_OneParam

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 58 · prototype

```
IMaterialEditorModule::DECLARE_EVENT_OneParam(IMaterialEditorModule,FMaterialFunctionEditorOpenedEvent,TWeakPtr<IMaterialEditor>)
```

Явное объявление · строки 58–58

```
Объявляет событие. Аргументы объявления — (IMaterialEditorModule,FMaterialFunctionEditorOpenedEvent,TWeakPtr<IMaterialEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1060270"></a>

## IMaterialEditorModule::OnMaterialFunctionEditorOpened

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 59 · function

```
FMaterialFunctionEditorOpenedEvent & IMaterialEditorModule::OnMaterialFunctionEditorOpened()
```

Границы Ctags · строки 59–59

```
59 Возвращает MaterialFunctionEditorOpenedEvent
```

<a id="sym-1060271"></a>

## IMaterialEditorModule::DECLARE_EVENT_OneParam

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 62 · prototype

```
IMaterialEditorModule::DECLARE_EVENT_OneParam(IMaterialEditorModule,FMaterialInstanceEditorOpenedEvent,TWeakPtr<IMaterialEditor>)
```

Явное объявление · строки 62–62

```
Объявляет событие. Аргументы объявления — (IMaterialEditorModule,FMaterialInstanceEditorOpenedEvent,TWeakPtr<IMaterialEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1060272"></a>

## IMaterialEditorModule::OnMaterialInstanceEditorOpened

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 63 · function

```
FMaterialInstanceEditorOpenedEvent & IMaterialEditorModule::OnMaterialInstanceEditorOpened()
```

Границы Ctags · строки 63–63

```
63 Возвращает MaterialInstanceEditorOpenedEvent
```

<a id="sym-1060273"></a>

## IMaterialEditorModule::Get

Source/Editor/MaterialEditor/Public/MaterialEditorModule.h, строка 71 · function

```
IMaterialEditorModule & IMaterialEditorModule::Get()
```

Границы Ctags · строки 71–75

```
73 Объявляет — static const FName ModuleName("MaterialEditor");
74 Возвращает FModuleManager::LoadModuleChecked<IMaterialEditorModule>(ModuleName)
```

<a id="sym-1060274"></a>

## FCheckerboardSettings::FCheckerboardSettings

Source/Editor/MaterialEditor/Public/MaterialEditorSettings.h, строка 45 · function

```
FCheckerboardSettings::FCheckerboardSettings()
```

AST · строки 45–51

```
46 Инициализирует — : ColorOne(FColor(128, 128, 128)) , ColorTwo(FColor(64, 64, 64)) , Size(32)
49 Пустое тело функции.
```

<a id="sym-1060275"></a>

## operator ==

Source/Editor/MaterialEditor/Public/MaterialEditorSettings.h, строка 54 · function

```
bool operator ==(const FCheckerboardSettings & Lhs,const FCheckerboardSettings & Rhs)
```

AST · строки 54–59

```
56 Возвращает Lhs.ColorOne == Rhs.ColorOne && Lhs.ColorTwo == Rhs.ColorTwo && Lhs.Size == Rhs.Size
```

<a id="sym-1060276"></a>

## operator !=

Source/Editor/MaterialEditor/Public/MaterialEditorSettings.h, строка 61 · function

```
bool operator !=(const FCheckerboardSettings & Lhs,const FCheckerboardSettings & Rhs)
```

AST · строки 61–64

```
63 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1060277"></a>

## FPreviewBackgroundSettings::FPreviewBackgroundSettings

Source/Editor/MaterialEditor/Public/MaterialEditorSettings.h, строка 91 · function

```
FPreviewBackgroundSettings::FPreviewBackgroundSettings()
```

AST · строки 91–98

```
92 Инициализирует — : bShowBorder(false) , BorderColor(FColor::White) , BackgroundType(EBackgroundType::SolidColor) , BackgroundColor(FColor::Black)
96 Пустое тело функции.
```

<a id="sym-1060278"></a>

## UMaterialEditorSettings::GetPreviewViewportStartingSize

Source/Editor/MaterialEditor/Public/MaterialEditorSettings.h, строка 205 · function

```
FIntPoint UMaterialEditorSettings::GetPreviewViewportStartingSize() const
```

Возвращает результат FIntPoint с аргументами DefaultPreviewWidth, DefaultPreviewHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FIntPoint(DefaultPreviewWidth, DefaultPreviewHeight)
```

<a id="sym-1060279"></a>

## UMaterialEditorSettings::PostEditChangeProperty

Source/Editor/MaterialEditor/Public/MaterialEditorSettings.h, строка 213 · function

```
void UMaterialEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 213–217

```
215 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
216 Вызывает OnPostEditChange.Broadcast()
```

<a id="sym-1060280"></a>

## FGetVisibleMaterialParametersFunctionState::FGetVisibleMaterialParametersFunctionState

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 31 · function

```
FGetVisibleMaterialParametersFunctionState::FGetVisibleMaterialParametersFunctionState(UMaterialExpressionMaterialFunctionCall * InFunctionCall)
```

AST · строки 31–38

```
31 Инициализирует — : FunctionCall(InFunctionCall)
34 Если (FunctionCall)
36   Записывает в StackParameterInfo значение FunctionCall->FunctionParameterInfo
```

<a id="sym-1060281"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 58 · prototype

```
UE_API UMaterialExpression * FMaterialEditorUtilities::CreateNewMaterialExpression(const class UEdGraph * Graph,UClass * NewExpressionClass,const UE::Slate::FDeprecateVector2DParameter & NodePos,bool bAutoSelect,bool bAutoAssignResource)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058353)

Комментарий исходника

```
Creates a new material expression of the specified class on the material represented by a graph.

@param	Graph				Graph representing a material.
@param	NewExpressionClass	The type of material expression to add.  Must be a child of UMaterialExpression.
@param	NodePos				Position of the new node.
@param	bAutoSelect			If true, deselect all expressions and select the newly created one.
@param	bAutoAssignResource	If true, assign resources to new expression.
```

<a id="sym-1060282"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpression

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 69 · function

```
MaterialExpressionClass * FMaterialEditorUtilities::CreateNewMaterialExpression(const UEdGraph * Graph,const UE::Slate::FDeprecateVector2DParameter & NodePos,bool bAutoSelect,bool bAutoAssignResource=false)
```

AST · строки 69–73

```
71 Операция — static_assert(TIsDerivedFrom<MaterialExpressionClass, UMaterialExpression>::Value, "MaterialExpressionClass needs to inherit from UMaterialExpression");
72 Возвращает CastChecked<MaterialExpressionClass>(CreateNewMaterialExpression(Graph, MaterialExpressionClass::StaticClass(), NodePos, bAutoSelect, bAutoAssignResource), ECastCheckedType::NullAllowed)
```

<a id="sym-1060283"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpressionComposite

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 83 · prototype

```
UE_API UMaterialExpressionComposite * FMaterialEditorUtilities::CreateNewMaterialExpressionComposite(const class UEdGraph * Graph,const FVector2D & NodePos)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058354)

Комментарий исходника

```
Creates a new material expression composite on the material represented by a graph.

@param	Graph	Graph to add comment to
@param	NodePos	Position to place new comment at

@return	UMaterialExpressionComment*	Newly created comment
```

<a id="sym-1060284"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpressionComment

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 93 · prototype

```
UE_API UMaterialExpressionComment * FMaterialEditorUtilities::CreateNewMaterialExpressionComment(const class UEdGraph * Graph,const FVector2D & NodePos)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058355)

Комментарий исходника

```
Creates a new material expression comment on the material represented by a graph.

@param	Graph	Graph to add comment to
@param	NodePos	Position to place new comment at

@return	UMaterialExpressionComment*	Newly created comment
```

<a id="sym-1060285"></a>

## FMaterialEditorUtilities::ForceRefreshExpressionPreviews

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 100 · prototype

```
UE_API void FMaterialEditorUtilities::ForceRefreshExpressionPreviews(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058356)

Комментарий исходника

```
Refreshes all material expression previews, regardless of whether or not realtime previews are enabled.

@param	Graph	Graph representing a material.
```

<a id="sym-1060286"></a>

## FMaterialEditorUtilities::AddToSelection

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 108 · prototype

```
UE_API void FMaterialEditorUtilities::AddToSelection(const class UEdGraph * Graph,UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058357)

Комментарий исходника

```
Add the specified object to the list of selected objects

@param	Graph	Graph representing a material.
@param	Obj		Object to add to selection.
```

<a id="sym-1060287"></a>

## FMaterialEditorUtilities::DeleteSelectedNodes

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 115 · prototype

```
UE_API void FMaterialEditorUtilities::DeleteSelectedNodes(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058358)

Комментарий исходника

```
Disconnects and removes the selected material graph nodes.

@param	Graph	Graph representing a material.
```

<a id="sym-1060288"></a>

## FMaterialEditorUtilities::DeleteNodes

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 122 · prototype

```
UE_API void FMaterialEditorUtilities::DeleteNodes(const class UEdGraph * Graph,const TArray<UEdGraphNode * > & NodesToDelete)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058359)

Комментарий исходника

```
Delete the specified nodes from the graph.
@param Graph Graph representing the material.
@param NodesToDelete Array of nodes to be removed from the graph.
```

<a id="sym-1060289"></a>

## FMaterialEditorUtilities::GetOriginalObjectName

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 130 · prototype

```
UE_API FText FMaterialEditorUtilities::GetOriginalObjectName(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058360)

Комментарий исходника

```
Gets the name of the material or material function that we are editing

@param	Graph	Graph representing a material or material function.
```

<a id="sym-1060290"></a>

## FMaterialEditorUtilities::MakeMaterialAssetReferenceFilter

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 137 · prototype

```
UE_API TSharedPtr<IAssetReferenceFilter> FMaterialEditorUtilities::MakeMaterialAssetReferenceFilter(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058361)

Комментарий исходника

```
Creates an IAssetReferenceFilter that can be used to check if an asset is valid to be used with this material.

@param	Graph	Graph representing a material or material function.
```

<a id="sym-1060291"></a>

## FMaterialEditorUtilities::UpdateMaterialAfterGraphChange

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 144 · prototype

```
UE_API void FMaterialEditorUtilities::UpdateMaterialAfterGraphChange(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058362)

Комментарий исходника

```
Re-links the material and updates its representation in the editor

@param	Graph	Graph representing a material or material function.
```

<a id="sym-1060292"></a>

## FMaterialEditorUtilities::MarkMaterialDirty

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 147 · prototype

```
UE_API void FMaterialEditorUtilities::MarkMaterialDirty(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058363)

Комментарий исходника

```
Mark the material as dirty.
```

<a id="sym-1060293"></a>

## FMaterialEditorUtilities::UpdateDetailView

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 149 · prototype

```
UE_API void FMaterialEditorUtilities::UpdateDetailView(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058364)

<a id="sym-1060294"></a>

## FMaterialEditorUtilities::CanPasteNodes

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 152 · prototype

```
UE_API bool FMaterialEditorUtilities::CanPasteNodes(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058365)

Комментарий исходника

```
Can we paste to this graph?
```

<a id="sym-1060295"></a>

## FMaterialEditorUtilities::PasteNodesHere

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 155 · prototype

```
UE_API void FMaterialEditorUtilities::PasteNodesHere(class UEdGraph * Graph,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058366)

Комментарий исходника

```
Perform paste on graph, at location
```

<a id="sym-1060296"></a>

## FMaterialEditorUtilities::GetNumberOfSelectedNodes

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 158 · prototype

```
UE_API int32 FMaterialEditorUtilities::GetNumberOfSelectedNodes(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058367)

Комментарий исходника

```
Gets the number of selected nodes on this graph
```

<a id="sym-1060297"></a>

## FMaterialEditorUtilities::GetMaterialExpressionActions

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 167 · prototype

```
UE_API void FMaterialEditorUtilities::GetMaterialExpressionActions(FGraphActionMenuBuilder & ActionMenuBuilder,bool bMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058368)

Комментарий исходника

```
Get all actions for placing material expressions

@param [in,out]	ActionMenuBuilder	The output menu builder.
@param bMaterialFunction				Whether we're dealing with a Material Function
```

<a id="sym-1060298"></a>

## FMaterialEditorUtilities::GetMaterialExpressionActions

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 175 · prototype

```
UE_API void FMaterialEditorUtilities::GetMaterialExpressionActions(FGraphActionMenuBuilder & ActionMenuBuilder,const UObject * MaterialOrFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058369)

Комментарий исходника

```
Get all actions for placing material expressions

@param [in,out]	ActionMenuBuilder	The output menu builder.
@param MaterialOrFunction			A UMaterial or UMaterialFunction object
```

<a id="sym-1060299"></a>

## FMaterialEditorUtilities::IsMaterialExpressionInFavorites

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 182 · prototype

```
UE_API bool FMaterialEditorUtilities::IsMaterialExpressionInFavorites(UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058370)

Комментарий исходника

```
Check whether an expression is in the favourites list

@param	InExpression	The Expression we are checking
```

<a id="sym-1060300"></a>

## FMaterialEditorUtilities::GetExpressionPreview

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 192 · prototype

```
UE_API FMaterialRenderProxy * FMaterialEditorUtilities::GetExpressionPreview(const class UEdGraph * Graph,UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058371)

Комментарий исходника

```
Get a preview material render proxy for an expression

@param	Graph			Graph representing material
@param	InExpression	Expression we want preview for

@return	FMaterialRenderProxy*	Preview for this expression or NULL
```

<a id="sym-1060301"></a>

## FMaterialEditorUtilities::UpdateSearchResults

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 199 · prototype

```
UE_API void FMaterialEditorUtilities::UpdateSearchResults(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058372)

Комментарий исходника

```
Updates the material editor search results

@param	Graph			Graph representing material
```

<a id="sym-1060302"></a>

## FMaterialEditorUtilities::GetVisibleMaterialParameters

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 211 · prototype

```
UE_API void FMaterialEditorUtilities::GetVisibleMaterialParameters(const UMaterial * Material,UMaterialInstance * MaterialInstance,TArray<FMaterialParameterInfo> & VisibleExpressions)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058373)

Комментарий исходника

```
Retrieves all visible parameters within the material.

@param	Material			The material to retrieve the parameters from.
@param	MaterialInstance	The material instance that contains all parameter overrides.
@param	VisisbleExpressions	The array that will contain the name's of the visible parameter expressions.
```

<a id="sym-1060303"></a>

## FMaterialEditorUtilities::FindInputById

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 214 · prototype

```
UE_API const FFunctionExpressionInput * FMaterialEditorUtilities::FindInputById(const UMaterialExpressionFunctionInput * InputExpression,const TArray<FFunctionExpressionInput> & Inputs)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058375)

Комментарий исходника

```
Finds an input in the passed in array with a matching Id.
```

<a id="sym-1060304"></a>

## FMaterialEditorUtilities::GetStaticSwitchExpressionValue

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 227 · prototype

```
UE_API bool FMaterialEditorUtilities::GetStaticSwitchExpressionValue(UMaterialInstance * MaterialInstance,UMaterialExpression * SwitchValueExpression,bool & OutValue,FGuid & OutExpressionID,TArray<FGetVisibleMaterialParametersFunctionState * > & FunctionStack)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058374)

Комментарий исходника

```
Returns the value for a static switch material expression.

@param	MaterialInstance		The material instance that contains all parameter overrides.
@param	SwitchValueExpression	The switch expression to find the value for.
@param	OutValue				The value for the switch expression.
@param	OutExpressionID			The Guid of the expression that is input as the switch value.
@param	FunctionStack			The current function stack frame.

@return	Returns true if a value for the switch expression is found, otherwise returns false.
```

<a id="sym-1060305"></a>

## FMaterialEditorUtilities::InitExpressions

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 235 · prototype

```
UE_API void FMaterialEditorUtilities::InitExpressions(UMaterial * Material)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058376)

Комментарий исходника

```
Populates the specified material's Expressions array (eg if cooked out or old content).
Also ensures materials and expressions are RF_Transactional for undo/redo support.

@param	Material	Material we are initializing
```

<a id="sym-1060306"></a>

## FMaterialEditorUtilities::BuildTextureStreamingData

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 242 · prototype

```
UE_API void FMaterialEditorUtilities::BuildTextureStreamingData(UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058384)

Комментарий исходника

```
Build the texture streaming data for a given material. Also update the parent hierarchy has only the delta are stored.

@param	MaterialInterface	The material to update.
```

<a id="sym-1060307"></a>

## FMaterialEditorUtilities::GetIMaterialEditorForObject

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 245 · prototype

```
UE_API TSharedPtr<class IMaterialEditor> FMaterialEditorUtilities::GetIMaterialEditorForObject(const UObject * ObjectToFocusOn)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058378)

Комментарий исходника

```
Get IMaterialEditor for given object, if it exists
```

<a id="sym-1060308"></a>

## FMaterialEditorUtilities::BringFocusAttentionOnObject

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 248 · prototype

```
UE_API void FMaterialEditorUtilities::BringFocusAttentionOnObject(const UObject * ObjectToFocusOn)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058379)

Комментарий исходника

```
Get IMaterialEditor to focus on given object, if it exists
```

<a id="sym-1060309"></a>

## FMaterialEditorUtilities::OnOpenMaterial

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 252 · prototype

```
UE_API void FMaterialEditorUtilities::OnOpenMaterial(const FAssetData InMaterial)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058385)

Комментарий исходника

```
Commands for the Parents menu
```

<a id="sym-1060310"></a>

## FMaterialEditorUtilities::OnOpenFunction

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 253 · prototype

```
UE_API void FMaterialEditorUtilities::OnOpenFunction(const FAssetData InFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058386)

<a id="sym-1060311"></a>

## FMaterialEditorUtilities::OnShowMaterialInContentBrowser

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 254 · prototype

```
UE_API void FMaterialEditorUtilities::OnShowMaterialInContentBrowser(const FAssetData InMaterial)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058387)

<a id="sym-1060312"></a>

## FMaterialEditorUtilities::OnShowFunctionInContentBrowser

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 255 · prototype

```
UE_API void FMaterialEditorUtilities::OnShowFunctionInContentBrowser(const FAssetData InFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058388)

<a id="sym-1060313"></a>

## FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 262 · prototype

```
UE_API void FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials(UMaterialInterface * ExcludeMaterialInterface,bool bRedrawOnly=false)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058391)

Комментарий исходника

```
Triggers a refresh or redraw for post process preview materials and material instances.  A refresh is useful when a material generating a UserSceneTexture
output is loaded or unloaded.  Other loaded materials that have UserSceneTexture inputs may include the material in question in their preview, which
necessitates a refresh.  A redraw is useful when debug settings change that may affect post process material viewports.
```

<a id="sym-1060314"></a>

## FMaterialEditorUtilities::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 266 · prototype

```
UE_API void FMaterialEditorUtilities::OpenSelectedParentEditor(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058390)

<a id="sym-1060315"></a>

## FMaterialEditorUtilities::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 267 · prototype

```
UE_API void FMaterialEditorUtilities::OpenSelectedParentEditor(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058389)

<a id="sym-1060316"></a>

## FMaterialEditorUtilities::GetVisibleMaterialParametersFromExpression

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 276 · prototype

```
UE_API void FMaterialEditorUtilities::GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey MaterialExpressionKey,UMaterialInstance * MaterialInstance,TArray<FMaterialParameterInfo> & VisibleExpressions,TArray<FGetVisibleMaterialParametersFunctionState * > & FunctionStack)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058377)

Комментарий исходника

```
Recursively walks the expression tree and parses the visible expression branches.

@param	MaterialExpression				The expression to parse.
@param	MaterialInstance				The material instance that contains all parameter overrides.
@param	VisisbleExpressions				The array that will contain the name's of the visible parameter expressions.
```

<a id="sym-1060317"></a>

## FMaterialEditorUtilities::AddMaterialExpressionCategory

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 291 · prototype

```
UE_API void FMaterialEditorUtilities::AddMaterialExpressionCategory(FGraphActionMenuBuilder & ActionMenuBuilder,FText CategoryName,TArray<struct FMaterialExpression> * MaterialExpressions,bool bMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058380)

Комментарий исходника

```
Adds a category of Material Expressions to an action builder

@param	ActionMenuBuilder	The builder to add to.
@param	CategoryName		The name of the category.
@param	MaterialExpressions	List of Material Expressions in the category.
@param	bMaterialFunction	Whether we are building for a material function.
```

<a id="sym-1060318"></a>

## FMaterialEditorUtilities::AddMaterialExpressionCategory

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 301 · prototype

```
UE_API void FMaterialEditorUtilities::AddMaterialExpressionCategory(FGraphActionMenuBuilder & ActionMenuBuilder,FText CategoryName,TArray<struct FMaterialExpression> * MaterialExpressions,const UObject * MaterialOrFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058381)

Комментарий исходника

```
Adds a category of Material Expressions to an action builder

@param	ActionMenuBuilder	The builder to add to.
@param	CategoryName		The name of the category.
@param	MaterialExpressions	List of Material Expressions in the category.
@param	MaterialOrFunction	UMaterial or UMaterialFunction object
```

<a id="sym-1060319"></a>

## FMaterialEditorUtilities::HasCompatibleConnection

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 314 · prototype

```
UE_API bool FMaterialEditorUtilities::HasCompatibleConnection(UClass * ExpressionClass,uint32 TestType,EEdGraphPinDirection TestDirection,bool bMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058382)

Комментарий исходника

```
Checks whether a Material Expression class has any connections that are compatible with a type/direction

@param	ExpressionClass		Class of Expression we are testing against.
@param	TestType			Material Value Type we are testing.
@param	TestDirection		Pin Direction we are testing.
@param	bMaterialFunction	Whether we are testing for a material function.
```

<a id="sym-1060320"></a>

## FMaterialEditorUtilities::HasCompatibleConnection

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 315 · prototype

```
UE_API bool FMaterialEditorUtilities::HasCompatibleConnection(UClass * ExpressionClass,EMaterialValueType TestType,EEdGraphPinDirection TestDirection,bool bMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058383)

<a id="sym-1060321"></a>

## FMaterialEditorUtilities::FMaterialEditorUtilities

Source/Editor/MaterialEditor/Public/MaterialEditorUtilities.h, строка 318 · function

```
FMaterialEditorUtilities::FMaterialEditorUtilities()
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1060322"></a>

## UMaterialEditorValidatorBase::Validate

Source/Editor/MaterialEditor/Public/MaterialEditorValidation.h, строка 28 · function

```
bool UMaterialEditorValidatorBase::Validate(UMaterialInterface * InMaterial,FMaterialEditorValidatorContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1060323"></a>

## UMaterialEditorValidationSubsystem::AddValidator

Source/Editor/MaterialEditor/Public/MaterialEditorValidation.h, строка 39 · prototype

```
UE_API void UMaterialEditorValidationSubsystem::AddValidator(UMaterialEditorValidatorBase * InValidator)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058392)

Комментарий исходника

```
Register a validator. Added validators will be called on Validate().
```

<a id="sym-1060324"></a>

## UMaterialEditorValidationSubsystem::RemoveValidator

Source/Editor/MaterialEditor/Public/MaterialEditorValidation.h, строка 41 · prototype

```
UE_API void UMaterialEditorValidationSubsystem::RemoveValidator(UMaterialEditorValidatorBase * InValidator)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058393)

Комментарий исходника

```
Unregister a validator.
```

<a id="sym-1060325"></a>

## UMaterialEditorValidationSubsystem::Validate

Source/Editor/MaterialEditor/Public/MaterialEditorValidation.h, строка 44 · prototype

```
UE_API bool UMaterialEditorValidationSubsystem::Validate(UMaterialInterface * InMaterial,FMaterialEditorValidatorContext & InContext) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058394)

Комментарий исходника

```
Call Validate() on all registered validators.
```

<a id="sym-1060326"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/MaterialEditor/Public/MaterialNodes/SGraphNodeMaterialComment.h, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1060327"></a>

## SGraphNodeMaterialComment::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialNodes/SGraphNodeMaterialComment.h, строка 24 · function

```
SGraphNodeMaterialComment::SLATE_BEGIN_ARGS(SGraphNodeMaterialComment)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1060328"></a>

## SGraphNodeMaterialComment::SLATE_END_ARGS

Source/Editor/MaterialEditor/Public/MaterialNodes/SGraphNodeMaterialComment.h, строка 25 · prototype

```
SGraphNodeMaterialComment::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1060329"></a>

## SGraphNodeMaterialComment::MoveTo

Source/Editor/MaterialEditor/Public/MaterialNodes/SGraphNodeMaterialComment.h, строка 30 · prototype

```
UE_API void SGraphNodeMaterialComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058680)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1060330"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FGetShowHiddenParameters,bool &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetShowHiddenParameters,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1060331"></a>

## FSortedParamData::GENERATED_USTRUCT_BODY

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 44 · prototype

```
FSortedParamData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1060332"></a>

## FUnsortedParamData::GENERATED_USTRUCT_BODY

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 70 · prototype

```
FUnsortedParamData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1060333"></a>

## IDraggableItem::OnLayerDragEnter

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 85 · prototype

```
void IDraggableItem::OnLayerDragEnter(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060334"></a>

## IDraggableItem::OnLayerDragLeave

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 86 · prototype

```
void IDraggableItem::OnLayerDragLeave(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060335"></a>

## IDraggableItem::OnLayerDragDetected

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 87 · prototype

```
void IDraggableItem::OnLayerDragDetected()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060336"></a>

## SLayerHandle::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 93 · function

```
SLayerHandle::SLATE_BEGIN_ARGS(SLayerHandle)
```

AST · строки 93–94

```
94 Пустое тело функции.
```

<a id="sym-1060337"></a>

## SLayerHandle::SLATE_DEFAULT_SLOT

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 95 · prototype

```
SLayerHandle::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1060338"></a>

## SLayerHandle::OnMouseButtonDown

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 101 · function

```
FReply SLayerHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–104

```
103 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1060339"></a>

## SLayerHandle::OnDragDetected

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 107 · prototype

```
FReply SLayerHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058778)

<a id="sym-1060340"></a>

## SLayerHandle::CreateDragDropOperation

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 108 · prototype

```
TSharedPtr<class FLayerDragDropOp> SLayerHandle::CreateDragDropOperation(TSharedPtr<IDraggableItem> InOwningStack)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058779)

<a id="sym-1060341"></a>

## FLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 118 · function

```
FLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLayerDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 118–138

```
122 Записывает в OwningStack значение InOwningStack
123 Записывает в DecoratorWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("LayerDragDrop", "PlaceLayerHere", "Place Layer and Blend Here")) ] ]
137 Вызывает Construct()
```

<a id="sym-1060342"></a>

## FLayerDragDropOp::GetDefaultDecorator

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 142 · function

```
TSharedPtr<SWidget> FLayerDragDropOp::GetDefaultDecorator() const
```

AST · строки 142–145

```
144 Возвращает DecoratorWidget
```

<a id="sym-1060343"></a>

## FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 189 · prototype

```
UE_API bool FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(UDEditorParameterValue * Parameter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058788)

<a id="sym-1060344"></a>

## FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 190 · prototype

```
UE_API bool FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter(UDEditorParameterValue * Parameter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058789)

<a id="sym-1060345"></a>

## FMaterialPropertyHelpers::ConfigurePropertyRowForParameter

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 191 · prototype

```
UE_API void FMaterialPropertyHelpers::ConfigurePropertyRowForParameter(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorInstanceConstant * MaterialEditorInstance,const FMaterialParameterPropertyRowOverrides & RowOverrides=FMaterialParameterPropertyRowOverrides ())
```

[Разбор связанной реализации](symbols-1059.md#sym-1058790)

<a id="sym-1060346"></a>

## FMaterialPropertyHelpers::SetPropertyRowParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 193 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058791)

<a id="sym-1060347"></a>

## FMaterialPropertyHelpers::SetPropertyRowMaskParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 194 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowMaskParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058792)

<a id="sym-1060348"></a>

## FMaterialPropertyHelpers::SetPropertyRowVectorChannelMaskParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 195 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowVectorChannelMaskParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058794)

<a id="sym-1060349"></a>

## FMaterialPropertyHelpers::SetPropertyRowScalarAtlasPositionParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 196 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowScalarAtlasPositionParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058795)

<a id="sym-1060350"></a>

## FMaterialPropertyHelpers::SetPropertyRowScalarEnumerationParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 197 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowScalarEnumerationParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,const TSoftObjectPtr<UObject> & SoftEnumeration)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058796)

<a id="sym-1060351"></a>

## FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 198 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058797)

<a id="sym-1060352"></a>

## FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 199 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,class UMaterialParameterCollection * BaseParameterCollection,TArray<TSharedRef<IPropertyHandle>> && AllPropertyHandles)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058800)

<a id="sym-1060353"></a>

## FMaterialPropertyHelpers::IsOverriddenExpression

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 202 · prototype

```
UE_API bool FMaterialPropertyHelpers::IsOverriddenExpression(UDEditorParameterValue * Parameter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058803)

Комментарий исходника

```
Returns true if the parameter is being overridden
```

<a id="sym-1060354"></a>

## FMaterialPropertyHelpers::IsOverriddenExpression

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 203 · function

```
bool FMaterialPropertyHelpers::IsOverriddenExpression(TObjectPtr<UDEditorParameterValue> Parameter)
```

AST · строки 203–203

```
203 Возвращает IsOverriddenExpression(Parameter.Get())
```

<a id="sym-1060355"></a>

## FMaterialPropertyHelpers::IsOverriddenExpression

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 204 · function

```
bool FMaterialPropertyHelpers::IsOverriddenExpression(TWeakObjectPtr<UDEditorParameterValue> Parameter)
```

AST · строки 204–204

```
204 Возвращает IsOverriddenExpression(Parameter.Get())
```

<a id="sym-1060356"></a>

## FMaterialPropertyHelpers::IsOverriddenExpressionCheckbox

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 205 · prototype

```
UE_API ECheckBoxState FMaterialPropertyHelpers::IsOverriddenExpressionCheckbox(UDEditorParameterValue * Parameter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058804)

<a id="sym-1060357"></a>

## FMaterialPropertyHelpers::UsesCustomPrimitiveData

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 206 · prototype

```
UE_API bool FMaterialPropertyHelpers::UsesCustomPrimitiveData(UDEditorParameterValue * Parameter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058805)

<a id="sym-1060358"></a>

## FMaterialPropertyHelpers::GetParameterExpressionDescription

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 209 · prototype

```
UE_API FText FMaterialPropertyHelpers::GetParameterExpressionDescription(UDEditorParameterValue * Parameter,UObject * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058807)

Комментарий исходника

```
Gets the expression description of this parameter from the base material
```

<a id="sym-1060359"></a>

## FMaterialPropertyHelpers::GetParameterTooltip

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 211 · prototype

```
UE_API FText FMaterialPropertyHelpers::GetParameterTooltip(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058810)

<a id="sym-1060360"></a>

## FMaterialPropertyHelpers::GetParameterTooltip

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 212 · prototype

```
UE_API FText FMaterialPropertyHelpers::GetParameterTooltip(UDEditorParameterValue * Parameter,UMaterial * Material)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058809)

<a id="sym-1060361"></a>

## FMaterialPropertyHelpers::GetParameterTooltip

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 215 · prototype

```
UE_API FText FMaterialPropertyHelpers::GetParameterTooltip(UDEditorParameterValue * Parameter,UObject * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058808)

<a id="sym-1060362"></a>

## FMaterialPropertyHelpers::OnOverrideParameter

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 219 · prototype

```
UE_API void FMaterialPropertyHelpers::OnOverrideParameter(bool NewValue,UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058806)

Комментарий исходника

```
Called when a parameter is overridden;
```

<a id="sym-1060363"></a>

## FMaterialPropertyHelpers::ShouldShowExpression

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 221 · prototype

```
UE_API EVisibility FMaterialPropertyHelpers::ShouldShowExpression(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,FGetShowHiddenParameters ShowHiddenDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058780)

<a id="sym-1060364"></a>

## FMaterialPropertyHelpers::ShouldShowExpression

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 222 · function

```
EVisibility FMaterialPropertyHelpers::ShouldShowExpression(TObjectPtr<UDEditorParameterValue> Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,FGetShowHiddenParameters ShowHiddenDelegate)
```

AST · строки 222–222

```
222 Возвращает ShouldShowExpression(Parameter.Get(), MaterialEditorInstance, ShowHiddenDelegate)
```

<a id="sym-1060365"></a>

## FMaterialPropertyHelpers::CreateResetToDefaultOverride

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 225 · prototype

```
UE_API FResetToDefaultOverride FMaterialPropertyHelpers::CreateResetToDefaultOverride(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058811)

Комментарий исходника

```
Generic material property reset to default implementation.  Resets Parameter to default
```

<a id="sym-1060366"></a>

## FMaterialPropertyHelpers::ResetToDefault

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 226 · prototype

```
UE_API void FMaterialPropertyHelpers::ResetToDefault(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058812)

<a id="sym-1060367"></a>

## FMaterialPropertyHelpers::ShouldShowResetToDefault

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 227 · prototype

```
UE_API bool FMaterialPropertyHelpers::ShouldShowResetToDefault(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058815)

<a id="sym-1060368"></a>

## FMaterialPropertyHelpers::ResetLayerAssetToDefault

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 230 · prototype

```
UE_API void FMaterialPropertyHelpers::ResetLayerAssetToDefault(UDEditorParameterValue * InParameter,TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 Index,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058813)

Комментарий исходника

```
Specific resets for layer and blend asses
```

<a id="sym-1060369"></a>

## FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 232 · prototype

```
UE_API bool FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault(TSharedPtr<FSortedParamData> InParameterData,UMaterialInstanceConstant * InMaterialInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058814)

Комментарий исходника

```
If reset to default button should show for a layer or blend asset
```

<a id="sym-1060370"></a>

## FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 233 · function

```
bool FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault(TSharedPtr<FSortedParamData> InParameterData,TObjectPtr<UMaterialInstanceConstant> InMaterialInstance)
```

AST · строки 233–233

```
233 Возвращает ShouldLayerAssetShowResetToDefault(InParameterData, InMaterialInstance.Get())
```

<a id="sym-1060371"></a>

## FMaterialPropertyHelpers::OnMaterialLayerAssetChanged

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 235 · prototype

```
UE_API void FMaterialPropertyHelpers::OnMaterialLayerAssetChanged(const struct FAssetData & InAssetData,int32 Index,EMaterialParameterAssociation MaterialType,TSharedPtr<class IPropertyHandle> InHandle,FMaterialLayersFunctions * InMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058781)

<a id="sym-1060372"></a>

## FMaterialPropertyHelpers::FilterLayerAssets

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 237 · prototype

```
UE_API bool FMaterialPropertyHelpers::FilterLayerAssets(const struct FAssetData & InAssetData,FMaterialLayersFunctions * LayerFunction,EMaterialParameterAssociation MaterialType,int32 Index)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058782)

<a id="sym-1060373"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 239 · prototype

```
UE_API FReply FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance(class UMaterialInterface * Object,UObject * EditorObject)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058783)

<a id="sym-1060374"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 240 · function

```
FReply FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance(TObjectPtr<class UMaterialInterface> Object,UObject * EditorObject)
```

AST · строки 240–240

```
240 Возвращает OnClickedSaveNewMaterialInstance(Object.Get(), EditorObject)
```

<a id="sym-1060375"></a>

## FMaterialPropertyHelpers::CopyMaterialToInstance

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 242 · prototype

```
UE_API void FMaterialPropertyHelpers::CopyMaterialToInstance(class UMaterialInstanceConstant * ChildInstance,TArray<FEditorParameterGroup> & ParameterGroups)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058784)

<a id="sym-1060376"></a>

## FMaterialPropertyHelpers::TransitionAndCopyParameters

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 243 · prototype

```
UE_API void FMaterialPropertyHelpers::TransitionAndCopyParameters(class UMaterialInstanceConstant * ChildInstance,TArray<FEditorParameterGroup> & ParameterGroups,bool bForceCopy=false)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058785)

<a id="sym-1060377"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 244 · prototype

```
UE_API FReply FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance(class UMaterialFunctionInterface * Object,class UMaterialInterface * PreviewMaterial,UObject * EditorObject)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058786)

<a id="sym-1060378"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewLayerInstance

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 245 · prototype

```
UE_API FReply FMaterialPropertyHelpers::OnClickedSaveNewLayerInstance(class UMaterialFunctionInterface * Object,TSharedPtr<FSortedParamData> InSortedData)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058787)

<a id="sym-1060379"></a>

## FMaterialPropertyHelpers::GetVectorChannelMaskComboBoxStrings

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 247 · prototype

```
UE_API void FMaterialPropertyHelpers::GetVectorChannelMaskComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<class SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058817)

<a id="sym-1060380"></a>

## FMaterialPropertyHelpers::GetVectorChannelMaskValue

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 248 · prototype

```
UE_API FString FMaterialPropertyHelpers::GetVectorChannelMaskValue(UDEditorParameterValue * InParameter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058818)

<a id="sym-1060381"></a>

## FMaterialPropertyHelpers::SetVectorChannelMaskValue

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 249 · prototype

```
UE_API void FMaterialPropertyHelpers::SetVectorChannelMaskValue(const FString & StringValue,TSharedPtr<IPropertyHandle> PropertyHandle,UDEditorParameterValue * InParameter,UObject * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058819)

<a id="sym-1060382"></a>

## FMaterialPropertyHelpers::GetAssetFactories

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 251 · prototype

```
UE_API TArray<class UFactory * > FMaterialPropertyHelpers::GetAssetFactories(EMaterialParameterAssociation AssetType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058820)

<a id="sym-1060383"></a>

## FMaterialPropertyHelpers::GetParameterGroup

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 257 · prototype

```
UE_API FEditorParameterGroup & FMaterialPropertyHelpers::GetParameterGroup(class UMaterial * InMaterial,FName & ParameterGroup,TArray<FEditorParameterGroup> & ParameterGroups)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058816)

Комментарий исходника

```
Returns group for parameter. Creates one if needed.

@param ParameterGroup		Name to be looked for.
```

<a id="sym-1060384"></a>

## FMaterialPropertyHelpers::MakeStackReorderHandle

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 259 · prototype

```
UE_API TSharedRef<SWidget> FMaterialPropertyHelpers::MakeStackReorderHandle(TSharedPtr<IDraggableItem> InOwningStack)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058821)

<a id="sym-1060385"></a>

## FMaterialPropertyHelpers::OnShouldSetCurveAsset

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 261 · prototype

```
UE_API bool FMaterialPropertyHelpers::OnShouldSetCurveAsset(const FAssetData & AssetData,TSoftObjectPtr<UCurveLinearColorAtlas> InAtlas)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058822)

<a id="sym-1060386"></a>

## FMaterialPropertyHelpers::OnShouldFilterCurveAsset

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 262 · prototype

```
UE_API bool FMaterialPropertyHelpers::OnShouldFilterCurveAsset(const FAssetData & AssetData,TSoftObjectPtr<UCurveLinearColorAtlas> InAtlas)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058823)

<a id="sym-1060387"></a>

## FMaterialPropertyHelpers::SetPositionFromCurveAsset

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 263 · prototype

```
UE_API void FMaterialPropertyHelpers::SetPositionFromCurveAsset(const FAssetData & AssetData,TSoftObjectPtr<UCurveLinearColorAtlas> InAtlas,class UDEditorScalarParameterValue * InParameter,TSharedPtr<IPropertyHandle> PropertyHandle,UObject * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058824)

<a id="sym-1060388"></a>

## FMaterialPropertyHelpers::ResetCurveToDefault

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 265 · prototype

```
UE_API void FMaterialPropertyHelpers::ResetCurveToDefault(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058825)

<a id="sym-1060389"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget

Source/Editor/MaterialEditor/Public/MaterialPropertyHelpers.h, строка 267 · prototype

```
TSharedRef<SWidget> FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget(TSoftObjectPtr<UObject> const & SoftEnumeration,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058826)

<a id="sym-1060390"></a>

## FMaterialResourceStats::FMaterialResourceStats

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 15 · function

```
FMaterialResourceStats::FMaterialResourceStats()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1060391"></a>

## FMaterialResourceStats::~FMaterialResourceStats

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 16 · prototype

```
FMaterialResourceStats::~FMaterialResourceStats()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1060392"></a>

## FMaterialResourceStats::GetMaterial

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 18 · function

```
UMaterial * FMaterialResourceStats::GetMaterial()
```

AST · строки 18–21

```
20 Возвращает Material
```

<a id="sym-1060393"></a>

## FMaterialResourceStats::IsPersistent

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 26 · function

```
bool FMaterialResourceStats::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1060394"></a>

## FMaterialResourceStats::IsPreview

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 29 · function

```
bool FMaterialResourceStats::IsPreview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1060395"></a>

## FMaterialResourceStats::RequiresSynchronousCompilation

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 32 · function

```
bool FMaterialResourceStats::RequiresSynchronousCompilation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1060396"></a>

## FMaterialResourceStats::SetupExtraCompilationSettings

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 35 · prototype

```
UE_API void FMaterialResourceStats::SetupExtraCompilationSettings(FExtraShaderCompilerSettings & Settings) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059049)

Комментарий исходника

```
this will enable shader source extraction and pass paths to (eventual) offline shader compilers
```

<a id="sym-1060397"></a>

## FMaterialStatsUtils::FRepresentativeShaderInfo::FRepresentativeShaderInfo

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 94 · function

```
FMaterialStatsUtils::FRepresentativeShaderInfo::FRepresentativeShaderInfo(const ERepresentativeShader _ShaderType,const FName _ShaderName,const FString & _StrDescription)
```

AST · строки 94–96

```
94 Инициализирует — : ShaderType(_ShaderType), ShaderName(_ShaderName), ShaderDescription(_StrDescription)
96 Пустое тело функции.
```

<a id="sym-1060398"></a>

## FMaterialStatsUtils::CreateMaterialStats

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 101 · prototype

```
TSharedPtr<class FMaterialStats> FMaterialStatsUtils::CreateMaterialStats(class IMaterialEditor * MaterialEditor,const bool bShowMaterialInstancesMenu,const bool bAllowIgnoringCompilationErrors)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059050)

Комментарий исходника

```
call this to create an instance to FMaterialStats
```

<a id="sym-1060399"></a>

## FMaterialStatsUtils::MaterialQualityToString

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 104 · prototype

```
FString FMaterialStatsUtils::MaterialQualityToString(const EMaterialQualityLevel::Type Quality)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059051)

Комментарий исходника

```
utility functions that translate various enum values to strings
```

<a id="sym-1060400"></a>

## FMaterialStatsUtils::MaterialQualityToShortString

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 105 · prototype

```
FString FMaterialStatsUtils::MaterialQualityToShortString(const EMaterialQualityLevel::Type Quality)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059052)

<a id="sym-1060401"></a>

## FMaterialStatsUtils::StringToMaterialQuality

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 106 · prototype

```
EMaterialQualityLevel::Type FMaterialStatsUtils::StringToMaterialQuality(const FString & StrQuality)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059053)

<a id="sym-1060402"></a>

## FMaterialStatsUtils::GetPlatformTypeName

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 108 · prototype

```
FString FMaterialStatsUtils::GetPlatformTypeName(const EPlatformCategoryType InEnumValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059054)

<a id="sym-1060403"></a>

## FMaterialStatsUtils::ShaderPlatformTypeName

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 109 · prototype

```
FString FMaterialStatsUtils::ShaderPlatformTypeName(const EShaderPlatform PlatformID)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059055)

<a id="sym-1060404"></a>

## FMaterialStatsUtils::GetRepresentativeInstructionCounts

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 115 · prototype

```
void FMaterialStatsUtils::GetRepresentativeInstructionCounts(TArray<FShaderInstructionsInfo> & Results,const class FMaterialResource * Target)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059067)

Комментарий исходника

```
Gets instruction counts that best represent the likely usage of this material based on shading model and other factors.
@param Results - an array of descriptions to be populated
```

<a id="sym-1060405"></a>

## FMaterialStatsUtils::GetRepresentativeShaderTypesAndDescriptions

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 117 · prototype

```
void FMaterialStatsUtils::GetRepresentativeShaderTypesAndDescriptions(TMap<FName,TArray<FRepresentativeShaderInfo>> & OutShaderTypeNameAndDescriptions,const class FMaterial * TargetMaterial)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059064)

<a id="sym-1060406"></a>

## FMaterialStatsUtils::ExtractMatertialStatsInfo

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 118 · prototype

```
void FMaterialStatsUtils::ExtractMatertialStatsInfo(EShaderPlatform ShaderPlatform,struct FShaderStatsInfo & OutInfo,const FMaterialResource * Target)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059068)

<a id="sym-1060407"></a>

## FMaterialStatsUtils::RepresentativeShaderTypeToString

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 120 · prototype

```
FString FMaterialStatsUtils::RepresentativeShaderTypeToString(const ERepresentativeShader ShaderType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059061)

<a id="sym-1060408"></a>

## FMaterialStatsUtils::QualitySettingColor

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 122 · prototype

```
FSlateColor FMaterialStatsUtils::QualitySettingColor(const EMaterialQualityLevel::Type QualityType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059063)

<a id="sym-1060409"></a>

## FMaterialStatsUtils::PlatformTypeColor

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 123 · prototype

```
FSlateColor FMaterialStatsUtils::PlatformTypeColor(EPlatformCategoryType PlatformType)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059062)

<a id="sym-1060410"></a>

## FMaterialStatsUtils::IsPlatformOfflineCompilerAvailable

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 125 · prototype

```
bool FMaterialStatsUtils::IsPlatformOfflineCompilerAvailable(const EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059059)

<a id="sym-1060411"></a>

## FMaterialStatsUtils::GetPlatformOfflineCompilerPath

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 127 · prototype

```
FString FMaterialStatsUtils::GetPlatformOfflineCompilerPath(const EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059056)

<a id="sym-1060412"></a>

## FMaterialStatsUtils::GetPlatformOfflineCompilerSettings

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 128 · prototype

```
void FMaterialStatsUtils::GetPlatformOfflineCompilerSettings(const EShaderPlatform ShaderPlatform,FExtraShaderCompilerSettings & SCSettings)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059057)

<a id="sym-1060413"></a>

## FMaterialStatsUtils::PlatformNeedsOfflineCompiler

Source/Editor/MaterialEditor/Public/MaterialStatsCommon.h, строка 129 · prototype

```
bool FMaterialStatsUtils::PlatformNeedsOfflineCompiler(const EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059060)

<a id="sym-1060414"></a>

## FMergeActorsModule::StartupModule

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 38 · prototype

```
void FMergeActorsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060422)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1060415"></a>

## FMergeActorsModule::ShutdownModule

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 43 · prototype

```
void FMergeActorsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060423)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1060416"></a>

## FMergeActorsModule::RegisterMergeActorsTool

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 48 · prototype

```
bool FMergeActorsModule::RegisterMergeActorsTool(TUniquePtr<IMergeActorsTool> Tool)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060424)

Комментарий исходника

```
Register an IMergeActorsTool with the module, passing ownership to it
```

<a id="sym-1060417"></a>

## FMergeActorsModule::UnregisterMergeActorsTool

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 53 · prototype

```
bool FMergeActorsModule::UnregisterMergeActorsTool(IMergeActorsTool * Tool)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060425)

Комментарий исходника

```
Unregister an IMergeActorsTool with the module
```

<a id="sym-1060418"></a>

## FMergeActorsModule::GetRegisteredMergeActorsTools

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 58 · prototype

```
void FMergeActorsModule::GetRegisteredMergeActorsTools(TArray<IMergeActorsTool * > & OutTools)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060427)

Комментарий исходника

```
Get list of registered tools
```

<a id="sym-1060419"></a>

## FMergeActorsModule::CreateMergeActorsTab

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 63 · prototype

```
TSharedRef<SDockTab> FMergeActorsModule::CreateMergeActorsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060421)

Комментарий исходника

```
Creates the dock tab widget used by the tab manager
```

<a id="sym-1060420"></a>

## IMPLEMENT_MODULE

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 74 · prototype

```
IMPLEMENT_MODULE(FMergeActorsModule,MergeActors)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1060421"></a>

## FMergeActorsModule::CreateMergeActorsTab

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 77 · function

```
TSharedRef<SDockTab> FMergeActorsModule::CreateMergeActorsTab(const FSpawnTabArgs & Args)
```

AST · строки 77–104

```
80 Объявляет — TArray<IMergeActorsTool*> ToolsToRegister;
81 Перебор — for (const auto& MergeActorTool : MergeActorsTools)
83   Вызывает check(MergeActorTool.Get() != nullptr)
84   Вызывает ToolsToRegister.Add(MergeActorTool.Get())
88 Объявляет — TSharedRef<SMergeActorsToolbar> MergeActorsToolbar = SNew(SMergeActorsToolbar) .ToolsToRegister(ToolsToRegister);
93 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MergeActorsToolbar ];
101 Записывает в MergeActorsToolbarPtr значение MergeActorsToolbar
103 Возвращает DockTab
```

<a id="sym-1060422"></a>

## FMergeActorsModule::StartupModule

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 106 · function

```
void FMergeActorsModule::StartupModule()
```

AST · строки 106–131

```
108 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MergeActorsTabName, FOnSpawnTab::CreateRaw(this, &FMergeActorsModule::CreateMergeActorsTab)) .SetDisplayName(NSLOCTEXT("MergeActorsModule", "TabTitle", "Merge Actors")) .SetTooltipText(NSLOCTEXT("MergeActorsModule", "TooltipText", "Open the Merge Actors tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "MergeActors.TabIcon"))
115 Вызывает ensure(RegisterMergeActorsTool(MakeUnique<FMeshMergingTool>()))
118 Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
119 Если (MeshReductionModule.GetMeshMergingInterface() != nullptr)
121   Если (MeshReductionModule.GetMeshMergingInterface()->GetName().Equals(FString("ProxyLODMeshMerging")))
124     Вызывает ensure(RegisterMergeActorsTool(MakeUnique<FMeshProxyTool>()))
128 Вызывает ensure(RegisterMergeActorsTool(MakeUnique<FMeshInstancingTool>()))
130 Вызывает ensure(RegisterMergeActorsTool(MakeUnique<FMeshApproximationTool>()))
```

<a id="sym-1060423"></a>

## FMergeActorsModule::ShutdownModule

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 134 · function

```
void FMergeActorsModule::ShutdownModule()
```

AST · строки 134–142

```
136 Если (FSlateApplication::IsInitialized())
138   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MergeActorsTabName)
141 Вызывает MergeActorsTools.Empty()
```

<a id="sym-1060424"></a>

## FMergeActorsModule::RegisterMergeActorsTool

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 145 · function

```
bool FMergeActorsModule::RegisterMergeActorsTool(TUniquePtr<IMergeActorsTool> Tool)
```

AST · строки 145–162

```
147 Если (Tool.Get() != nullptr && !MergeActorsTools.Contains(MoveTemp(Tool)))
149   Вызывает MergeActorsTools.Add(MoveTemp(Tool))
152   Объявляет — TSharedPtr<SMergeActorsToolbar> MergeActorsToolbar = MergeActorsToolbarPtr.Pin();
153   Если (MergeActorsToolbar.IsValid())
155     Вызывает MergeActorsToolbar->AddTool(Tool.Get())
158   Возвращает true
161 Возвращает false
```

<a id="sym-1060425"></a>

## FMergeActorsModule::UnregisterMergeActorsTool

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 165 · function

```
bool FMergeActorsModule::UnregisterMergeActorsTool(IMergeActorsTool * Tool)
```

AST · строки 165–181

```
167 Если (Tool != nullptr)
169   Если (MergeActorsTools.RemoveAll([=](const TUniquePtr<IMergeActorsTool>& Ptr) { return Ptr.Get() == Tool; }) > 0)
171     Объявляет — TSharedPtr<SMergeActorsToolbar> MergeActorsToolbar = MergeActorsToolbarPtr.Pin();
172     Если (MergeActorsToolbar.IsValid())
174       Вызывает MergeActorsToolbar->RemoveTool(Tool)
177     Возвращает true
180 Возвращает false
```

<a id="sym-1060426"></a>

## FMergeActorsModule::UnregisterMergeActorsTool::__anondc4fb8030102

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 169 · function

```
FMergeActorsModule::UnregisterMergeActorsTool::__anondc4fb8030102(const TUniquePtr<IMergeActorsTool>& Ptr)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [=]
169 Возвращает Ptr.Get() == Tool
```

<a id="sym-1060427"></a>

## FMergeActorsModule::GetRegisteredMergeActorsTools

Source/Editor/MergeActors/Private/MergeActorsModule.cpp, строка 183 · function

```
void FMergeActorsModule::GetRegisteredMergeActorsTools(TArray<IMergeActorsTool * > & OutTools)
```

AST · строки 183–191

```
185 Вызывает OutTools.Empty()
186 Перебор — for (const auto& MergeActorTool : MergeActorsTools)
188   Вызывает check(MergeActorTool.Get() != nullptr)
189   Вызывает OutTools.Add(MergeActorTool.Get())
```

<a id="sym-1060428"></a>

## FMergeActorsTool::GetReplaceSourceActors

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 6 · function

```
bool FMergeActorsTool::GetReplaceSourceActors() const
```

AST · строки 6–9

```
8 Возвращает bReplaceSourceActors
```

<a id="sym-1060429"></a>

## FMergeActorsTool::SetReplaceSourceActors

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 11 · function

```
void FMergeActorsTool::SetReplaceSourceActors(bool bInReplaceSourceActors)
```

Выполняет присваивание bReplaceSourceActors из bInReplaceSourceActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в bReplaceSourceActors значение bInReplaceSourceActors
```

<a id="sym-1060430"></a>

## FMergeActorsTool::RunMergeFromSelection

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 16 · function

```
bool FMergeActorsTool::RunMergeFromSelection()
```

AST · строки 16–35

```
18 Объявляет — TArray<TSharedPtr<FMergeComponentData>> SelectionData;
19 Вызывает BuildMergeComponentDataFromSelection(SelectionData, bAllowShapeComponents)
21 Если (SelectionData.Num() == 0)
23   Возвращает false
26 Объявляет — FString PackageName;
27 Если (GetPackageNameForMergeAction(GetDefaultPackageName(), PackageName))
29   Возвращает RunMerge(PackageName, SelectionData)
31 Иначе
33   Возвращает false
```

<a id="sym-1060431"></a>

## FMergeActorsTool::RunMergeFromWidget

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 37 · function

```
bool FMergeActorsTool::RunMergeFromWidget()
```

AST · строки 37–48

```
39 Объявляет — FString PackageName;
40 Если (GetPackageNameForMergeAction(GetDefaultPackageName(), PackageName))
42   Возвращает RunMerge(PackageName, GetSelectedComponentsInWidget())
44 Иначе
46   Возвращает false
```

<a id="sym-1060432"></a>

## HasAtLeastOneStaticMesh

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 50 · function

```
bool HasAtLeastOneStaticMesh(const TArray<TSharedPtr<FMergeComponentData>> & ComponentsData)
```

AST · строки 50–64

```
52 Перебор — for (const TSharedPtr<FMergeComponentData>& ComponentData : ComponentsData)
54   Если (!ComponentData->bShouldIncorporate)
55     Переходит к следующей итерации — continue;
57   Объявляет — const bool bIsMesh = (Cast<UStaticMeshComponent>(ComponentData->PrimComponent.Get()) != nullptr);
59   Если (bIsMesh)
60     Возвращает true
63 Возвращает false
```

<a id="sym-1060433"></a>

## FMergeActorsTool::CanMergeFromSelection

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 66 · function

```
bool FMergeActorsTool::CanMergeFromSelection() const
```

AST · строки 66–71

```
68 Объявляет — TArray<TSharedPtr<FMergeComponentData>> SelectedComponents;
69 Вызывает BuildMergeComponentDataFromSelection(SelectedComponents, bAllowShapeComponents)
70 Возвращает HasAtLeastOneStaticMesh(SelectedComponents)
```

<a id="sym-1060434"></a>

## FMergeActorsTool::CanMergeFromWidget

Source/Editor/MergeActors/Private/MergeActorsTool.cpp, строка 73 · function

```
bool FMergeActorsTool::CanMergeFromWidget() const
```

AST · строки 73–77

```
75 Объявляет — const TArray<TSharedPtr<FMergeComponentData>>& SelectedComponents = GetSelectedComponentsInWidget();
76 Возвращает HasAtLeastOneStaticMesh(SelectedComponents)
```

<a id="sym-1060435"></a>

## FMergeActorsTool::GetReplaceSourceActors

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 14 · prototype

```
bool FMergeActorsTool::GetReplaceSourceActors() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060428)

Комментарий исходника

```
IMergeActorsTool partial implementation
```

<a id="sym-1060436"></a>

## FMergeActorsTool::SetReplaceSourceActors

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 16 · prototype

```
void FMergeActorsTool::SetReplaceSourceActors(bool bReplaceSourceActors)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060429)

<a id="sym-1060437"></a>

## FMergeActorsTool::RunMergeFromSelection

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 18 · prototype

```
bool FMergeActorsTool::RunMergeFromSelection()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060430)

<a id="sym-1060438"></a>

## FMergeActorsTool::RunMergeFromWidget

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 20 · prototype

```
bool FMergeActorsTool::RunMergeFromWidget()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060431)

<a id="sym-1060439"></a>

## FMergeActorsTool::CanMergeFromSelection

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 22 · prototype

```
bool FMergeActorsTool::CanMergeFromSelection() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060433)

<a id="sym-1060440"></a>

## FMergeActorsTool::CanMergeFromWidget

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 24 · prototype

```
bool FMergeActorsTool::CanMergeFromWidget() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060434)

<a id="sym-1060441"></a>

## FMergeActorsTool::RunMerge

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 30 · prototype

```
bool FMergeActorsTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060442"></a>

## FMergeActorsTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MergeActorsTool.h, строка 35 · prototype

```
const TArray<TSharedPtr<FMergeComponentData>> & FMergeActorsTool::GetSelectedComponentsInWidget() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060443"></a>

## SMeshProxyCommonDialog::SMeshProxyCommonDialog

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 24 · function

```
SMeshProxyCommonDialog::SMeshProxyCommonDialog()
```

AST · строки 24–30

```
26 Записывает в bRefreshListView значение false
27 Записывает в MergeStaticMeshComponentsLabel значение LOCTEXT("MergeStaticMeshComponentsLabel", "Mesh Components to be incorporated in the merge:")
28 Записывает в SelectedComponentsListBoxToolTip значение LOCTEXT("SelectedComponentsListBoxToolTip", "The selected mesh components will be incorporated into the merged mesh")
29 Записывает в DeleteUndoLabel значение LOCTEXT("DeleteUndo", "Insufficient mesh components found for merging.")
```

<a id="sym-1060444"></a>

## SMeshProxyCommonDialog::~SMeshProxyCommonDialog

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 32 · function

```
SMeshProxyCommonDialog::~SMeshProxyCommonDialog()
```

AST · строки 32–39

```
35 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
36 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
37 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
38 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-1060445"></a>

## SMeshProxyCommonDialog::Construct

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 42 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMeshProxyCommonDialog::Construct(const FArguments & InArgs)
```

AST · строки 42–148

```
44 Вызывает UpdateSelectedStaticMeshComponents()
45 Вызывает CreateSettingsView()
48 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) // Left-side: the component selection pane + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) // We want to emulate the style of the table we'll place here .BorderImage(&FAppStyle::GetWidgetStyle<FTableRowStyle>("TableView.Row").EvenRowBackgroundBrush) [ SNew(SVerticalBox) // Selected components count + SVerticalBox::Slot() .AutoHeight() .Padding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MergeStaticMeshComponentsLabel) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { return FText::AsNumber(ComponentSelectionControl.NumSelectedMeshComponents); }) ] ] // List of selected/unselected components + SVerticalBox::Slot() .AutoHeight() .Padding(FAppStyle::GetMargin("StandardDialog.ContentPadding") + FAppStyle::GetMargin("StandardDialog.SlotPadding")) [ SAssignNew(ComponentSelectionControl.ComponentsListView, SListView<TSharedPtr<FMergeComponentData>>) .ListItemsSource(&ComponentSelectionControl.SelectedComponents) .OnGenerateRow(this, &SMeshProxyCommonDialog::MakeComponentListItemWidget) .ToolTipText(SelectedComponentsListBoxToolTip) ] ] ] // Right-side: the settings view + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SettingsView->AsShared() ] ] ] // Diagnostics bar + SVerticalBox::Slot() .AutoHeight() .Padding(10) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Yellow) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility_Lambda([this]()->EVisibility { return this->GetContentEnabledState() ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(STextBlock) .Text(DeleteUndoLabel) ] ] // Predictive results bar + SVerticalBox::Slot() .AutoHeight() .Padding(10) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Green) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Visibility_Lambda([this]()->EVisibility { return this->GetPredictedResultsText().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(STextBlock) .Text(this, &SMeshProxyCommonDialog::GetPredictedResultsText) ] ] ]
144 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &SMeshProxyCommonDialog::OnLevelSelectionChanged)
145 Вызывает USelection::SelectObjectEvent.AddRaw(this, &SMeshProxyCommonDialog::OnLevelSelectionChanged)
146 Вызывает FEditorDelegates::MapChange.AddSP(this, &SMeshProxyCommonDialog::OnMapChange)
147 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &SMeshProxyCommonDialog::OnNewCurrentLevel)
```

<a id="sym-1060446"></a>

## SMeshProxyCommonDialog::Construct::__anon6960868e0102

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 84 · function

```
FText SMeshProxyCommonDialog::Construct::__anon6960868e0102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Возвращает FText::AsNumber(ComponentSelectionControl.NumSelectedMeshComponents)
```

<a id="sym-1060447"></a>

## SMeshProxyCommonDialog::Construct::__anon6960868e0202

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 120 · function

```
EVisibility SMeshProxyCommonDialog::Construct::__anon6960868e0202()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Возвращает this->GetContentEnabledState() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1060448"></a>

## SMeshProxyCommonDialog::Construct::__anon6960868e0302

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 135 · function

```
EVisibility SMeshProxyCommonDialog::Construct::__anon6960868e0302()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Возвращает this->GetPredictedResultsText().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1060449"></a>

## SMeshProxyCommonDialog::OnMapChange

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 150 · function

```
void SMeshProxyCommonDialog::OnMapChange(uint32 MapFlags)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Reset()
```

<a id="sym-1060450"></a>

## SMeshProxyCommonDialog::OnNewCurrentLevel

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 155 · function

```
void SMeshProxyCommonDialog::OnNewCurrentLevel()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Reset()
```

<a id="sym-1060451"></a>

## SMeshProxyCommonDialog::Tick

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 160 · function

```
void SMeshProxyCommonDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 160–168

```
163 Если (bRefreshListView == true)
165   Вызывает ComponentSelectionControl.UpdateSelectedCompnentsAndListBox()
166   Записывает в bRefreshListView значение false
```

<a id="sym-1060452"></a>

## SMeshProxyCommonDialog::Reset

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 170 · function

```
void SMeshProxyCommonDialog::Reset()
```

Выполняет присваивание bRefreshListView из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в bRefreshListView значение true
```

<a id="sym-1060453"></a>

## SMeshProxyCommonDialog::GetContentEnabledState

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 175 · function

```
bool SMeshProxyCommonDialog::GetContentEnabledState() const
```

AST · строки 175–178

```
177 Возвращает (GetNumSelectedMeshComponents() >= 1)
```

<a id="sym-1060454"></a>

## SMeshProxyCommonDialog::UpdateSelectedStaticMeshComponents

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 180 · function

```
void SMeshProxyCommonDialog::UpdateSelectedStaticMeshComponents()
```

Передаёт управление ComponentSelectionControl.UpdateSelectedStaticMeshComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает ComponentSelectionControl.UpdateSelectedStaticMeshComponents()
```

<a id="sym-1060455"></a>

## SMeshProxyCommonDialog::MakeComponentListItemWidget

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 185 · function

```
TSharedRef<ITableRow> SMeshProxyCommonDialog::MakeComponentListItemWidget(TSharedPtr<FMergeComponentData> ComponentData,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат ComponentSelectionControl.MakeComponentListItemWidget с аргументами ComponentData, OwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает ComponentSelectionControl.MakeComponentListItemWidget(ComponentData, OwnerTable)
```

<a id="sym-1060456"></a>

## SMeshProxyCommonDialog::CreateSettingsView

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 191 · function

```
void SMeshProxyCommonDialog::CreateSettingsView()
```

AST · строки 191–219

```
194 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
196 Объявляет — FDetailsViewArgs DetailsViewArgs;
197 Записывает в DetailsViewArgs.bUpdatesFromSelection значение true
198 Записывает в DetailsViewArgs.bLockable значение true
199 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение false
200 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
201 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
202 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
204 Записывает в SettingsView значение EditModule.CreateDetailView(DetailsViewArgs)
207 Операция — struct Local { /** Delegate to show all properties */ static bool IsPropertyVisible(const FPropertyAndParent& PropertyAndParent, bool bInShouldShowNonEditable) { return (PropertyAndParent.Property.GetFName() != GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, GutterSpace)); } }
216 Вызывает SettingsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateStatic(&Local::IsPropertyVisible, true))
218 Вызывает SettingsView->OnFinishedChangingProperties().AddSP(this, &SMeshProxyCommonDialog::OnSettingChanged)
```

<a id="sym-1060457"></a>

## SMeshProxyCommonDialog::CreateSettingsView::Local::IsPropertyVisible

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 210 · function

```
bool SMeshProxyCommonDialog::CreateSettingsView::Local::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent,bool bInShouldShowNonEditable)
```

AST · строки 210–213

```
212 Возвращает (PropertyAndParent.Property.GetFName() != GET_MEMBER_NAME_CHECKED(FMaterialProxySettings, GutterSpace))
```

<a id="sym-1060458"></a>

## SMeshProxyCommonDialog::OnLevelSelectionChanged

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 223 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMeshProxyCommonDialog::OnLevelSelectionChanged(UObject * Obj)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Reset()
```

<a id="sym-1060459"></a>

## SMeshProxyCommonDialog::OnSettingChanged

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 228 · function

```
void SMeshProxyCommonDialog::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Reset()
```

<a id="sym-1060460"></a>

## SMeshProxyCommonDialog::GetPredictedResultsTextInternal

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 233 · function

```
FText SMeshProxyCommonDialog::GetPredictedResultsTextInternal() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FText()
```

<a id="sym-1060461"></a>

## SMeshProxyCommonDialog::GetPredictedResultsText

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.cpp, строка 238 · function

```
FText SMeshProxyCommonDialog::GetPredictedResultsText() const
```

Возвращает результат GetPredictedResultsTextInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает GetPredictedResultsTextInternal()
```

<a id="sym-1060462"></a>

## SMeshProxyCommonDialog::SLATE_BEGIN_ARGS

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 20 · function

```
SMeshProxyCommonDialog::SLATE_BEGIN_ARGS(SMeshProxyCommonDialog)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1060463"></a>

## SMeshProxyCommonDialog::SMeshProxyCommonDialog

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 28 · prototype

```
SMeshProxyCommonDialog::SMeshProxyCommonDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060443)

Комментарий исходника

```
*
```

<a id="sym-1060464"></a>

## SMeshProxyCommonDialog::~SMeshProxyCommonDialog

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 29 · prototype

```
SMeshProxyCommonDialog::~SMeshProxyCommonDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060444)

<a id="sym-1060465"></a>

## SMeshProxyCommonDialog::Construct

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 32 · prototype

```
void SMeshProxyCommonDialog::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
SWidget functions
```

<a id="sym-1060466"></a>

## SMeshProxyCommonDialog::GetSelectedComponents

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 35 · function

```
const TArray<TSharedPtr<FMergeComponentData>> & SMeshProxyCommonDialog::GetSelectedComponents() const
```

Границы Ctags · строки 35–35

```
35 Возвращает ComponentSelectionControl.SelectedComponents
```

<a id="sym-1060467"></a>

## SMeshProxyCommonDialog::GetNumSelectedMeshComponents

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 37 · function

```
const int32 SMeshProxyCommonDialog::GetNumSelectedMeshComponents() const
```

AST · строки 37–37

```
37 Возвращает ComponentSelectionControl.NumSelectedMeshComponents
```

<a id="sym-1060468"></a>

## SMeshProxyCommonDialog::Reset

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 40 · prototype

```
void SMeshProxyCommonDialog::Reset()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060452)

Комментарий исходника

```
Resets the state of the UI and flags it for refreshing
```

<a id="sym-1060469"></a>

## SMeshProxyCommonDialog::GetPredictedResultsTextInternal

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 44 · prototype

```
FText SMeshProxyCommonDialog::GetPredictedResultsTextInternal() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060460)

Комментарий исходника

```
Predicted results of the merge given the current settings
```

<a id="sym-1060470"></a>

## SMeshProxyCommonDialog::Tick

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 48 · prototype

```
void SMeshProxyCommonDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060451)

Комментарий исходника

```
Begin override SCompoundWidget
```

<a id="sym-1060471"></a>

## SMeshProxyCommonDialog::CreateSettingsView

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 52 · prototype

```
void SMeshProxyCommonDialog::CreateSettingsView()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060456)

Комментарий исходника

```
Creates and sets up the settings view element
```

<a id="sym-1060472"></a>

## SMeshProxyCommonDialog::MakeComponentListItemWidget

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 55 · prototype

```
TSharedRef<ITableRow> SMeshProxyCommonDialog::MakeComponentListItemWidget(TSharedPtr<FMergeComponentData> ComponentData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060455)

Комментарий исходника

```
Delegate for the creation of the list view item's widget
```

<a id="sym-1060473"></a>

## SMeshProxyCommonDialog::GetContentEnabledState

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 58 · prototype

```
bool SMeshProxyCommonDialog::GetContentEnabledState() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060453)

Комментарий исходника

```
Delegate to determine whether or not the UI elements should be enabled (determined by number of selected actors / mesh components)
```

<a id="sym-1060474"></a>

## SMeshProxyCommonDialog::OnLevelSelectionChanged

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 61 · prototype

```
void SMeshProxyCommonDialog::OnLevelSelectionChanged(UObject * Obj)
```

Комментарий исходника

```
Editor delegates for map and selection changes
```

<a id="sym-1060475"></a>

## SMeshProxyCommonDialog::OnMapChange

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 62 · prototype

```
void SMeshProxyCommonDialog::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060449)

<a id="sym-1060476"></a>

## SMeshProxyCommonDialog::OnNewCurrentLevel

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 63 · prototype

```
void SMeshProxyCommonDialog::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060450)

<a id="sym-1060477"></a>

## SMeshProxyCommonDialog::OnSettingChanged

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 64 · prototype

```
void SMeshProxyCommonDialog::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060459)

<a id="sym-1060478"></a>

## SMeshProxyCommonDialog::GetPredictedResultsText

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 67 · prototype

```
FText SMeshProxyCommonDialog::GetPredictedResultsText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060461)

Комментарий исходника

```
Delegates for predicted results display
```

<a id="sym-1060479"></a>

## SMeshProxyCommonDialog::UpdateSelectedStaticMeshComponents

Source/Editor/MergeActors/Private/MergeProxyUtils/SMeshProxyCommonDialog.h, строка 70 · prototype

```
void SMeshProxyCommonDialog::UpdateSelectedStaticMeshComponents()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060454)

Комментарий исходника

```
Updates the selection control
```

<a id="sym-1060480"></a>

## BuildMergeComponentDataFromSelection

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 22 · function

```
void BuildMergeComponentDataFromSelection(TArray<TSharedPtr<FMergeComponentData>> & OutComponentsData,bool bAllowShapeComponents)
```

AST · строки 22–77

```
24 Вызывает OutComponentsData.Empty()
27 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
29 Объявляет — TSet<AActor*> Actors;
31 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
33   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
34   Если (Actor)
36     Вызывает Actors.Add(Actor)
39     Вызывает Actor->EditorGetUnderlyingActors(Actors)
43 Перебор — for (AActor* Actor : Actors)
45   Вызывает check(Actor != nullptr)
47   Объявляет — TArray<UPrimitiveComponent*> PrimComponents;
48   Вызывает Actor->GetComponents(PrimComponents)
49   Перебор — for (UPrimitiveComponent* PrimComponent : PrimComponents)
51     Объявляет — bool bInclude = false;
52     Объявляет — bool bShouldIncorporate = false;
53     Объявляет — bool bIsMesh = false;
54     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimComponent))
56       Записывает в bShouldIncorporate значение (StaticMeshComponent->GetStaticMesh() != nullptr)
57       Записывает в bInclude значение true
58       Записывает в bIsMesh значение true
60     Иначе
60       Если (UShapeComponent* ShapeComponent = Cast<UShapeComponent>(PrimComponent))
62         Если (bAllowShapeComponents)
64           Записывает в bShouldIncorporate значение true
65           Записывает в bInclude значение true
69     Если (bInclude)
71       Вызывает OutComponentsData.Add(TSharedPtr<FMergeComponentData>(new FMergeComponentData(PrimComponent)))
72       Объявляет — TSharedPtr<FMergeComponentData>& ComponentData = OutComponentsData.Last();
73       Записывает в ComponentData->bShouldIncorporate значение bShouldIncorporate
```

<a id="sym-1060481"></a>

## BuildActorsListFromMergeComponentsData

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 79 · function

```
void BuildActorsListFromMergeComponentsData(const TArray<TSharedPtr<FMergeComponentData>> & InComponentsData,TArray<AActor * > & OutActors,TArray<ULevel * > * OutLevels)
```

AST · строки 79–91

```
81 Перебор — for (const TSharedPtr<FMergeComponentData>& SelectedComponent : InComponentsData)
83   Если (SelectedComponent->PrimComponent.IsValid())
85     Объявляет — AActor* Actor = SelectedComponent->PrimComponent.Get()->GetOwner();
86     Вызывает OutActors.AddUnique(Actor)
87     Если (OutLevels)
88       Вызывает OutLevels->AddUnique(Actor->GetLevel())
```

<a id="sym-1060482"></a>

## GetPackageNameForMergeAction

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 93 · function

```
bool GetPackageNameForMergeAction(const FString & DefaultPackageName,FString & OutPackageName)
```

AST · строки 93–125

```
95 Если (DefaultPackageName.Len() > 0)
97   Объявляет — const FString DefaultPath = FPackageName::GetLongPackagePath(DefaultPackageName);
98   Объявляет — const FString DefaultName = FPackageName::GetShortName(DefaultPackageName);
101   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
102   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("CreateMergedActorTitle", "Create Merged Actor")
103   Записывает в SaveAssetDialogConfig.DefaultPath значение DefaultPath
104   Записывает в SaveAssetDialogConfig.DefaultAssetName значение DefaultName
105   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
106   Записывает в SaveAssetDialogConfig.AssetClassNames значение { UStaticMesh::StaticClass()->GetClassPathName() }
108   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
109   Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
110   Если (!SaveObjectPath.IsEmpty())
112     Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
113     Возвращает true
115   Иначе
117     Возвращает false
120 Иначе
122   Записывает в OutPackageName значение DefaultPackageName
123   Возвращает true
```

<a id="sym-1060483"></a>

## FComponentSelectionControl::UpdateSelectedCompnentsAndListBox

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 127 · function

```
void FComponentSelectionControl::UpdateSelectedCompnentsAndListBox()
```

AST · строки 127–133

```
129 Вызывает StoreCheckBoxState()
130 Вызывает UpdateSelectedStaticMeshComponents()
131 Вызывает ComponentsListView->ClearSelection()
132 Вызывает ComponentsListView->RequestListRefresh()
```

<a id="sym-1060484"></a>

## FComponentSelectionControl::StoreCheckBoxState

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 135 · function

```
void FComponentSelectionControl::StoreCheckBoxState()
```

AST · строки 135–146

```
137 Вызывает StoredCheckBoxStates.Empty()
140 Перебор — for (TSharedPtr<FMergeComponentData> SelectedComponent : SelectedComponents)
142   Объявляет — UPrimitiveComponent* PrimComponent = SelectedComponent->PrimComponent.Get();
143   Объявляет — const ECheckBoxState State = SelectedComponent->bShouldIncorporate ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
144   Вызывает StoredCheckBoxStates.Add(PrimComponent, State)
```

<a id="sym-1060485"></a>

## FComponentSelectionControl::UpdateSelectedStaticMeshComponents

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 148 · function

```
void FComponentSelectionControl::UpdateSelectedStaticMeshComponents()
```

AST · строки 148–170

```
150 Вызывает BuildMergeComponentDataFromSelection(SelectedComponents, bAllowShapeComponents)
153 Записывает в NumSelectedMeshComponents значение 0
155 Перебор — for (TSharedPtr<FMergeComponentData>& ComponentData : SelectedComponents)
157   Объявляет — ECheckBoxState* StoredState = StoredCheckBoxStates.Find(ComponentData->PrimComponent.Get());
158   Если (StoredState != nullptr)
160     Записывает в ComponentData->bShouldIncorporate значение (*StoredState == ECheckBoxState::Checked)
164   Объявляет — const bool bIsMesh = (Cast<UStaticMeshComponent>(ComponentData->PrimComponent.Get()) != nullptr);
165   Если (ComponentData->bShouldIncorporate && bIsMesh)
167     Операция — NumSelectedMeshComponents++
```

<a id="sym-1060486"></a>

## FComponentSelectionControl::MakeComponentListItemWidget

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 172 · function

```
TSharedRef<ITableRow> FComponentSelectionControl::MakeComponentListItemWidget(TSharedPtr<FMergeComponentData> ComponentData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 172–250

```
174 Вызывает check(ComponentData->PrimComponent != nullptr)
177 Объявляет — bool bEnabled = true;
178 Объявляет — bool bIsMesh = false;
181 Объявляет — ECheckBoxState State = bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
182 Объявляет — ECheckBoxState* StoredState = StoredCheckBoxStates.Find(ComponentData->PrimComponent.Get());
183 Если (StoredState)
185   Записывает в State значение *StoredState
188 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ComponentData->PrimComponent.Get()))
190   Записывает в bEnabled значение (StaticMeshComponent->GetStaticMesh() != nullptr)
191   Записывает в bIsMesh значение true
195 Возвращает SNew(STableRow<TSharedPtr<FMergeComponentData>>, OwnerTable) [ SNew(SBox) [ // Disable UI element if this static mesh component has invalid static mesh data SNew(SHorizontalBox) .IsEnabled(bEnabled) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(State) .ToolTipText(LOCTEXT("IncorporateCheckBoxToolTip", "When ticked the Component will be incorporated into the merge")) .OnCheckStateChanged_Lambda([this, ComponentData, bIsMesh](ECheckBoxState NewState) { ComponentData->bShouldIncorporate = (NewState == ECheckBoxState::Checked); if (bIsMesh) { this->NumSelectedMeshComponents += (NewState == ECheckBoxState::Checked) ? 1 : -1; } }) ] + SHorizontalBox::Slot() .Padding(5.0, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([ComponentData]() -> FText { if (ComponentData.IsValid() && ComponentData->PrimComponent.IsValid()) { const FString OwningActorName = ComponentData->PrimComponent->GetOwner()->GetName(); const FString ComponentName = ComponentData->PrimComponent->GetName(); FString ComponentInfo; if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ComponentData->PrimComponent.Get())) { ComponentInfo = (StaticMeshComponent->GetStaticMesh() != nullptr) ? StaticMeshComponent->GetStaticMesh()->GetName() : TEXT("No Static Mesh Available"); } else if (UShapeComponent* ShapeComponent = Cast<UShapeComponent>(ComponentData->PrimComponent.Get())) { ComponentInfo = ShapeComponent->GetClass()->GetName(); } return FText::FromString(OwningActorName + " - " + ComponentInfo + " - " + ComponentName); } return FText::FromString("Invalid Actor"); }) ] ] ]
```

<a id="sym-1060487"></a>

## FComponentSelectionControl::MakeComponentListItemWidget::__anon3f07cb840102

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 210 · function

```
FComponentSelectionControl::MakeComponentListItemWidget::__anon3f07cb840102(ECheckBoxState NewState)
```

Лямбда AST · строки 210–217

```
209 Захват лямбды — [this, ComponentData, bIsMesh]
211 Записывает в ComponentData->bShouldIncorporate значение (NewState == ECheckBoxState::Checked)
213 Если (bIsMesh)
215   Обновляет this->NumSelectedMeshComponents операцией += с (NewState == ECheckBoxState::Checked) ? 1 : -1
```

<a id="sym-1060488"></a>

## FComponentSelectionControl::MakeComponentListItemWidget::__anon3f07cb840202

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.cpp, строка 226 · function

```
FText FComponentSelectionControl::MakeComponentListItemWidget::__anon3f07cb840202()
```

Лямбда AST · строки 226–245

```
225 Захват лямбды — [ComponentData]
227 Если (ComponentData.IsValid() && ComponentData->PrimComponent.IsValid())
229   Объявляет — const FString OwningActorName = ComponentData->PrimComponent->GetOwner()->GetName();
230   Объявляет — const FString ComponentName = ComponentData->PrimComponent->GetName();
231   Объявляет — FString ComponentInfo;
232   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ComponentData->PrimComponent.Get()))
234     Записывает в ComponentInfo значение (StaticMeshComponent->GetStaticMesh() != nullptr) ? StaticMeshComponent->GetStaticMesh()->GetName() : TEXT("No Static Mesh Available")
236   Иначе
236     Если (UShapeComponent* ShapeComponent = Cast<UShapeComponent>(ComponentData->PrimComponent.Get()))
238       Записывает в ComponentInfo значение ShapeComponent->GetClass()->GetName()
241   Возвращает FText::FromString(OwningActorName + " - " + ComponentInfo + " - " + ComponentName)
244 Возвращает FText::FromString("Invalid Actor")
```

<a id="sym-1060489"></a>

## FMergeComponentData::FMergeComponentData

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 14 · function

```
FMergeComponentData::FMergeComponentData(UPrimitiveComponent * InPrimComponent)
```

AST · строки 14–17

```
15 Инициализирует — : PrimComponent(InPrimComponent) , bShouldIncorporate(true)
17 Пустое тело функции.
```

<a id="sym-1060490"></a>

## BuildMergeComponentDataFromSelection

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 25 · prototype

```
void BuildMergeComponentDataFromSelection(TArray<TSharedPtr<FMergeComponentData>> & OutComponentsData,bool bAllowShapeComponents)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060480)

<a id="sym-1060491"></a>

## BuildActorsListFromMergeComponentsData

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 26 · prototype

```
void BuildActorsListFromMergeComponentsData(const TArray<TSharedPtr<FMergeComponentData>> & InComponentsData,TArray<AActor * > & OutActors,TArray<ULevel * > * OutLevels=nullptr)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060481)

<a id="sym-1060492"></a>

## GetPackageNameForMergeAction

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 27 · prototype

```
bool GetPackageNameForMergeAction(const FString & DefaultPackageName,FString & OutPackageName)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060482)

<a id="sym-1060493"></a>

## FComponentSelectionControl::MakeComponentListItemWidget

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 33 · prototype

```
TSharedRef<ITableRow> FComponentSelectionControl::MakeComponentListItemWidget(TSharedPtr<FMergeComponentData> ComponentData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060486)

Комментарий исходника

```
Delegate for the creation of the list view item's widget
```

<a id="sym-1060494"></a>

## FComponentSelectionControl::UpdateSelectedCompnentsAndListBox

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 36 · prototype

```
void FComponentSelectionControl::UpdateSelectedCompnentsAndListBox()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060483)

<a id="sym-1060495"></a>

## FComponentSelectionControl::StoreCheckBoxState

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 39 · prototype

```
void FComponentSelectionControl::StoreCheckBoxState()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060484)

Комментарий исходника

```
Stores the individual check box states for the currently selected mesh components
```

<a id="sym-1060496"></a>

## FComponentSelectionControl::UpdateSelectedStaticMeshComponents

Source/Editor/MergeActors/Private/MergeProxyUtils/Utils.h, строка 42 · prototype

```
void FComponentSelectionControl::UpdateSelectedStaticMeshComponents()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060485)

Комментарий исходника

```
Updates SelectedMeshComponent array according to retrieved mesh components from editor selection
```

<a id="sym-1060497"></a>

## FMeshApproximationTool::FMeshApproximationTool

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 49 · function

```
FMeshApproximationTool::FMeshApproximationTool()
```

AST · строки 49–52

```
51 Записывает в SettingsObject значение UMeshApproximationSettingsObject::Get()
```

<a id="sym-1060498"></a>

## FMeshApproximationTool::~FMeshApproximationTool

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 54 · function

```
FMeshApproximationTool::~FMeshApproximationTool()
```

AST · строки 54–58

```
56 Вызывает UMeshApproximationSettingsObject::Destroy()
57 Записывает в SettingsObject значение nullptr
```

<a id="sym-1060499"></a>

## FMeshApproximationTool::GetWidget

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 60 · function

```
TSharedRef<SWidget> FMeshApproximationTool::GetWidget()
```

AST · строки 60–64

```
62 Вызывает SAssignNew(ProxyDialog, SMeshApproximationDialog, this)
63 Возвращает ProxyDialog.ToSharedRef()
```

<a id="sym-1060500"></a>

## FMeshApproximationTool::GetIconName

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 66 · function

```
FName FMeshApproximationTool::GetIconName() const
```

AST · строки 66–69

```
68 Возвращает "MergeActors.Approximate"
```

<a id="sym-1060501"></a>

## FMeshApproximationTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 71 · function

```
FText FMeshApproximationTool::GetToolNameText() const
```

Возвращает результат LOCTEXT с аргументами "MeshApproximationToolName", "Approximate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("MeshApproximationToolName", "Approximate")
```

<a id="sym-1060502"></a>

## FMeshApproximationTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 76 · function

```
FText FMeshApproximationTool::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MeshApproximationToolTooltip", "Merge source actors meshes and perform an approximation pass. Will generate a single static mesh with baked textures.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает LOCTEXT("MeshApproximationToolTooltip", "Merge source actors meshes and perform an approximation pass. Will generate a single static mesh with baked textures.")
```

<a id="sym-1060503"></a>

## FMeshApproximationTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 81 · function

```
FString FMeshApproximationTool::GetDefaultPackageName() const
```

AST · строки 81–120

```
83 Объявляет — FString PackageName;
85 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
89 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
91   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
92   Если (Actor)
94     Объявляет — TInlineComponentArray<UStaticMeshComponent*> SMComponets;
95     Вызывает Actor->GetComponents(SMComponets)
96     Перебор — for (UStaticMeshComponent* Component : SMComponets)
98       Если (Component->GetStaticMesh())
100         Записывает в PackageName значение FPackageName::GetLongPackagePath(Component->GetStaticMesh()->GetOutermost()->GetName())
101         Обновляет PackageName операцией += с FString(TEXT("/APPROX_")) + Component->GetStaticMesh()->GetName()
102         Выходит из ближайшего цикла или switch — break;
107   Если (!PackageName.IsEmpty())
109     Выходит из ближайшего цикла или switch — break;
113 Если (PackageName.IsEmpty())
115   Записывает в PackageName значение FPackageName::FilenameToLongPackageName(FPaths::ProjectContentDir() + TEXT("APPROX"))
116   Записывает в PackageName значение MakeUniqueObjectName(NULL, UPackage::StaticClass(), *PackageName).ToString()
119 Возвращает PackageName
```

<a id="sym-1060504"></a>

## FMeshApproximationTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 123 · function

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshApproximationTool::GetSelectedComponentsInWidget() const
```

Возвращает результат ProxyDialog->GetSelectedComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает ProxyDialog->GetSelectedComponents()
```

<a id="sym-1060505"></a>

## ReplaceSourceActorsByApproximationMeshes

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 129 · function

```
void ReplaceSourceActorsByApproximationMeshes(TArray<UObject * > & NewAssetsToSync,ULevel * Level,TArray<AActor * > & Actors)
```

AST · строки 129–156

```
131 Объявляет — UStaticMesh* MergedMesh = nullptr;
132 Если (NewAssetsToSync.FindItemByClass(&MergedMesh))
134   Вызывает Level->Modify()
136   Объявляет — UWorld* World = Level->OwningWorld;
137   Объявляет — FActorSpawnParameters Params;
138   Записывает в Params.OverrideLevel значение Level
139   Объявляет — FRotator MergedActorRotation(ForceInit);
141   Объявляет — FVector MergedActorLocation(0, 0, 0);
143   Объявляет — AStaticMeshActor* MergedActor = World->SpawnActor<AStaticMeshActor>(MergedActorLocation, MergedActorRotation, Params);
144   Вызывает MergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
145   Вызывает MergedActor->SetActorLabel(MergedMesh->GetName())
146   Вызывает World->UpdateCullDistanceVolumes(MergedActor, MergedActor->GetStaticMeshComponent())
147   Вызывает GEditor->SelectNone(true, true)
148   Вызывает GEditor->SelectActor(MergedActor, true, true)
151   Перебор — for (AActor* Actor : Actors)
153     Вызывает Actor->Destroy()
```

<a id="sym-1060506"></a>

## FMeshApproximationTool::RunMerge

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 158 · function

```
bool FMeshApproximationTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

AST · строки 158–301

```
160 Объявляет — TArray<AActor*> Actors;
161 Объявляет — TArray<ULevel*> UniqueLevels;
162 Объявляет — TArray<UObject*> AssetsToSync;
164 Вызывает BuildActorsListFromMergeComponentsData(SelectedComponents, Actors, bReplaceSourceActors ? &UniqueLevels : nullptr)
167 Если (UniqueLevels.Num() > 1 && bReplaceSourceActors)
169   Объявляет — FText Message = NSLOCTEXT("UnrealEd", "FailedToMergeActorsSublevels_Msg", "The selected actors should be in the same level");
170   Объявляет — const FText Title = NSLOCTEXT("UnrealEd", "FailedToMergeActors_Title", "Unable to merge actors");
171   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
172   Возвращает false
175 Объявляет — const FMeshApproximationSettings& UseSettings = SettingsObject->Settings;
177 Объявляет — IGeometryProcessingInterfacesModule& GeomProcInterfaces = FModuleManager::Get().LoadModuleChecked<IGeometryProcessingInterfacesModule>("GeometryProcessingInterfaces");
178 Объявляет — IGeometryProcessing_ApproximateActors* ApproxActorsAPI = GeomProcInterfaces.GetApproximateActorsImplementation();
184 Объявляет — IGeometryProcessing_ApproximateActors::FOptions Options = ApproxActorsAPI->ConstructOptions(UseSettings);
186 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
187 Объявляет — auto IsValidPrimitiveComponent = [](const TSharedPtr<FMergeComponentData>& Component) { return Component.IsValid() && Component.Get()->bShouldIncorporate; };
188 Объявляет — auto GetPrimitiveComponent = [](const TSharedPtr<FMergeComponentData>& Component) { return Component.Get()->PrimComponent.Get(); };
189 Вызывает Algo::TransformIf(SelectedComponents, PrimitiveComponents, IsValidPrimitiveComponent, GetPrimitiveComponent)
192 Если (UseSettings.MaterialSettings.ResolveTexelDensity(PrimitiveComponents, Options.MeshTexelDensity))
194   Записывает в Options.TextureSizePolicy значение IGeometryProcessing_ApproximateActors::ETextureSizePolicy::TexelDensity
198 Объявляет — const FString NewAssetNamePrefix(TEXT("NEWASSET_"));
199 Объявляет — FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
200 Объявляет — FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
201 Записывает в Options.BasePackagePath значение PackagePath / NewAssetNamePrefix + AssetName
204 Объявляет — IGeometryProcessing_ApproximateActors::FInput Input;
206 Перебор — for (const TSharedPtr<FMergeComponentData>& SelectedComponent : SelectedComponents)
209   Если (SelectedComponent->bShouldIncorporate && SelectedComponent->PrimComponent.IsValid())
211     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SelectedComponent->PrimComponent.Get()))
213       Если (StaticMeshComponent->GetStaticMesh() != nullptr)
215         Вызывает Input.Components.Add(StaticMeshComponent)
222 Объявляет — IGeometryProcessing_ApproximateActors::FResults Results;
223 Вызывает ApproxActorsAPI->ApproximateActors(Input, Options, Results)
225 Объявляет — auto ProcessNewAsset = [&PackagePath, &NewAssetNamePrefix](UObject* NewAsset) { // Move asset out of the temp package and into its final package { FString AssetName = NewAsset->GetName(); AssetName.RemoveFromStart(NewAssetNamePrefix); FString TargetPackageName = FPaths::Combine(PackagePath, AssetName); UPackage* TargetPackage = CreatePackage(*TargetPackageName); TargetPackage->FullyLoad(); // Remplace existing asset UObject* AssetToReplace = StaticFindObjectFast(UObject::StaticClass(), TargetPackage, *AssetName); if (AssetToReplace) { // Replace references TArray<UObject*> ObjectsToReplace(&AssetToReplace, 1); ObjectTools::ForceReplaceReferences(NewAsset, ObjectsToReplace); // Move the previous asset to the transient package AssetToReplace->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional); } UPackage* TempPackage = NewAsset->GetPackage(); // Rename the asset to its final destination NewAsset->Rename(*AssetName, TargetPackage, REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch); check(NewAsset->HasAllFlags(RF_Public | RF_Standalone)); // Clean up flags on the temp package. It is not useful anymore. TempPackage->ClearDirtyFlag(); TempPackage->SetFlags(RF_Transient); TempPackage->ClearFlags(RF_Public | RF_Standalone); } // Notify Asset Browser about new Assets FAssetRegistryModule::AssetCreated(NewAsset); };
264 Если (Results.ResultCode != IGeometryProcessing_ApproximateActors::EResultCode::Success)
266   Объявляет — FText Message;
267   Объявляет — FText Title = LOCTEXT("ApproximateActorsFailed_Title", "Failed to merge actors");
269   Выбор ветви — switch (Results.ResultCode)
271     Ветка IGeometryProcessing_ApproximateActors::EResultCode::MeshGenerationFailed
272       Записывает в Message значение LOCTEXT("ApproximateActors_MeshGeneratedFailed", "Mesh generation failed. Please review the merge settings and look for additional errors in the console log.")
273       Выходит из ближайшего цикла или switch — break;
274     Ветка IGeometryProcessing_ApproximateActors::EResultCode::MaterialGenerationFailed
275       Записывает в Message значение LOCTEXT("ApproximateActors_MaterialGenerationFailed", "Material generation failed. Please review the merge settings and look for additional errors in the console log.")
276       Выходит из ближайшего цикла или switch — break;
277     Ветка IGeometryProcessing_ApproximateActors::EResultCode::UnknownError
278       Записывает в Message значение LOCTEXT("ApproximateActors_UnknownError", "Unknown merge error. Please review the merge settings and look for additional errors in the console log.")
279       Выходит из ближайшего цикла или switch — break;
282   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
283   Возвращает false
286 Вызывает Algo::ForEach(Results.NewMeshAssets, ProcessNewAsset)
287 Вызывает Algo::ForEach(Results.NewMaterials, ProcessNewAsset)
288 Вызывает Algo::ForEach(Results.NewTextures, ProcessNewAsset)
290 Если (ensure(Results.NewMeshAssets.Num() == 1))
292   Объявляет — TArray<UObject*> NewAssetsToSync;
293   Вызывает NewAssetsToSync.Add(Results.NewMeshAssets[0])
294   Если (bReplaceSourceActors && UniqueLevels[0])
296     Вызывает ReplaceSourceActorsByApproximationMeshes(NewAssetsToSync, UniqueLevels[0], Actors)
300 Возвращает true
```

<a id="sym-1060507"></a>

## FMeshApproximationTool::RunMerge::__anon92315bbc0102

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 187 · function

```
FMeshApproximationTool::RunMerge::__anon92315bbc0102(const TSharedPtr<FMergeComponentData>& Component)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — []
187 Возвращает Component.IsValid() && Component.Get()->bShouldIncorporate
```

<a id="sym-1060508"></a>

## FMeshApproximationTool::RunMerge::__anon92315bbc0202

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 188 · function

```
FMeshApproximationTool::RunMerge::__anon92315bbc0202(const TSharedPtr<FMergeComponentData>& Component)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает Component.Get()->PrimComponent.Get()
```

<a id="sym-1060509"></a>

## FMeshApproximationTool::RunMerge::__anon92315bbc0302

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.cpp, строка 226 · function

```
FMeshApproximationTool::RunMerge::__anon92315bbc0302(UObject* NewAsset)
```

Лямбда AST · строки 226–262

```
225 Захват лямбды — [&PackagePath, &NewAssetNamePrefix]
229 Объявляет — FString AssetName = NewAsset->GetName();
230 Вызывает AssetName.RemoveFromStart(NewAssetNamePrefix)
231 Объявляет — FString TargetPackageName = FPaths::Combine(PackagePath, AssetName);
233 Объявляет — UPackage* TargetPackage = CreatePackage(*TargetPackageName);
234 Вызывает TargetPackage->FullyLoad()
237 Объявляет — UObject* AssetToReplace = StaticFindObjectFast(UObject::StaticClass(), TargetPackage, *AssetName);
238 Если (AssetToReplace)
241   Объявляет — TArray<UObject*> ObjectsToReplace(&AssetToReplace, 1);
242   Вызывает ObjectTools::ForceReplaceReferences(NewAsset, ObjectsToReplace)
245   Вызывает AssetToReplace->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
248 Объявляет — UPackage* TempPackage = NewAsset->GetPackage();
251 Вызывает NewAsset->Rename(*AssetName, TargetPackage, REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
252 Вызывает check(NewAsset->HasAllFlags(RF_Public | RF_Standalone))
255 Вызывает TempPackage->ClearDirtyFlag()
256 Вызывает TempPackage->SetFlags(RF_Transient)
257 Вызывает TempPackage->ClearFlags(RF_Public | RF_Standalone)
261 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
```

<a id="sym-1060510"></a>

## UMeshApproximationSettingsObject::UMeshApproximationSettingsObject

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 19 · function

```
UMeshApproximationSettingsObject::UMeshApproximationSettingsObject()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1060511"></a>

## UMeshApproximationSettingsObject::Get

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 23 · function

```
UMeshApproximationSettingsObject * UMeshApproximationSettingsObject::Get()
```

AST · строки 23–34

```
26 Если (!bInitialized)
28   Записывает в DefaultSettings значение DuplicateObject(GetMutableDefault<UMeshApproximationSettingsObject>(), nullptr)
29   Вызывает DefaultSettings->AddToRoot()
30   Записывает в bInitialized значение true
33 Возвращает DefaultSettings
```

<a id="sym-1060512"></a>

## UMeshApproximationSettingsObject::Destroy

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 36 · function

```
void UMeshApproximationSettingsObject::Destroy()
```

AST · строки 36–49

```
38 Если (bInitialized)
40   Если (UObjectInitialized() && DefaultSettings)
42     Вызывает DefaultSettings->RemoveFromRoot()
43     Вызывает DefaultSettings->MarkAsGarbage()
46   Записывает в DefaultSettings значение nullptr
47   Записывает в bInitialized значение false
```

<a id="sym-1060513"></a>

## FMeshApproximationTool::FMeshApproximationTool

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 67 · prototype

```
FMeshApproximationTool::FMeshApproximationTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060497)

<a id="sym-1060514"></a>

## FMeshApproximationTool::~FMeshApproximationTool

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 68 · prototype

```
FMeshApproximationTool::~FMeshApproximationTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060498)

<a id="sym-1060515"></a>

## FMeshApproximationTool::GetWidget

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 71 · prototype

```
TSharedRef<SWidget> FMeshApproximationTool::GetWidget()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060499)

Комментарий исходника

```
IMergeActorsTool interface
```

<a id="sym-1060516"></a>

## FMeshApproximationTool::GetIconName

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 72 · prototype

```
FName FMeshApproximationTool::GetIconName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060500)

<a id="sym-1060517"></a>

## FMeshApproximationTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 73 · prototype

```
FText FMeshApproximationTool::GetToolNameText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060501)

<a id="sym-1060518"></a>

## FMeshApproximationTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 74 · prototype

```
FText FMeshApproximationTool::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060502)

<a id="sym-1060519"></a>

## FMeshApproximationTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 75 · prototype

```
FString FMeshApproximationTool::GetDefaultPackageName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060503)

<a id="sym-1060520"></a>

## FMeshApproximationTool::RunMerge

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 78 · prototype

```
bool FMeshApproximationTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060506)

<a id="sym-1060521"></a>

## FMeshApproximationTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshApproximationTool/MeshApproximationTool.h, строка 79 · prototype

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshApproximationTool::GetSelectedComponentsInWidget() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060504)

<a id="sym-1060522"></a>

## SMeshApproximationDialog::SMeshApproximationDialog

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.cpp, строка 28 · function

```
SMeshApproximationDialog::SMeshApproximationDialog()
```

AST · строки 28–33

```
30 Записывает в MergeStaticMeshComponentsLabel значение LOCTEXT("CreateProxyMeshComponentsLabel", "Mesh components used to compute the proxy mesh:")
31 Записывает в SelectedComponentsListBoxToolTip значение LOCTEXT("CreateProxyMeshSelectedComponentsListBoxToolTip", "The selected mesh components will be used to compute the proxy mesh")
32 Записывает в DeleteUndoLabel значение LOCTEXT("DeleteUndo", "Insufficient mesh components found for Mesh Approximation.")
```

<a id="sym-1060523"></a>

## SMeshApproximationDialog::~SMeshApproximationDialog

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.cpp, строка 35 · function

```
SMeshApproximationDialog::~SMeshApproximationDialog()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1060524"></a>

## SMeshApproximationDialog::Construct

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.cpp, строка 40 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMeshApproximationDialog::Construct(const FArguments & InArgs,FMeshApproximationTool * InTool)
```

AST · строки 40–49

```
42 Вызывает checkf(InTool != nullptr, TEXT("Invalid owner tool supplied"))
43 Записывает в Tool значение InTool
45 Вызывает SMeshProxyCommonDialog::Construct(SMeshProxyCommonDialog::FArguments())
47 Записывает в ProxySettings значение UMeshApproximationSettingsObject::Get()
48 Вызывает SettingsView->SetObject(ProxySettings)
```

<a id="sym-1060525"></a>

## SMeshApproximationDialog::SLATE_BEGIN_ARGS

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.h, строка 24 · function

```
SMeshApproximationDialog::SLATE_BEGIN_ARGS(SMeshApproximationDialog)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1060526"></a>

## SMeshApproximationDialog::SMeshApproximationDialog

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.h, строка 31 · prototype

```
SMeshApproximationDialog::SMeshApproximationDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060522)

Комментарий исходника

```
*
```

<a id="sym-1060527"></a>

## SMeshApproximationDialog::~SMeshApproximationDialog

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.h, строка 32 · prototype

```
SMeshApproximationDialog::~SMeshApproximationDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060523)

<a id="sym-1060528"></a>

## SMeshApproximationDialog::Construct

Source/Editor/MergeActors/Private/MeshApproximationTool/SMeshApproximationDialog.h, строка 35 · prototype

```
void SMeshApproximationDialog::Construct(const FArguments & InArgs,FMeshApproximationTool * InTool)
```

Комментарий исходника

```
SWidget functions
```

<a id="sym-1060529"></a>

## FMeshInstancingTool::FMeshInstancingTool

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 31 · function

```
FMeshInstancingTool::FMeshInstancingTool()
```

AST · строки 31–35

```
33 Записывает в bAllowShapeComponents значение false
34 Записывает в SettingsObject значение UMeshInstancingSettingsObject::Get()
```

<a id="sym-1060530"></a>

## FMeshInstancingTool::~FMeshInstancingTool

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 37 · function

```
FMeshInstancingTool::~FMeshInstancingTool()
```

AST · строки 37–41

```
39 Вызывает UMeshInstancingSettingsObject::Destroy()
40 Записывает в SettingsObject значение nullptr
```

<a id="sym-1060531"></a>

## FMeshInstancingTool::GetWidget

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 43 · function

```
TSharedRef<SWidget> FMeshInstancingTool::GetWidget()
```

AST · строки 43–47

```
45 Вызывает SAssignNew(InstancingDialog, SMeshInstancingDialog, this)
46 Возвращает InstancingDialog.ToSharedRef()
```

<a id="sym-1060532"></a>

## FMeshInstancingTool::GetIconName

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 49 · function

```
FName FMeshInstancingTool::GetIconName() const
```

AST · строки 49–52

```
51 Возвращает "MergeActors.MeshInstancingTool"
```

<a id="sym-1060533"></a>

## FMeshInstancingTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 54 · function

```
FText FMeshInstancingTool::GetToolNameText() const
```

Возвращает результат LOCTEXT с аргументами "MeshInstancingToolName", "Batch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает LOCTEXT("MeshInstancingToolName", "Batch")
```

<a id="sym-1060534"></a>

## FMeshInstancingTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 59 · function

```
FText FMeshInstancingTool::GetTooltipText() const
```

AST · строки 59–62

```
61 Возвращает LOCTEXT("MeshInstancingToolTooltip", "Batch the source actors components to use instancing as much as possible. Will generate an actor with instanced static mesh component(s).")
```

<a id="sym-1060535"></a>

## FMeshInstancingTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 64 · function

```
FString FMeshInstancingTool::GetDefaultPackageName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FString()
```

<a id="sym-1060536"></a>

## FMeshInstancingTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 69 · function

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshInstancingTool::GetSelectedComponentsInWidget() const
```

Возвращает результат InstancingDialog->GetSelectedComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает InstancingDialog->GetSelectedComponents()
```

<a id="sym-1060537"></a>

## FMeshInstancingTool::RunMerge

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 74 · function

```
bool FMeshInstancingTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

AST · строки 74–124

```
76 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
77 Объявляет — TArray<AActor*> Actors;
78 Объявляет — TArray<ULevel*> UniqueLevels;
80 Вызывает BuildActorsListFromMergeComponentsData(SelectedComponents, Actors, &UniqueLevels)
83 Если (UniqueLevels.Num() > 1)
85   Объявляет — FText Message = NSLOCTEXT("UnrealEd", "FailedToInstanceActorsSublevels_Msg", "The selected actors should be in the same level");
86   Объявляет — FText Title = NSLOCTEXT("UnrealEd", "FailedToInstanceActors_Title", "Unable to replace actors with instanced meshes");
87   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
88   Возвращает false
93 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("MergingActorsSlowTask", "Instancing actors..."));
94 Вызывает SlowTask.MakeDialog()
97 Объявляет — TArray<UPrimitiveComponent*> ComponentsToMerge;
99 Перебор — for ( const TSharedPtr<FMergeComponentData>& SelectedComponent : SelectedComponents)
102   Если (SelectedComponent->bShouldIncorporate && SelectedComponent->PrimComponent.IsValid())
104     Вызывает ComponentsToMerge.Add(SelectedComponent->PrimComponent.Get())
108 Если (ComponentsToMerge.Num())
111   Объявляет — UWorld* World = ComponentsToMerge[0]->GetWorld();
112   Вызывает checkf(World != nullptr, TEXT("Invalid World retrieved from Mesh components"))
113   Объявляет — const bool bActuallyMerge = true;
114   Вызывает MeshUtilities.MergeComponentsToInstances(ComponentsToMerge, World, UniqueLevels[0], SettingsObject->Settings, bActuallyMerge, bReplaceSourceActors, nullptr)
118 Если (InstancingDialog)
120   Вызывает InstancingDialog->Reset()
123 Возвращает true
```

<a id="sym-1060538"></a>

## FMeshInstancingTool::GetPredictedResultsText

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.cpp, строка 126 · function

```
FText FMeshInstancingTool::GetPredictedResultsText()
```

AST · строки 126–167

```
128 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
129 Объявляет — const TArray<TSharedPtr<FMergeComponentData>>& SelectedComponents = InstancingDialog->GetSelectedComponents();
130 Объявляет — TArray<AActor*> Actors;
131 Объявляет — TArray<ULevel*> UniqueLevels;
133 Вызывает BuildActorsListFromMergeComponentsData(SelectedComponents, Actors, &UniqueLevels)
136 Если (UniqueLevels.Num() > 1)
138   Возвращает NSLOCTEXT("UnrealEd", "FailedToInstanceActorsSublevels_Msg", "The selected actors should be in the same level")
142 Объявляет — TArray<UPrimitiveComponent*> ComponentsToMerge;
144 Перебор — for ( const TSharedPtr<FMergeComponentData>& SelectedComponent : SelectedComponents)
147   Если (SelectedComponent->bShouldIncorporate)
149     Вызывает ComponentsToMerge.Add(SelectedComponent->PrimComponent.Get())
153 Объявляет — FText OutResultsText;
154 Если (ComponentsToMerge.Num() > 0 && ComponentsToMerge[0])
156   Объявляет — UWorld* World = ComponentsToMerge[0]->GetWorld();
157   Вызывает checkf(World != nullptr, TEXT("Invalid World retrieved from Mesh components"))
158   Объявляет — const bool bActuallyMerge = false;
159   Вызывает MeshUtilities.MergeComponentsToInstances(ComponentsToMerge, World, UniqueLevels.Num() > 0 ? UniqueLevels[0] : nullptr, SettingsObject->Settings, bActuallyMerge, bReplaceSourceActors, &OutResultsText)
161 Иначе
163   Записывает в OutResultsText значение LOCTEXT("InstanceMergePredictedResultsNone", "The current settings will not result in any instanced meshes being created")
166 Возвращает OutResultsText
```

<a id="sym-1060539"></a>

## UMeshInstancingSettingsObject::UMeshInstancingSettingsObject

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 21 · function

```
UMeshInstancingSettingsObject::UMeshInstancingSettingsObject()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1060540"></a>

## UMeshInstancingSettingsObject::Get

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 25 · function

```
UMeshInstancingSettingsObject * UMeshInstancingSettingsObject::Get()
```

AST · строки 25–35

```
27 Если (!bInitialized)
29   Записывает в DefaultSettings значение DuplicateObject(GetMutableDefault<UMeshInstancingSettingsObject>(), nullptr)
30   Вызывает DefaultSettings->AddToRoot()
31   Записывает в bInitialized значение true
34 Возвращает DefaultSettings
```

<a id="sym-1060541"></a>

## UMeshInstancingSettingsObject::Destroy

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 37 · function

```
void UMeshInstancingSettingsObject::Destroy()
```

AST · строки 37–50

```
39 Если (bInitialized)
41   Если (UObjectInitialized() && DefaultSettings)
43     Вызывает DefaultSettings->RemoveFromRoot()
44     Вызывает DefaultSettings->MarkAsGarbage()
47   Записывает в DefaultSettings значение nullptr
48   Записывает в bInitialized значение false
```

<a id="sym-1060542"></a>

## FMeshInstancingTool::FMeshInstancingTool

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 71 · prototype

```
FMeshInstancingTool::FMeshInstancingTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060529)

<a id="sym-1060543"></a>

## FMeshInstancingTool::~FMeshInstancingTool

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 72 · prototype

```
FMeshInstancingTool::~FMeshInstancingTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060530)

<a id="sym-1060544"></a>

## FMeshInstancingTool::GetWidget

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 75 · prototype

```
TSharedRef<SWidget> FMeshInstancingTool::GetWidget()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060531)

Комментарий исходника

```
IMergeActorsTool interface
```

<a id="sym-1060545"></a>

## FMeshInstancingTool::GetIconName

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 76 · prototype

```
FName FMeshInstancingTool::GetIconName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060532)

<a id="sym-1060546"></a>

## FMeshInstancingTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 77 · prototype

```
FText FMeshInstancingTool::GetToolNameText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060533)

<a id="sym-1060547"></a>

## FMeshInstancingTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 78 · prototype

```
FText FMeshInstancingTool::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060534)

<a id="sym-1060548"></a>

## FMeshInstancingTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 79 · prototype

```
FString FMeshInstancingTool::GetDefaultPackageName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060535)

<a id="sym-1060549"></a>

## FMeshInstancingTool::GetPredictedResultsText

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 82 · prototype

```
FText FMeshInstancingTool::GetPredictedResultsText()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060538)

Комментарий исходника

```
Runs the merging logic to determine predicted results
```

<a id="sym-1060550"></a>

## FMeshInstancingTool::RunMerge

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 85 · prototype

```
bool FMeshInstancingTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060537)

<a id="sym-1060551"></a>

## FMeshInstancingTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshInstancingTool/MeshInstancingTool.h, строка 86 · prototype

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshInstancingTool::GetSelectedComponentsInWidget() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060536)

<a id="sym-1060552"></a>

## SMeshInstancingDialog::SMeshInstancingDialog

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.cpp, строка 11 · function

```
SMeshInstancingDialog::SMeshInstancingDialog()
```

Выполняет присваивание ComponentSelectionControl.bAllowShapeComponents из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в ComponentSelectionControl.bAllowShapeComponents значение false
```

<a id="sym-1060553"></a>

## SMeshInstancingDialog::~SMeshInstancingDialog

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.cpp, строка 16 · function

```
SMeshInstancingDialog::~SMeshInstancingDialog()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1060554"></a>

## SMeshInstancingDialog::Construct

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.cpp, строка 22 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMeshInstancingDialog::Construct(const FArguments & InArgs,FMeshInstancingTool * InTool)
```

AST · строки 22–33

```
24 Вызывает checkf(InTool != nullptr, TEXT("Invalid owner tool supplied"))
25 Записывает в Tool значение InTool
27 Вызывает SMeshProxyCommonDialog::Construct(SMeshProxyCommonDialog::FArguments())
29 Записывает в InstancingSettings значение UMeshInstancingSettingsObject::Get()
30 Вызывает SettingsView->SetObject(InstancingSettings)
32 Вызывает Reset()
```

<a id="sym-1060555"></a>

## SMeshInstancingDialog::GetPredictedResultsTextInternal

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.cpp, строка 37 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SMeshInstancingDialog::GetPredictedResultsTextInternal() const
```

Возвращает результат Tool->GetPredictedResultsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Tool->GetPredictedResultsText()
```

<a id="sym-1060556"></a>

## SMeshInstancingDialog::SLATE_BEGIN_ARGS

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.h, строка 22 · function

```
SMeshInstancingDialog::SLATE_BEGIN_ARGS(SMeshInstancingDialog)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1060557"></a>

## SMeshInstancingDialog::SMeshInstancingDialog

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.h, строка 30 · prototype

```
SMeshInstancingDialog::SMeshInstancingDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060552)

Комментарий исходника

```
*
```

<a id="sym-1060558"></a>

## SMeshInstancingDialog::~SMeshInstancingDialog

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.h, строка 31 · prototype

```
SMeshInstancingDialog::~SMeshInstancingDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060553)

<a id="sym-1060559"></a>

## SMeshInstancingDialog::Construct

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.h, строка 34 · prototype

```
void SMeshInstancingDialog::Construct(const FArguments & InArgs,FMeshInstancingTool * InTool)
```

Комментарий исходника

```
SWidget functions
```

<a id="sym-1060560"></a>

## SMeshInstancingDialog::GetPredictedResultsTextInternal

Source/Editor/MergeActors/Private/MeshInstancingTool/SMeshInstancingDialog.h, строка 38 · prototype

```
FText SMeshInstancingDialog::GetPredictedResultsTextInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1060561"></a>

## FMeshMergingTool::FMeshMergingTool

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 33 · function

```
FMeshMergingTool::FMeshMergingTool()
```

AST · строки 33–36

```
35 Записывает в SettingsObject значение UMeshMergingSettingsObject::Get()
```

<a id="sym-1060562"></a>

## FMeshMergingTool::~FMeshMergingTool

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 38 · function

```
FMeshMergingTool::~FMeshMergingTool()
```

AST · строки 38–42

```
40 Вызывает UMeshMergingSettingsObject::Destroy()
41 Записывает в SettingsObject значение nullptr
```

<a id="sym-1060563"></a>

## FMeshMergingTool::GetWidget

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 44 · function

```
TSharedRef<SWidget> FMeshMergingTool::GetWidget()
```

AST · строки 44–48

```
46 Вызывает SAssignNew(MergingDialog, SMeshMergingDialog, this)
47 Возвращает MergingDialog.ToSharedRef()
```

<a id="sym-1060564"></a>

## FMeshMergingTool::GetIconName

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 50 · function

```
FName FMeshMergingTool::GetIconName() const
```

AST · строки 50–53

```
52 Возвращает "MergeActors.MeshMergingTool"
```

<a id="sym-1060565"></a>

## FMeshMergingTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 55 · function

```
FText FMeshMergingTool::GetToolNameText() const
```

Возвращает результат LOCTEXT с аргументами "MeshMergingToolName", "Merge". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("MeshMergingToolName", "Merge")
```

<a id="sym-1060566"></a>

## FMeshMergingTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 60 · function

```
FText FMeshMergingTool::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MeshMergingToolTooltip", "Merge the source actors components to generate a single mesh. No simplification pass is performed. Will generate a single static mesh & optionally bake down textures.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает LOCTEXT("MeshMergingToolTooltip", "Merge the source actors components to generate a single mesh. No simplification pass is performed. Will generate a single static mesh & optionally bake down textures.")
```

<a id="sym-1060567"></a>

## FMeshMergingTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 65 · function

```
FString FMeshMergingTool::GetDefaultPackageName() const
```

AST · строки 65–89

```
67 Объявляет — FString PackageName = FPackageName::FilenameToLongPackageName(FPaths::ProjectContentDir() + TEXT("MERGED"));
69 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
72 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
74   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
75   Если (Actor)
77     Объявляет — FString ActorName = Actor->GetName();
78     Записывает в PackageName значение FString::Printf(TEXT("%s_%s"), *PackageName, *ActorName)
79     Выходит из ближайшего цикла или switch — break;
83 Если (PackageName.IsEmpty())
85   Записывает в PackageName значение MakeUniqueObjectName(NULL, UPackage::StaticClass(), *PackageName).ToString()
88 Возвращает PackageName
```

<a id="sym-1060568"></a>

## FMeshMergingTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 91 · function

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshMergingTool::GetSelectedComponentsInWidget() const
```

Возвращает результат MergingDialog->GetSelectedComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–94

```
93 Возвращает MergingDialog->GetSelectedComponents()
```

<a id="sym-1060569"></a>

## FMeshMergingTool::RunMerge

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 96 · function

```
bool FMeshMergingTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

AST · строки 96–270

```
98 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
99 Объявляет — TArray<AActor*> Actors;
100 Объявляет — TArray<ULevel*> UniqueLevels;
102 Вызывает BuildActorsListFromMergeComponentsData(SelectedComponents, Actors, bReplaceSourceActors ? &UniqueLevels : nullptr)
105 Если (UniqueLevels.Num() > 1 && bReplaceSourceActors)
107   Объявляет — FText Message = NSLOCTEXT("UnrealEd", "FailedToMergeActorsSublevels_Msg", "The selected actors should be in the same level");
108   Объявляет — const FText Title = NSLOCTEXT("UnrealEd", "FailedToMergeActors_Title", "Unable to merge actors");
109   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
110   Возвращает false
113 Объявляет — FVector MergedActorLocation;
114 Объявляет — TArray<UObject*> MergedMeshAssets;
118 Объявляет — TArray<TStrongObjectPtr<UObject>> RootedObjects;
122 Объявляет — FScopedSlowTask SlowTask(0, LOCTEXT("MergingActorsSlowTask", "Merging actors..."));
123 Вызывает SlowTask.MakeDialog()
126 Объявляет — TArray<UPrimitiveComponent*> ComponentsToMerge;
128 Перебор — for ( const TSharedPtr<FMergeComponentData>& SelectedComponent : SelectedComponents)
131   Если (SelectedComponent->bShouldIncorporate && SelectedComponent->PrimComponent.IsValid())
133     Вызывает ComponentsToMerge.Add(SelectedComponent->PrimComponent.Get())
137 Если (ComponentsToMerge.Num())
139   Объявляет — UWorld* World = ComponentsToMerge[0]->GetWorld();
140   Вызывает checkf(World != nullptr, TEXT("Invalid World retrieved from Mesh components"))
141   Объявляет — const float ScreenAreaSize = TNumericLimits<float>::Max();
145   Если (FindObject<UObject>(nullptr, *PackageName))
147     Объявляет — FGlobalComponentReregisterContext GlobalReregister;
148     Вызывает MeshUtilities.MergeComponentsToStaticMesh(ComponentsToMerge, World, SettingsObject->Settings, nullptr, nullptr, PackageName, MergedMeshAssets, MergedActorLocation, ScreenAreaSize, true)
150   Иначе
152     Вызывает MeshUtilities.MergeComponentsToStaticMesh(ComponentsToMerge, World, SettingsObject->Settings, nullptr, nullptr, PackageName, MergedMeshAssets, MergedActorLocation, ScreenAreaSize, true)
157 Вызывает Algo::Transform(MergedMeshAssets, RootedObjects, [](UObject* AssetToSync) { return TStrongObjectPtr(AssetToSync); })
159 Если (MergedMeshAssets.Num())
161   Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
165   Операция — struct FAssetMoveInfo { UObject* OldAsset; UObject* NewAsset; FString AssetName; UPackage* AssetPackage; }
172   Объявляет — TArray<FAssetMoveInfo> AssetMoveInfos;
175   Перебор — for (UObject* NewAsset : MergedMeshAssets)
177     Если (NewAsset && !NewAsset->IsA<UStaticMesh>())
179       Объявляет — FString NewAssetName = NewAsset->GetName();
180       Объявляет — FString NewAssetPackagePath = FPackageName::GetLongPackagePath(NewAsset->GetPathName());
181       Объявляет — FString NewAssetPackageName = NewAssetPackagePath / NewAssetName;
183       Объявляет — UPackage* NewAssetPackage = CreatePackage(*NewAssetPackageName);
184       Вызывает check(NewAssetPackage)
185       Вызывает NewAssetPackage->FullyLoad()
186       Вызывает NewAssetPackage->Modify()
187       Вызывает RootedObjects.Emplace(NewAssetPackage)
189       Объявляет — UObject* OldAsset = FindObject<UObject>(NewAssetPackage, *NewAssetName);
190       Если (OldAsset)
193         Вызывает OldAsset->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors)
195       Вызывает AssetMoveInfos.Add({ OldAsset, NewAsset, MoveTemp(NewAssetName), NewAssetPackage })
201   Объявляет — TArray<ObjectTools::FReplaceRequest> ConsolidateRequests;
202   Перебор — for (FAssetMoveInfo& MoveInfo : AssetMoveInfos)
204     Если (MoveInfo.OldAsset)
206       Вызывает ConsolidateRequests.Add({MoveInfo.NewAsset, MakeArrayView(&MoveInfo.OldAsset, 1)})
210   Если (ConsolidateRequests.Num())
212     Объявляет — TSet<UObject*> ObjectsToConsolidateWithin;
213     Объявляет — TSet<UObject*> ObjectsToNotConsolidateWithin;
214     Вызывает ObjectTools::ConsolidateObjects(ConsolidateRequests, ObjectsToConsolidateWithin, ObjectsToNotConsolidateWithin, /*bShouldDeleteAfterConsolidate=*/false)
219   Перебор — for (FAssetMoveInfo& MoveInfo : AssetMoveInfos)
221     Вызывает MoveInfo.NewAsset->Rename(*MoveInfo.AssetName, MoveInfo.AssetPackage, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
222     Вызывает MoveInfo.NewAsset->SetFlags(RF_Public | RF_Standalone)
225   Перебор — for (UObject* AssetToSync : MergedMeshAssets)
227     Вызывает AssetRegistry.AssetCreated(AssetToSync)
228     Вызывает GEditor->BroadcastObjectReimported(AssetToSync)
232   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
233   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(MergedMeshAssets, true)
236   Если (bReplaceSourceActors)
238     Объявляет — UStaticMesh* MergedMesh = nullptr;
239     Если (MergedMeshAssets.FindItemByClass(&MergedMesh))
241       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PlaceMergedActor", "Place Merged Actor"));
242       Вызывает UniqueLevels[0]->Modify()
244       Объявляет — UWorld* World = UniqueLevels[0]->OwningWorld;
245       Объявляет — FActorSpawnParameters Params;
246       Записывает в Params.OverrideLevel значение UniqueLevels[0]
247       Объявляет — FRotator MergedActorRotation(ForceInit);
249       Объявляет — AStaticMeshActor* MergedActor = World->SpawnActor<AStaticMeshActor>(MergedActorLocation, MergedActorRotation, Params);
250       Вызывает MergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
251       Вызывает MergedActor->SetActorLabel(MergedMesh->GetName())
252       Вызывает World->UpdateCullDistanceVolumes(MergedActor, MergedActor->GetStaticMeshComponent())
253       Вызывает GEditor->SelectNone(true, true)
254       Вызывает GEditor->SelectActor(MergedActor, true, true)
256       Перебор — for (AActor* Actor : Actors)
258         Вызывает Actor->Destroy()
264 Если (MergingDialog)
266   Вызывает MergingDialog->Reset()
269 Возвращает true
```

<a id="sym-1060570"></a>

## FMeshMergingTool::RunMerge::__anon4b9e9eb80102

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.cpp, строка 157 · function

```
FMeshMergingTool::RunMerge::__anon4b9e9eb80102(UObject* AssetToSync)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает TStrongObjectPtr(AssetToSync)
```

<a id="sym-1060571"></a>

## UMeshMergingSettingsObject::UMeshMergingSettingsObject

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 21 · function

```
UMeshMergingSettingsObject::UMeshMergingSettingsObject()
```

AST · строки 21–26

```
23 Записывает в Settings.bMergePhysicsData значение true
25 Записывает в Settings.LODSelectionType значение EMeshLODSelectionType::AllLODs
```

<a id="sym-1060572"></a>

## UMeshMergingSettingsObject::Get

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 30 · function

```
UMeshMergingSettingsObject * UMeshMergingSettingsObject::Get()
```

AST · строки 30–41

```
33 Если (!bInitialized)
35   Записывает в DefaultSettings значение DuplicateObject(GetMutableDefault<UMeshMergingSettingsObject>(), nullptr)
36   Вызывает DefaultSettings->AddToRoot()
37   Записывает в bInitialized значение true
40 Возвращает DefaultSettings
```

<a id="sym-1060573"></a>

## UMeshMergingSettingsObject::Destroy

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 43 · function

```
void UMeshMergingSettingsObject::Destroy()
```

AST · строки 43–56

```
45 Если (bInitialized)
47   Если (UObjectInitialized() && DefaultSettings)
49     Вызывает DefaultSettings->RemoveFromRoot()
50     Вызывает DefaultSettings->MarkAsGarbage()
53   Записывает в DefaultSettings значение nullptr
54   Записывает в bInitialized значение false
```

<a id="sym-1060574"></a>

## FMeshMergingTool::FMeshMergingTool

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 76 · prototype

```
FMeshMergingTool::FMeshMergingTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060561)

<a id="sym-1060575"></a>

## FMeshMergingTool::~FMeshMergingTool

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 77 · prototype

```
FMeshMergingTool::~FMeshMergingTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060562)

<a id="sym-1060576"></a>

## FMeshMergingTool::GetWidget

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 80 · prototype

```
TSharedRef<SWidget> FMeshMergingTool::GetWidget()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060563)

Комментарий исходника

```
IMergeActorsTool interface
```

<a id="sym-1060577"></a>

## FMeshMergingTool::GetIconName

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 81 · prototype

```
FName FMeshMergingTool::GetIconName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060564)

<a id="sym-1060578"></a>

## FMeshMergingTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 82 · prototype

```
FText FMeshMergingTool::GetToolNameText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060565)

<a id="sym-1060579"></a>

## FMeshMergingTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 83 · prototype

```
FText FMeshMergingTool::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060566)

<a id="sym-1060580"></a>

## FMeshMergingTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 84 · prototype

```
FString FMeshMergingTool::GetDefaultPackageName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060567)

<a id="sym-1060581"></a>

## FMeshMergingTool::RunMerge

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 87 · prototype

```
bool FMeshMergingTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060569)

<a id="sym-1060582"></a>

## FMeshMergingTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshMergingTool/MeshMergingTool.h, строка 88 · prototype

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshMergingTool::GetSelectedComponentsInWidget() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060568)

<a id="sym-1060583"></a>

## SMeshMergingDialog::SMeshMergingDialog

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.cpp, строка 12 · function

```
SMeshMergingDialog::SMeshMergingDialog()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1060584"></a>

## SMeshMergingDialog::~SMeshMergingDialog

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.cpp, строка 16 · function

```
SMeshMergingDialog::~SMeshMergingDialog()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1060585"></a>

## SMeshMergingDialog::Construct

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMeshMergingDialog::Construct(const FArguments & InArgs,FMeshMergingTool * InTool)
```

AST · строки 21–30

```
23 Вызывает checkf(InTool != nullptr, TEXT("Invalid owner tool supplied"))
24 Записывает в Tool значение InTool
26 Вызывает SMeshProxyCommonDialog::Construct(SMeshProxyCommonDialog::FArguments())
28 Записывает в MergeSettings значение UMeshMergingSettingsObject::Get()
29 Вызывает SettingsView->SetObject(MergeSettings)
```

<a id="sym-1060586"></a>

## SMeshMergingDialog::SLATE_BEGIN_ARGS

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.h, строка 23 · function

```
SMeshMergingDialog::SLATE_BEGIN_ARGS(SMeshMergingDialog)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1060587"></a>

## SMeshMergingDialog::SMeshMergingDialog

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.h, строка 31 · prototype

```
SMeshMergingDialog::SMeshMergingDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060583)

Комментарий исходника

```
*
```

<a id="sym-1060588"></a>

## SMeshMergingDialog::~SMeshMergingDialog

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.h, строка 32 · prototype

```
SMeshMergingDialog::~SMeshMergingDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060584)

<a id="sym-1060589"></a>

## SMeshMergingDialog::Construct

Source/Editor/MergeActors/Private/MeshMergingTool/SMeshMergingDialog.h, строка 35 · prototype

```
void SMeshMergingDialog::Construct(const FArguments & InArgs,FMeshMergingTool * InTool)
```

Комментарий исходника

```
SWidget functions
```

<a id="sym-1060590"></a>

## FMeshProxyTool::FMeshProxyTool

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 36 · function

```
FMeshProxyTool::FMeshProxyTool()
```

AST · строки 36–39

```
38 Записывает в SettingsObject значение UMeshProxySettingsObject::Get()
```

<a id="sym-1060591"></a>

## FMeshProxyTool::~FMeshProxyTool

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 41 · function

```
FMeshProxyTool::~FMeshProxyTool()
```

AST · строки 41–45

```
43 Вызывает UMeshProxySettingsObject::Destroy()
44 Записывает в SettingsObject значение nullptr
```

<a id="sym-1060592"></a>

## FMeshProxyTool::GetWidget

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 47 · function

```
TSharedRef<SWidget> FMeshProxyTool::GetWidget()
```

AST · строки 47–51

```
49 Вызывает SAssignNew(ProxyDialog, SMeshProxyDialog, this)
50 Возвращает ProxyDialog.ToSharedRef()
```

<a id="sym-1060593"></a>

## FMeshProxyTool::GetIconName

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 53 · function

```
FName FMeshProxyTool::GetIconName() const
```

AST · строки 53–56

```
55 Возвращает "MergeActors.MeshProxyTool"
```

<a id="sym-1060594"></a>

## FMeshProxyTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 58 · function

```
FText FMeshProxyTool::GetToolNameText() const
```

Возвращает результат LOCTEXT с аргументами "MeshProxyToolName", "Simplify". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("MeshProxyToolName", "Simplify")
```

<a id="sym-1060595"></a>

## FMeshProxyTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 63 · function

```
FText FMeshProxyTool::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MeshProxyToolTooltip", "Merge source actors meshes and perform a simplification pass. Will generate a single static mesh with baked textures.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("MeshProxyToolTooltip", "Merge source actors meshes and perform a simplification pass. Will generate a single static mesh with baked textures.")
```

<a id="sym-1060596"></a>

## FMeshProxyTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 68 · function

```
FString FMeshProxyTool::GetDefaultPackageName() const
```

AST · строки 68–107

```
70 Объявляет — FString PackageName;
72 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
76 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
78   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
79   Если (Actor)
81     Объявляет — TInlineComponentArray<UStaticMeshComponent*> SMComponets;
82     Вызывает Actor->GetComponents(SMComponets)
83     Перебор — for (UStaticMeshComponent* Component : SMComponets)
85       Если (Component->GetStaticMesh())
87         Записывает в PackageName значение FPackageName::GetLongPackagePath(Component->GetStaticMesh()->GetOutermost()->GetName())
88         Обновляет PackageName операцией += с FString(TEXT("/PROXY_")) + Component->GetStaticMesh()->GetName()
89         Выходит из ближайшего цикла или switch — break;
94   Если (!PackageName.IsEmpty())
96     Выходит из ближайшего цикла или switch — break;
100 Если (PackageName.IsEmpty())
102   Записывает в PackageName значение FPackageName::FilenameToLongPackageName(FPaths::ProjectContentDir() + TEXT("PROXY"))
103   Записывает в PackageName значение MakeUniqueObjectName(NULL, UPackage::StaticClass(), *PackageName).ToString()
106 Возвращает PackageName
```

<a id="sym-1060597"></a>

## FMeshProxyTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 109 · function

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshProxyTool::GetSelectedComponentsInWidget() const
```

Возвращает результат ProxyDialog->GetSelectedComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 109–112

```
111 Возвращает ProxyDialog->GetSelectedComponents()
```

<a id="sym-1060598"></a>

## ReplaceSourceActorsByProxyMesh

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 114 · function

```
void ReplaceSourceActorsByProxyMesh(TArray<UObject * > & NewAssetsToSync,ULevel * Level,TArray<AActor * > & Actors)
```

AST · строки 114–141

```
116 Объявляет — UStaticMesh* MergedMesh = nullptr;
117 Если (NewAssetsToSync.FindItemByClass(&MergedMesh))
119   Вызывает Level->Modify()
121   Объявляет — UWorld* World = Level->OwningWorld;
122   Объявляет — FActorSpawnParameters Params;
123   Записывает в Params.OverrideLevel значение Level
124   Объявляет — FRotator MergedActorRotation(ForceInit);
126   Объявляет — FVector MergedActorLocation(0, 0, 0);
128   Объявляет — AStaticMeshActor* MergedActor = World->SpawnActor<AStaticMeshActor>(MergedActorLocation, MergedActorRotation, Params);
129   Вызывает MergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
130   Вызывает MergedActor->SetActorLabel(MergedMesh->GetName())
131   Вызывает World->UpdateCullDistanceVolumes(MergedActor, MergedActor->GetStaticMeshComponent())
132   Вызывает GEditor->SelectNone(true, true)
133   Вызывает GEditor->SelectActor(MergedActor, true, true)
136   Перебор — for (AActor* Actor : Actors)
138     Вызывает Actor->Destroy()
```

<a id="sym-1060599"></a>

## FMeshProxyTool::RunMerge

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 143 · function

```
bool FMeshProxyTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

AST · строки 143–224

```
145 Объявляет — TArray<AActor*> Actors;
146 Объявляет — TArray<ULevel*> UniqueLevels;
147 Объявляет — TArray<UObject*> AssetsToSync;
149 Вызывает BuildActorsListFromMergeComponentsData(SelectedComponents, Actors, bReplaceSourceActors ? &UniqueLevels : nullptr)
152 Если (UniqueLevels.Num() > 1 && bReplaceSourceActors)
154   Объявляет — FText Message = NSLOCTEXT("UnrealEd", "FailedToMergeActorsSublevels_Msg", "The selected actors should be in the same level");
155   Объявляет — const FText Title = NSLOCTEXT("UnrealEd", "FailedToMergeActors_Title", "Unable to merge actors");
156   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, Title)
157   Возвращает false
161 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
163 Если (Actors.Num())
165   Вызывает GWarn->BeginSlowTask(LOCTEXT("MeshProxy_CreatingProxy", "Creating Mesh Proxy"), true)
166   Вызывает GEditor->BeginTransaction(LOCTEXT("MeshProxy_Create", "Creating Mesh Proxy"))
168   Объявляет — FVector ProxyLocation = FVector::ZeroVector;
169   Объявляет — TArray<UObject*> NewAssetsToSync;
171   Объявляет — FCreateProxyDelegate ProxyDelegate;
172   Вызывает ProxyDelegate.BindLambda( [&NewAssetsToSync](const FGuid Guid, TArray<UObject*>& InAssetsToSync) { //Update the asset registry that a new static mash and material has been created if (InAssetsToSync.Num()) { FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry"); int32 AssetCount = InAssetsToSync.Num(); for (int32 AssetIndex = 0; AssetIndex < AssetCount; AssetIndex++) { AssetRegistry.AssetCreated(InAssetsToSync[AssetIndex]); GEditor->BroadcastObjectReimported(InAssetsToSync[AssetIndex]); } //Also notify the content browser that the new assets exists FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(InAssetsToSync, true); NewAssetsToSync += InAssetsToSync; } })
195   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponentsToMerge;
197   Перебор — for (const TSharedPtr<FMergeComponentData>& SelectedComponent : SelectedComponents)
200     Если (SelectedComponent->bShouldIncorporate && SelectedComponent->PrimComponent.IsValid())
202       Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(SelectedComponent->PrimComponent.Get()))
203         Вызывает StaticMeshComponentsToMerge.Add(StaticMeshComponent)
206   Вызывает StaticMeshComponentsToMerge.RemoveAll([](UStaticMeshComponent* Val) { return Val->GetStaticMesh() == nullptr; })
208   Если ( StaticMeshComponentsToMerge.Num())
210     Объявляет — FGuid JobGuid = FGuid::NewGuid();
211     Вызывает MeshMergeUtilities.CreateProxyMesh(StaticMeshComponentsToMerge, SettingsObject->Settings, nullptr, PackageName, JobGuid, ProxyDelegate)
214   Если (bReplaceSourceActors && UniqueLevels[0])
216     Вызывает ReplaceSourceActorsByProxyMesh(NewAssetsToSync, UniqueLevels[0], Actors)
219   Вызывает GEditor->EndTransaction()
220   Вызывает GWarn->EndSlowTask()
223 Возвращает true
```

<a id="sym-1060600"></a>

## FMeshProxyTool::RunMerge::__anondd61ddea0102

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 174 · function

```
FMeshProxyTool::RunMerge::__anondd61ddea0102(const FGuid Guid, TArray<UObject*>& InAssetsToSync)
```

Лямбда AST · строки 174–192

```
173 Захват лямбды — [&NewAssetsToSync]
176 Если (InAssetsToSync.Num())
178   Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
179   Объявляет — int32 AssetCount = InAssetsToSync.Num();
180   Цикл — for (int32 AssetIndex = 0; AssetIndex < AssetCount; AssetIndex++)
182     Вызывает AssetRegistry.AssetCreated(InAssetsToSync[AssetIndex])
183     Вызывает GEditor->BroadcastObjectReimported(InAssetsToSync[AssetIndex])
187   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
188   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(InAssetsToSync, true)
190   Обновляет NewAssetsToSync операцией += с InAssetsToSync
```

<a id="sym-1060601"></a>

## FMeshProxyTool::RunMerge::__anondd61ddea0202

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.cpp, строка 206 · function

```
FMeshProxyTool::RunMerge::__anondd61ddea0202(UStaticMeshComponent* Val)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Возвращает Val->GetStaticMesh() == nullptr
```

<a id="sym-1060602"></a>

## UMeshProxySettingsObject::UMeshProxySettingsObject

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 19 · function

```
UMeshProxySettingsObject::UMeshProxySettingsObject()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1060603"></a>

## UMeshProxySettingsObject::Get

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 23 · function

```
UMeshProxySettingsObject * UMeshProxySettingsObject::Get()
```

AST · строки 23–34

```
26 Если (!bInitialized)
28   Записывает в DefaultSettings значение DuplicateObject(GetMutableDefault<UMeshProxySettingsObject>(), nullptr)
29   Вызывает DefaultSettings->AddToRoot()
30   Записывает в bInitialized значение true
33 Возвращает DefaultSettings
```

<a id="sym-1060604"></a>

## UMeshProxySettingsObject::Destroy

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 36 · function

```
void UMeshProxySettingsObject::Destroy()
```

AST · строки 36–49

```
38 Если (bInitialized)
40   Если (UObjectInitialized() && DefaultSettings)
42     Вызывает DefaultSettings->RemoveFromRoot()
43     Вызывает DefaultSettings->MarkAsGarbage()
46   Записывает в DefaultSettings значение nullptr
47   Записывает в bInitialized значение false
```

<a id="sym-1060605"></a>

## FMeshProxyTool::FMeshProxyTool

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 67 · prototype

```
FMeshProxyTool::FMeshProxyTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060590)

<a id="sym-1060606"></a>

## FMeshProxyTool::~FMeshProxyTool

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 68 · prototype

```
FMeshProxyTool::~FMeshProxyTool()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060591)

<a id="sym-1060607"></a>

## FMeshProxyTool::GetWidget

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 71 · prototype

```
TSharedRef<SWidget> FMeshProxyTool::GetWidget()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060592)

Комментарий исходника

```
IMergeActorsTool interface
```

<a id="sym-1060608"></a>

## FMeshProxyTool::GetIconName

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 72 · prototype

```
FName FMeshProxyTool::GetIconName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060593)

<a id="sym-1060609"></a>

## FMeshProxyTool::GetToolNameText

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 73 · prototype

```
FText FMeshProxyTool::GetToolNameText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060594)

<a id="sym-1060610"></a>

## FMeshProxyTool::GetTooltipText

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 74 · prototype

```
FText FMeshProxyTool::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060595)

<a id="sym-1060611"></a>

## FMeshProxyTool::GetDefaultPackageName

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 75 · prototype

```
FString FMeshProxyTool::GetDefaultPackageName() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060596)

<a id="sym-1060612"></a>

## FMeshProxyTool::RunMerge

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 78 · prototype

```
bool FMeshProxyTool::RunMerge(const FString & PackageName,const TArray<TSharedPtr<FMergeComponentData>> & SelectedComponents)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060599)

<a id="sym-1060613"></a>

## FMeshProxyTool::GetSelectedComponentsInWidget

Source/Editor/MergeActors/Private/MeshProxyTool/MeshProxyTool.h, строка 79 · prototype

```
const TArray<TSharedPtr<FMergeComponentData>> & FMeshProxyTool::GetSelectedComponentsInWidget() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060597)

<a id="sym-1060614"></a>

## SMeshProxyDialog::SMeshProxyDialog

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.cpp, строка 29 · function

```
SMeshProxyDialog::SMeshProxyDialog()
```

AST · строки 29–34

```
31 Записывает в MergeStaticMeshComponentsLabel значение LOCTEXT("CreateProxyMeshComponentsLabel", "Mesh components used to compute the proxy mesh:")
32 Записывает в SelectedComponentsListBoxToolTip значение LOCTEXT("CreateProxyMeshSelectedComponentsListBoxToolTip", "The selected mesh components will be used to compute the proxy mesh")
33 Записывает в DeleteUndoLabel значение LOCTEXT("DeleteUndo", "Insufficient mesh components found for ProxyLOD merging.")
```

<a id="sym-1060615"></a>

## SMeshProxyDialog::~SMeshProxyDialog

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.cpp, строка 36 · function

```
SMeshProxyDialog::~SMeshProxyDialog()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1060616"></a>

## SMeshProxyDialog::Construct

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.cpp, строка 41 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMeshProxyDialog::Construct(const FArguments & InArgs,FMeshProxyTool * InTool)
```

AST · строки 41–50

```
43 Вызывает checkf(InTool != nullptr, TEXT("Invalid owner tool supplied"))
44 Записывает в Tool значение InTool
46 Вызывает SMeshProxyCommonDialog::Construct(SMeshProxyCommonDialog::FArguments())
48 Записывает в ProxySettings значение UMeshProxySettingsObject::Get()
49 Вызывает SettingsView->SetObject(ProxySettings)
```

<a id="sym-1060617"></a>

## SMeshProxyDialog::SLATE_BEGIN_ARGS

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.h, строка 24 · function

```
SMeshProxyDialog::SLATE_BEGIN_ARGS(SMeshProxyDialog)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1060618"></a>

## SMeshProxyDialog::SMeshProxyDialog

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.h, строка 31 · prototype

```
SMeshProxyDialog::SMeshProxyDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060614)

Комментарий исходника

```
*
```

<a id="sym-1060619"></a>

## SMeshProxyDialog::~SMeshProxyDialog

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.h, строка 32 · prototype

```
SMeshProxyDialog::~SMeshProxyDialog()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060615)

<a id="sym-1060620"></a>

## SMeshProxyDialog::Construct

Source/Editor/MergeActors/Private/MeshProxyTool/SMeshProxyDialog.h, строка 35 · prototype

```
void SMeshProxyDialog::Construct(const FArguments & InArgs,FMeshProxyTool * InTool)
```

Комментарий исходника

```
SWidget functions
```

<a id="sym-1060621"></a>

## SMergeActorsToolbar::Construct

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 28 · function

```
void SMergeActorsToolbar::Construct(const FArguments & InArgs)
```

AST · строки 28–111

```
33 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
34 Вызывает LevelEditor.OnActorSelectionChanged().AddRaw(this, &SMergeActorsToolbar::OnActorSelectionChanged)
36 Записывает в RegisteredTools значение InArgs._ToolsToRegister
38 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) [ SAssignNew(ToolbarContainer, SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(10) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0, 0, 0, 0) [ SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .Padding(0.f) .IsEnabled(this, &SMergeActorsToolbar::GetContentEnabledState) [ SNew(SScrollBox) +SScrollBox::Slot() [ SAssignNew(InlineContentHolder, SBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(10) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) [ SNew(SCheckBox) .Type(ESlateCheckBoxType::CheckBox) .IsChecked_Lambda([this]() { return this->RegisteredTools[CurrentlySelectedTool]->GetReplaceSourceActors() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewValue) { this->RegisteredTools[CurrentlySelectedTool]->SetReplaceSourceActors(NewValue == ECheckBoxState::Checked); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ReplaceSourceActorsLabel", "Replace Source Actors")) .Font(FAppStyle::GetFontStyle("StandardDialog.SmallFont")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(4, 4, 10, 4) [ SNew(SPrimaryButton) .Text(LOCTEXT("MergeActors", "Merge Actors")) .OnClicked(this, &SMergeActorsToolbar::OnMergeActorsClicked) .IsEnabled_Lambda([this]() -> bool { return this->RegisteredTools[CurrentlySelectedTool]->CanMergeFromWidget(); }) ] ] ] ]
107 Вызывает UpdateToolbar()
110 Вызывает GUnrealEd->UpdateFloatingPropertyWindows()
```

<a id="sym-1060622"></a>

## SMergeActorsToolbar::Construct::__anonb9b410230102

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 84 · function

```
SMergeActorsToolbar::Construct::__anonb9b410230102()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Возвращает this->RegisteredTools[CurrentlySelectedTool]->GetReplaceSourceActors() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1060623"></a>

## SMergeActorsToolbar::Construct::__anonb9b410230202

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 85 · function

```
SMergeActorsToolbar::Construct::__anonb9b410230202(ECheckBoxState NewValue)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Вызывает this->RegisteredTools[CurrentlySelectedTool]->SetReplaceSourceActors(NewValue == ECheckBoxState::Checked)
```

<a id="sym-1060624"></a>

## SMergeActorsToolbar::Construct::__anonb9b410230302

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 101 · function

```
bool SMergeActorsToolbar::Construct::__anonb9b410230302()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Возвращает this->RegisteredTools[CurrentlySelectedTool]->CanMergeFromWidget()
```

<a id="sym-1060625"></a>

## SMergeActorsToolbar::~SMergeActorsToolbar

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 114 · function

```
SMergeActorsToolbar::~SMergeActorsToolbar()
```

AST · строки 114–118

```
116 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
117 Вызывает LevelEditor.OnActorSelectionChanged().RemoveAll(this)
```

<a id="sym-1060626"></a>

## SMergeActorsToolbar::OnActorSelectionChanged

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 121 · function

```
void SMergeActorsToolbar::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 121–125

```
123 Записывает в SelectedObjects значение NewSelection
124 Записывает в bIsContentEnabled значение (NewSelection.Num() > 0)
```

<a id="sym-1060627"></a>

## SMergeActorsToolbar::OnToolSelectionChanged

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 127 · function

```
void SMergeActorsToolbar::OnToolSelectionChanged(TSharedPtr<FDropDownItem> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 127–135

```
129 Объявляет — int32 Index = 0;
130 Если (ToolDropDownEntries.Find(NewSelection, Index) && Index != CurrentlySelectedTool)
132   Записывает в CurrentlySelectedTool значение Index
133   Вызывает UpdateInlineContent()
```

<a id="sym-1060628"></a>

## SMergeActorsToolbar::OnMergeActorsClicked

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 137 · function

```
FReply SMergeActorsToolbar::OnMergeActorsClicked()
```

AST · строки 137–145

```
139 Если (CurrentlySelectedTool >= 0 && CurrentlySelectedTool < RegisteredTools.Num())
141   Вызывает RegisteredTools[CurrentlySelectedTool]->RunMergeFromWidget()
144 Возвращает FReply::Handled()
```

<a id="sym-1060629"></a>

## SMergeActorsToolbar::GetContentEnabledState

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 148 · function

```
bool SMergeActorsToolbar::GetContentEnabledState() const
```

AST · строки 148–151

```
150 Возвращает bIsContentEnabled
```

<a id="sym-1060630"></a>

## SMergeActorsToolbar::AddTool

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 154 · function

```
void SMergeActorsToolbar::AddTool(IMergeActorsTool * Tool)
```

AST · строки 154–159

```
156 Вызывает check(!RegisteredTools.Contains(Tool))
157 Вызывает RegisteredTools.Add(Tool)
158 Вызывает UpdateToolbar()
```

<a id="sym-1060631"></a>

## SMergeActorsToolbar::RemoveTool

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 162 · function

```
void SMergeActorsToolbar::RemoveTool(IMergeActorsTool * Tool)
```

AST · строки 162–175

```
164 Объявляет — int32 IndexToRemove = RegisteredTools.Find(Tool);
165 Если (IndexToRemove != INDEX_NONE)
167   Вызывает RegisteredTools.RemoveAt(IndexToRemove)
169   Если (CurrentlySelectedTool > IndexToRemove)
171     Операция — CurrentlySelectedTool--
173   Вызывает UpdateToolbar()
```

<a id="sym-1060632"></a>

## SMergeActorsToolbar::FDropDownItem::FDropDownItem

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 177 · function

```
SMergeActorsToolbar::FDropDownItem::FDropDownItem(const FText & InName,const FName & InIconName,const FText & InDescription)
```

Границы Ctags · строки 177–181

```
181 Пустое тело функции.
```

<a id="sym-1060633"></a>

## SMergeActorsToolbar::UpdateToolbar

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 183 · function

```
void SMergeActorsToolbar::UpdateToolbar()
```

AST · строки 183–282

```
186 Вызывает ToolDropDownEntries.Empty()
188 Цикл — for(int32 ToolIndex = 0; ToolIndex < RegisteredTools.Num(); ++ToolIndex)
190   Объявляет — const IMergeActorsTool* Tool = RegisteredTools[ToolIndex];
191   Вызывает ToolDropDownEntries.Add(MakeShareable(new FDropDownItem(Tool->GetToolNameText(), Tool->GetIconName(), Tool->GetTooltipText())))
195 Объявляет — const ISlateStyle& StyleSet = FAppStyle::Get();
197 Объявляет — TSharedRef <SComboBox<TSharedPtr<FDropDownItem> > > ComboBox = SNew(SComboBox<TSharedPtr<FDropDownItem> >) .OptionsSource(&ToolDropDownEntries) .OnGenerateWidget(this, &SMergeActorsToolbar::MakeWidgetFromEntry) .InitiallySelectedItem(ToolDropDownEntries[CurrentlySelectedTool]) .OnSelectionChanged(this, &SMergeActorsToolbar::OnToolSelectionChanged) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image_Lambda([this](){ return FAppStyle::Get().GetBrush(ToolDropDownEntries[CurrentlySelectedTool]->IconName); }) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(5.0, 0, 0, 0) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { return ToolDropDownEntries[CurrentlySelectedTool]->Name; }) ] ];
227 Объявляет — TSharedRef<SVerticalBox> ToolbarContent = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("MergeMethodLabel", "Merge Method")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(10.0, 0, 0, 0) [ ComboBox ] // Filler so that the combo box is just the right size + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) ] ] + SVerticalBox::Slot() .Padding(10, 10, 10, 10) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Info")) ] + SHorizontalBox::Slot() .Padding(10, 0, 0, 0) [ SNew(STextBlock) .AutoWrapText(true) .Text_Lambda([this]() -> FText { return ToolDropDownEntries[CurrentlySelectedTool]->Description; }) ] ];
279 Вызывает ToolbarContainer->SetContent(ToolbarContent)
281 Вызывает UpdateInlineContent()
```

<a id="sym-1060634"></a>

## SMergeActorsToolbar::UpdateToolbar::__anonb9b410230402

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 211 · function

```
SMergeActorsToolbar::UpdateToolbar::__anonb9b410230402()
```

Лямбда AST · строки 211–213

```
211 Захват лямбды — [this]
212 Возвращает FAppStyle::Get().GetBrush(ToolDropDownEntries[CurrentlySelectedTool]->IconName)
```

<a id="sym-1060635"></a>

## SMergeActorsToolbar::UpdateToolbar::__anonb9b410230502

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 221 · function

```
FText SMergeActorsToolbar::UpdateToolbar::__anonb9b410230502()
```

Лямбда AST · строки 221–223

```
221 Захват лямбды — [this]
222 Возвращает ToolDropDownEntries[CurrentlySelectedTool]->Name
```

<a id="sym-1060636"></a>

## SMergeActorsToolbar::UpdateToolbar::__anonb9b410230602

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 273 · function

```
FText SMergeActorsToolbar::UpdateToolbar::__anonb9b410230602()
```

Лямбда AST · строки 273–275

```
273 Захват лямбды — [this]
274 Возвращает ToolDropDownEntries[CurrentlySelectedTool]->Description
```

<a id="sym-1060637"></a>

## SMergeActorsToolbar::MakeWidgetFromEntry

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 284 · function

```
TSharedRef<SWidget> SMergeActorsToolbar::MakeWidgetFromEntry(TSharedPtr<FDropDownItem> InItem)
```

AST · строки 284–302

```
286 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(InItem->IconName)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(5.0, 0, 0, 0) [ SNew(STextBlock) .Text(InItem->Name) ]
```

<a id="sym-1060638"></a>

## SMergeActorsToolbar::UpdateInlineContent

Source/Editor/MergeActors/Private/SMergeActorsToolbar.cpp, строка 304 · function

```
void SMergeActorsToolbar::UpdateInlineContent()
```

AST · строки 304–310

```
306 Если (CurrentlySelectedTool >= 0 && CurrentlySelectedTool < RegisteredTools.Num())
308   Вызывает InlineContentHolder->SetContent(RegisteredTools[CurrentlySelectedTool]->GetWidget())
```

<a id="sym-1060639"></a>

## SMergeActorsToolbar::SLATE_BEGIN_ARGS

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 22 · function

```
SMergeActorsToolbar::SLATE_BEGIN_ARGS(SMergeActorsToolbar)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1060640"></a>

## SMergeActorsToolbar::SLATE_ARGUMENT

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 23 · prototype

```
SMergeActorsToolbar::SLATE_ARGUMENT(TArray<IMergeActorsTool * >,ToolsToRegister)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1060641"></a>

## SMergeActorsToolbar::SMergeActorsToolbar

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 34 · function

```
SMergeActorsToolbar::SMergeActorsToolbar()
```

AST · строки 34–36

```
35 Инициализирует — : CurrentlySelectedTool(0)
36 Пустое тело функции.
```

<a id="sym-1060642"></a>

## SMergeActorsToolbar::~SMergeActorsToolbar

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 39 · prototype

```
SMergeActorsToolbar::~SMergeActorsToolbar()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060625)

Комментарий исходника

```
Destructor
```

<a id="sym-1060643"></a>

## SMergeActorsToolbar::AddTool

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 42 · prototype

```
void SMergeActorsToolbar::AddTool(IMergeActorsTool * Tool)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060630)

Комментарий исходника

```
Add a new tool to the toolbar
```

<a id="sym-1060644"></a>

## SMergeActorsToolbar::RemoveTool

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 45 · prototype

```
void SMergeActorsToolbar::RemoveTool(IMergeActorsTool * Tool)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060631)

Комментарий исходника

```
Remove an existing tool from the toolbar
```

<a id="sym-1060645"></a>

## SMergeActorsToolbar::FDropDownItem::FDropDownItem

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 51 · prototype

```
SMergeActorsToolbar::FDropDownItem::FDropDownItem(const FText & InName,const FName & InIconName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060632)

<a id="sym-1060646"></a>

## SMergeActorsToolbar::MakeWidgetFromEntry

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 59 · prototype

```
TSharedRef<SWidget> SMergeActorsToolbar::MakeWidgetFromEntry(TSharedPtr<FDropDownItem> InItem)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060637)

Комментарий исходника

```
Called to create the combo box entries
```

<a id="sym-1060647"></a>

## SMergeActorsToolbar::OnActorSelectionChanged

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 62 · prototype

```
void SMergeActorsToolbar::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060626)

Комментарий исходника

```
Called when the level actor selection changes
```

<a id="sym-1060648"></a>

## SMergeActorsToolbar::OnToolSelectionChanged

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 65 · prototype

```
void SMergeActorsToolbar::OnToolSelectionChanged(TSharedPtr<FDropDownItem> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060627)

Комментарий исходника

```
Called when the currently selected tool changes
```

<a id="sym-1060649"></a>

## SMergeActorsToolbar::OnMergeActorsClicked

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 68 · prototype

```
FReply SMergeActorsToolbar::OnMergeActorsClicked()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060628)

Комментарий исходника

```
Called when the Merge Actors button is clicked
```

<a id="sym-1060650"></a>

## SMergeActorsToolbar::GetContentEnabledState

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 71 · prototype

```
bool SMergeActorsToolbar::GetContentEnabledState() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060629)

Комментарий исходника

```
Determine whether the widget content is enabled or not
```

<a id="sym-1060651"></a>

## SMergeActorsToolbar::UpdateToolbar

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 74 · prototype

```
void SMergeActorsToolbar::UpdateToolbar()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060633)

Комментарий исходника

```
Update the toolbar container based on the currently registered tools
```

<a id="sym-1060652"></a>

## SMergeActorsToolbar::UpdateInlineContent

Source/Editor/MergeActors/Private/SMergeActorsToolbar.h, строка 77 · prototype

```
void SMergeActorsToolbar::UpdateInlineContent()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060638)

Комментарий исходника

```
Updates the inline content widget for the current tool
```

<a id="sym-1060653"></a>

## IMergeActorsModule::Get

Source/Editor/MergeActors/Public/IMergeActorsModule.h, строка 21 · function

```
IMergeActorsModule & IMergeActorsModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IMergeActorsModule>("MergeActors")
```

<a id="sym-1060654"></a>

## IMergeActorsModule::RegisterMergeActorsTool

Source/Editor/MergeActors/Public/IMergeActorsModule.h, строка 29 · prototype

```
bool IMergeActorsModule::RegisterMergeActorsTool(TUniquePtr<IMergeActorsTool> Tool)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060655"></a>

## IMergeActorsModule::UnregisterMergeActorsTool

Source/Editor/MergeActors/Public/IMergeActorsModule.h, строка 34 · prototype

```
bool IMergeActorsModule::UnregisterMergeActorsTool(IMergeActorsTool * Tool)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060656"></a>

## IMergeActorsModule::GetRegisteredMergeActorsTools

Source/Editor/MergeActors/Public/IMergeActorsModule.h, строка 39 · prototype

```
void IMergeActorsModule::GetRegisteredMergeActorsTools(TArray<IMergeActorsTool * > & OutTools)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060657"></a>

## IMergeActorsTool::~IMergeActorsTool

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 16 · prototype

```
IMergeActorsTool::~IMergeActorsTool()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1060658"></a>

## IMergeActorsTool::GetWidget

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 21 · prototype

```
TSharedRef<SWidget> IMergeActorsTool::GetWidget()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060659"></a>

## IMergeActorsTool::GetIconName

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 26 · prototype

```
FName IMergeActorsTool::GetIconName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060660"></a>

## IMergeActorsTool::GetToolNameText

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 31 · prototype

```
FText IMergeActorsTool::GetToolNameText() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060661"></a>

## IMergeActorsTool::GetTooltipText

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 36 · prototype

```
FText IMergeActorsTool::GetTooltipText() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060662"></a>

## IMergeActorsTool::GetDefaultPackageName

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 41 · prototype

```
FString IMergeActorsTool::GetDefaultPackageName() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060663"></a>

## IMergeActorsTool::GetReplaceSourceActors

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 46 · prototype

```
bool IMergeActorsTool::GetReplaceSourceActors() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060664"></a>

## IMergeActorsTool::SetReplaceSourceActors

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 53 · prototype

```
void IMergeActorsTool::SetReplaceSourceActors(bool bReplaceSourceActors)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060665"></a>

## IMergeActorsTool::RunMergeFromSelection

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 60 · prototype

```
bool IMergeActorsTool::RunMergeFromSelection()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060666"></a>

## IMergeActorsTool::RunMergeFromWidget

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 65 · prototype

```
bool IMergeActorsTool::RunMergeFromWidget()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060667"></a>

## IMergeActorsTool::CanMergeFromSelection

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 72 · prototype

```
bool IMergeActorsTool::CanMergeFromSelection() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060668"></a>

## IMergeActorsTool::CanMergeFromWidget

Source/Editor/MergeActors/Public/IMergeActorsTool.h, строка 79 · prototype

```
bool IMergeActorsTool::CanMergeFromWidget() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060669"></a>

## FBaseMeshPaintGeometryAdapter::Initialize

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 10 · function

```
bool FBaseMeshPaintGeometryAdapter::Initialize()
```

AST · строки 10–13

```
12 Возвращает InitializeVertexData() && BuildOctree()
```

<a id="sym-1060670"></a>

## FBaseMeshPaintGeometryAdapter::BuildOctree

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 15 · function

```
bool FBaseMeshPaintGeometryAdapter::BuildOctree()
```

AST · строки 15–61

```
17 Объявляет — bool bValidOctree = false;
19 Если (MeshVertices.Num() > 0 && MeshIndices.Num() > 0)
21   Записывает в bValidOctree значение true
24   Объявляет — FBox Bounds(ForceInit);
25   Перебор — for (const FVector& Vertex : MeshVertices)
27     Обновляет Bounds операцией += с Vertex
30   Записывает в MeshTriOctree значение MakeUnique<FMeshPaintTriangleOctree>(Bounds.GetCenter(), Bounds.GetExtent().GetMax())
32   Объявляет — const uint32 NumIndexBufferIndices = MeshIndices.Num();
33   Вызывает check(NumIndexBufferIndices % 3 == 0)
34   Объявляет — const uint32 NumTriangles = NumIndexBufferIndices / 3;
36   Цикл — for (uint32 TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
39     Объявляет — FMeshPaintTriangle MeshTri;
40     Записывает в MeshTri.Vertices[0] значение MeshVertices[MeshIndices[TriIndex * 3 + 0]]
41     Записывает в MeshTri.Vertices[1] значение MeshVertices[MeshIndices[TriIndex * 3 + 1]]
42     Записывает в MeshTri.Vertices[2] значение MeshVertices[MeshIndices[TriIndex * 3 + 2]]
43     Записывает в MeshTri.Normal значение FVector::CrossProduct(MeshTri.Vertices[1] - MeshTri.Vertices[0], MeshTri.Vertices[2] - MeshTri.Vertices[0]).GetSafeNormal()
44     Записывает в MeshTri.Index значение TriIndex
46     Объявляет — FBox TriBox;
47     Записывает в TriBox.Min.X значение FMath::Min3(MeshTri.Vertices[0].X, MeshTri.Vertices[1].X, MeshTri.Vertices[2].X)
48     Записывает в TriBox.Min.Y значение FMath::Min3(MeshTri.Vertices[0].Y, MeshTri.Vertices[1].Y, MeshTri.Vertices[2].Y)
49     Записывает в TriBox.Min.Z значение FMath::Min3(MeshTri.Vertices[0].Z, MeshTri.Vertices[1].Z, MeshTri.Vertices[2].Z)
51     Записывает в TriBox.Max.X значение FMath::Max3(MeshTri.Vertices[0].X, MeshTri.Vertices[1].X, MeshTri.Vertices[2].X)
52     Записывает в TriBox.Max.Y значение FMath::Max3(MeshTri.Vertices[0].Y, MeshTri.Vertices[1].Y, MeshTri.Vertices[2].Y)
53     Записывает в TriBox.Max.Z значение FMath::Max3(MeshTri.Vertices[0].Z, MeshTri.Vertices[1].Z, MeshTri.Vertices[2].Z)
55     Записывает в MeshTri.BoxCenterAndExtent значение FBoxCenterAndExtent(TriBox)
56     Вызывает MeshTriOctree->AddElement(MeshTri)
60 Возвращает bValidOctree
```

<a id="sym-1060671"></a>

## FBaseMeshPaintGeometryAdapter::GetMeshVertices

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 63 · function

```
const TArray<FVector> & FBaseMeshPaintGeometryAdapter::GetMeshVertices() const
```

Границы Ctags · строки 63–66

```
65 Возвращает MeshVertices
```

<a id="sym-1060672"></a>

## FBaseMeshPaintGeometryAdapter::GetMeshIndices

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 68 · function

```
const TArray<uint32> & FBaseMeshPaintGeometryAdapter::GetMeshIndices() const
```

Границы Ctags · строки 68–71

```
70 Возвращает MeshIndices
```

<a id="sym-1060673"></a>

## FBaseMeshPaintGeometryAdapter::GetVertexPosition

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 73 · function

```
void FBaseMeshPaintGeometryAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

AST · строки 73–76

```
75 Записывает в OutVertex значение MeshVertices[VertexIndex]
```

<a id="sym-1060674"></a>

## FBaseMeshPaintGeometryAdapter::SphereIntersectTriangles

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 78 · function

```
TArray<uint32> FBaseMeshPaintGeometryAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 78–96

```
80 Объявляет — TArray<uint32> OutTriangles;
84 Объявляет — const float SquaredRadiusBias = ComponentSpaceSquaredBrushRadius * 0.025f;
86 Вызывает MeshTriOctree->FindElementsWithBoundsTest(FBoxCenterAndExtent(ComponentSpaceBrushPosition, FVector(FMath::Sqrt(ComponentSpaceSquaredBrushRadius + SquaredRadiusBias))), [bOnlyFrontFacing , &OutTriangles, &ComponentSpaceCameraPosition](const FMeshPaintTriangle& CurrentTri) { const float SignedPlaneDist = FVector::PointPlaneDist(ComponentSpaceCameraPosition, CurrentTri.Vertices[0], CurrentTri.Normal); if (!bOnlyFrontFacing || SignedPlaneDist < 0.0f) { OutTriangles.Add(CurrentTri.Index); } })
95 Возвращает OutTriangles
```

<a id="sym-1060675"></a>

## FBaseMeshPaintGeometryAdapter::SphereIntersectTriangles::__anon8d8cc13f0102

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 87 · function

```
FBaseMeshPaintGeometryAdapter::SphereIntersectTriangles::__anon8d8cc13f0102(const FMeshPaintTriangle& CurrentTri)
```

Лямбда AST · строки 87–93

```
86 Захват лямбды — [bOnlyFrontFacing , &OutTriangles, &ComponentSpaceCameraPosition]
88 Объявляет — const float SignedPlaneDist = FVector::PointPlaneDist(ComponentSpaceCameraPosition, CurrentTri.Vertices[0], CurrentTri.Normal);
89 Если (!bOnlyFrontFacing || SignedPlaneDist < 0.0f)
91   Вызывает OutTriangles.Add(CurrentTri.Index)
```

<a id="sym-1060676"></a>

## FBaseMeshPaintGeometryAdapter::GetInfluencedVertexIndices

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 98 · function

```
void FBaseMeshPaintGeometryAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

AST · строки 98–123

```
101 Объявляет — const TArray<uint32> InfluencedTriangles = SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
108 Объявляет — const int32 NumIndexBufferIndices = MeshIndices.Num();
109 Вызывает check(NumIndexBufferIndices % 3 == 0)
111 Вызывает InfluencedVertices.Reserve(InfluencedTriangles.Num())
112 Перебор — for (const int32 InfluencedTriangle : InfluencedTriangles)
114   Цикл — for (int32 Index = 0; Index < 3; ++Index)
116     Объявляет — const FVector& VertexPosition = MeshVertices[MeshIndices[InfluencedTriangle * 3 + Index]];
117     Если ((VertexPosition - ComponentSpaceBrushPosition).SizeSquared() <= ComponentSpaceSquaredBrushRadius)
119       Вызывает InfluencedVertices.Add(MeshIndices[InfluencedTriangle * 3 + Index])
```

<a id="sym-1060677"></a>

## FBaseMeshPaintGeometryAdapter::GetInfluencedVertexData

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 125 · function

```
void FBaseMeshPaintGeometryAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

AST · строки 125–153

```
128 Объявляет — TArray<uint32> InfluencedTriangles = SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
135 Объявляет — const int32 NumIndexBufferIndices = MeshIndices.Num();
136 Вызывает check(NumIndexBufferIndices % 3 == 0)
138 Вызывает OutData.Reserve(InfluencedTriangles.Num() * 3)
139 Перебор — for(int32 InfluencedTriangle : InfluencedTriangles)
141   Цикл — for(int32 Index = 0; Index < 3; ++Index)
143     Объявляет — const FVector& VertexPosition = MeshVertices[MeshIndices[InfluencedTriangle * 3 + Index]];
144     Если ((VertexPosition - ComponentSpaceBrushPosition).SizeSquared() <= ComponentSpaceSquaredBrushRadius)
146       Вызывает OutData.AddDefaulted()
147       Объявляет — TPair<int32, FVector>& OutPair = OutData.Last();
148       Записывает в OutPair.Key значение MeshIndices[InfluencedTriangle * 3 + Index]
149       Записывает в OutPair.Value значение MeshVertices[OutPair.Key]
```

<a id="sym-1060678"></a>

## FBaseMeshPaintGeometryAdapter::SphereIntersectVertices

Source/Editor/MeshPaint/Private/BaseMeshPaintGeometryAdapter.cpp, строка 155 · function

```
TArray<FVector> FBaseMeshPaintGeometryAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 155–181

```
158 Объявляет — const TArray<uint32> IntersectedTriangles = SphereIntersectTriangles(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
160 Объявляет — TSet<int32> InfluencedVertices;
161 Вызывает InfluencedVertices.Reserve(IntersectedTriangles.Num())
162 Перебор — for (int32 IntersectedTriangle : IntersectedTriangles)
164   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 0])
165   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 1])
166   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 2])
169 Объявляет — TArray<FVector> InRangeVertices;
170 Вызывает InRangeVertices.Empty(MeshVertices.Num())
171 Перебор — for (int32 VertexIndex : InfluencedVertices)
173   Объявляет — const FVector& Vertex = MeshVertices[VertexIndex];
174   Если (FVector::DistSquared(ComponentSpaceBrushPosition, Vertex) <= ComponentSpaceSquaredBrushRadius)
176     Вызывает InRangeVertices.Add(Vertex)
180 Возвращает InRangeVertices
```

<a id="sym-1060679"></a>

## IMeshPaintGeometryAdapter::DefaultApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Private/IMeshPaintGeometryAdapter.cpp, строка 19 · function

```
void IMeshPaintGeometryAdapter::DefaultApplyOrRemoveTextureOverride(UMeshComponent * InMeshComponent,UTexture * SourceTexture,UTexture * OverrideTexture)
```

AST · строки 19–37

```
21 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = InMeshComponent->GetWorld()->GetFeatureLevel();
24 Объявляет — int32 MaterialIndex = 0;
25 Объявляет — UMaterialInterface* MaterialToCheck = InMeshComponent->GetMaterial(MaterialIndex);
26 Цикл с условием — while (MaterialToCheck != nullptr)
28   Объявляет — const bool bIsTextureUsed = DoesMaterialUseTexture(MaterialToCheck, SourceTexture);
29   Если (bIsTextureUsed)
31     Вызывает MaterialToCheck->OverrideTexture(SourceTexture, OverrideTexture, FeatureLevel)
34   Операция — ++MaterialIndex
35   Записывает в MaterialToCheck значение InMeshComponent->GetMaterial(MaterialIndex)
```

<a id="sym-1060680"></a>

## IMeshPaintGeometryAdapter::DefaultQueryPaintableTextures

Source/Editor/MeshPaint/Private/IMeshPaintGeometryAdapter.cpp, строка 39 · function

```
void IMeshPaintGeometryAdapter::DefaultQueryPaintableTextures(int32 MaterialIndex,const UMeshComponent * MeshComponent,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 39–97

```
41 Записывает в OutDefaultIndex значение INDEX_NONE
44 Объявляет — UMaterialInterface* Material = MeshComponent->GetMaterial(MaterialIndex);
46 Если (Material != NULL)
48   Объявляет — FPaintableTexture PaintableTexture;
52   Перебор — for (UMaterialExpression* Expression : Material->GetMaterial()->GetExpressions())
54     Объявляет — UMaterialExpressionTextureBase* TextureBase = Cast<UMaterialExpressionTextureBase>(Expression);
55     Если (TextureBase != NULL && TextureBase->Texture != NULL && !TextureBase->Texture->IsNormalMap() && !TextureBase->Texture->VirtualTextureStreaming && !TextureBase->Texture->HasHDRSource() && // Currently HDR textures are not supported to paint on. (TextureBase->Texture->Source.GetBytesPerPixel() <= TexturePaintHelpers::GetMaxSupportedBytesPerPixelForPainting()))
63       Записывает в PaintableTexture значение FPaintableTexture(TextureBase->Texture, 0)
67       Объявляет — UMaterialExpressionTextureSample* TextureSample = Cast<UMaterialExpressionTextureSample>(Expression);
68       Если (TextureSample != NULL)
70         Объявляет — UMaterialExpressionTextureCoordinate* TextureCoords = Cast<UMaterialExpressionTextureCoordinate>(TextureSample->Coordinates.Expression);
71         Если (TextureCoords != NULL)
74           Записывает в PaintableTexture.UVChannelIndex значение TextureCoords->CoordinateIndex
78         Объявляет — UMaterialExpressionTextureSampleParameter* TextureSampleParameter = Cast<UMaterialExpressionTextureSampleParameter>(TextureSample);
79         Если (TextureSampleParameter != NULL)
82           Вызывает Material->GetTextureParameterValue(TextureSampleParameter->ParameterName, PaintableTexture.Texture)
87       Объявляет — int32 TextureIndex = InOutTextureList.AddUnique(PaintableTexture);
90       Если ((OutDefaultIndex == INDEX_NONE) && TextureBase->IsDefaultMeshpaintTexture)
92         Записывает в OutDefaultIndex значение TextureIndex
```

<a id="sym-1060681"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshPaintEdMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1060682"></a>

## IMeshPaintEdMode::IMeshPaintEdMode

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 40 · function

```
IMeshPaintEdMode::IMeshPaintEdMode()
```

AST · строки 40–44

```
41 Инициализирует — : FEdMode()
43 Вызывает GEditor->OnEditorClose().AddRaw(this, &IMeshPaintEdMode::OnResetViewMode)
```

<a id="sym-1060683"></a>

## IMeshPaintEdMode::~IMeshPaintEdMode

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 46 · function

```
IMeshPaintEdMode::~IMeshPaintEdMode()
```

AST · строки 46–52

```
48 Если (GEditor)
50   Вызывает GEditor->OnEditorClose().RemoveAll(this)
```

<a id="sym-1060684"></a>

## IMeshPaintEdMode::AddReferencedObjects

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 55 · function

```
void IMeshPaintEdMode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 55–60

```
58 Вызывает FEdMode::AddReferencedObjects(Collector)
59 Вызывает MeshPainter->AddReferencedObjects(Collector)
```

<a id="sym-1060685"></a>

## IMeshPaintEdMode::Enter

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 62 · function

```
void IMeshPaintEdMode::Enter()
```

AST · строки 62–108

```
65 Вызывает FEdMode::Enter()
67 Вызывает checkf(MeshPainter != nullptr, TEXT("Mesh Paint was not initialized"))
70 Записывает в bWasSelectionLockedOnStart значение GEdSelectionLock
73 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &IMeshPaintEdMode::OnObjectsReplaced)
76 Вызывает FEditorDelegates::PreSaveWorldWithContext.AddSP(this, &IMeshPaintEdMode::OnPreSaveWorld)
77 Вызывает FEditorDelegates::PostSaveWorldWithContext.AddSP(this, &IMeshPaintEdMode::OnPostSaveWorld)
80 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddSP(this, &IMeshPaintEdMode::OnPostImportAsset)
81 Вызывает FReimportManager::Instance()->OnPostReimport().AddSP(this, &IMeshPaintEdMode::OnPostReimportAsset)
83 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
84 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &IMeshPaintEdMode::OnAssetRemoved)
87 Вызывает FMeshPaintAdapterFactory::InitializeAdapterGlobals()
89 Записывает в SelectionChangedHandle значение USelection::SelectionChangedEvent.AddLambda([this](UObject* Object) { MeshPainter->Refresh(); })
91 Если (UsesToolkits() && !Toolkit.IsValid())
93   Записывает в Toolkit значение GetToolkit()
94   Вызывает Toolkit->Init(Owner->GetToolkitHost())
100 Вызывает GEngine->OverrideSelectedMaterialColor( FLinearColor::Black )
102 Если (UsesToolkits())
104   Вызывает MeshPainter->RegisterCommands(Toolkit->GetToolkitCommands())
107 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060686"></a>

## IMeshPaintEdMode::Enter::__anon455e46050102

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 89 · function

```
IMeshPaintEdMode::Enter::__anon455e46050102(UObject* Object)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060687"></a>

## IMeshPaintEdMode::Exit

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 110 · function

```
void IMeshPaintEdMode::Exit()
```

AST · строки 110–151

```
113 Если (MeshPainter->IsPainting())
115   Вызывает MeshPainter->FinishPainting()
119 Вызывает MeshPainter->Reset()
120 Если (UsesToolkits())
122   Вызывает MeshPainter->UnregisterCommands(Toolkit->GetToolkitCommands())
126 Записывает в GEdSelectionLock значение bWasSelectionLockedOnStart
128 Вызывает OnResetViewMode()
131 Вызывает GEngine->RestoreSelectedMaterialColor()
133 Если (Toolkit.IsValid())
135   Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
136   Вызывает Toolkit.Reset()
140 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
141 Вызывает AssetRegistryModule.Get().OnAssetRemoved().RemoveAll(this)
142 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
143 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
144 Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
145 Вызывает FEditorDelegates::PostSaveWorldWithContext.RemoveAll(this)
146 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
147 Вызывает USelection::SelectionChangedEvent.Remove(SelectionChangedHandle)
150 Вызывает FEdMode::Exit()
```

<a id="sym-1060688"></a>

## IMeshPaintEdMode::ProcessCapturedMouseMoves

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 153 · function

```
bool IMeshPaintEdMode::ProcessCapturedMouseMoves(FEditorViewportClient * InViewportClient,FViewport * InViewport,const TArrayView<FIntPoint> & CapturedMouseMoves)
```

AST · строки 153–184

```
156 Объявляет — bool bPaintApplied = false;
157 Если ( InViewportClient->IsPerspective() )
159   Если ( MeshPainter->IsPainting() && CapturedMouseMoves.Num() > 0 )
162     Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( InViewportClient->Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags) .SetRealtimeUpdate( InViewportClient->IsRealtime() ));
167     Объявляет — FSceneView* View = InViewportClient->CalcSceneView( &ViewFamily );
169     Объявляет — TArray<TPair<FVector, FVector>> Rays;
170     Вызывает Rays.Reserve(CapturedMouseMoves.Num())
172     Объявляет — FEditorViewportClient* Client = (FEditorViewportClient*)InViewport->GetClient();
173     Цикл — for (int32 i = 0; i < CapturedMouseMoves.Num(); ++i)
175       Объявляет — FViewportCursorLocation MouseViewportRay(View, Client, CapturedMouseMoves[i].X, CapturedMouseMoves[i].Y);
176       Вызывает Rays.Emplace(TPair<FVector, FVector>(MouseViewportRay.GetOrigin(), MouseViewportRay.GetDirection()))
179     Записывает в bPaintApplied значение MeshPainter->Paint(InViewport, View->ViewMatrices.GetViewOrigin(), Rays)
183 Возвращает bPaintApplied
```

<a id="sym-1060689"></a>

## IMeshPaintEdMode::EndTracking

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 187 · function

```
bool IMeshPaintEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 187–196

```
189 Записывает в InViewportClient->bLockFlightCamera значение false
190 Если (MeshPainter->IsPainting())
192   Вызывает MeshPainter->FinishPainting()
195 Возвращает true
```

<a id="sym-1060690"></a>

## IMeshPaintEdMode::InputKey

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 199 · function

```
bool IMeshPaintEdMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 199–297

```
201 Объявляет — bool bHandled = MeshPainter->InputKey(InViewportClient, InViewport, InKey, InEvent);
203 Если (bHandled)
205   Возвращает bHandled
207 Объявляет — const bool bIsLeftButtonDown = ( InKey == EKeys::LeftMouseButton && InEvent != IE_Released ) || InViewport->KeyState( EKeys::LeftMouseButton );
208 Объявляет — const bool bIsRightButtonDown = (InKey == EKeys::RightMouseButton && InEvent != IE_Released) || InViewport->KeyState(EKeys::RightMouseButton);
209 Объявляет — const bool bIsCtrlDown = ((InKey == EKeys::LeftControl || InKey == EKeys::RightControl) && InEvent != IE_Released) || InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
210 Объявляет — const bool bIsShiftDown = ( ( InKey == EKeys::LeftShift || InKey == EKeys::RightShift ) && InEvent != IE_Released ) || InViewport->KeyState( EKeys::LeftShift ) || InViewport->KeyState( EKeys::RightShift );
211 Объявляет — const bool bIsAltDown = ( ( InKey == EKeys::LeftAlt || InKey == EKeys::RightAlt ) && InEvent != IE_Released ) || InViewport->KeyState( EKeys::LeftAlt ) || InViewport->KeyState( EKeys::RightAlt );
214 Если ( !bIsAltDown && InViewportClient->IsPerspective() )
217   Объявляет — const bool bUserWantsPaint = bIsLeftButtonDown && !bIsRightButtonDown && !bIsAltDown;
218   Объявляет — bool bPaintApplied = false;
221   Если ( MeshPainter->IsPainting() && !bUserWantsPaint && ( InKey == EKeys::LeftMouseButton || InKey == EKeys::RightMouseButton || InKey == EKeys::LeftAlt || InKey == EKeys::RightAlt ) )
224     Записывает в bHandled значение true
225     Вызывает MeshPainter->FinishPainting()
226     Записывает в InViewportClient->bLockFlightCamera значение false
228   Иначе
228     Если ( !MeshPainter->IsPainting() && bUserWantsPaint && !InViewportClient->IsMovingCamera())
230       Записывает в bHandled значение true
233       Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( InViewportClient->Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags ) .SetRealtimeUpdate( InViewportClient->IsRealtime() ));
239       Объявляет — FSceneView* View = InViewportClient->CalcSceneView( &ViewFamily );
240       Объявляет — const FViewportCursorLocation MouseViewportRay( View, (FEditorViewportClient*)InViewport->GetClient(), InViewport->GetMouseX(), InViewport->GetMouseY() );
243       Записывает в bPaintApplied значение MeshPainter->Paint(InViewport, View->ViewMatrices.GetViewOrigin(), MouseViewportRay.GetOrigin(), MouseViewportRay.GetDirection())
246     Иначе
246       Если (MeshPainter->IsPainting() && bUserWantsPaint)
248         Записывает в bHandled значение true
251   Если ( !bPaintApplied && !MeshPainter->IsPainting())
253     Записывает в bHandled значение false
255   Иначе
257     Записывает в InViewportClient->bLockFlightCamera значение true
263   Объявляет — const bool bIsOtherMouseButtonEvent = ( InKey == EKeys::MiddleMouseButton || InKey == EKeys::RightMouseButton );
264   Объявляет — const bool bCtrlButtonEvent = (InKey == EKeys::LeftControl || InKey == EKeys::RightControl);
265   Объявляет — const bool bShiftButtonEvent = (InKey == EKeys::LeftShift || InKey == EKeys::RightShift);
266   Объявляет — const bool bAltButtonEvent = (InKey == EKeys::LeftAlt || InKey == EKeys::RightAlt);
267   Если ( MeshPainter->IsPainting() && ( bIsOtherMouseButtonEvent || bShiftButtonEvent || bAltButtonEvent ) )
269     Записывает в bHandled значение true
272   Если ( bCtrlButtonEvent && !MeshPainter->IsPainting())
274     Записывает в bHandled значение false
276   Иначе
276     Если ( bIsCtrlDown)
279       Записывает в bHandled значение true
282       Если ( !(bShiftButtonEvent || bAltButtonEvent || bIsOtherMouseButtonEvent) && ( (InKey == EKeys::B) && (InEvent == IE_Pressed) ) )
284         Записывает в bHandled значение false
288       Если ( !MeshPainter->IsPainting() && ( InKey == EKeys::Z || InKey == EKeys::Y ) )
290         Записывает в bHandled значение false
296 Возвращает bHandled
```

<a id="sym-1060691"></a>

## IMeshPaintEdMode::OnPreSaveWorld

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 299 · function

```
void IMeshPaintEdMode::OnPreSaveWorld(UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060692"></a>

## IMeshPaintEdMode::OnPostSaveWorld

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 304 · function

```
void IMeshPaintEdMode::OnPostSaveWorld(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060693"></a>

## IMeshPaintEdMode::OnPostImportAsset

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 309 · function

```
void IMeshPaintEdMode::OnPostImportAsset(UFactory * Factory,UObject * Object)
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060694"></a>

## IMeshPaintEdMode::OnPostReimportAsset

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 314 · function

```
void IMeshPaintEdMode::OnPostReimportAsset(UObject * Object,bool bSuccess)
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060695"></a>

## IMeshPaintEdMode::OnAssetRemoved

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 319 · function

```
void IMeshPaintEdMode::OnAssetRemoved(const FAssetData & AssetData)
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060696"></a>

## IMeshPaintEdMode::OnObjectsReplaced

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 324 · function

```
void IMeshPaintEdMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060697"></a>

## IMeshPaintEdMode::OnResetViewMode

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 329 · function

```
void IMeshPaintEdMode::OnResetViewMode()
```

AST · строки 329–341

```
332 Перебор — for(FEditorViewportClient* ViewportClient : GEditor->GetAllViewportClients())
334   Если (!ViewportClient || ViewportClient->GetModeTools() != GetModeManager())
336     Переходит к следующей итерации — continue;
339   Вызывает MeshPaintHelpers::SetViewportColorMode(EMeshPaintColorViewMode::Normal, ViewportClient)
```

<a id="sym-1060698"></a>

## IMeshPaintEdMode::PostUndo

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 344 · function

```
void IMeshPaintEdMode::PostUndo()
```

AST · строки 344–348

```
346 Вызывает FEdMode::PostUndo()
347 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060699"></a>

## IMeshPaintEdMode::Render

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 351 · function

```
void IMeshPaintEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 351–376

```
354 Вызывает FEdMode::Render( View, Viewport, PDI )
355 Вызывает MeshPainter->Render(View, Viewport, PDI)
358 Если (MeshPainter->IsPainting() && MeshPainter->GetBrushSettings()->bEnableFlow)
361   Если (Viewport->IsCursorVisible())
364     Объявляет — FIntPoint MousePosition;
365     Вызывает Viewport->GetMousePos(MousePosition)
368     Если ((MousePosition.X >= 0 && MousePosition.Y >= 0 && MousePosition.X < (int32)Viewport->GetSizeXY().X && MousePosition.Y < (int32)Viewport->GetSizeXY().Y))
371       Объявляет — FViewportCursorLocation MouseViewportRay(View, static_cast<FEditorViewportClient*>(Viewport->GetClient()), MousePosition.X, MousePosition.Y);
372       Вызывает MeshPainter->Paint(Viewport, View->ViewMatrices.GetViewOrigin(), MouseViewportRay.GetOrigin(), MouseViewportRay.GetDirection())
```

<a id="sym-1060700"></a>

## IMeshPaintEdMode::Select

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 379 · function

```
bool IMeshPaintEdMode::Select(AActor * InActor,bool bInSelected)
```

AST · строки 379–391

```
381 Если (bInSelected)
383   Вызывает MeshPainter->ActorSelected(InActor)
385 Иначе
387   Вызывает MeshPainter->ActorDeselected(InActor)
390 Возвращает false
```

<a id="sym-1060701"></a>

## IMeshPaintEdMode::ActorSelectionChangeNotify

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 394 · function

```
void IMeshPaintEdMode::ActorSelectionChangeNotify()
```

Передаёт управление MeshPainter->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает MeshPainter->Refresh()
```

<a id="sym-1060702"></a>

## IMeshPaintEdMode::Tick

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 400 · function

```
void IMeshPaintEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 400–404

```
402 Вызывает FEdMode::Tick(ViewportClient,DeltaTime)
403 Вызывает MeshPainter->Tick(ViewportClient, DeltaTime)
```

<a id="sym-1060703"></a>

## IMeshPaintEdMode::GetMeshPainter

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 406 · function

```
IMeshPainter * IMeshPaintEdMode::GetMeshPainter()
```

AST · строки 406–410

```
408 Вызывает checkf(MeshPainter != nullptr, TEXT("Invalid Mesh painter ptr"))
409 Возвращает MeshPainter
```

<a id="sym-1060704"></a>

## IMeshPaintEdMode::ProcessEditDelete

Source/Editor/MeshPaint/Private/IMeshPaintMode.cpp, строка 412 · function

```
bool IMeshPaintEdMode::ProcessEditDelete()
```

AST · строки 412–416

```
414 Вызывает MeshPainter->Refresh()
415 Возвращает false
```

<a id="sym-1060705"></a>

## IMeshPainter::IMeshPainter

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 18 · function

```
IMeshPainter::IMeshPainter()
```

AST · строки 18–27

```
18 Инициализирует — : bArePainting(false), TimeSinceStartedPainting(0.0f), Time(0.0f), WidgetLineThickness(1.0f), VertexPointColor(FLinearColor::White), HoverVertexPointColor(0.3f, 1.0f, 0.3f), PaintTransaction(nullptr)
26 Пустое тело функции.
```

<a id="sym-1060706"></a>

## IMeshPainter::~IMeshPainter

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 29 · function

```
IMeshPainter::~IMeshPainter()
```

Передаёт управление UICommandList.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает UICommandList.Reset()
```

<a id="sym-1060707"></a>

## IMeshPainter::RenderInteractors

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 34 · function

```
void IMeshPainter::RenderInteractors(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI,bool bRenderVertices,ESceneDepthPriorityGroup DepthGroup)
```

AST · строки 34–46

```
36 Объявляет — TArray<MeshPaintHelpers::FPaintRay> PaintRays;
37 Вызывает MeshPaintHelpers::RetrieveViewportPaintRays(View, Viewport, PDI, PaintRays)
40 Перебор — for (const MeshPaintHelpers::FPaintRay& PaintRay : PaintRays)
42   Объявляет — EMeshPaintAction RayPaintAction = (Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl)) ? EMeshPaintAction::Erase : EMeshPaintAction::Paint;
44   Вызывает RenderInteractorWidget(PaintRay.CameraLocation, PaintRay.RayStart, PaintRay.RayDirection, PDI, RayPaintAction, bRenderVertices, DepthGroup)
```

<a id="sym-1060708"></a>

## IMeshPainter::Tick

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 48 · function

```
void IMeshPainter::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 48–65

```
50 Если (bArePainting)
52   Обновляет TimeSinceStartedPainting операцией += с DeltaTime
55 Если (ViewportClient->IsPerspective())
58   Вызывает MeshPaintHelpers::SetRealtimeViewport(true)
61   Вызывает MeshPaintHelpers::SetViewportColorMode(GetBrushSettings()->ColorViewMode, ViewportClient)
64 Обновляет Time операцией += с DeltaTime
```

<a id="sym-1060709"></a>

## IMeshPainter::ChangeBrushRadius

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 67 · function

```
void IMeshPainter::ChangeBrushRadius(float Multiplier)
```

AST · строки 67–74

```
69 Объявляет — const float ChangePercentage = 0.05f;
70 Объявляет — const float OldValue = GetBrushSettings()->GetBrushRadius();
72 Объявляет — float NewValue = OldValue * (1 + ChangePercentage * Multiplier);
73 Вызывает GetBrushSettings()->SetBrushRadius(NewValue)
```

<a id="sym-1060710"></a>

## IMeshPainter::ChangeBrushStrength

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 76 · function

```
void IMeshPainter::ChangeBrushStrength(float Multiplier)
```

AST · строки 76–83

```
78 Объявляет — const float ChangeAmount = 0.02f;
79 Объявляет — const float OldValue = GetBrushSettings()->GetBrushStrength();
81 Объявляет — float NewValue = OldValue + ChangeAmount * Multiplier;
82 Вызывает GetBrushSettings()->SetBrushStrength(NewValue)
```

<a id="sym-1060711"></a>

## IMeshPainter::ChangeBrushFalloff

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 85 · function

```
void IMeshPainter::ChangeBrushFalloff(float Multiplier)
```

AST · строки 85–92

```
87 Объявляет — const float ChangeAmount = 0.02f;
88 Объявляет — const float OldValue = GetBrushSettings()->GetBrushFalloff();
90 Объявляет — float NewValue = OldValue + ChangeAmount * Multiplier;
91 Вызывает GetBrushSettings()->SetBrushFalloff(NewValue)
```

<a id="sym-1060712"></a>

## IMeshPainter::RegisterCommands

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 94 · function

```
void IMeshPainter::RegisterCommands(TSharedRef<FUICommandList> CommandList)
```

AST · строки 94–108

```
96 Объявляет — const FMeshPainterCommands& Commands = FMeshPainterCommands::Get();
98 Вызывает CommandList->MapAction(Commands.IncreaseBrushRadius, FExecuteAction::CreateRaw(this, &IMeshPainter::ChangeBrushRadius, 1.0f), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled)
99 Вызывает CommandList->MapAction(Commands.DecreaseBrushRadius, FExecuteAction::CreateRaw(this, &IMeshPainter::ChangeBrushRadius, -1.0f), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled)
101 Вызывает CommandList->MapAction(Commands.IncreaseBrushStrength, FExecuteAction::CreateRaw(this, &IMeshPainter::ChangeBrushStrength, 1.0f), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled)
102 Вызывает CommandList->MapAction(Commands.DecreaseBrushStrength, FExecuteAction::CreateRaw(this, &IMeshPainter::ChangeBrushStrength, -1.0f), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled)
104 Вызывает CommandList->MapAction(Commands.IncreaseBrushFalloff, FExecuteAction::CreateRaw(this, &IMeshPainter::ChangeBrushFalloff, 1.0f), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled)
105 Вызывает CommandList->MapAction(Commands.DecreaseBrushFalloff, FExecuteAction::CreateRaw(this, &IMeshPainter::ChangeBrushFalloff, -1.0f), FCanExecuteAction(), EUIActionRepeatMode::RepeatEnabled)
107 Записывает в UICommandList значение CommandList
```

<a id="sym-1060713"></a>

## IMeshPainter::UnregisterCommands

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 110 · function

```
void IMeshPainter::UnregisterCommands(TSharedRef<FUICommandList> CommandList)
```

AST · строки 110–119

```
112 Вызывает UICommandList.Reset()
114 Объявляет — const FMeshPainterCommands& Commands = FMeshPainterCommands::Get();
115 Перебор — for (const TSharedPtr<const FUICommandInfo> Action : Commands.Commands)
117   Вызывает CommandList->UnmapAction(Action)
```

<a id="sym-1060714"></a>

## IMeshPainter::Paint

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 121 · function

```
bool IMeshPainter::Paint(FViewport * Viewport,const FVector & InCameraOrigin,const FVector & InRayOrigin,const FVector & InRayDirection)
```

AST · строки 121–130

```
124 Объявляет — const EMeshPaintAction PaintAction = (Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift)) ? EMeshPaintAction::Erase : EMeshPaintAction::Paint;
126 Объявляет — const float PaintStrength = Viewport->IsPenActive() ? Viewport->GetTabletPressure() : 1.f;
128 Объявляет — TPair<FVector, FVector> Ray(InRayOrigin, InRayDirection);
129 Возвращает PaintInternal(InCameraOrigin, MakeArrayView(&Ray, 1), PaintAction, PaintStrength)
```

<a id="sym-1060715"></a>

## IMeshPainter::Paint

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 132 · function

```
bool IMeshPainter::Paint(FViewport * Viewport,const FVector & InCameraOrigin,const TArrayView<TPair<FVector,FVector>> & Rays)
```

AST · строки 132–140

```
135 Объявляет — const EMeshPaintAction PaintAction = (Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift)) ? EMeshPaintAction::Erase : EMeshPaintAction::Paint;
137 Объявляет — const float PaintStrength = Viewport->IsPenActive() ? Viewport->GetTabletPressure() : 1.f;
139 Возвращает PaintInternal(InCameraOrigin, Rays, PaintAction, PaintStrength)
```

<a id="sym-1060716"></a>

## IMeshPainter::InputKey

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 142 · function

```
bool IMeshPainter::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 142–152

```
144 Объявляет — bool bHandled = false;
146 Если (UICommandList.IsValid())
148   Записывает в bHandled значение UICommandList->ProcessCommandBindings(InKey, FSlateApplication::Get().GetModifierKeys(), InEvent == IE_Repeat)
151 Возвращает bHandled
```

<a id="sym-1060717"></a>

## IMeshPainter::FinishPainting

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 154 · function

```
void IMeshPainter::FinishPainting()
```

AST · строки 154–164

```
156 Если (bArePainting)
158   Записывает в bArePainting значение false
159   Если (PaintTransaction)
161     Вызывает EndTransaction()
```

<a id="sym-1060718"></a>

## IMeshPainter::RenderInteractorWidget

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 166 · function

```
void IMeshPainter::RenderInteractorWidget(const FVector & InCameraOrigin,const FVector & InRayOrigin,const FVector & InRayDirection,FPrimitiveDrawInterface * PDI,EMeshPaintAction PaintAction,bool bRenderVertices,ESceneDepthPriorityGroup DepthGroup)
```

AST · строки 166–256

```
168 Объявляет — const UPaintBrushSettings* BrushSettings = GetBrushSettings();
169 Объявляет — const float BrushRadius = BrushSettings->GetBrushRadius();
171 Объявляет — const FHitResult& HitResult = GetHitResult(InRayOrigin, InRayDirection);
173 Объявляет — const float DrawThickness = WidgetLineThickness;
174 Объявляет — const float DrawIntensity = 1.0f;
176 Если (HitResult.Component != nullptr)
179   Объявляет — const float BrushFalloffAmount = BrushSettings->BrushFalloffAmount;
182   Объявляет — const float VisualBiasDistance = 0.15f;
183   Объявляет — const float NormalLineSize(BrushRadius * 0.35f);
184   Объявляет — const FLinearColor NormalLineColor(0.3f, 1.0f, 0.3f);
185   Объявляет — const FLinearColor BrushCueColor = (bArePainting ? FLinearColor(1.0f, 1.0f, 0.3f) : FLinearColor(0.3f, 1.0f, 0.3f));
186   Объявляет — const FLinearColor InnerBrushCueColor = (bArePainting ? FLinearColor(0.5f, 0.5f, 0.1f) : FLinearColor(0.1f, 0.5f, 0.1f));
187   Объявляет — const UMeshPaintSettings* const PaintSettings = GetPainterSettings();
188   Объявляет — const float PointDrawSize = PaintSettings ? PaintSettings->VertexPreviewSize : GetDefault<UMeshPaintSettings>()->VertexPreviewSize;
190   Объявляет — FVector BrushXAxis, BrushYAxis;
191   Вызывает HitResult.Normal.FindBestAxisVectors(BrushXAxis, BrushYAxis)
192   Объявляет — const FVector BrushVisualPosition = HitResult.Location + HitResult.Normal * VisualBiasDistance;
195   Если (PDI != NULL)
198     Объявляет — const int32 NumCircleSides = 128;
199     Вызывает DrawCircle(PDI, BrushVisualPosition, BrushXAxis, BrushYAxis, BrushCueColor, BrushRadius, NumCircleSides, DepthGroup, DrawThickness)
202     Объявляет — const float InnerBrushRadius = (BrushRadius * BrushFalloffAmount);
203     Вызывает DrawCircle(PDI, BrushVisualPosition, BrushXAxis, BrushYAxis, InnerBrushCueColor, InnerBrushRadius, NumCircleSides, DepthGroup, DrawThickness)
206     Если (bArePainting)
208       Объявляет — const float EffectDuration = 0.2f;
210       Объявляет — const double CurTime = FPlatformTime::Seconds();
211       Если (TimeSinceStartedPainting <= EffectDuration)
214         Объявляет — float EffectAlpha = TimeSinceStartedPainting / EffectDuration;
215         Если (PaintAction == EMeshPaintAction::Erase)
217           Записывает в EffectAlpha значение 1.0f - EffectAlpha
220         Объявляет — const FLinearColor EffectColor(0.1f + EffectAlpha * 0.4f, 0.1f + EffectAlpha * 0.4f, 0.1f + EffectAlpha * 0.4f);
221         Объявляет — const float EffectRadius = BrushRadius * EffectAlpha * EffectAlpha;
222         Вызывает DrawCircle(PDI, BrushVisualPosition, BrushXAxis, BrushYAxis, EffectColor, EffectRadius, NumCircleSides, DepthGroup)
227     Объявляет — const FVector NormalLineEnd(BrushVisualPosition + HitResult.Normal * NormalLineSize);
228     Вызывает PDI->DrawLine(BrushVisualPosition, NormalLineEnd, NormalLineColor, DepthGroup, DrawThickness)
230     Объявляет — TSharedPtr<IMeshPaintGeometryAdapter> MeshAdapter = GetMeshAdapterForComponent(Cast<UMeshComponent>(HitResult.Component.Get()));
232     Если (MeshAdapter->IsValid() && bRenderVertices && MeshAdapter->SupportsVertexPaint())
234       Объявляет — const FMatrix ComponentToWorldMatrix = MeshAdapter->GetComponentToWorldMatrix();
235       Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(InCameraOrigin));
236       Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
239       Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushRadius, 0.0f, 0.0f)).Size();
240       Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
242       Объявляет — const TArray<FVector>& InRangeVertices = MeshAdapter->SphereIntersectVertices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, GetBrushSettings()->bOnlyFrontFacingTriangles);
244       Перебор — for (const FVector& Vertex : InRangeVertices)
246         Объявляет — const FVector WorldPositionVertex = ComponentToWorldMatrix.TransformPosition(Vertex);
247         Если (( HitResult.Location - WorldPositionVertex).Size() <= BrushRadius)
249           Объявляет — const FVector VertexVisualPosition = WorldPositionVertex + HitResult.Normal * VisualBiasDistance;
250           Вызывает PDI->DrawPoint(VertexVisualPosition, HoverVertexPointColor, PointDrawSize, DepthGroup)
```

<a id="sym-1060719"></a>

## IMeshPainter::BeginTransaction

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 258 · function

```
void IMeshPainter::BeginTransaction(const FText Description)
```

AST · строки 258–267

```
262 Вызывает checkf(PaintTransaction == NULL, TEXT("Cannot create Transaction while another one is still active"))
263 Если (PaintTransaction == NULL)
265   Записывает в PaintTransaction значение new FScopedTransaction(Description)
```

<a id="sym-1060720"></a>

## IMeshPainter::EndTransaction

Source/Editor/MeshPaint/Private/IMeshPainter.cpp, строка 269 · function

```
void IMeshPainter::EndTransaction()
```

AST · строки 269–274

```
271 Вызывает checkf(PaintTransaction != NULL, TEXT("Cannot end Transaction since there isn't one Active"))
272 Операция — delete PaintTransaction
273 Записывает в PaintTransaction значение NULL
```

<a id="sym-1060721"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 32 · function

```
void FVertexColorImportOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 32–134

```
34 Объявляет — UVertexColorImportOptions* Options = GetMutableDefault<UVertexColorImportOptions>();
36 Объявляет — const FName CategoryName = "Options";
37 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryName);
40 Объявляет — TSharedRef<IPropertyHandle> UVProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, UVIndex));
41 Объявляет — TSharedRef<IPropertyHandle> LODProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, LODIndex));
42 Объявляет — TSharedRef<IPropertyHandle> InstanceImportProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, bImportToInstance));
45 Вызывает DetailBuilder.HideProperty(UVProperty)
46 Вызывает DetailBuilder.HideProperty(LODProperty)
47 Вызывает DetailBuilder.HideProperty(InstanceImportProperty)
50 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("LODPropertyLabel", "LOD Index")) .NameContent() [ LODProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .Value_Lambda([=]() -> int32 { return Options->LODIndex; }) .MaxValue_Lambda([=]() -> int32 { return Options->NumLODs - 1; }) .MinSliderValue(0) .MaxSliderValue_Lambda([=]() -> int32 { return Options->NumLODs - 1; }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([=](int32 Value) { Options->LODIndex = Value; Options->UVIndex = FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value)); })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([=](int32 Value, ETextCommit::Type CommitType) { Options->LODIndex = Value; // Ensure that UV index is always valid for the given LOD Options->UVIndex = FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value)); })) ]
78 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("UVPropertyLabel", "UV Index")) .NameContent() [ UVProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .Value_Lambda([=]() -> int32 { return Options->UVIndex; }) .MinSliderValue(0) .MaxSliderValue_Lambda([=]() -> int32 { return Options->LODToMaxUVMap.FindChecked(Options->LODIndex); }) .MaxValue_Lambda([=]() -> int32 { return Options->LODToMaxUVMap.FindChecked(Options->LODIndex); }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([=](int32 Value) { Options->UVIndex = Value; })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([=](int32 Value, ETextCommit::Type CommitType) { Options->UVIndex = Value; })) ]
97 Объявляет — TSharedRef<IPropertyHandle> RedChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, bRed));
98 Объявляет — TSharedRef<IPropertyHandle> GreenChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, bGreen));
99 Объявляет — TSharedRef<IPropertyHandle> BlueChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, bBlue));
100 Объявляет — TSharedRef<IPropertyHandle> AlphaChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexColorImportOptions, bAlpha));
101 Объявляет — TArray<TSharedRef<IPropertyHandle>> Channels = { RedChannel, GreenChannel, BlueChannel, AlphaChannel };
102 Объявляет — TSharedPtr<SHorizontalBox> ChannelsWidget;
104 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("ChannelLabel", "Channels")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT( "ChannelsLabel", "Channels")) .ToolTipText(LOCTEXT( "ChannelsToolTip", "Colors Channels which should be Imported.")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SAssignNew(ChannelsWidget, SHorizontalBox) ]
118 Перебор — for (TSharedRef<IPropertyHandle> Channel : Channels)
120   Вызывает DetailBuilder.HideProperty(Channel)
121   Операция — ChannelsWidget->AddSlot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ CreateColorChannelWidget(Channel) ]
130 Если (Options->bCanImportToInstance)
132   Вызывает CategoryBuilder.AddProperty(InstanceImportProperty, EPropertyLocation::Common)
```

<a id="sym-1060722"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0102

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 60 · function

```
int32 FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0102()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [=]
60 Возвращает Options->LODIndex
```

<a id="sym-1060723"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0202

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 61 · function

```
int32 FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0202()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [=]
61 Возвращает Options->NumLODs - 1
```

<a id="sym-1060724"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0302

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 63 · function

```
int32 FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0302()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [=]
63 Возвращает Options->NumLODs - 1
```

<a id="sym-1060725"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0402

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 65 · function

```
FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0402(int32 Value)
```

Лямбда AST · строки 65–68

```
64 Захват лямбды — [=]
66 Записывает в Options->LODIndex значение Value
67 Записывает в Options->UVIndex значение FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value))
```

<a id="sym-1060726"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0502

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 70 · function

```
FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0502(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 70–74

```
69 Захват лямбды — [=]
71 Записывает в Options->LODIndex значение Value
73 Записывает в Options->UVIndex значение FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value))
```

<a id="sym-1060727"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0602

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 88 · function

```
int32 FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0602()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [=]
88 Возвращает Options->UVIndex
```

<a id="sym-1060728"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0702

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 90 · function

```
int32 FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0702()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [=]
90 Возвращает Options->LODToMaxUVMap.FindChecked(Options->LODIndex)
```

<a id="sym-1060729"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0802

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 91 · function

```
int32 FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0802()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [=]
91 Возвращает Options->LODToMaxUVMap.FindChecked(Options->LODIndex)
```

<a id="sym-1060730"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0902

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 92 · function

```
FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0902(int32 Value)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [=]
92 Записывает в Options->UVIndex значение Value
```

<a id="sym-1060731"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0a02

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 93 · function

```
FVertexColorImportOptionsCustomization::CustomizeDetails::__anon3e34328b0a02(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [=]
93 Записывает в Options->UVIndex значение Value
```

<a id="sym-1060732"></a>

## FVertexColorImportOptionsCustomization::CreateColorChannelWidget

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.cpp, строка 136 · function

```
TSharedRef<SHorizontalBox> FVertexColorImportOptionsCustomization::CreateColorChannelWidget(TSharedRef<IPropertyHandle> ChannelProperty)
```

AST · строки 136–152

```
138 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ChannelProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ ChannelProperty->CreatePropertyNameWidget() ]
```

<a id="sym-1060733"></a>

## FVertexColorImportOptionsCustomization::MakeInstance

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.h, строка 15 · function

```
TSharedRef<IDetailCustomization> FVertexColorImportOptionsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVertexColorImportOptionsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FVertexColorImportOptionsCustomization)
```

<a id="sym-1060734"></a>

## FVertexColorImportOptionsCustomization::CustomizeDetails

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.h, строка 21 · prototype

```
void FVertexColorImportOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060721)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1060735"></a>

## FVertexColorImportOptionsCustomization::CreateColorChannelWidget

Source/Editor/MeshPaint/Private/ImportVertexColorOptionsCustomization.h, строка 23 · prototype

```
TSharedRef<SHorizontalBox> FVertexColorImportOptionsCustomization::CreateColorChannelWidget(TSharedRef<class IPropertyHandle> ChannelProperty)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060732)

<a id="sym-1060736"></a>

## FMeshPaintAdapterFactory::CreateAdapterForMesh

Source/Editor/MeshPaint/Private/MeshPaintAdapterFactory.cpp, строка 8 · function

```
TSharedPtr<class IMeshPaintGeometryAdapter> FMeshPaintAdapterFactory::CreateAdapterForMesh(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex)
```

AST · строки 8–23

```
10 Объявляет — TSharedPtr<IMeshPaintGeometryAdapter> Result;
12 Перебор — for (const auto& Factory : FactoryList)
14   Записывает в Result значение Factory->Construct(InComponent, InPaintingMeshLODIndex)
16   Если (Result.IsValid())
18     Выходит из ближайшего цикла или switch — break;
22 Возвращает Result
```

<a id="sym-1060737"></a>

## FMeshPaintAdapterFactory::InitializeAdapterGlobals

Source/Editor/MeshPaint/Private/MeshPaintAdapterFactory.cpp, строка 25 · function

```
void FMeshPaintAdapterFactory::InitializeAdapterGlobals()
```

AST · строки 25–31

```
27 Перебор — for (const auto& Factory : FactoryList)
29   Вызывает Factory->InitializeAdapterGlobals()
```

<a id="sym-1060738"></a>

## FMeshPaintAdapterFactory::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Private/MeshPaintAdapterFactory.cpp, строка 33 · function

```
void FMeshPaintAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 33–39

```
35 Перебор — for (const auto& Factory : FactoryList)
37   Вызывает Factory->AddReferencedObjectsGlobals(Collector)
```

<a id="sym-1060739"></a>

## FMeshPaintAdapterFactory::CleanupGlobals

Source/Editor/MeshPaint/Private/MeshPaintAdapterFactory.cpp, строка 41 · function

```
void FMeshPaintAdapterFactory::CleanupGlobals()
```

AST · строки 41–47

```
43 Перебор — for (const auto& Factory : FactoryList)
45   Вызывает Factory->CleanupGlobals()
```

<a id="sym-1060740"></a>

## PropagateVertexPaintToAsset

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 51 · prototype

```
void PropagateVertexPaintToAsset(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1060741"></a>

## MeshPaintHelpers::RemoveInstanceVertexColors

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 53 · function

```
void MeshPaintHelpers::RemoveInstanceVertexColors(UObject * Obj)
```

AST · строки 53–69

```
56 Объявляет — AActor* Actor = Cast<AActor>(Obj);
57 Если (Actor != nullptr)
59   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
60   Вызывает Actor->GetComponents(StaticMeshComponents)
61   Перебор — for (const auto& StaticMeshComponent : StaticMeshComponents)
63     Если (StaticMeshComponent != nullptr)
65       Вызывает MeshPaintHelpers::RemoveComponentInstanceVertexColors(StaticMeshComponent)
```

<a id="sym-1060742"></a>

## MeshPaintHelpers::RemoveComponentInstanceVertexColors

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 71 · function

```
void MeshPaintHelpers::RemoveComponentInstanceVertexColors(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 71–93

```
73 Если (StaticMeshComponent != nullptr && StaticMeshComponent->GetStaticMesh() != nullptr)
76   Вызывает StaticMeshComponent->Modify()
81   Если (StaticMeshComponent->IsRenderStateCreated())
84     Объявляет — FComponentReregisterContext ComponentReregisterContext(StaticMeshComponent);
86     Вызывает StaticMeshComponent->RemoveInstanceVertexColors()
88   Иначе
90     Вызывает StaticMeshComponent->RemoveInstanceVertexColors()
```

<a id="sym-1060743"></a>

## MeshPaintHelpers::PropagateColorsToRawMesh

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 96 · function

```
bool MeshPaintHelpers::PropagateColorsToRawMesh(UStaticMesh * StaticMesh,int32 LODIndex,FStaticMeshComponentLODInfo & ComponentLODInfo)
```

AST · строки 96–186

```
98 Вызывает check(ComponentLODInfo.OverrideVertexColors)
99 Вызывает check(StaticMesh->IsSourceModelValid(LODIndex))
100 Вызывает check(StaticMesh->GetRenderData())
101 Вызывает check(StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
103 Объявляет — bool bPropagatedColors = false;
104 Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
105 Объявляет — FStaticMeshRenderData& RenderData = *StaticMesh->GetRenderData();
106 Объявляет — FStaticMeshLODResources& RenderModel = RenderData.LODResources[LODIndex];
107 Объявляет — FColorVertexBuffer& ColorVertexBuffer = *ComponentLODInfo.OverrideVertexColors;
108 Если (RenderModel.WedgeMap.Num() > 0 && ColorVertexBuffer.GetNumVertices() == RenderModel.GetNumVertices())
111   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
113   Если (MeshDescription == nullptr)
116     Возвращает false
119   Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
120   Объявляет — int32 NumWedges = MeshDescription->VertexInstances().Num();
121   Если (RenderModel.WedgeMap.Num() == NumWedges)
123     Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = Attributes.GetVertexInstanceColors();
124     Объявляет — int32 VertexInstanceIndex = 0;
125     Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
127       Объявляет — FLinearColor WedgeColor = FLinearColor::White;
128       Объявляет — int32 Index = RenderModel.WedgeMap[VertexInstanceIndex];
129       Если (Index != INDEX_NONE)
131         Записывает в WedgeColor значение FLinearColor(ColorVertexBuffer.VertexColor(Index))
133       Записывает в Colors[VertexInstanceID] значение WedgeColor
134       Операция — VertexInstanceIndex++
136     Вызывает StaticMesh->CommitMeshDescription(LODIndex)
137     Записывает в bPropagatedColors значение true
140 Иначе
142   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
144   Если (MeshDescription == nullptr || ComponentLODInfo.OverrideVertexColors == nullptr)
146     Возвращает false
149   Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
152   Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
153   Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = Attributes.GetVertexInstanceColors();
154   Объявляет — TArray<FColor> NewVertexColors;
155   Объявляет — FPositionVertexBuffer TempPositionVertexBuffer;
156   Объявляет — int32 NumVertex = MeshDescription->Vertices().Num();
157   Объявляет — TArray<FVector3f> VertexPositionsDup;
158   Вызывает VertexPositionsDup.AddZeroed(NumVertex)
159   Объявляет — int32 VertexIndex = 0;
160   Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
162     Записывает в VertexPositionsDup[VertexIndex++] значение VertexPositions[VertexID]
164   Вызывает TempPositionVertexBuffer.Init(VertexPositionsDup)
165   Вызывает RemapPaintedVertexColors( ComponentLODInfo.PaintedVertices, ComponentLODInfo.OverrideVertexColors, RenderModel.VertexBuffers.PositionVertexBuffer, RenderModel.VertexBuffers.StaticMeshVertexBuffer, TempPositionVertexBuffer, /*OptionalVertexBuffer=*/ nullptr, NewVertexColors )
174   Если (NewVertexColors.Num() == NumVertex)
176     Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
178       Объявляет — const FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(VertexInstanceID);
179       Записывает в Colors[VertexInstanceID] значение FLinearColor(NewVertexColors[VertexID.GetValue()])
181     Вызывает StaticMesh->CommitMeshDescription(LODIndex)
182     Записывает в bPropagatedColors значение true
185 Возвращает bPropagatedColors
```

<a id="sym-1060744"></a>

## MeshPaintHelpers::PaintVertex

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 188 · function

```
bool MeshPaintHelpers::PaintVertex(const FVector & InVertexPosition,const FMeshPaintParameters & InParams,FColor & InOutVertexColor)
```

AST · строки 188–221

```
190 Объявляет — float SquaredDistanceToVertex2D;
191 Объявляет — float VertexDepthToBrush;
192 Если (MeshPaintHelpers::IsPointInfluencedByBrush(InVertexPosition, InParams, SquaredDistanceToVertex2D, VertexDepthToBrush))
195   Объявляет — const float PaintAmount = ComputePaintMultiplier(SquaredDistanceToVertex2D, InParams.BrushStrength, InParams.InnerBrushRadius, InParams.BrushRadialFalloffRange, InParams.BrushDepth, InParams.BrushDepthFalloffRange, VertexDepthToBrush);
197   Объявляет — const FLinearColor OldColor = InOutVertexColor.ReinterpretAsLinear();
198   Объявляет — FLinearColor NewColor = OldColor;
200   Если (InParams.PaintMode == EMeshPaintMode::PaintColors)
202     Вызывает ApplyVertexColorPaint(InParams, OldColor, NewColor, PaintAmount)
205   Иначе
205     Если (InParams.PaintMode == EMeshPaintMode::PaintWeights)
207       Вызывает ApplyVertexWeightPaint(InParams, OldColor, PaintAmount, NewColor)
211   Записывает в InOutVertexColor.R значение FMath::Clamp(FMath::RoundToInt(NewColor.R * 255.0f), 0, 255)
212   Записывает в InOutVertexColor.G значение FMath::Clamp(FMath::RoundToInt(NewColor.G * 255.0f), 0, 255)
213   Записывает в InOutVertexColor.B значение FMath::Clamp(FMath::RoundToInt(NewColor.B * 255.0f), 0, 255)
214   Записывает в InOutVertexColor.A значение FMath::Clamp(FMath::RoundToInt(NewColor.A * 255.0f), 0, 255)
216   Возвращает true
220 Возвращает false
```

<a id="sym-1060745"></a>

## MeshPaintHelpers::ApplyVertexColorPaint

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 223 · function

```
void MeshPaintHelpers::ApplyVertexColorPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,FLinearColor & NewColor,const float PaintAmount)
```

AST · строки 223–245

```
226 Если (InParams.bWriteRed)
228   Записывает в NewColor.R значение (OldColor.R < InParams.BrushColor.R) ? FMath::Min(InParams.BrushColor.R, OldColor.R + PaintAmount) : FMath::Max(InParams.BrushColor.R, OldColor.R - PaintAmount)
231 Если (InParams.bWriteGreen)
233   Записывает в NewColor.G значение (OldColor.G < InParams.BrushColor.G) ? FMath::Min(InParams.BrushColor.G, OldColor.G + PaintAmount) : FMath::Max(InParams.BrushColor.G, OldColor.G - PaintAmount)
236 Если (InParams.bWriteBlue)
238   Записывает в NewColor.B значение (OldColor.B < InParams.BrushColor.B) ? FMath::Min(InParams.BrushColor.B, OldColor.B + PaintAmount) : FMath::Max(InParams.BrushColor.B, OldColor.B - PaintAmount)
241 Если (InParams.bWriteAlpha)
243   Записывает в NewColor.A значение (OldColor.A < InParams.BrushColor.A) ? FMath::Min(InParams.BrushColor.A, OldColor.A + PaintAmount) : FMath::Max(InParams.BrushColor.A, OldColor.A - PaintAmount)
```

<a id="sym-1060746"></a>

## MeshPaintHelpers::ApplyVertexWeightPaint

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 247 · function

```
void MeshPaintHelpers::ApplyVertexWeightPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,const float PaintAmount,FLinearColor & NewColor)
```

AST · строки 247–399

```
250 Вызывает check(InParams.TotalWeightCount > 1)
251 Вызывает check(InParams.TotalWeightCount <= MeshPaintDefs::MaxSupportedWeights)
260 Объявляет — const bool bUsingOneMinusTotal = InParams.TotalWeightCount == 2 || // Two textures: Use a lerp() in pixel shader (single value) InParams.TotalWeightCount == 5;
263 Вызывает check(bUsingOneMinusTotal || InParams.TotalWeightCount <= MeshPaintDefs::MaxSupportedPhysicalWeights)
266 Объявляет — const int32 TotalPhysicalWeights = bUsingOneMinusTotal ? InParams.TotalWeightCount - 1 : InParams.TotalWeightCount;
267 Объявляет — const bool bUseColorAlpha = TotalPhysicalWeights != 2 && // Two physical weights: Use RG instead of AR TotalPhysicalWeights != 3;
272 Вызывает check(InParams.PaintWeightIndex >= 0 && InParams.PaintWeightIndex < MeshPaintDefs::MaxSupportedWeights)
275 Объявляет — float Weights[MeshPaintDefs::MaxSupportedWeights];
277 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
279   Если (CurWeightIndex == TotalPhysicalWeights)
282     Объявляет — float OtherWeightsTotal = 0.0f;
283     Цикл — for (int32 OtherWeightIndex = 0; OtherWeightIndex < CurWeightIndex; ++OtherWeightIndex)
285       Обновляет OtherWeightsTotal операцией += с Weights[OtherWeightIndex]
287     Записывает в Weights[CurWeightIndex] значение 1.0f - OtherWeightsTotal
289   Иначе
291     Выбор ветви — switch (CurWeightIndex)
293       Ветка 0
294         Записывает в Weights[CurWeightIndex] значение bUseColorAlpha ? OldColor.A : OldColor.R
295         Выходит из ближайшего цикла или switch — break;
297       Ветка 1
298         Записывает в Weights[CurWeightIndex] значение bUseColorAlpha ? OldColor.R : OldColor.G
299         Выходит из ближайшего цикла или switch — break;
301       Ветка 2
302         Записывает в Weights[CurWeightIndex] значение bUseColorAlpha ? OldColor.G : OldColor.B
303         Выходит из ближайшего цикла или switch — break;
305       Ветка 3
306         Вызывает check(bUseColorAlpha)
307         Записывает в Weights[CurWeightIndex] значение OldColor.B
308         Выходит из ближайшего цикла или switch — break;
315 Обновляет Weights[InParams.PaintWeightIndex] операцией += с PaintAmount
316 Записывает в Weights[InParams.PaintWeightIndex] значение FMath::Clamp(Weights[InParams.PaintWeightIndex], 0.0f, 1.0f)
320 Объявляет — float OtherWeightsTotal = 0.0f;
321 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
323   Если (CurWeightIndex != InParams.PaintWeightIndex)
325     Обновляет OtherWeightsTotal операцией += с Weights[CurWeightIndex]
328 Объявляет — const float NormalizeTarget = 1.0f - Weights[InParams.PaintWeightIndex];
329 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
331   Если (CurWeightIndex != InParams.PaintWeightIndex)
333     Если (OtherWeightsTotal == 0.0f)
335       Записывает в Weights[CurWeightIndex] значение NormalizeTarget / (InParams.TotalWeightCount - 1)
337     Иначе
339       Записывает в Weights[CurWeightIndex] значение Weights[CurWeightIndex] / OtherWeightsTotal * NormalizeTarget
345 Объявляет — float WeightsTotal = 0.0f;
346 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
348   Обновляет WeightsTotal операцией += с Weights[CurWeightIndex]
350 Вызывает check(FMath::IsNearlyEqual(WeightsTotal, 1.0f, 0.01f))
353 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
356   Если (CurWeightIndex != TotalPhysicalWeights)
358     Выбор ветви — switch (CurWeightIndex)
360       Ветка 0
361         Если (bUseColorAlpha)
363           Записывает в NewColor.A значение Weights[CurWeightIndex]
365         Иначе
367           Записывает в NewColor.R значение Weights[CurWeightIndex]
369         Выходит из ближайшего цикла или switch — break;
371       Ветка 1
372         Если (bUseColorAlpha)
374           Записывает в NewColor.R значение Weights[CurWeightIndex]
376         Иначе
378           Записывает в NewColor.G значение Weights[CurWeightIndex]
380         Выходит из ближайшего цикла или switch — break;
382       Ветка 2
383         Если (bUseColorAlpha)
385           Записывает в NewColor.G значение Weights[CurWeightIndex]
387         Иначе
389           Записывает в NewColor.B значение Weights[CurWeightIndex]
391         Выходит из ближайшего цикла или switch — break;
393       Ветка 3
394         Записывает в NewColor.B значение Weights[CurWeightIndex]
395         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1060747"></a>

## MeshPaintHelpers::GenerateColorForTextureWeight

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 401 · function

```
FLinearColor MeshPaintHelpers::GenerateColorForTextureWeight(const int32 NumWeights,const int32 WeightIndex)
```

AST · строки 401–496

```
403 Объявляет — const bool bUsingOneMinusTotal = NumWeights == 2 || // Two textures: Use a lerp() in pixel shader (single value) NumWeights == 5;
406 Вызывает check(bUsingOneMinusTotal || NumWeights <= MeshPaintDefs::MaxSupportedPhysicalWeights)
409 Объявляет — const int32 TotalPhysicalWeights = bUsingOneMinusTotal ? NumWeights - 1 : NumWeights;
410 Объявляет — const bool bUseColorAlpha = TotalPhysicalWeights != 2 && // Two physical weights: Use RG instead of AR TotalPhysicalWeights != 3;
415 Вызывает check(WeightIndex >= 0 && WeightIndex < MeshPaintDefs::MaxSupportedWeights)
418 Объявляет — float Weights[MeshPaintDefs::MaxSupportedWeights];
420 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < NumWeights; ++CurWeightIndex)
422   Если (CurWeightIndex == TotalPhysicalWeights)
425     Объявляет — float OtherWeightsTotal = 0.0f;
426     Цикл — for (int32 OtherWeightIndex = 0; OtherWeightIndex < CurWeightIndex; ++OtherWeightIndex)
428       Обновляет OtherWeightsTotal операцией += с Weights[OtherWeightIndex]
430     Записывает в Weights[CurWeightIndex] значение 1.0f - OtherWeightsTotal
432   Иначе
434     Если (CurWeightIndex == WeightIndex)
436       Записывает в Weights[CurWeightIndex] значение 1.0f
438     Иначе
440       Записывает в Weights[CurWeightIndex] значение 0.0f
446 Объявляет — FLinearColor NewColor(FLinearColor::Black);
448 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < NumWeights; ++CurWeightIndex)
451   Если (CurWeightIndex != TotalPhysicalWeights)
453     Выбор ветви — switch (CurWeightIndex)
455       Ветка 0
456         Если (bUseColorAlpha)
458           Записывает в NewColor.A значение Weights[CurWeightIndex]
460         Иначе
462           Записывает в NewColor.R значение Weights[CurWeightIndex]
464         Выходит из ближайшего цикла или switch — break;
466       Ветка 1
467         Если (bUseColorAlpha)
469           Записывает в NewColor.R значение Weights[CurWeightIndex]
471         Иначе
473           Записывает в NewColor.G значение Weights[CurWeightIndex]
475         Выходит из ближайшего цикла или switch — break;
477       Ветка 2
478         Если (bUseColorAlpha)
480           Записывает в NewColor.G значение Weights[CurWeightIndex]
482         Иначе
484           Записывает в NewColor.B значение Weights[CurWeightIndex]
486         Выходит из ближайшего цикла или switch — break;
488       Ветка 3
489         Записывает в NewColor.B значение Weights[CurWeightIndex]
490         Выходит из ближайшего цикла или switch — break;
495 Возвращает NewColor
```

<a id="sym-1060748"></a>

## MeshPaintHelpers::ComputePaintMultiplier

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 498 · function

```
float MeshPaintHelpers::ComputePaintMultiplier(float SquaredDistanceToVertex2D,float BrushStrength,float BrushInnerRadius,float BrushRadialFalloff,float BrushInnerDepth,float BrushDepthFallof,float VertexDepthToBrush)
```

AST · строки 498–526

```
500 Объявляет — float PaintAmount = 1.0f;
503 Объявляет — float DistanceToVertex2D = 0.0f;
504 Если (SquaredDistanceToVertex2D > KINDA_SMALL_NUMBER)
506   Записывает в DistanceToVertex2D значение FMath::Sqrt(SquaredDistanceToVertex2D)
510 Если (DistanceToVertex2D > BrushInnerRadius)
512   Объявляет — const float RadialBasedFalloff = (DistanceToVertex2D - BrushInnerRadius) / BrushRadialFalloff;
513   Обновляет PaintAmount операцией *= с 1.0f - RadialBasedFalloff
517 Если (VertexDepthToBrush > BrushInnerDepth)
519   Объявляет — const float DepthBasedFalloff = (VertexDepthToBrush - BrushInnerDepth) / BrushDepthFallof;
520   Обновляет PaintAmount операцией *= с 1.0f - DepthBasedFalloff
523 Обновляет PaintAmount операцией *= с BrushStrength
525 Возвращает PaintAmount
```

<a id="sym-1060749"></a>

## MeshPaintHelpers::IsPointInfluencedByBrush

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 528 · function

```
bool MeshPaintHelpers::IsPointInfluencedByBrush(const FVector & InPosition,const FMeshPaintParameters & InParams,float & OutSquaredDistanceToVertex2D,float & OutVertexDepthToBrush)
```

AST · строки 528–550

```
531 Объявляет — FVector BrushSpaceVertexPosition = InParams.InverseBrushToWorldMatrix.TransformPosition(InPosition);
532 Объявляет — FVector2D BrushSpaceVertexPosition2D(BrushSpaceVertexPosition.X, BrushSpaceVertexPosition.Y);
535 Объявляет — const float SquaredDistanceToVertex2D = BrushSpaceVertexPosition2D.SizeSquared();
536 Если (SquaredDistanceToVertex2D <= InParams.SquaredBrushRadius)
540   Объявляет — const float VertexDepthToBrush = FMath::Abs(BrushSpaceVertexPosition.Z);
541   Если (VertexDepthToBrush <= InParams.BrushDepth)
543     Записывает в OutSquaredDistanceToVertex2D значение SquaredDistanceToVertex2D
544     Записывает в OutVertexDepthToBrush значение VertexDepthToBrush
545     Возвращает true
549 Возвращает false
```

<a id="sym-1060750"></a>

## MeshPaintHelpers::IsPointInfluencedByBrush

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 552 · function

```
bool MeshPaintHelpers::IsPointInfluencedByBrush(const FVector2D & BrushSpacePosition,const float BrushRadius,float & OutInRangeValue)
```

AST · строки 552–562

```
554 Объявляет — const float DistanceToBrush = BrushSpacePosition.SizeSquared();
555 Если (DistanceToBrush <= BrushRadius)
557   Записывает в OutInRangeValue значение DistanceToBrush / BrushRadius
558   Возвращает true
561 Возвращает false
```

<a id="sym-1060751"></a>

## MeshPaintHelpers::RetrieveViewportPaintRays

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 564 · function

```
bool MeshPaintHelpers::RetrieveViewportPaintRays(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI,TArray<FPaintRay> & OutPaintRays)
```

AST · строки 564–599

```
566 Вызывает checkf(View && Viewport && PDI, TEXT("Invalid Viewport data"))
567 Объявляет — FEditorViewportClient* ViewportClient = (FEditorViewportClient*)Viewport->GetClient();
568 Вызывает checkf(ViewportClient != nullptr, TEXT("Unable to retrieve viewport client"))
570 Если (ViewportClient->IsPerspective())
574   Если (Viewport->IsCursorVisible())
576     Если (!PDI->IsHitTesting())
579       Объявляет — FIntPoint MousePosition;
580       Вызывает Viewport->GetMousePos(MousePosition)
583       Если ((MousePosition.X >= 0 && MousePosition.Y >= 0 && MousePosition.X < (int32)Viewport->GetSizeXY().X && MousePosition.Y < (int32)Viewport->GetSizeXY().Y))
586         Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, MousePosition.X, MousePosition.Y);
588         Объявляет — FPaintRay& NewPaintRay = *new(OutPaintRays) FPaintRay();
589         Записывает в NewPaintRay.CameraLocation значение View->ViewMatrices.GetViewOrigin()
590         Записывает в NewPaintRay.RayStart значение MouseViewportRay.GetOrigin()
591         Записывает в NewPaintRay.RayDirection значение MouseViewportRay.GetDirection()
592         Записывает в NewPaintRay.ViewportInteractor значение nullptr
598 Возвращает false
```

<a id="sym-1060752"></a>

## MeshPaintHelpers::GetVertexColorBufferSize

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 601 · function

```
uint32 MeshPaintHelpers::GetVertexColorBufferSize(UMeshComponent * MeshComponent,int32 LODIndex,bool bInstance)
```

AST · строки 601–658

```
603 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
605 Объявляет — uint32 SizeInBytes = 0;
608 Если (bInstance)
610   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
612     Если (StaticMeshComponent->LODData.IsValidIndex(LODIndex))
614       Объявляет — const FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[LODIndex];
615       Если (InstanceMeshLODInfo.OverrideVertexColors)
617         Записывает в SizeInBytes значение InstanceMeshLODInfo.OverrideVertexColors->GetAllocatedSize()
621   Иначе
621     Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent))
623       Если (SkinnedMeshComponent->LODInfo.IsValidIndex(LODIndex))
625         Объявляет — const FSkelMeshComponentLODInfo& LODInfo = SkinnedMeshComponent->LODInfo[LODIndex];
626         Если (LODInfo.OverrideVertexColors)
628           Записывает в SizeInBytes значение LODInfo.OverrideVertexColors->GetAllocatedSize()
634 Иначе
636   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
638     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
639     Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh ptr"))
640     Если (StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
643       Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
644       Записывает в SizeInBytes значение LODModel.VertexBuffers.ColorVertexBuffer.GetAllocatedSize()
647   Иначе
647     Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent))
649       Объявляет — FSkeletalMeshRenderData* RenderData = SkinnedMeshComponent->GetSkeletalMeshRenderData();
650       Если (RenderData && RenderData->LODRenderData.IsValidIndex(LODIndex))
652         Записывает в SizeInBytes значение RenderData->LODRenderData[LODIndex].StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize()
657 Возвращает SizeInBytes
```

<a id="sym-1060753"></a>

## MeshPaintHelpers::GetVerticesForLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 660 · function

```
TArray<FVector> MeshPaintHelpers::GetVerticesForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 660–677

```
662 Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh ptr"))
665 Объявляет — TArray<FVector> Vertices;
666 Если (StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
668   Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
669   Объявляет — const FPositionVertexBuffer* VertexBuffer = &LODModel.VertexBuffers.PositionVertexBuffer;
670   Объявляет — const uint32 NumVertices = VertexBuffer->GetNumVertices();
671   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
673     Вызывает Vertices.Add((FVector)VertexBuffer->VertexPosition(VertexIndex))
676 Возвращает Vertices
```

<a id="sym-1060754"></a>

## MeshPaintHelpers::GetColorDataForLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 679 · function

```
TArray<FColor> MeshPaintHelpers::GetColorDataForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 679–695

```
681 Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh ptr"))
683 Объявляет — TArray<FColor> Colors;
684 Если (StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
686   Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
687   Объявляет — const FColorVertexBuffer& ColorBuffer = LODModel.VertexBuffers.ColorVertexBuffer;
688   Объявляет — const uint32 NumColors = ColorBuffer.GetNumVertices();
689   Цикл — for (uint32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
691     Вызывает Colors.Add(ColorBuffer.VertexColor(ColorIndex))
694 Возвращает Colors
```

<a id="sym-1060755"></a>

## MeshPaintHelpers::GetInstanceColorDataForLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 697 · function

```
TArray<FColor> MeshPaintHelpers::GetInstanceColorDataForLOD(const UStaticMeshComponent * MeshComponent,int32 LODIndex)
```

AST · строки 697–718

```
699 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
700 Объявляет — TArray<FColor> Colors;
703 Если (MeshComponent->LODData.IsValidIndex(LODIndex))
705   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = MeshComponent->LODData[LODIndex];
706   Объявляет — const FColorVertexBuffer* ColorBuffer = ComponentLODInfo.OverrideVertexColors;
707   Если (ColorBuffer)
709     Объявляет — const uint32 NumColors = ColorBuffer->GetNumVertices();
710     Цикл — for (uint32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
712       Вызывает Colors.Add(ColorBuffer->VertexColor(ColorIndex))
717 Возвращает Colors
```

<a id="sym-1060756"></a>

## MeshPaintHelpers::SetInstanceColorDataForLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 720 · function

```
void MeshPaintHelpers::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const TArray<FColor> & Colors)
```

AST · строки 720–752

```
722 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
724 Объявляет — const UStaticMesh* Mesh = MeshComponent->GetStaticMesh();
725 Если (Mesh)
727   Объявляет — const FStaticMeshLODResources& RenderData = Mesh->GetRenderData()->LODResources[LODIndex];
728   Объявляет — FStaticMeshComponentLODInfo& ComponentLodInfo = MeshComponent->LODData[LODIndex];
731   Если (ComponentLodInfo.OverrideVertexColors)
733     Вызывает ComponentLodInfo.ReleaseOverrideVertexColorsAndBlock()
737   Если (LODIndex > 0)
739     Записывает в MeshComponent->bCustomOverrideVertexColorPerLOD значение true
743   Записывает в ComponentLodInfo.OverrideVertexColors значение new FColorVertexBuffer
744   Вызывает ComponentLodInfo.OverrideVertexColors->InitFromColorArray(Colors)
747   Вызывает ComponentLodInfo.PaintedVertices.Empty()
748   Вызывает MeshComponent->CachePaintedDataIfNecessary()
750   Вызывает BeginInitResource(ComponentLodInfo.OverrideVertexColors)
```

<a id="sym-1060757"></a>

## MeshPaintHelpers::SetInstanceColorDataForLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 754 · function

```
void MeshPaintHelpers::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 754–812

```
756 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
758 Объявляет — const UStaticMesh* Mesh = MeshComponent->GetStaticMesh();
759 Если (Mesh)
761   Объявляет — const FStaticMeshLODResources& RenderData = Mesh->GetRenderData()->LODResources[LODIndex];
763   Вызывает MeshComponent->SetLODDataCount(LODIndex + 1, MeshComponent->LODData.Num())
764   Объявляет — FStaticMeshComponentLODInfo& ComponentLodInfo = MeshComponent->LODData[LODIndex];
766   Если (MaskColor == FColor::White)
769     Если (ComponentLodInfo.OverrideVertexColors)
771       Вызывает ComponentLodInfo.ReleaseOverrideVertexColorsAndBlock()
775     Если (LODIndex > 0)
777       Записывает в MeshComponent->bCustomOverrideVertexColorPerLOD значение true
781     Записывает в ComponentLodInfo.OverrideVertexColors значение new FColorVertexBuffer
782     Вызывает ComponentLodInfo.OverrideVertexColors->InitFromSingleColor(FillColor, RenderData.GetNumVertices())
784   Иначе
786     Объявляет — const FStaticMeshLODResources& LODModel = MeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
788     Если (ComponentLodInfo.OverrideVertexColors)
790       Объявляет — const uint32 NumVertices = ComponentLodInfo.OverrideVertexColors->GetNumVertices();
791       Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
793         Вызывает ApplyFillWithMask(ComponentLodInfo.OverrideVertexColors->VertexColor(VertexIndex), MaskColor, FillColor)
796     Иначе
799       Записывает в ComponentLodInfo.OverrideVertexColors значение new FColorVertexBuffer
800       Объявляет — FColor NewFillColor(EForceInit::ForceInitToZero);
801       Вызывает ApplyFillWithMask(NewFillColor, MaskColor, FillColor)
802       Вызывает ComponentLodInfo.OverrideVertexColors->InitFromSingleColor(NewFillColor, RenderData.GetNumVertices())
807   Вызывает ComponentLodInfo.PaintedVertices.Empty()
808   Вызывает MeshComponent->CachePaintedDataIfNecessary()
810   Вызывает BeginInitResource(ComponentLodInfo.OverrideVertexColors)
```

<a id="sym-1060758"></a>

## MeshPaintHelpers::FillStaticMeshVertexColors

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 814 · function

```
void MeshPaintHelpers::FillStaticMeshVertexColors(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 814–835

```
816 Объявляет — UStaticMesh* Mesh = MeshComponent->GetStaticMesh();
817 Если (Mesh)
819   Объявляет — const int32 NumLODs = Mesh->GetNumLODs();
820   Если (LODIndex < NumLODs)
822     Если (LODIndex == -1)
824       Цикл — for (LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
826         Вызывает MeshPaintHelpers::SetInstanceColorDataForLOD(MeshComponent, LODIndex, FillColor, MaskColor)
829     Иначе
831       Вызывает MeshPaintHelpers::SetInstanceColorDataForLOD(MeshComponent, LODIndex, FillColor, MaskColor)
```

<a id="sym-1060759"></a>

## MeshPaintHelpers::FillSkeletalMeshVertexColors

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 837 · function

```
void MeshPaintHelpers::FillSkeletalMeshVertexColors(USkeletalMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 837–870

```
839 Объявляет — TUniquePtr< FSkinnedMeshComponentRecreateRenderStateContext > RecreateRenderStateContext;
840 Объявляет — USkeletalMesh* Mesh = MeshComponent->GetSkeletalMeshAsset();
841 Если (Mesh)
844   Вызывает Mesh->SetFlags(RF_Transactional)
845   Вызывает Mesh->Modify()
846   Вызывает Mesh->SetHasVertexColors(true)
847   Вызывает Mesh->SetVertexColorGuid(FGuid::NewGuid())
850   Вызывает Mesh->ReleaseResources()
854   Вызывает Mesh->ReleaseResourcesFence.Wait()
856   Объявляет — const int32 NumLODs = Mesh->GetLODNum();
857   Если (NumLODs > 0)
859     Записывает в RecreateRenderStateContext значение MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(Mesh)
862     Цикл — for (LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
864       Вызывает MeshPaintHelpers::SetColorDataForLOD(Mesh, LODIndex, FillColor, MaskColor)
865       Вызывает PropagateVertexPaintToAsset(Mesh, LODIndex)
867     Вызывает Mesh->InitResources()
```

<a id="sym-1060760"></a>

## MeshPaintHelpers::SetColorDataForLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 872 · function

```
void MeshPaintHelpers::SetColorDataForLOD(USkeletalMesh * SkeletalMesh,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 872–913

```
874 Вызывает checkf(SkeletalMesh != nullptr, TEXT("Invalid Skeletal Mesh Ptr"))
875 Объявляет — FSkeletalMeshRenderData* Resource = SkeletalMesh->GetResourceForRendering();
876 Если (Resource && Resource->LODRenderData.IsValidIndex(LODIndex))
878   Объявляет — FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[LODIndex];
880   Если (MaskColor == FColor::White)
882     Вызывает LODData.StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FillColor, LODData.GetNumVertices())
884   Иначе
887     Объявляет — const uint32 NumVertices = LODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices();
888     Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
890       Вызывает ApplyFillWithMask(LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex), MaskColor, FillColor)
894   Вызывает BeginInitResource(&LODData.StaticVertexBuffers.ColorVertexBuffer)
897 Вызывает checkf(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex), TEXT("Invalid Imported Model index for vertex painting"))
898 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
899 Объявляет — const uint32 NumVertices = LODModel.NumVertices;
900 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
902   Объявляет — int32 SectionIndex = INDEX_NONE;
903   Объявляет — int32 SectionVertexIndex = INDEX_NONE;
904   Вызывает LODModel.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
906   Вызывает ApplyFillWithMask(LODModel.Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color, MaskColor, FillColor)
909 Если (!SkeletalMesh->GetLODInfo(LODIndex)->bHasPerLODVertexColors)
911   Записывает в SkeletalMesh->GetLODInfo(LODIndex)->bHasPerLODVertexColors значение true
```

<a id="sym-1060761"></a>

## MeshPaintHelpers::ApplyFillWithMask

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 915 · function

```
void MeshPaintHelpers::ApplyFillWithMask(FColor & InOutColor,const FColor & MaskColor,const FColor & FillColor)
```

AST · строки 915–921

```
917 Записывает в InOutColor.R значение ((InOutColor.R & (~MaskColor.R)) | (FillColor.R & MaskColor.R))
918 Записывает в InOutColor.G значение ((InOutColor.G & (~MaskColor.G)) | (FillColor.G & MaskColor.G))
919 Записывает в InOutColor.B значение ((InOutColor.B & (~MaskColor.B)) | (FillColor.B & MaskColor.B))
920 Записывает в InOutColor.A значение ((InOutColor.A & (~MaskColor.A)) | (FillColor.A & MaskColor.A))
```

<a id="sym-1060762"></a>

## MeshPaintHelpers::ImportVertexColorsFromTexture

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 923 · function

```
void MeshPaintHelpers::ImportVertexColorsFromTexture(UMeshComponent * MeshComponent)
```

AST · строки 923–1027

```
925 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid mesh component ptr"))
928 Объявляет — FString ChosenFilename("");
929 Объявляет — FString ExtensionStr;
930 Обновляет ExtensionStr операцией += с TEXT("TGA Files|*.tga|")
932 Объявляет — FString PromptTitle("Pick TGA Texture File");
935 Объявляет — TArray<FString> Filenames;
936 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
937 Объявляет — bool bOpen = false;
938 Если (DesktopPlatform)
940   Записывает в bOpen значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), PromptTitle, TEXT(""), TEXT(""), *ExtensionStr, EFileDialogFlags::None, Filenames )
951 Если (bOpen && Filenames.Num() == 1)
954   Объявляет — const FString FileName = Filenames[0];
955   Объявляет — UTexture2D* ColorTexture = ImportObject<UTexture2D>(GEngine, NAME_None, RF_Public, *FileName, nullptr, nullptr, TEXT("NOMIPMAPS=1 NOCOMPRESSION=1"));
957   Если (ColorTexture && ColorTexture->Source.GetFormat() == TSF_BGRA8)
960     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(FText::FromString(TEXT("Vertex Color Import Options"))) .SizingRule(ESizingRule::Autosized);
964     Объявляет — TSharedPtr<SImportVertexColorOptions> OptionsWindow = SNew(SImportVertexColorOptions).WidgetWindow(Window) .WidgetWindow(Window) .Component(MeshComponent) .FullPath(FText::FromString(ChosenFilename));
969     Вызывает Window->SetContent ( OptionsWindow->AsShared() )
974     Объявляет — TSharedPtr<SWindow> ParentWindow;
975     Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
977       Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
978       Записывает в ParentWindow значение MainFrame.GetParentWindow()
980     Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
982     Если (OptionsWindow->ShouldImport())
985       Объявляет — UVertexColorImportOptions* Options = OptionsWindow->GetOptions();
987       Если (MeshComponent->IsA<UStaticMeshComponent>())
989         Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
990         Если (StaticMeshComponent)
992           Если (Options->bImportToInstance)
995             Вызывает ImportVertexColorsToStaticMeshComponent(StaticMeshComponent, Options, ColorTexture)
997           Иначе
999             Если (StaticMeshComponent->GetStaticMesh())
1001               Вызывает ImportVertexColorsToStaticMesh(StaticMeshComponent->GetStaticMesh(), Options, ColorTexture)
1006       Иначе
1006         Если (MeshComponent->IsA<USkeletalMeshComponent>())
1008           Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent);
1010           Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
1013             Вызывает ImportVertexColorsToSkeletalMesh(SkeletalMeshComponent->GetSkeletalMeshAsset(), Options, ColorTexture)
1018   Иначе
1018     Если (!ColorTexture)
1022     Иначе
1022       Если (ColorTexture && ColorTexture->Source.GetFormat() != TSF_BGRA8)
```

<a id="sym-1060763"></a>

## MeshPaintHelpers::SetViewportColorMode

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1029 · function

```
void MeshPaintHelpers::SetViewportColorMode(EMeshPaintColorViewMode ColorViewMode,FEditorViewportClient * ViewportClient)
```

AST · строки 1029–1098

```
1031 Если (ViewportClient->IsPerspective())
1036   Если (ColorViewMode == EMeshPaintColorViewMode::Normal)
1038     Записывает в ColorViewMode значение EMeshPaintColorViewMode::Normal
1041   Если (ColorViewMode == EMeshPaintColorViewMode::Normal)
1043     Если (ViewportClient->EngineShowFlags.VertexColors)
1047       Вызывает ViewportClient->EngineShowFlags.SetVertexColors(false)
1050       Вызывает ApplyViewMode(ViewportClient->GetViewMode(), ViewportClient->IsPerspective(), ViewportClient->EngineShowFlags)
1051       Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Color)
1054   Иначе
1056     Вызывает ViewportClient->EngineShowFlags.SetMaterials(true)
1057     Вызывает ViewportClient->EngineShowFlags.SetLighting(false)
1058     Вызывает ViewportClient->EngineShowFlags.SetBSPTriangles(true)
1059     Вызывает ViewportClient->EngineShowFlags.SetVertexColors(true)
1060     Вызывает ViewportClient->EngineShowFlags.SetPostProcessing(false)
1061     Вызывает ViewportClient->EngineShowFlags.SetHMDDistortion(false)
1063     Выбор ветви — switch (ColorViewMode)
1065       Ветка EMeshPaintColorViewMode::RGB
1067         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Color)
1069         Выходит из ближайшего цикла или switch — break;
1071       Ветка EMeshPaintColorViewMode::Alpha
1073         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Alpha)
1075         Выходит из ближайшего цикла или switch — break;
1077       Ветка EMeshPaintColorViewMode::Red
1079         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Red)
1081         Выходит из ближайшего цикла или switch — break;
1083       Ветка EMeshPaintColorViewMode::Green
1085         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Green)
1087         Выходит из ближайшего цикла или switch — break;
1089       Ветка EMeshPaintColorViewMode::Blue
1091         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Blue)
1093         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1060764"></a>

## MeshPaintHelpers::SetRealtimeViewport

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1100 · function

```
void MeshPaintHelpers::SetRealtimeViewport(bool bRealtime)
```

AST · строки 1100–1121

```
1102 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1103 Объявляет — TSharedPtr< IAssetViewport > ViewportWindow = LevelEditorModule.GetFirstActiveViewport();
1104 Объявляет — const bool bRememberCurrentState = false;
1105 Если (ViewportWindow.IsValid())
1107   Объявляет — FEditorViewportClient &Viewport = ViewportWindow->GetAssetViewportClient();
1108   Если (Viewport.IsPerspective())
1110     Объявляет — const FText SystemDisplayName = NSLOCTEXT("MeshPaint", "RealtimeOverrideMessage_MeshPaint", "Mesh Paint");
1111     Если (bRealtime)
1113       Вызывает Viewport.AddRealtimeOverride(bRealtime, SystemDisplayName)
1115     Иначе
1117       Вызывает Viewport.RemoveRealtimeOverride(SystemDisplayName)
```

<a id="sym-1060765"></a>

## MeshPaintHelpers::ForceRenderMeshLOD

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1124 · function

```
void MeshPaintHelpers::ForceRenderMeshLOD(UMeshComponent * Component,int32 LODIndex)
```

AST · строки 1124–1134

```
1126 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
1128   Записывает в StaticMeshComponent->ForcedLodModel значение LODIndex + 1
1130 Иначе
1130   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component))
1132     Вызывает SkeletalMeshComponent->SetForcedLOD(LODIndex + 1)
```

<a id="sym-1060766"></a>

## MeshPaintHelpers::ClearMeshTextureOverrides

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1136 · function

```
void MeshPaintHelpers::ClearMeshTextureOverrides(const IMeshPaintGeometryAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

AST · строки 1136–1151

```
1138 Если (InMeshComponent != nullptr)
1140   Объявляет — TArray<UTexture*> UsedTextures;
1141   Вызывает InMeshComponent->GetUsedTextures(/*out*/ UsedTextures, EMaterialQualityLevel::High)
1143   Перебор — for (UTexture* Texture : UsedTextures)
1145     Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
1147       Вызывает GeometryInfo.ApplyOrRemoveTextureOverride(Texture2D, nullptr)
```

<a id="sym-1060767"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1153 · function

```
void MeshPaintHelpers::ApplyVertexColorsToAllLODs(IMeshPaintGeometryAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

AST · строки 1153–1163

```
1155 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InMeshComponent))
1157   Вызывает ApplyVertexColorsToAllLODs(GeometryInfo, StaticMeshComponent)
1159 Иначе
1159   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InMeshComponent))
1161     Вызывает ApplyVertexColorsToAllLODs(GeometryInfo, SkeletalMeshComponent)
```

<a id="sym-1060768"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1165 · function

```
void MeshPaintHelpers::ApplyVertexColorsToAllLODs(IMeshPaintGeometryAdapter & GeometryInfo,UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 1165–1246

```
1168 Если (!StaticMeshComponent || !StaticMeshComponent->GetStaticMesh())
1170   Завершает вызов без значения
1173 Если (StaticMeshComponent->LODData.Num() < 1)
1176   Завершает вызов без значения
1180 Если (StaticMeshComponent->LODData[0].OverrideVertexColors == nullptr && StaticMeshComponent->LODData[0].PaintedVertices.Num() <= 0)
1182   Завершает вызов без значения
1185 Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение false
1187 Объявляет — uint32 NumLODs = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources.Num();
1188 Вызывает StaticMeshComponent->Modify()
1191 Вызывает StaticMeshComponent->SetLODDataCount(NumLODs, StaticMeshComponent->LODData.Num())
1192 Цикл — for (uint32 i = 1; i < NumLODs; ++i)
1194   Объявляет — FStaticMeshComponentLODInfo* CurrInstanceMeshLODInfo = &StaticMeshComponent->LODData[i];
1195   Объявляет — FStaticMeshLODResources& CurrRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[i];
1197   Если (CurrInstanceMeshLODInfo->OverrideVertexColors && CurrInstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() != CurrRenderData.GetNumVertices())
1200     Вызывает CurrInstanceMeshLODInfo->ReleaseOverrideVertexColorsAndBlock()
1203   Если (CurrInstanceMeshLODInfo->OverrideVertexColors)
1205     Вызывает CurrInstanceMeshLODInfo->BeginReleaseOverrideVertexColors()
1207   Иначе
1210     Записывает в CurrInstanceMeshLODInfo->OverrideVertexColors значение new FColorVertexBuffer
1214 Вызывает FlushRenderingCommands()
1216 Объявляет — const FStaticMeshComponentLODInfo& SourceCompLODInfo = StaticMeshComponent->LODData[0];
1217 Объявляет — const FStaticMeshLODResources& SourceRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[0];
1218 Цикл — for (uint32 i = 1; i < NumLODs; ++i)
1220   Объявляет — FStaticMeshComponentLODInfo& CurCompLODInfo = StaticMeshComponent->LODData[i];
1221   Объявляет — FStaticMeshLODResources& CurRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[i];
1223   Вызывает check(CurCompLODInfo.OverrideVertexColors)
1224   Вызывает check(SourceCompLODInfo.OverrideVertexColors)
1226   Объявляет — TArray<FColor> NewOverrideColors;
1228   Вызывает RemapPaintedVertexColors( SourceCompLODInfo.PaintedVertices, SourceCompLODInfo.OverrideVertexColors, SourceRenderData.VertexBuffers.PositionVertexBuffer, SourceRenderData.VertexBuffers.StaticMeshVertexBuffer, CurRenderData.VertexBuffers.PositionVertexBuffer, &CurRenderData.VertexBuffers.StaticMeshVertexBuffer, NewOverrideColors )
1238   Если (NewOverrideColors.Num())
1240     Вызывает CurCompLODInfo.OverrideVertexColors->InitFromColorArray(NewOverrideColors)
1244   Вызывает BeginInitResource(CurCompLODInfo.OverrideVertexColors)
```

<a id="sym-1060769"></a>

## MeshPaintHelpers::TryGetNumberOfLODs

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1248 · function

```
bool MeshPaintHelpers::TryGetNumberOfLODs(const UMeshComponent * MeshComponent,int32 & OutNumLODs)
```

AST · строки 1248–1270

```
1250 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
1252   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1253   Если (StaticMesh != nullptr)
1255     Записывает в OutNumLODs значение StaticMesh->GetNumLODs()
1256     Возвращает true
1259 Иначе
1259   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
1261     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1262     Если (SkeletalMesh != nullptr)
1264       Записывает в OutNumLODs значение SkeletalMesh->GetLODNum()
1265       Возвращает true
1269 Возвращает false
```

<a id="sym-1060770"></a>

## MeshPaintHelpers::GetNumberOfLODs

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1272 · function

```
int32 MeshPaintHelpers::GetNumberOfLODs(const UMeshComponent * MeshComponent)
```

AST · строки 1272–1277

```
1274 Объявляет — int32 NumLODs = 1;
1275 Вызывает TryGetNumberOfLODs(MeshComponent, NumLODs)
1276 Возвращает NumLODs
```

<a id="sym-1060771"></a>

## MeshPaintHelpers::GetNumberOfUVs

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1279 · function

```
int32 MeshPaintHelpers::GetNumberOfUVs(const UMeshComponent * MeshComponent,int32 LODIndex)
```

AST · строки 1279–1301

```
1281 Объявляет — int32 NumUVs = 0;
1283 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
1285   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1286   Если (StaticMesh != nullptr && StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
1288     Записывает в NumUVs значение StaticMesh->GetRenderData()->LODResources[LODIndex].GetNumTexCoords()
1291 Иначе
1291   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
1293     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1294     Если (SkeletalMesh != nullptr && SkeletalMesh->GetResourceForRendering() && SkeletalMesh->GetResourceForRendering()->LODRenderData.IsValidIndex(LODIndex))
1296       Записывает в NumUVs значение SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex].GetNumTexCoords()
1300 Возвращает NumUVs
```

<a id="sym-1060772"></a>

## MeshPaintHelpers::DoesMeshComponentContainPerLODColors

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1303 · function

```
bool MeshPaintHelpers::DoesMeshComponentContainPerLODColors(const UMeshComponent * MeshComponent)
```

AST · строки 1303–1348

```
1305 Объявляет — bool bPerLODColors = false;
1307 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
1309   Записывает в bPerLODColors значение StaticMeshComponent->bCustomOverrideVertexColorPerLOD
1311   Объявляет — bool bInstancedLODColors = false;
1312   Если (bPerLODColors)
1315     Объявляет — const int32 NumLODs = StaticMeshComponent->LODData.Num();
1317     Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; ++LODIndex)
1319       Если (StaticMeshComponent->LODData[LODIndex].PaintedVertices.Num() > 0)
1321         Записывает в bInstancedLODColors значение true
1322         Выходит из ближайшего цикла или switch — break;
1327   Записывает в bPerLODColors значение bPerLODColors && bInstancedLODColors
1329 Иначе
1329   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
1331     Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1332     Если (SkeletalMesh)
1335       Цикл — for (int32 LODIndex = 1, NumLODs = SkeletalMesh->GetLODNum(); LODIndex < NumLODs; ++LODIndex)
1337         Объявляет — const FSkeletalMeshLODInfo* Info = SkeletalMesh->GetLODInfo(LODIndex);
1338         Если (Info->bHasPerLODVertexColors)
1340           Записывает в bPerLODColors значение true
1341           Выходит из ближайшего цикла или switch — break;
1347 Возвращает bPerLODColors
```

<a id="sym-1060773"></a>

## MeshPaintHelpers::GetInstanceColorDataInfo

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1350 · function

```
void MeshPaintHelpers::GetInstanceColorDataInfo(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,int32 & OutTotalInstanceVertexColorBytes)
```

AST · строки 1350–1365

```
1352 Вызывает checkf(StaticMeshComponent, TEXT("Invalid StaticMeshComponent"))
1353 Записывает в OutTotalInstanceVertexColorBytes значение 0
1355 Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1356 Если (StaticMesh != nullptr && StaticMesh->GetNumLODs() > (int32)LODIndex && StaticMeshComponent->LODData.IsValidIndex(LODIndex))
1359   Объявляет — const FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[LODIndex];
1360   Если (InstanceMeshLODInfo.OverrideVertexColors)
1362     Обновляет OutTotalInstanceVertexColorBytes операцией += с InstanceMeshLODInfo.OverrideVertexColors->GetAllocatedSize()
```

<a id="sym-1060774"></a>

## MeshPaintHelpers::ImportVertexColorsToStaticMesh

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1367 · function

```
void MeshPaintHelpers::ImportVertexColorsToStaticMesh(UStaticMesh * StaticMesh,const UVertexColorImportOptions * Options,UTexture2D * Texture)
```

AST · строки 1367–1411

```
1369 Вызывает checkf(StaticMesh && Options && Texture, TEXT("Invalid ptr"))
1373 Объявляет — TArray64<uint8> SrcMipData;
1374 Вызывает verify( Texture->Source.GetMipData(SrcMipData, 0) )
1375 Объявляет — const uint8* MipData = SrcMipData.GetData();
1377 Объявляет — TUniquePtr< FStaticMeshComponentRecreateRenderStateContext > RecreateRenderStateContext = MakeUnique<FStaticMeshComponentRecreateRenderStateContext>(StaticMesh);
1378 Объявляет — const int32 ImportLOD = Options->LODIndex;
1379 Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[ImportLOD];
1382 Вызывает StaticMesh->Modify()
1385 Вызывает StaticMesh->ReleaseResources()
1389 Вызывает StaticMesh->ReleaseResourcesFence.Wait()
1391 Если (LODModel.VertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
1394   Вызывает LODModel.VertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, LODModel.GetNumVertices())
1397   Вызывает BeginInitResource(&LODModel.VertexBuffers.ColorVertexBuffer)
1400 Объявляет — const int32 UVIndex = Options->UVIndex;
1401 Объявляет — const FColor ColorMask = Options->CreateColorMask();
1402 Цикл — for (uint32 VertexIndex = 0; VertexIndex < LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices(); ++VertexIndex)
1404   Объявляет — const FVector2D UV = FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex));
1405   Записывает в LODModel.VertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
1410 Вызывает StaticMesh->InitResources()
```

<a id="sym-1060775"></a>

## MeshPaintHelpers::ImportVertexColorsToStaticMeshComponent

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1413 · function

```
void MeshPaintHelpers::ImportVertexColorsToStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent,const UVertexColorImportOptions * Options,UTexture2D * Texture)
```

AST · строки 1413–1482

```
1415 Вызывает checkf(StaticMeshComponent && Options && Texture, TEXT("Invalid ptr"))
1419 Объявляет — TArray64<uint8> SrcMipData;
1420 Вызывает verify( Texture->Source.GetMipData(SrcMipData, 0) )
1421 Объявляет — const uint8* MipData = SrcMipData.GetData();
1423 Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
1424 Объявляет — const UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh();
1425 Если (Mesh)
1427   Записывает в ComponentReregisterContext значение MakeUnique<FComponentReregisterContext>(StaticMeshComponent)
1428   Вызывает StaticMeshComponent->Modify()
1430   Объявляет — const int32 ImportLOD = Options->LODIndex;
1431   Объявляет — const FStaticMeshLODResources& LODModel = Mesh->GetRenderData()->LODResources[ImportLOD];
1433   Если (!StaticMeshComponent->LODData.IsValidIndex(ImportLOD))
1435     Вызывает StaticMeshComponent->SetLODDataCount(ImportLOD + 1, StaticMeshComponent->LODData.Num())
1438   Объявляет — FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[ImportLOD];
1440   Если (InstanceMeshLODInfo.OverrideVertexColors)
1442     Вызывает InstanceMeshLODInfo.ReleaseOverrideVertexColorsAndBlock()
1446   Записывает в InstanceMeshLODInfo.OverrideVertexColors значение new FColorVertexBuffer
1448   Если ((int32)LODModel.VertexBuffers.ColorVertexBuffer.GetNumVertices() == LODModel.GetNumVertices())
1451     Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromColorArray(&LODModel.VertexBuffers.ColorVertexBuffer.VertexColor(0), LODModel.GetNumVertices())
1453   Иначе
1456     Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromSingleColor(FColor::White, LODModel.GetNumVertices())
1459   Если (ImportLOD > 0)
1461     Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение true
1464   Объявляет — const int32 UVIndex = Options->UVIndex;
1465   Объявляет — const FColor ColorMask = Options->CreateColorMask();
1466   Цикл — for (uint32 VertexIndex = 0; VertexIndex < LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices(); ++VertexIndex)
1468     Объявляет — const FVector2D UV = FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex));
1469     Записывает в InstanceMeshLODInfo.OverrideVertexColors->VertexColor(VertexIndex) значение PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
1473   Вызывает InstanceMeshLODInfo.PaintedVertices.Empty()
1474   Вызывает StaticMeshComponent->CachePaintedDataIfNecessary()
1476   Вызывает BeginInitResource(InstanceMeshLODInfo.OverrideVertexColors)
1478 Иначе
```

<a id="sym-1060776"></a>

## MeshPaintHelpers::ImportVertexColorsToSkeletalMesh

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1484 · function

```
void MeshPaintHelpers::ImportVertexColorsToSkeletalMesh(USkeletalMesh * SkeletalMesh,const UVertexColorImportOptions * Options,UTexture2D * Texture)
```

AST · строки 1484–1548

```
1486 Вызывает checkf(SkeletalMesh && Options && Texture, TEXT("Invalid ptr"))
1490 Объявляет — TArray64<uint8> SrcMipData;
1491 Вызывает verify( Texture->Source.GetMipData(SrcMipData, 0) )
1492 Объявляет — const uint8* MipData = SrcMipData.GetData();
1494 Объявляет — TUniquePtr< FSkinnedMeshComponentRecreateRenderStateContext > RecreateRenderStateContext;
1495 Объявляет — FSkeletalMeshRenderData* Resource = SkeletalMesh->GetResourceForRendering();
1496 Объявляет — const int32 ImportLOD = Options->LODIndex;
1497 Объявляет — const int32 UVIndex = Options->UVIndex;
1498 Объявляет — const FColor ColorMask = Options->CreateColorMask();
1499 Если (Resource && Resource->LODRenderData.IsValidIndex(ImportLOD))
1501   Записывает в RecreateRenderStateContext значение MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(SkeletalMesh)
1502   Вызывает SkeletalMesh->Modify()
1503   Вызывает SkeletalMesh->ReleaseResources()
1504   Вызывает SkeletalMesh->ReleaseResourcesFence.Wait()
1506   Объявляет — FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[ImportLOD];
1508   Если (LODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
1510     Вызывает LODData.StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, LODData.GetNumVertices())
1511     Вызывает BeginInitResource(&LODData.StaticVertexBuffers.ColorVertexBuffer)
1514   Цикл — for (uint32 VertexIndex = 0; VertexIndex < LODData.GetNumVertices(); ++VertexIndex)
1516     Объявляет — const FVector2D UV = FVector2D(LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex));
1517     Записывает в LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
1520   Вызывает SkeletalMesh->InitResources()
1524 Вызывает checkf(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(ImportLOD), TEXT("Invalid Imported Model index for vertex painting"))
1525 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[ImportLOD];
1526 Объявляет — const uint32 NumVertices = LODModel.NumVertices;
1527 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
1529   Объявляет — int32 SectionIndex = INDEX_NONE;
1530   Объявляет — int32 SectionVertexIndex = INDEX_NONE;
1531   Вызывает LODModel.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
1533   Объявляет — const FVector2D UV = FVector2D(LODModel.Sections[SectionIndex].SoftVertices[SectionVertexIndex].UVs[UVIndex]);
1534   Записывает в LODModel.Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color значение PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
1538 Если (SkeletalMesh->GetAssetImportData())
1540   Объявляет — UFbxSkeletalMeshImportData* ImportData = Cast<UFbxSkeletalMeshImportData>(SkeletalMesh->GetAssetImportData());
1541   Если (ImportData && ImportData->VertexColorImportOption != EVertexColorImportOption::Ignore)
1543     Вызывает ImportData->SetFlags(RF_Transactional)
1544     Вызывает ImportData->Modify()
1545     Записывает в ImportData->VertexColorImportOption значение EVertexColorImportOption::Ignore
```

<a id="sym-1060777"></a>

## MeshPaintHelpers::PickVertexColorFromTextureData

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1550 · function

```
FColor MeshPaintHelpers::PickVertexColorFromTextureData(const uint8 * MipData,const FVector2D & UVCoordinate,const UTexture2D * Texture,const FColor ColorMask)
```

AST · строки 1550–1570

```
1552 Вызывает checkf(MipData, TEXT("Invalid texture MIP data"))
1553 Объявляет — FColor VertexColor = FColor::Black;
1555 Если ((UVCoordinate.X >= 0.0f) && (UVCoordinate.X < 1.0f) && (UVCoordinate.Y >= 0.0f) && (UVCoordinate.Y < 1.0f))
1557   Объявляет — const int32 X = Texture->GetSizeX()*UVCoordinate.X;
1558   Объявляет — const int32 Y = Texture->GetSizeY()*UVCoordinate.Y;
1560   Объявляет — const int32 Index = ((Y * Texture->GetSizeX()) + X) * 4;
1561   Записывает в VertexColor.B значение MipData[Index + 0]
1562   Записывает в VertexColor.G значение MipData[Index + 1]
1563   Записывает в VertexColor.R значение MipData[Index + 2]
1564   Записывает в VertexColor.A значение MipData[Index + 3]
1566   Обновляет VertexColor.DWColor() операцией &= с ColorMask.DWColor()
1569 Возвращает VertexColor
```

<a id="sym-1060778"></a>

## MeshPaintHelpers::GetPerVertexPaintInfluencedVertices

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1572 · function

```
bool MeshPaintHelpers::GetPerVertexPaintInfluencedVertices(FPerVertexPaintActionArgs & InArgs,TSet<int32> & InfluencedVertices)
```

AST · строки 1572–1590

```
1575 Объявляет — const FMatrix& ComponentToWorldMatrix = InArgs.Adapter->GetComponentToWorldMatrix();
1578 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.CameraPosition));
1579 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.HitResult.Location));
1582 Объявляет — const float BrushRadius = InArgs.BrushSettings->GetBrushRadius();
1583 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushRadius, 0.0f, 0.0f)).Size();
1584 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
1587 Вызывает InArgs.Adapter->GetInfluencedVertexIndices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, InArgs.BrushSettings->bOnlyFrontFacingTriangles, InfluencedVertices)
1589 Возвращает (InfluencedVertices.Num() > 0)
```

<a id="sym-1060779"></a>

## MeshPaintHelpers::ApplyPerVertexPaintAction

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1592 · function

```
bool MeshPaintHelpers::ApplyPerVertexPaintAction(FPerVertexPaintActionArgs & InArgs,FPerVertexPaintAction Action)
```

AST · строки 1592–1610

```
1595 Объявляет — TSet<int32> InfluencedVertices;
1596 Вызывает GetPerVertexPaintInfluencedVertices(InArgs, InfluencedVertices)
1598 Если (InfluencedVertices.Num())
1600   Вызывает InArgs.Adapter->PreEdit()
1601   Перебор — for (const int32 VertexIndex : InfluencedVertices)
1604     Вызывает Action.ExecuteIfBound(InArgs, VertexIndex)
1606   Вызывает InArgs.Adapter->PostEdit()
1609 Возвращает (InfluencedVertices.Num() > 0)
```

<a id="sym-1060780"></a>

## MeshPaintHelpers::ApplyPerTrianglePaintAction

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1612 · function

```
bool MeshPaintHelpers::ApplyPerTrianglePaintAction(IMeshPaintGeometryAdapter * Adapter,const FVector & CameraPosition,const FVector & HitPosition,const UPaintBrushSettings * Settings,FPerTrianglePaintAction Action)
```

AST · строки 1612–1648

```
1615 Объявляет — const FMatrix& ComponentToWorldMatrix = Adapter->GetComponentToWorldMatrix();
1618 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(CameraPosition));
1619 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitPosition));
1622 Объявляет — const float BrushRadius = Settings->GetBrushRadius();
1623 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushRadius, 0.0f, 0.0f)).Size();
1624 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
1627 Объявляет — TArray<uint32> InfluencedTriangles = Adapter->SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, Settings->bOnlyFrontFacingTriangles);
1633 Объявляет — int32 TriangleIndices[3];
1635 Объявляет — const TArray<uint32> VertexIndices = Adapter->GetMeshIndices();
1636 Перебор — for (uint32 TriangleIndex : InfluencedTriangles)
1639   Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
1641     Записывает в TriangleIndices[TriVertexNum] значение VertexIndices[TriangleIndex * 3 + TriVertexNum]
1644   Вызывает Action.Execute(Adapter, TriangleIndex, TriangleIndices)
1647 Возвращает (InfluencedTriangles.Num() > 0)
```

<a id="sym-1060781"></a>

## FVertexColorPropogationOctreeSemantics::GetBoundingBox

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1674 · function

```
FBoxCenterAndExtent FVertexColorPropogationOctreeSemantics::GetBoundingBox(const FPaintedMeshVertex & Element)
```

Возвращает результат FBoxCenterAndExtent с аргументами  Element.Position, FVector::ZeroVector . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1674–1677

```
1676 Возвращает FBoxCenterAndExtent( Element.Position, FVector::ZeroVector )
```

<a id="sym-1060782"></a>

## FVertexColorPropogationOctreeSemantics::AreElementsEqual

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1687 · function

```
bool FVertexColorPropogationOctreeSemantics::AreElementsEqual(const FPaintedMeshVertex & A,const FPaintedMeshVertex & B)
```

AST · строки 1687–1690

```
1689 Возвращает ( A.Position == B.Position && A.Normal == B.Normal && A.Color == B.Color )
```

<a id="sym-1060783"></a>

## FVertexColorPropogationOctreeSemantics::SetElementId

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1693 · function

```
void FVertexColorPropogationOctreeSemantics::SetElementId(const FPaintedMeshVertex & Element,FOctreeElementId2 Id)
```

AST · строки 1693–1695

```
1694 Пустое тело функции.
```

<a id="sym-1060784"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1699 · function

```
void MeshPaintHelpers::ApplyVertexColorsToAllLODs(IMeshPaintGeometryAdapter & GeometryInfo,USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 1699–1831

```
1701 Вызывает checkf(SkeletalMeshComponent != nullptr, TEXT("Invalid Skeletal Mesh Component"))
1702 Объявляет — USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1703 Если (Mesh)
1705   Объявляет — FSkeletalMeshRenderData* Resource = Mesh->GetResourceForRendering();
1706   Объявляет — FSkeletalMeshModel* SrcMesh = Mesh->GetImportedModel();
1707   Если (Resource)
1709     Объявляет — const int32 NumLODs = Resource->LODRenderData.Num();
1710     Если (NumLODs > 1)
1712       Объявляет — const FSkeletalMeshLODRenderData& BaseLOD = Resource->LODRenderData[0];
1713       Вызывает GeometryInfo.PreEdit()
1715       Вызывает PropagateVertexPaintToAsset(Mesh, 0)
1717       Объявляет — FBox BaseBounds(ForceInitToZero);
1719       Объявляет — TArray<FPaintedMeshVertex> PaintedVertices;
1720       Вызывает PaintedVertices.Empty(BaseLOD.GetNumVertices())
1722       Объявляет — FPaintedMeshVertex PaintedVertex;
1723       Цикл — for (uint32 VertexIndex = 0; VertexIndex < BaseLOD.GetNumVertices(); ++VertexIndex )
1725         Объявляет — const FVector VertexPos = (FVector)BaseLOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex);
1727         Объявляет — FPackedNormal VertexTangentX, VertexTangentZ;
1728         Записывает в VertexTangentX значение BaseLOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentX(VertexIndex)
1729         Записывает в VertexTangentZ значение BaseLOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertexIndex)
1731         Обновляет BaseBounds операцией += с VertexPos
1732         Записывает в PaintedVertex.Position значение VertexPos
1733         Записывает в PaintedVertex.Normal значение VertexTangentZ
1734         Записывает в PaintedVertex.Color значение BaseLOD.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex)
1735         Вызывает PaintedVertices.Add(PaintedVertex)
1738       Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; ++LODIndex)
1741         Объявляет — FSkeletalMeshLODRenderData& ApplyLOD = Resource->LODRenderData[LODIndex];
1742         Объявляет — FSkeletalMeshLODModel& SrcLOD = SrcMesh->LODModels[LODIndex];
1744         Объявляет — FBox CombinedBounds = BaseBounds;
1745         Записывает в Mesh->GetLODInfo(LODIndex)->bHasPerLODVertexColors значение false
1747         Если (!ApplyLOD.StaticVertexBuffers.ColorVertexBuffer.IsInitialized())
1749           Вызывает ApplyLOD.StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, ApplyLOD.GetNumVertices())
1752         Цикл — for (uint32 VertIndex=0; VertIndex<ApplyLOD.GetNumVertices(); VertIndex++)
1754           Объявляет — const FVector VertexPos = (FVector)ApplyLOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertIndex);
1755           Обновляет CombinedBounds операцией += с VertexPos
1758         Объявляет — TVertexColorPropogationPosOctree VertPosOctree(CombinedBounds.GetCenter(), CombinedBounds.GetExtent().GetMax());
1761         Перебор — for (const FPaintedMeshVertex& Vertex : PaintedVertices)
1763           Вызывает VertPosOctree.AddElement(Vertex)
1768         Объявляет — const float DistanceOverNormalThreshold = KINDA_SMALL_NUMBER;
1769         Вызывает check(SrcLOD.NumVertices == ApplyLOD.GetNumVertices())
1770         Цикл — for (uint32 VertexIndex = 0; VertexIndex < ApplyLOD.GetNumVertices(); ++VertexIndex)
1772           Объявляет — TArray<FPaintedMeshVertex> PointsToConsider;
1773           Объявляет — const FVector CurPosition = (FVector)ApplyLOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex);
1775           Объявляет — FPackedNormal VertexTangentZ;
1776           Записывает в VertexTangentZ значение BaseLOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertexIndex)
1778           Объявляет — FVector CurNormal = VertexTangentZ.ToFVector();
1781           Вызывает VertPosOctree.FindNearbyElements(CurPosition, [&PointsToConsider](const FPaintedMeshVertex& Vertex) { PointsToConsider.Add(Vertex); })
1787           Если (PointsToConsider.Num() > 0)
1789             Объявляет — int32 BestVertexIndex = 0;
1790             Объявляет — FVector BestVertexNormal = PointsToConsider[BestVertexIndex].Normal.ToFVector();
1792             Объявляет — float BestDistanceSquared = (PointsToConsider[BestVertexIndex].Position - CurPosition).SizeSquared();
1793             Объявляет — float BestNormalDot = BestVertexNormal | CurNormal;
1795             Цикл — for (int32 ConsiderationIndex = 1; ConsiderationIndex < PointsToConsider.Num(); ++ConsiderationIndex)
1797               Объявляет — FPaintedMeshVertex& CheckVertex = PointsToConsider[ConsiderationIndex];
1798               Объявляет — FVector VertexNormal = CheckVertex.Normal.ToFVector();
1800               Объявляет — const float DistSqrd = (CheckVertex.Position - CurPosition).SizeSquared();
1801               Объявляет — const float NormalDot = VertexNormal | CurNormal;
1802               Если (DistSqrd < BestDistanceSquared - DistanceOverNormalThreshold)
1804                 Записывает в BestVertexIndex значение ConsiderationIndex
1806                 Записывает в BestDistanceSquared значение DistSqrd
1807                 Записывает в BestNormalDot значение NormalDot
1809               Иначе
1809                 Если (DistSqrd < BestDistanceSquared + DistanceOverNormalThreshold && NormalDot > BestNormalDot)
1811                   Записывает в BestVertexIndex значение ConsiderationIndex
1812                   Записывает в BestDistanceSquared значение DistSqrd
1813                   Записывает в BestNormalDot значение NormalDot
1817             Записывает в ApplyLOD.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение PointsToConsider[BestVertexIndex].Color
1819             Объявляет — int32 SectionIndex = INDEX_NONE;
1820             Объявляет — int32 SectionVertexIndex = INDEX_NONE;
1821             Вызывает SrcLOD.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
1822             Записывает в SrcLOD.Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color значение PointsToConsider[BestVertexIndex].Color
1825         Вызывает PropagateVertexPaintToAsset(Mesh, LODIndex)
1827       Вызывает GeometryInfo.PostEdit()
```

<a id="sym-1060785"></a>

## MeshPaintHelpers::ApplyVertexColorsToAllLODs::__anon9a96510a0402

Source/Editor/MeshPaint/Private/MeshPaintHelpers.cpp, строка 1782 · function

```
MeshPaintHelpers::ApplyVertexColorsToAllLODs::__anon9a96510a0402(const FPaintedMeshVertex& Vertex)
```

Лямбда AST · строки 1782–1784

```
1781 Захват лямбды — [&PointsToConsider]
1783 Вызывает PointsToConsider.Add(Vertex)
```

<a id="sym-1060786"></a>

## FMeshPaintModule::StartupModule

Source/Editor/MeshPaint/Private/MeshPaintModule.cpp, строка 40 · function

```
void FMeshPaintModule::StartupModule()
```

AST · строки 40–62

```
42 Вызывает FMeshPainterCommands::Register()
44 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintGeometryAdapterForSplineMeshesFactory))
45 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintGeometryAdapterForStaticMeshesFactory))
46 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintGeometryAdapterForSkeletalMeshesFactory))
48 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
49 Вызывает PropertyModule.RegisterCustomClassLayout("VertexColorImportOptions", FOnGetDetailCustomizationInstance::CreateStatic(&FVertexColorImportOptionsCustomization::MakeInstance))
51 Объявляет — ISettingsModule* SettingsModule = FModuleManager::LoadModulePtr<ISettingsModule>("Settings");
52 Если (SettingsModule)
54   Вызывает SettingsModule->RegisterSettings( MeshPaintModuleConstants::SettingsContainerName, MeshPaintModuleConstants::SettingsCategoryName, MeshPaintModuleConstants::SettingsSectionName, NSLOCTEXT("MeshPaintModule", "SettingsName", "Mesh Paint"), NSLOCTEXT("MeshPaintModule", "SettingsDesc", "Settings related to mesh painting within the editor."), GetMutableDefault<UMeshPaintSettings>())
```

<a id="sym-1060787"></a>

## FMeshPaintModule::ShutdownModule

Source/Editor/MeshPaint/Private/MeshPaintModule.cpp, строка 64 · function

```
void FMeshPaintModule::ShutdownModule()
```

AST · строки 64–79

```
66 Вызывает FMeshPainterCommands::Unregister()
68 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
69 Вызывает PropertyModule.UnregisterCustomClassLayout("VertexColorImportOptions")
71 Объявляет — ISettingsModule* SettingsModule = FModuleManager::LoadModulePtr<ISettingsModule>("Settings");
72 Если (SettingsModule)
74   Вызывает SettingsModule->UnregisterSettings( MeshPaintModuleConstants::SettingsContainerName, MeshPaintModuleConstants::SettingsCategoryName, MeshPaintModuleConstants::SettingsSectionName)
```

<a id="sym-1060788"></a>

## FMeshPaintModule::RegisterGeometryAdapterFactory

Source/Editor/MeshPaint/Private/MeshPaintModule.cpp, строка 81 · function

```
void FMeshPaintModule::RegisterGeometryAdapterFactory(TSharedRef<IMeshPaintGeometryAdapterFactory> Factory)
```

Передаёт управление FMeshPaintAdapterFactory::FactoryList.Add с аргументами Factory. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FMeshPaintAdapterFactory::FactoryList.Add(Factory)
```

<a id="sym-1060789"></a>

## FMeshPaintModule::UnregisterGeometryAdapterFactory

Source/Editor/MeshPaint/Private/MeshPaintModule.cpp, строка 86 · function

```
void FMeshPaintModule::UnregisterGeometryAdapterFactory(TSharedRef<IMeshPaintGeometryAdapterFactory> Factory)
```

Передаёт управление FMeshPaintAdapterFactory::FactoryList.Remove с аргументами Factory. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает FMeshPaintAdapterFactory::FactoryList.Remove(Factory)
```

<a id="sym-1060790"></a>

## IMPLEMENT_MODULE

Source/Editor/MeshPaint/Private/MeshPaintModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(FMeshPaintModule,MeshPaint)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1060791"></a>

## UPaintBrushSettings::UPaintBrushSettings

Source/Editor/MeshPaint/Private/MeshPaintSettings.cpp, строка 9 · function

```
UPaintBrushSettings::UPaintBrushSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–62

```
10 Инициализирует — : Super(ObjectInitializer), BrushRadius(128.0f), BrushStrength(0.5f), BrushFalloffAmount(0.5f), bEnableFlow(true), bOnlyFrontFacingTriangles(true), ColorViewMode(EMeshPaintColorViewMode::Normal)
18 Объявляет — const FName ClampMin("ClampMin");
19 Объявляет — const FName ClampMax("ClampMax");
22 Объявляет — const FProperty* BrushRadiusProperty = UPaintBrushSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, BrushRadius));
23 Записывает в BrushRadiusMin значение BrushRadiusProperty->GetFloatMetaData(ClampMin)
24 Записывает в BrushRadiusMax значение BrushRadiusProperty->GetFloatMetaData(ClampMax)
26 Вызывает GConfig->GetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushRadius"), BrushRadius, GEditorPerProjectIni)
27 Записывает в BrushRadius значение FMath::Clamp(BrushRadius, BrushRadiusMin, BrushRadiusMax)
31 Объявляет — const FProperty* BrushStrengthProperty = UPaintBrushSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, BrushStrength));
32 Объявляет — float BrushStrengthMin = BrushStrengthProperty->GetFloatMetaData(ClampMin);
33 Объявляет — float BrushStrengthMax = BrushStrengthProperty->GetFloatMetaData(ClampMax);
35 Вызывает GConfig->GetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushStrength"), BrushStrength, GEditorPerProjectIni)
36 Записывает в BrushStrength значение FMath::Clamp(BrushStrength, BrushStrengthMin, BrushStrengthMax)
40 Объявляет — const FProperty* BrushFalloffProperty = UPaintBrushSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, BrushFalloffAmount));
41 Объявляет — float BrushFalloffMin = BrushFalloffProperty->GetFloatMetaData(ClampMin);
42 Объявляет — float BrushFalloffMax = BrushFalloffProperty->GetFloatMetaData(ClampMax);
44 Вызывает GConfig->GetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushFalloff"), BrushFalloffAmount, GEditorPerProjectIni)
45 Записывает в BrushFalloffAmount значение FMath::Clamp(BrushFalloffAmount, BrushFalloffMin, BrushFalloffMax)
48 Вызывает GConfig->GetBool(TEXT("MeshPaintEdit"), TEXT("IgnoreBackFacing"), bOnlyFrontFacingTriangles, GEditorPerProjectIni)
50 Вызывает GConfig->GetBool(TEXT("MeshPaintEdit"), TEXT("EnableBrushFlow"), bEnableFlow, GEditorPerProjectIni)
52 Объявляет — FString ColorViewModeString;
53 Если (GConfig->GetString(TEXT("MeshPaintEdit"), TEXT("ColorViewMode"), ColorViewModeString, GEditorPerProjectIni))
55   Объявляет — const UEnum* ColorViewModeEnum = StaticEnum<EMeshPaintColorViewMode>();
56   Объявляет — int64 Value = ColorViewModeEnum->GetValueByNameString(ColorViewModeString);
57   Если (Value != INDEX_NONE)
59     Записывает в ColorViewMode значение (EMeshPaintColorViewMode) Value
```

<a id="sym-1060792"></a>

## UPaintBrushSettings::~UPaintBrushSettings

Source/Editor/MeshPaint/Private/MeshPaintSettings.cpp, строка 64 · function

```
UPaintBrushSettings::~UPaintBrushSettings()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1060793"></a>

## UPaintBrushSettings::SetBrushRadius

Source/Editor/MeshPaint/Private/MeshPaintSettings.cpp, строка 68 · function

```
void UPaintBrushSettings::SetBrushRadius(float InRadius)
```

AST · строки 68–72

```
70 Записывает в BrushRadius значение (float)FMath::Clamp(InRadius, BrushRadiusMin, BrushRadiusMax)
71 Вызывает GConfig->SetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushRadius"), BrushRadius, GEditorPerProjectIni)
```

<a id="sym-1060794"></a>

## UPaintBrushSettings::SetBrushStrength

Source/Editor/MeshPaint/Private/MeshPaintSettings.cpp, строка 74 · function

```
void UPaintBrushSettings::SetBrushStrength(float InStrength)
```

AST · строки 74–78

```
76 Записывает в BrushStrength значение FMath::Clamp(InStrength, 0.f, 1.f)
77 Вызывает GConfig->SetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushStrength"), BrushStrength, GEditorPerProjectIni)
```

<a id="sym-1060795"></a>

## UPaintBrushSettings::SetBrushFalloff

Source/Editor/MeshPaint/Private/MeshPaintSettings.cpp, строка 80 · function

```
void UPaintBrushSettings::SetBrushFalloff(float InFalloff)
```

AST · строки 80–84

```
82 Записывает в BrushFalloffAmount значение FMath::Clamp(InFalloff, 0.f, 1.f)
83 Вызывает GConfig->SetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushFalloff"), BrushFalloffAmount, GEditorPerProjectIni)
```

<a id="sym-1060796"></a>

## UPaintBrushSettings::PostEditChangeProperty

Source/Editor/MeshPaint/Private/MeshPaintSettings.cpp, строка 86 · function

```
void UPaintBrushSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 86–120

```
88 Если (PropertyChangedEvent.Property == nullptr || PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
90   Завершает вызов без значения
93 Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
94 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, BrushRadius))
96   Вызывает GConfig->SetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushRadius"), BrushRadius, GEditorPerProjectIni)
98 Иначе
98   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, BrushStrength))
100     Вызывает GConfig->SetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushStrength"), BrushStrength, GEditorPerProjectIni)
102   Иначе
102     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, BrushFalloffAmount))
104       Вызывает GConfig->SetFloat(TEXT("MeshPaintEdit"), TEXT("DefaultBrushFalloff"), BrushFalloffAmount, GEditorPerProjectIni)
106     Иначе
106       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, bOnlyFrontFacingTriangles))
108         Вызывает GConfig->SetBool(TEXT("MeshPaintEdit"), TEXT("IgnoreBackFacing"), bOnlyFrontFacingTriangles, GEditorPerProjectIni)
110       Иначе
110         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, bEnableFlow))
112           Вызывает GConfig->SetBool(TEXT("MeshPaintEdit"), TEXT("EnableBrushFlow"), bEnableFlow, GEditorPerProjectIni)
114         Иначе
114           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, ColorViewMode))
116             Объявляет — const UEnum* ColorViewModeEnum = StaticEnum<EMeshPaintColorViewMode>();
117             Объявляет — FString ColorViewModeString = ColorViewModeEnum->GetNameStringByValue((int64) ColorViewMode);
118             Вызывает GConfig->SetString(TEXT("MeshPaintEdit"), TEXT("ColorViewMode"), *ColorViewModeString, GEditorPerProjectIni)
```

<a id="sym-1060797"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshPaintSkeletalMeshAdapter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1060798"></a>

## PropagateVertexPaintToAsset

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 25 · function

```
void PropagateVertexPaintToAsset(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

AST · строки 25–109

```
27 Операция — struct FMatchFaceData { int32 SoftVertexIndexes[3]; }
32 Если (!SkeletalMesh || !SkeletalMesh->HasMeshDescription(LODIndex))
35   Завершает вызов без значения
38 Объявляет — auto GetMatchKey = [](const FVector3f& PositionA, const FVector3f& PositionB, const FVector3f& PositionC)->FSHAHash { FSHA1 SHA; FSHAHash SHAHash; SHA.Update(reinterpret_cast<const uint8*>(&PositionA), sizeof(FVector3f)); SHA.Update(reinterpret_cast<const uint8*>(&PositionB), sizeof(FVector3f)); SHA.Update(reinterpret_cast<const uint8*>(&PositionC), sizeof(FVector3f)); SHA.Final(); SHA.GetHash(&SHAHash.Hash[0]); return SHAHash; };
52 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
53 Объявляет — const TArray<uint32>& SrcIndexBuffer = LODModel.IndexBuffer;
55 Объявляет — TArray<FSoftSkinVertex> SrcVertices;
56 Вызывает LODModel.GetVertices(SrcVertices)
58 Объявляет — FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
60 Объявляет — TMap<FSHAHash, FMatchFaceData> MatchTriangles;
61 Вызывает MatchTriangles.Reserve(MeshDescription->Triangles().Num())
63 Цикл — for (int32 IndexBufferIndex = 0, SrcIndexBufferNum = SrcIndexBuffer.Num(); IndexBufferIndex < SrcIndexBufferNum; IndexBufferIndex += 3)
65   Объявляет — const FVector3f& PositionA = SrcVertices[SrcIndexBuffer[IndexBufferIndex]].Position;
66   Объявляет — const FVector3f& PositionB = SrcVertices[SrcIndexBuffer[IndexBufferIndex + 1]].Position;
67   Объявляет — const FVector3f& PositionC = SrcVertices[SrcIndexBuffer[IndexBufferIndex + 2]].Position;
69   Объявляет — FSHAHash Key = GetMatchKey(PositionA, PositionB, PositionC);
70   Объявляет — FMatchFaceData MatchFaceData;
71   Записывает в MatchFaceData.SoftVertexIndexes[0] значение SrcIndexBuffer[IndexBufferIndex]
72   Записывает в MatchFaceData.SoftVertexIndexes[1] значение SrcIndexBuffer[IndexBufferIndex + 1]
73   Записывает в MatchFaceData.SoftVertexIndexes[2] значение SrcIndexBuffer[IndexBufferIndex + 2]
74   Вызывает MatchTriangles.Add(Key, MatchFaceData)
77 Объявляет — FStaticMeshAttributes MeshAttributes(*MeshDescription);
78 Объявляет — TVertexInstanceAttributesRef<FVector4f> ColorAttribute = MeshAttributes.GetVertexInstanceColors();
80 Объявляет — bool bAllVertexFound = true;
81 Перебор — for (const FTriangleID TriangleID: MeshDescription->Triangles().GetElementIDs())
83   Объявляет — TArrayView<const FVertexID> TriangleVertexIDs = MeshDescription->GetTriangleVertices(TriangleID);
85   Объявляет — FVector3f PositionA = MeshDescription->GetVertexPosition(TriangleVertexIDs[0]);
86   Объявляет — FVector3f PositionB = MeshDescription->GetVertexPosition(TriangleVertexIDs[1]);
87   Объявляет — FVector3f PositionC = MeshDescription->GetVertexPosition(TriangleVertexIDs[2]);
89   Объявляет — const FSHAHash Key = GetMatchKey(PositionA, PositionB, PositionC);
90   Если (const FMatchFaceData* MatchFaceData = MatchTriangles.Find(Key))
92     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexIndexIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
94     Цикл — for (int32 Index = 0; Index < 3; Index++)
96       Объявляет — FLinearColor Color(SrcVertices[MatchFaceData->SoftVertexIndexes[Index]].Color.ReinterpretAsLinear());
97       Вызывает ColorAttribute.Set(TriangleVertexIndexIDs[Index], Color)
100   Иначе
100     Если (bAllVertexFound)
102       Записывает в bAllVertexFound значение false
103       Объявляет — FString SkeletalMeshName(SkeletalMesh->GetName());
104       Вызывает UE_LOGF(LogMeshPaintSkeletalMeshAdapter, Warning, "Some vertex color data could not be applied to the %ls SkeletalMesh asset.", *SkeletalMeshName)
108 Вызывает SkeletalMesh->CommitMeshDescription(LODIndex)
```

<a id="sym-1060799"></a>

## PropagateVertexPaintToAsset::__anonba41ef3a0102

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 39 · function

```
FSHAHash PropagateVertexPaintToAsset::__anonba41ef3a0102(const FVector3f& PositionA, const FVector3f& PositionB, const FVector3f& PositionC)
```

Лямбда AST · строки 39–50

```
38 Захват лямбды — []
40 Объявляет — FSHA1 SHA;
41 Объявляет — FSHAHash SHAHash;
43 Вызывает SHA.Update(reinterpret_cast<const uint8*>(&PositionA), sizeof(FVector3f))
44 Вызывает SHA.Update(reinterpret_cast<const uint8*>(&PositionB), sizeof(FVector3f))
45 Вызывает SHA.Update(reinterpret_cast<const uint8*>(&PositionC), sizeof(FVector3f))
46 Вызывает SHA.Final()
47 Вызывает SHA.GetHash(&SHAHash.Hash[0])
49 Возвращает SHAHash
```

<a id="sym-1060800"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::Construct

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 112 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

AST · строки 112–129

```
114 Записывает в SkeletalMeshComponent значение Cast<USkeletalMeshComponent>(InComponent)
115 Если (SkeletalMeshComponent != nullptr)
117   Записывает в SkeletalMeshChangedHandle значение SkeletalMeshComponent->RegisterOnSkeletalMeshPropertyChanged(USkeletalMeshComponent::FOnSkeletalMeshPropertyChanged::CreateRaw(this, &FMeshPaintGeometryAdapterForSkeletalMeshes::OnSkeletalMeshChanged))
119   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
121     Записывает в ReferencedSkeletalMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
122     Записывает в MeshLODIndex значение InMeshLODIndex
123     Объявляет — const bool bSuccess = Initialize();
124     Возвращает bSuccess
128 Возвращает false
```

<a id="sym-1060801"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::~FMeshPaintGeometryAdapterForSkeletalMeshes

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 131 · function

```
FMeshPaintGeometryAdapterForSkeletalMeshes::~FMeshPaintGeometryAdapterForSkeletalMeshes()
```

AST · строки 131–137

```
133 Если (SkeletalMeshComponent != nullptr)
135   Вызывает SkeletalMeshComponent->UnregisterOnSkeletalMeshPropertyChanged(SkeletalMeshChangedHandle)
```

<a id="sym-1060802"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnSkeletalMeshChanged

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 139 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnSkeletalMeshChanged()
```

AST · строки 139–148

```
141 Вызывает OnRemoved()
142 Записывает в ReferencedSkeletalMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
143 Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
145   Вызывает Initialize()
146   Вызывает OnAdded()
```

<a id="sym-1060803"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnPostMeshCached

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 150 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnPostMeshCached(USkeletalMesh * SkeletalMesh)
```

AST · строки 150–156

```
152 Если (ReferencedSkeletalMesh == SkeletalMesh)
154   Вызывает OnSkeletalMeshChanged()
```

<a id="sym-1060804"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::Initialize

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 158 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::Initialize()
```

AST · строки 158–176

```
160 Вызывает check(ReferencedSkeletalMesh == SkeletalMeshComponent->GetSkeletalMeshAsset())
162 Объявляет — bool bInitializationResult = false;
164 Записывает в MeshResource значение ReferencedSkeletalMesh->GetResourceForRendering()
165 Если (MeshResource != nullptr)
167   Записывает в LODData значение &MeshResource->LODRenderData[MeshLODIndex]
168   Вызывает checkf(ReferencedSkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(MeshLODIndex), TEXT("Invalid Imported Model index for vertex painting"))
169   Записывает в LODModel значение &ReferencedSkeletalMesh->GetImportedModel()->LODModels[MeshLODIndex]
171   Записывает в bInitializationResult значение FBaseMeshPaintGeometryAdapter::Initialize()
175 Возвращает bInitializationResult
```

<a id="sym-1060805"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeVertexData

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 178 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeVertexData()
```

AST · строки 178–194

```
181 Объявляет — const int32 NumVertices = LODData->GetNumVertices();
182 Вызывает MeshVertices.Reset()
183 Вызывает MeshVertices.AddDefaulted(NumVertices)
184 Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
186   Объявляет — const FVector3f& Position = LODData->StaticVertexBuffers.PositionVertexBuffer.VertexPosition(Index);
187   Записывает в MeshVertices[Index] значение (FVector)Position
190 Вызывает MeshIndices.Reserve(LODData->MultiSizeIndexContainer.GetIndexBuffer()->Num())
191 Вызывает LODData->MultiSizeIndexContainer.GetIndexBuffer(MeshIndices)
193 Возвращает (MeshVertices.Num() >= 0 && MeshIndices.Num() > 0)
```

<a id="sym-1060806"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeAdapterGlobals

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 196 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::InitializeAdapterGlobals()
```

AST · строки 196–204

```
198 Объявляет — static bool bInitialized = false;
199 Если (!bInitialized)
201   Записывает в bInitialized значение true
202   Вызывает MeshToComponentMap.Empty()
```

<a id="sym-1060807"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::CleanupGlobals

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 206 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::CleanupGlobals()
```

AST · строки 206–217

```
208 Перебор — for (auto& Pair : MeshToComponentMap)
210   Если (Pair.Key && Pair.Value.RestoreBodySetup)
212     Вызывает Pair.Key->SetBodySetup(Pair.Value.RestoreBodySetup)
216 Вызывает MeshToComponentMap.Empty()
```

<a id="sym-1060808"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnAdded

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 219 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnAdded()
```

AST · строки 219–278

```
221 Вызывает checkf(SkeletalMeshComponent, TEXT("Invalid SkeletalMesh Component"))
222 Вызывает checkf(ReferencedSkeletalMesh, TEXT("Invalid reference to Skeletal Mesh"))
223 Вызывает checkf(ReferencedSkeletalMesh == SkeletalMeshComponent->GetSkeletalMeshAsset(), TEXT("Referenced Skeletal Mesh does not match one in Component"))
225 Объявляет — FSkeletalMeshReferencers& SkeletalMeshReferencers = MeshToComponentMap.FindOrAdd(ReferencedSkeletalMesh);
227 Вызывает checkf(!SkeletalMeshReferencers.Referencers.ContainsByPredicate( [this](const FSkeletalMeshReferencers::FReferencersInfo& Info) { return Info.SkeletalMeshComponent == this->SkeletalMeshComponent; }), TEXT("This Skeletal Mesh Component has already been Added"))
234 Если (SkeletalMeshReferencers.Referencers.Num() == 0)
237   Объявляет — const USkeletalMesh* ReferencedSkeletalMeshConst = ReferencedSkeletalMesh;
238   Записывает в SkeletalMeshReferencers.RestoreBodySetup значение ReferencedSkeletalMeshConst->GetBodySetup()
240   Если (SkeletalMeshReferencers.RestoreBodySetup)
244     Объявляет — UBodySetup* TempBodySetupRaw = DuplicateObject<UBodySetup>(ReferencedSkeletalMeshConst->GetBodySetup(), ReferencedSkeletalMesh);
245     Вызывает TempBodySetupRaw->ClearFlags(RF_Transactional)
248     Записывает в TempBodySetupRaw->bMeshCollideAll значение true
251     Вызывает TempBodySetupRaw->InvalidatePhysicsData()
254     Записывает в TempBodySetupRaw->CollisionTraceFlag значение CTF_UseComplexAsSimple
255     Вызывает TempBodySetupRaw->AggGeom.ConvexElems.Empty()
258     Вызывает ReferencedSkeletalMesh->SetBodySetup(TempBodySetupRaw)
262 Записывает в SkeletalMeshComponent->bUseRefPoseOnInitAnim значение true
263 Вызывает SkeletalMeshComponent->InitAnim(true)
264 Объявляет — ECollisionEnabled::Type CachedCollisionType = SkeletalMeshComponent->BodyInstance.GetCollisionEnabled();
265 Вызывает SkeletalMeshReferencers.Referencers.Emplace(SkeletalMeshComponent, CachedCollisionType)
268 Если (CachedCollisionType == ECollisionEnabled::NoCollision)
270   Вызывает SkeletalMeshComponent->BodyInstance.SetCollisionEnabled(ECollisionEnabled::QueryOnly, false)
274 Вызывает SkeletalMeshComponent->RecreatePhysicsState()
277 Вызывает ReferencedSkeletalMesh->OnPostMeshCached().AddRaw(this, &FMeshPaintGeometryAdapterForSkeletalMeshes::OnPostMeshCached)
```

<a id="sym-1060809"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnAdded::__anonba41ef3a0202

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 229 · function

```
FMeshPaintGeometryAdapterForSkeletalMeshes::OnAdded::__anonba41ef3a0202(const FSkeletalMeshReferencers::FReferencersInfo& Info)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Возвращает Info.SkeletalMeshComponent == this->SkeletalMeshComponent
```

<a id="sym-1060810"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnRemoved

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 280 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::OnRemoved()
```

AST · строки 280–322

```
284 Если (!ReferencedSkeletalMesh || !SkeletalMeshComponent)
286   Завершает вызов без значения
288 Вызывает PropagateVertexPaintToAsset(ReferencedSkeletalMesh, MeshLODIndex)
291 Объявляет — FSkeletalMeshReferencers* SkeletalMeshReferencers = MeshToComponentMap.Find(ReferencedSkeletalMesh);
292 Вызывает checkf(SkeletalMeshReferencers, TEXT("Could not find Reference to Skeletal Mesh"))
293 Вызывает checkf(SkeletalMeshReferencers->Referencers.Num() > 0, TEXT("Skeletal Mesh does not have any referencers"))
295 Объявляет — const int32 Index = SkeletalMeshReferencers->Referencers.IndexOfByPredicate( [this](const FSkeletalMeshReferencers::FReferencersInfo& Info) { return Info.SkeletalMeshComponent == this->SkeletalMeshComponent; } );
301 Вызывает check(Index != INDEX_NONE)
303 Записывает в SkeletalMeshComponent->bUseRefPoseOnInitAnim значение false
304 Вызывает SkeletalMeshComponent->InitAnim(true)
305 Вызывает SkeletalMeshComponent->BodyInstance.SetCollisionEnabled(SkeletalMeshReferencers->Referencers[Index].CachedCollisionType, false)
306 Вызывает SkeletalMeshComponent->RecreatePhysicsState()
308 Вызывает SkeletalMeshReferencers->Referencers.RemoveAtSwap(Index)
311 Если (SkeletalMeshReferencers->Referencers.Num() == 0)
313   Если (SkeletalMeshReferencers->RestoreBodySetup != nullptr)
315     Вызывает ReferencedSkeletalMesh->SetBodySetup(SkeletalMeshReferencers->RestoreBodySetup)
318   Вызывает verify(MeshToComponentMap.Remove(ReferencedSkeletalMesh) == 1)
321 Вызывает ReferencedSkeletalMesh->OnPostMeshCached().RemoveAll(this)
```

<a id="sym-1060811"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::OnRemoved::__anonba41ef3a0302

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 297 · function

```
FMeshPaintGeometryAdapterForSkeletalMeshes::OnRemoved::__anonba41ef3a0302(const FSkeletalMeshReferencers::FReferencersInfo& Info)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this]
298 Возвращает Info.SkeletalMeshComponent == this->SkeletalMeshComponent
```

<a id="sym-1060812"></a>

## LegacySegmentTriangleIntersection

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 324 · function

```
bool LegacySegmentTriangleIntersection(const FVector & StartPoint,const FVector & EndPoint,const FVector & A,const FVector & B,const FVector & C,FVector & OutIntersectPoint,FVector & OutTriangleNormal)
```

AST · строки 324–343

```
326 Объявляет — const FVector BA = A - B;
327 Объявляет — const FVector CB = B - C;
328 Объявляет — const FVector TriNormal = BA ^ CB;
330 Объявляет — bool bCollide = FMath::SegmentPlaneIntersection(StartPoint, EndPoint, FPlane(A, TriNormal), OutIntersectPoint);
331 Если (!bCollide)
333   Возвращает false
336 Объявляет — FVector BaryCentric = FMath::ComputeBaryCentric2D(OutIntersectPoint, A, B, C);
337 Если (BaryCentric.X > 0.0f && BaryCentric.Y > 0.0f && BaryCentric.Z > 0.0f)
339   Записывает в OutTriangleNormal значение TriNormal
340   Возвращает true
342 Возвращает false
```

<a id="sym-1060813"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::LineTraceComponent

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 344 · function

```
bool FMeshPaintGeometryAdapterForSkeletalMeshes::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

AST · строки 344–404

```
346 Объявляет — const bool bHitBounds = FMath::LineSphereIntersection(Start, End.GetSafeNormal(), (End - Start).SizeSquared(), SkeletalMeshComponent->Bounds.Origin, SkeletalMeshComponent->Bounds.SphereRadius);
347 Объявляет — const float SqrRadius = FMath::Square(SkeletalMeshComponent->Bounds.SphereRadius);
348 Объявляет — const bool bInsideBounds = (SkeletalMeshComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(Start) <= SqrRadius) || (SkeletalMeshComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(End) <= SqrRadius);
349 Объявляет — const bool bHitPhysicsBodies = SkeletalMeshComponent->LineTraceComponent(OutHit, Start, End, Params);
351 Объявляет — bool bHitTriangle = false;
352 Если ((bHitBounds || bInsideBounds) && !bHitPhysicsBodies)
354   Объявляет — const int32 NumTriangles = MeshIndices.Num() / 3;
355   Объявляет — const FTransform& ComponentTransform = SkeletalMeshComponent->GetComponentTransform();
356   Объявляет — const FTransform InverseComponentTransform = ComponentTransform.Inverse();
357   Объявляет — const FVector LocalStart = InverseComponentTransform.TransformPosition(Start);
358   Объявляет — const FVector LocalEnd = InverseComponentTransform.TransformPosition(End);
360   Объявляет — float MinDistance = FLT_MAX;
361   Объявляет — FVector Intersect;
362   Объявляет — FVector Normal;
364   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
367     Объявляет — const FVector& P0 = MeshVertices[MeshIndices[(TriangleIndex * 3) + 0]];
368     Объявляет — const FVector& P1 = MeshVertices[MeshIndices[(TriangleIndex * 3) + 1]];
369     Объявляет — const FVector& P2 = MeshVertices[MeshIndices[(TriangleIndex * 3) + 2]];
371     Объявляет — const FVector TriNorm = (P1 - P0) ^ (P2 - P0);
374     Если (TriNorm.SizeSquared() > SMALL_NUMBER)
376       Объявляет — FVector IntersectPoint;
377       Объявляет — FVector HitNormal;
378       Объявляет — bool bHit = LegacySegmentTriangleIntersection(LocalStart, LocalEnd, P0, P1, P2, IntersectPoint, HitNormal);
380       Если (bHit)
382         Объявляет — const float Distance = (LocalStart - IntersectPoint).SizeSquared();
383         Если (Distance < MinDistance)
385           Записывает в MinDistance значение Distance
386           Записывает в Intersect значение IntersectPoint
387           Записывает в Normal значение HitNormal
393   Если (MinDistance != FLT_MAX)
395     Записывает в OutHit.Component значение SkeletalMeshComponent
396     Записывает в OutHit.Normal значение Normal.GetSafeNormal()
397     Записывает в OutHit.Location значение ComponentTransform.TransformPosition(Intersect)
398     Записывает в OutHit.bBlockingHit значение true
399     Записывает в bHitTriangle значение true
403 Возвращает bHitPhysicsBodies || bHitTriangle
```

<a id="sym-1060814"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::QueryPaintableTextures

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 406 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

Передаёт управление DefaultQueryPaintableTextures с аргументами MaterialIndex, SkeletalMeshComponent, OutDefaultIndex, InOutTextureList. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает DefaultQueryPaintableTextures(MaterialIndex, SkeletalMeshComponent, OutDefaultIndex, InOutTextureList)
```

<a id="sym-1060815"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::ApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 411 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

Передаёт управление DefaultApplyOrRemoveTextureOverride с аргументами SkeletalMeshComponent, SourceTexture, OverrideTexture. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает DefaultApplyOrRemoveTextureOverride(SkeletalMeshComponent, SourceTexture, OverrideTexture)
```

<a id="sym-1060816"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 416 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 416–427

```
418 Перебор — for (auto& Pair : MeshToComponentMap)
420   Вызывает Collector.AddReferencedObject(Pair.Key)
421   Вызывает Collector.AddReferencedObject(Pair.Value.RestoreBodySetup)
422   Перебор — for (FSkeletalMeshReferencers::FReferencersInfo& ReferencerInfo : Pair.Value.Referencers)
424     Вызывает Collector.AddReferencedObject(ReferencerInfo.SkeletalMeshComponent)
```

<a id="sym-1060817"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjects

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 429 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 429–433

```
431 Вызывает Collector.AddReferencedObject(ReferencedSkeletalMesh)
432 Вызывает Collector.AddReferencedObject(SkeletalMeshComponent)
```

<a id="sym-1060818"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::GetTextureCoordinate

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 435 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 435–438

```
437 Записывает в OutTextureCoordinate значение FVector2D(LODData->StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, ChannelIndex))
```

<a id="sym-1060819"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::PreEdit

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 440 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::PreEdit()
```

AST · строки 440–478

```
442 Вызывает FlushRenderingCommands()
444 Вызывает SkeletalMeshComponent->Modify()
446 Вызывает ReferencedSkeletalMesh->SetFlags(RF_Transactional)
447 Вызывает ReferencedSkeletalMesh->Modify()
449 Вызывает ReferencedSkeletalMesh->SetHasVertexColors(true)
450 Вызывает ReferencedSkeletalMesh->SetVertexColorGuid(FGuid::NewGuid())
453 Вызывает ReferencedSkeletalMesh->ReleaseResources()
457 Вызывает ReferencedSkeletalMesh->ReleaseResourcesFence.Wait()
459 Если (LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
462   Вызывает LODData->StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor(255, 255, 255, 255), LODData->GetNumVertices())
463   Вызывает ReferencedSkeletalMesh->SetHasVertexColors(true)
464   Вызывает ReferencedSkeletalMesh->SetVertexColorGuid(FGuid::NewGuid())
465   Вызывает BeginInitResource(&LODData->StaticVertexBuffers.ColorVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
468 Если (ReferencedSkeletalMesh->GetAssetImportData())
470   Объявляет — UFbxSkeletalMeshImportData* ImportData = Cast<UFbxSkeletalMeshImportData>(ReferencedSkeletalMesh->GetAssetImportData());
471   Если (ImportData && ImportData->VertexColorImportOption != EVertexColorImportOption::Ignore)
473     Вызывает ImportData->SetFlags(RF_Transactional)
474     Вызывает ImportData->Modify()
475     Записывает в ImportData->VertexColorImportOption значение EVertexColorImportOption::Ignore
```

<a id="sym-1060820"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::PostEdit

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 480 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::PostEdit()
```

AST · строки 480–485

```
482 Объявляет — TUniquePtr< FSkinnedMeshComponentRecreateRenderStateContext > RecreateRenderStateContext = MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(ReferencedSkeletalMesh);
483 Вызывает ReferencedSkeletalMesh->InitResources()
484 Вызывает ReferencedSkeletalMesh->GetOnMeshChanged().Broadcast()
```

<a id="sym-1060821"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::GetVertexColor

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 487 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

AST · строки 487–494

```
489 Если (LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
491   Вызывает check((int32)LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > VertexIndex)
492   Записывает в OutColor значение LODData->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex)
```

<a id="sym-1060822"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::SetVertexColor

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 496 · function

```
void FMeshPaintGeometryAdapterForSkeletalMeshes::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 496–512

```
498 Если (LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
500   Записывает в LODData->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение Color
502   Объявляет — int32 SectionIndex = INDEX_NONE;
503   Объявляет — int32 SectionVertexIndex = INDEX_NONE;
504   Вызывает LODModel->GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
505   Записывает в LODModel->Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color значение Color
507   Если (!ReferencedSkeletalMesh->GetLODInfo(MeshLODIndex)->bHasPerLODVertexColors)
509     Записывает в ReferencedSkeletalMesh->GetLODInfo(MeshLODIndex)->bHasPerLODVertexColors значение true
```

<a id="sym-1060823"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshes::GetComponentToWorldMatrix

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 514 · function

```
FMatrix FMeshPaintGeometryAdapterForSkeletalMeshes::GetComponentToWorldMatrix() const
```

AST · строки 514–517

```
516 Возвращает SkeletalMeshComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-1060824"></a>

## FMeshPaintGeometryAdapterForSkeletalMeshesFactory::Construct

Source/Editor/MeshPaint/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 522 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintGeometryAdapterForSkeletalMeshesFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

AST · строки 522–537

```
524 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InComponent))
526   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
528     Объявляет — TSharedRef<FMeshPaintGeometryAdapterForSkeletalMeshes> Result = MakeShareable(new FMeshPaintGeometryAdapterForSkeletalMeshes());
529     Если (Result->Construct(InComponent, InMeshLODIndex))
531       Возвращает Result
536 Возвращает nullptr
```

<a id="sym-1060825"></a>

## FMeshPaintGeometryAdapterForSplineMeshes::InitializeVertexData

Source/Editor/MeshPaint/Private/MeshPaintSplineMeshAdapter.cpp, строка 11 · function

```
bool FMeshPaintGeometryAdapterForSplineMeshes::InitializeVertexData()
```

AST · строки 11–47

```
14 Объявляет — USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(StaticMeshComponent);
15 Вызывает check(SplineMeshComponent)
17 Объявляет — bool bValid = false;
18 Если (LODModel)
21   Объявляет — const int32 NumVertices = LODModel->VertexBuffers.PositionVertexBuffer.GetNumVertices();
22   Вызывает MeshVertices.Reset()
23   Вызывает MeshVertices.AddDefaulted(NumVertices)
26   Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
28     Объявляет — FVector Position = (FVector)LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(Index);
29     Объявляет — const FTransform SliceTransform = SplineMeshComponent->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(Position, SplineMeshComponent->ForwardAxis));
30     Записывает в USplineMeshComponent::GetAxisValueRef(Position, SplineMeshComponent->ForwardAxis) значение 0
31     Записывает в MeshVertices[Index] значение SliceTransform.TransformPosition(Position)
34   Объявляет — const int32 NumIndices = LODModel->IndexBuffer.GetNumIndices();
35   Вызывает MeshIndices.Reset()
36   Вызывает MeshIndices.AddDefaulted(NumIndices)
37   Объявляет — const FIndexArrayView ArrayView = LODModel->IndexBuffer.GetArrayView();
38   Цикл — for (int32 Index = 0; Index < NumIndices; Index++)
40     Записывает в MeshIndices[Index] значение ArrayView[Index]
43   Записывает в bValid значение (MeshVertices.Num() > 0 && MeshIndices.Num() > 0)
46 Возвращает bValid
```

<a id="sym-1060826"></a>

## FMeshPaintGeometryAdapterForSplineMeshesFactory::Construct

Source/Editor/MeshPaint/Private/MeshPaintSplineMeshAdapter.cpp, строка 53 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintGeometryAdapterForSplineMeshesFactory::Construct(class UMeshComponent * InComponent,int32 MeshLODIndex) const
```

AST · строки 53–68

```
55 Если (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(InComponent))
57   Если (SplineMeshComponent->GetStaticMesh() != nullptr)
59     Объявляет — TSharedRef<FMeshPaintGeometryAdapterForSplineMeshes> Result = MakeShareable(new FMeshPaintGeometryAdapterForSplineMeshes());
60     Если (Result->Construct(InComponent, MeshLODIndex))
62       Возвращает Result
67 Возвращает nullptr
```

<a id="sym-1060827"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::Construct

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 17 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

AST · строки 17–35

```
19 Записывает в StaticMeshComponent значение Cast<UStaticMeshComponent>(InComponent)
20 Если (StaticMeshComponent != nullptr)
22   Вызывает StaticMeshComponent->OnStaticMeshChanged().AddRaw(this, &FMeshPaintGeometryAdapterForStaticMeshes::OnStaticMeshChanged)
24   Если (StaticMeshComponent->GetStaticMesh() != nullptr)
26     Записывает в ReferencedStaticMesh значение StaticMeshComponent->GetStaticMesh()
27     Записывает в MeshLODIndex значение InMeshLODIndex
28     Вызывает ReferencedStaticMesh->OnPostMeshBuild().AddRaw(this, &FMeshPaintGeometryAdapterForStaticMeshes::OnPostMeshBuild)
29     Объявляет — const bool bSuccess = Initialize();
30     Возвращает bSuccess
34 Возвращает false
```

<a id="sym-1060828"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::~FMeshPaintGeometryAdapterForStaticMeshes

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 37 · function

```
FMeshPaintGeometryAdapterForStaticMeshes::~FMeshPaintGeometryAdapterForStaticMeshes()
```

AST · строки 37–48

```
39 Если (StaticMeshComponent != nullptr)
41   Если (ReferencedStaticMesh != nullptr)
43     Вызывает ReferencedStaticMesh->OnPostMeshBuild().RemoveAll(this)
46   Вызывает StaticMeshComponent->OnStaticMeshChanged().RemoveAll(this)
```

<a id="sym-1060829"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnPostMeshBuild

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 50 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnPostMeshBuild(UStaticMesh * StaticMesh)
```

AST · строки 50–54

```
52 Вызывает check(StaticMesh == ReferencedStaticMesh)
53 Вызывает Initialize()
```

<a id="sym-1060830"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnStaticMeshChanged

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 56 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnStaticMeshChanged(UStaticMeshComponent * InStaticMeshComponent)
```

AST · строки 56–68

```
58 Вызывает check(StaticMeshComponent == InStaticMeshComponent)
59 Вызывает OnRemoved()
60 Вызывает ReferencedStaticMesh->OnPostMeshBuild().RemoveAll(this)
61 Записывает в ReferencedStaticMesh значение InStaticMeshComponent->GetStaticMesh()
62 Если (ReferencedStaticMesh)
64   Вызывает ReferencedStaticMesh->OnPostMeshBuild().AddRaw(this, &FMeshPaintGeometryAdapterForStaticMeshes::OnPostMeshBuild)
65   Вызывает Initialize()
66   Вызывает OnAdded()
```

<a id="sym-1060831"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::Initialize

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 70 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::Initialize()
```

AST · строки 70–80

```
72 Вызывает check(ReferencedStaticMesh == StaticMeshComponent->GetStaticMesh())
73 Если (MeshLODIndex < ReferencedStaticMesh->GetNumLODs())
75   Записывает в LODModel значение &(ReferencedStaticMesh->GetRenderData()->LODResources[MeshLODIndex])
76   Возвращает FBaseMeshPaintGeometryAdapter::Initialize()
79 Возвращает false
```

<a id="sym-1060832"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::InitializeVertexData

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 82 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::InitializeVertexData()
```

AST · строки 82–104

```
85 Объявляет — const int32 NumVertices = LODModel->VertexBuffers.PositionVertexBuffer.GetNumVertices();
86 Вызывает MeshVertices.Reset()
87 Вызывает MeshVertices.AddDefaulted(NumVertices)
88 Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
90   Объявляет — const FVector& Position = (FVector)LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(Index);
91   Записывает в MeshVertices[Index] значение Position
94 Объявляет — const int32 NumIndices = LODModel->IndexBuffer.GetNumIndices();
95 Вызывает MeshIndices.Reset()
96 Вызывает MeshIndices.AddDefaulted(NumIndices)
97 Объявляет — const FIndexArrayView ArrayView = LODModel->IndexBuffer.GetArrayView();
98 Цикл — for (int32 Index = 0; Index < NumIndices; Index++)
100   Записывает в MeshIndices[Index] значение ArrayView[Index]
103 Возвращает (MeshVertices.Num() > 0 && MeshIndices.Num() > 0)
```

<a id="sym-1060833"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::PostEdit

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 106 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::PostEdit()
```

AST · строки 106–135

```
109 Объявляет — const bool bUnbuildLighting = false;
112 Объявляет — FStaticMeshComponentRecreateRenderStateContext RecreateRenderStateContext(ReferencedStaticMesh, bUnbuildLighting);
114 Объявляет — const bool bUsingInstancedVertexColors = true;
116 Если (bUsingInstancedVertexColors)
120   Объявляет — FComponentReregisterContext ComponentReregisterContext(StaticMeshComponent);
124   Объявляет — const int32 MaxLOD = (MeshLODIndex == 0) ? StaticMeshComponent->LODData.Num() : (MeshLODIndex + 1);
125   Цикл — for (int32 Index = MeshLODIndex; Index < MaxLOD; ++Index)
127     Вызывает BeginInitResource(StaticMeshComponent->LODData[Index].OverrideVertexColors)
130 Иначе
133   Вызывает ReferencedStaticMesh->InitResources()
```

<a id="sym-1060834"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::InitializeAdapterGlobals

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 137 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::InitializeAdapterGlobals()
```

AST · строки 137–145

```
139 Объявляет — static bool bInitialized = false;
140 Если (!bInitialized)
142   Записывает в bInitialized значение true
143   Вызывает MeshToComponentMap.Empty()
```

<a id="sym-1060835"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::CleanupGlobals

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 147 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::CleanupGlobals()
```

AST · строки 147–158

```
149 Перебор — for (auto& Pair : MeshToComponentMap)
151   Если (Pair.Key && Pair.Value.RestoreBodySetup)
153     Вызывает Pair.Key->SetBodySetup(Pair.Value.RestoreBodySetup)
157 Вызывает MeshToComponentMap.Empty()
```

<a id="sym-1060836"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnAdded

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 160 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnAdded()
```

AST · строки 160–218

```
162 Вызывает check(StaticMeshComponent)
163 Вызывает check(ReferencedStaticMesh)
164 Вызывает check(ReferencedStaticMesh == StaticMeshComponent->GetStaticMesh())
166 Объявляет — FStaticMeshReferencers& StaticMeshReferencers = MeshToComponentMap.FindOrAdd(ReferencedStaticMesh);
168 Вызывает check(!StaticMeshReferencers.Referencers.ContainsByPredicate( [this](const FStaticMeshReferencers::FReferencersInfo& Info) { return Info.StaticMeshComponent == this->StaticMeshComponent; } ))
175 Объявляет — bool bBodyChanged = false;
178 Если (StaticMeshReferencers.Referencers.Num() == 0)
181   Записывает в StaticMeshReferencers.RestoreBodySetup значение ReferencedStaticMesh->GetBodySetup()
185   Объявляет — UBodySetup* TempBodySetupRaw = DuplicateObject<UBodySetup>(ReferencedStaticMesh->GetBodySetup(), ReferencedStaticMesh);
186   Вызывает TempBodySetupRaw->ClearFlags(RF_Transactional)
189   Записывает в TempBodySetupRaw->bMeshCollideAll значение true
192   Вызывает TempBodySetupRaw->InvalidatePhysicsData()
195   Записывает в TempBodySetupRaw->CollisionTraceFlag значение CTF_UseComplexAsSimple
196   Вызывает TempBodySetupRaw->AggGeom.ConvexElems.Empty()
199   Вызывает ReferencedStaticMesh->SetBodySetup(TempBodySetupRaw)
201   Записывает в bBodyChanged значение true
204 Объявляет — ECollisionEnabled::Type CachedCollisionType = StaticMeshComponent->BodyInstance.GetCollisionEnabled();
205 Вызывает StaticMeshReferencers.Referencers.Emplace(StaticMeshComponent, CachedCollisionType)
208 Если (CachedCollisionType == ECollisionEnabled::NoCollision)
210   Вызывает StaticMeshComponent->BodyInstance.SetCollisionEnabled(ECollisionEnabled::QueryOnly, false)
213 Если (bBodyChanged)
216   Вызывает StaticMeshComponent->RecreatePhysicsState()
```

<a id="sym-1060837"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnAdded::__anon57e71bed0102

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 170 · function

```
FMeshPaintGeometryAdapterForStaticMeshes::OnAdded::__anon57e71bed0102(const FStaticMeshReferencers::FReferencersInfo& Info)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Возвращает Info.StaticMeshComponent == this->StaticMeshComponent
```

<a id="sym-1060838"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 220 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved()
```

AST · строки 220–265

```
224 Если (!ReferencedStaticMesh || !StaticMeshComponent)
226   Завершает вызов без значения
230 Объявляет — FStaticMeshReferencers* StaticMeshReferencers = MeshToComponentMap.Find(ReferencedStaticMesh);
232 Если (StaticMeshReferencers)
234   Вызывает check(StaticMeshReferencers->Referencers.Num() > 0)
235   Объявляет — int32 Index = StaticMeshReferencers->Referencers.IndexOfByPredicate( [this](const FStaticMeshReferencers::FReferencersInfo& Info) { return Info.StaticMeshComponent == this->StaticMeshComponent; } );
242   Если (Index != INDEX_NONE)
244     Вызывает StaticMeshComponent->BodyInstance.SetCollisionEnabled(StaticMeshReferencers->Referencers[Index].CachedCollisionType, false)
245     Вызывает StaticMeshComponent->RecreatePhysicsState()
247     Вызывает StaticMeshReferencers->Referencers.RemoveAtSwap(Index)
249   Иначе
252     Вызывает StaticMeshReferencers->Referencers.RemoveAll([=](const FStaticMeshReferencers::FReferencersInfo& Info) { return Info.StaticMeshComponent == nullptr; })
259   Если (StaticMeshReferencers->Referencers.Num() == 0)
261     Вызывает ReferencedStaticMesh->SetBodySetup(StaticMeshReferencers->RestoreBodySetup)
262     Вызывает verify(MeshToComponentMap.Remove(ReferencedStaticMesh) == 1)
```

<a id="sym-1060839"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved::__anon57e71bed0202

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 237 · function

```
FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved::__anon57e71bed0202(const FStaticMeshReferencers::FReferencersInfo& Info)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [this]
238 Возвращает Info.StaticMeshComponent == this->StaticMeshComponent
```

<a id="sym-1060840"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved::__anon57e71bed0302

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 253 · function

```
FMeshPaintGeometryAdapterForStaticMeshes::OnRemoved::__anon57e71bed0302(const FStaticMeshReferencers::FReferencersInfo& Info)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [=]
254 Возвращает Info.StaticMeshComponent == nullptr
```

<a id="sym-1060841"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::LineTraceComponent

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 267 · function

```
bool FMeshPaintGeometryAdapterForStaticMeshes::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

Возвращает результат StaticMeshComponent->LineTraceComponent с аргументами OutHit, Start, End, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–271

```
270 Возвращает StaticMeshComponent->LineTraceComponent(OutHit, Start, End, Params)
```

<a id="sym-1060842"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::QueryPaintableTextures

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 273 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

Передаёт управление DefaultQueryPaintableTextures с аргументами MaterialIndex, StaticMeshComponent, OutDefaultIndex, InOutTextureList. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает DefaultQueryPaintableTextures(MaterialIndex, StaticMeshComponent, OutDefaultIndex, InOutTextureList)
```

<a id="sym-1060843"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::ApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 278 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

Передаёт управление DefaultApplyOrRemoveTextureOverride с аргументами StaticMeshComponent, SourceTexture, OverrideTexture. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает DefaultApplyOrRemoveTextureOverride(StaticMeshComponent, SourceTexture, OverrideTexture)
```

<a id="sym-1060844"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 283 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 283–294

```
285 Перебор — for (auto& Pair : MeshToComponentMap)
287   Вызывает Collector.AddReferencedObject(Pair.Key)
288   Вызывает Collector.AddReferencedObject(Pair.Value.RestoreBodySetup)
289   Перебор — for (FStaticMeshReferencers::FReferencersInfo& ReferencerInfo : Pair.Value.Referencers)
291     Вызывает Collector.AddReferencedObject(ReferencerInfo.StaticMeshComponent)
```

<a id="sym-1060845"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjects

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 296 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 296–300

```
298 Вызывает Collector.AddReferencedObject(ReferencedStaticMesh)
299 Вызывает Collector.AddReferencedObject(StaticMeshComponent)
```

<a id="sym-1060846"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::GetVertexColor

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 302 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

AST · строки 302–334

```
304 Если (bInstance)
306   Объявляет — FStaticMeshComponentLODInfo* InstanceMeshLODInfo = &StaticMeshComponent->LODData[MeshLODIndex];
307   Если (!bInstance && LODModel->VertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
310     Вызывает LODModel->VertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor(255, 255, 255, 255), LODModel->GetNumVertices())
313     Вызывает BeginInitResource(&LODModel->VertexBuffers.ColorVertexBuffer)
317   Объявляет — const bool bValidInstanceData = InstanceMeshLODInfo && InstanceMeshLODInfo->OverrideVertexColors && InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == LODModel->GetNumVertices();
320   Если (bValidInstanceData)
322     Записывает в OutColor значение InstanceMeshLODInfo->OverrideVertexColors->VertexColor(VertexIndex)
325 Иначе
328   Объявляет — const bool bValidMeshData = LODModel->VertexBuffers.ColorVertexBuffer.GetNumVertices() > (uint32)VertexIndex;
329   Если (bValidMeshData)
331     Записывает в OutColor значение LODModel->VertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex)
```

<a id="sym-1060847"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::SetVertexColor

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 336 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 336–370

```
339 Если (bInstance)
341   Объявляет — FStaticMeshComponentLODInfo* InstanceMeshLODInfo = &StaticMeshComponent->LODData[MeshLODIndex];
342   Объявляет — const bool bValidInstanceData = InstanceMeshLODInfo && InstanceMeshLODInfo->OverrideVertexColors && InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == LODModel->GetNumVertices();
347   Если (bValidInstanceData)
349     Вызывает check(InstanceMeshLODInfo->OverrideVertexColors)
350     Вызывает check((uint32)VertexIndex < InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices())
351     Вызывает check(InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == InstanceMeshLODInfo->PaintedVertices.Num())
352     Записывает в InstanceMeshLODInfo->OverrideVertexColors->VertexColor(VertexIndex) значение Color
353     Записывает в InstanceMeshLODInfo->PaintedVertices[VertexIndex].Color значение Color
356     Если (MeshLODIndex > 0)
358       Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение true
362 Иначе
364   Объявляет — const bool bValidMeshData = LODModel->VertexBuffers.ColorVertexBuffer.GetNumVertices() >(uint32)VertexIndex;
365   Если (bValidMeshData)
367     Записывает в LODModel->VertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение Color
```

<a id="sym-1060848"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::GetComponentToWorldMatrix

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 372 · function

```
FMatrix FMeshPaintGeometryAdapterForStaticMeshes::GetComponentToWorldMatrix() const
```

AST · строки 372–375

```
374 Возвращает StaticMeshComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-1060849"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::GetTextureCoordinate

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 377 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 377–380

```
379 Записывает в OutTextureCoordinate значение FVector2D(LODModel->VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, ChannelIndex))
```

<a id="sym-1060850"></a>

## FMeshPaintGeometryAdapterForStaticMeshes::PreEdit

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 382 · function

```
void FMeshPaintGeometryAdapterForStaticMeshes::PreEdit()
```

AST · строки 382–455

```
384 Объявляет — const bool bUsingInstancedVertexColors = true;
385 Объявляет — UStaticMesh* StaticMesh = ReferencedStaticMesh;
386 Если (bUsingInstancedVertexColors)
389   Вызывает StaticMeshComponent->SetFlags(RF_Transactional)
390   Вызывает StaticMeshComponent->Modify()
391   Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение (MeshLODIndex > 0)
393   Объявляет — const int32 NumLODs = StaticMesh->GetNumLODs();
394   Объявляет — const int32 MaxIndex = (MeshLODIndex == 0) ? NumLODs : (MeshLODIndex + 1);
397   Вызывает StaticMeshComponent->SetLODDataCount(NumLODs, NumLODs)
401   Цикл — for (int32 Index = MeshLODIndex; Index < MaxIndex; ++Index)
403     Объявляет — FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[Index];
404     Объявляет — FStaticMeshLODResources& LODResource = StaticMesh->GetRenderData()->LODResources[Index];
407     Если (InstanceMeshLODInfo.OverrideVertexColors && InstanceMeshLODInfo.OverrideVertexColors->GetNumVertices() != LODResource.GetNumVertices())
410       Вызывает InstanceMeshLODInfo.ReleaseOverrideVertexColorsAndBlock()
413     Если (InstanceMeshLODInfo.OverrideVertexColors)
416       Вызывает InstanceMeshLODInfo.PaintedVertices.Empty()
417       Вызывает InstanceMeshLODInfo.BeginReleaseOverrideVertexColors()
418       Вызывает FlushRenderingCommands()
420     Иначе
423       Записывает в InstanceMeshLODInfo.OverrideVertexColors значение new FColorVertexBuffer
425       Если ((int32)LODResource.VertexBuffers.ColorVertexBuffer.GetNumVertices() >= LODResource.GetNumVertices())
428         Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromColorArray(&LODResource.VertexBuffers.ColorVertexBuffer.VertexColor(0), LODResource.GetNumVertices())
430       Иначе
433         Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromSingleColor(FColor::White, LODResource.GetNumVertices())
439   Вызывает StaticMeshComponent->CachePaintedDataIfNecessary()
440   Записывает в StaticMeshComponent->StaticMeshDerivedDataKey значение StaticMesh->GetRenderData()->DerivedDataKey
442 Иначе
445   Вызывает StaticMesh->SetFlags(RF_Transactional)
446   Вызывает StaticMesh->Modify()
449   Вызывает StaticMesh->ReleaseResources()
453   Вызывает StaticMesh->ReleaseResourcesFence.Wait()
```

<a id="sym-1060851"></a>

## FMeshPaintGeometryAdapterForStaticMeshesFactory::Construct

Source/Editor/MeshPaint/Private/MeshPaintStaticMeshAdapter.cpp, строка 460 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FMeshPaintGeometryAdapterForStaticMeshesFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

AST · строки 460–475

```
462 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InComponent))
464   Если (StaticMeshComponent->GetStaticMesh() != nullptr)
466     Объявляет — TSharedRef<FMeshPaintGeometryAdapterForStaticMeshes> Result = MakeShareable(new FMeshPaintGeometryAdapterForStaticMeshes());
467     Если (Result->Construct(InComponent, InMeshLODIndex))
469       Возвращает Result
474 Возвращает nullptr
```

<a id="sym-1060852"></a>

## FMeshPainterCommands::FMeshPainterCommands

Source/Editor/MeshPaint/Private/MeshPainterCommands.cpp, строка 17 · function

```
FMeshPainterCommands::FMeshPainterCommands()
```

AST · строки 17–24

```
18 Инициализирует — : TCommands<FMeshPainterCommands>( "MeshPainter", NSLOCTEXT("Contexts", "MeshPainter", "Mesh Painter"), NAME_None, FAppStyle::GetAppStyleSetName())
23 Пустое тело функции.
```

<a id="sym-1060853"></a>

## FMeshPainterCommands::RegisterCommands

Source/Editor/MeshPaint/Private/MeshPainterCommands.cpp, строка 26 · function

```
void FMeshPainterCommands::RegisterCommands()
```

AST · строки 26–42

```
28 Вызывает UI_COMMAND(IncreaseBrushRadius, "Increase Brush Radius", "Press this key to increase brush radius by a percentage of its current size.", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket))
29 Вызывает Commands.Add(IncreaseBrushRadius)
30 Вызывает UI_COMMAND(DecreaseBrushRadius, "Decrease Brush Size", "Press this key to decrease brush radius by a percentage of its current size.", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket))
31 Вызывает Commands.Add(DecreaseBrushRadius)
33 Вызывает UI_COMMAND(IncreaseBrushStrength, "Increase Brush Strength", "Press this key to increase brush strength by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::RightBracket))
34 Вызывает Commands.Add(IncreaseBrushStrength)
35 Вызывает UI_COMMAND(DecreaseBrushStrength, "Decrease Brush Strength", "Press this key to decrease brush strength by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::LeftBracket))
36 Вызывает Commands.Add(DecreaseBrushStrength)
38 Вызывает UI_COMMAND(IncreaseBrushFalloff, "Increase Brush Falloff", "Press this key to increase brush falloff by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::RightBracket)))
39 Вызывает Commands.Add(IncreaseBrushFalloff)
40 Вызывает UI_COMMAND(DecreaseBrushFalloff, "Decrease Brush Falloff", "Press this key to decrease brush falloff by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::LeftBracket)))
41 Вызывает Commands.Add(DecreaseBrushFalloff)
```

<a id="sym-1060854"></a>

## SImportVertexColorOptions::Construct

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.cpp, строка 19 · function

```
void SImportVertexColorOptions::Construct(const FArguments & InArgs)
```

AST · строки 19–107

```
21 Записывает в WidgetWindow значение InArgs._WidgetWindow
23 Записывает в Options значение GetMutableDefault<UVertexColorImportOptions>()
24 Записывает в Options->LODIndex значение 0
25 Записывает в Options->UVIndex значение 0
28 Объявляет — const int32 NumLODs = MeshPaintHelpers::GetNumberOfLODs(InArgs._Component);
29 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
31   Вызывает Options->LODToMaxUVMap.Add(LODIndex, MeshPaintHelpers::GetNumberOfUVs(InArgs._Component, LODIndex) - 1 )
33 Записывает в Options->NumLODs значение NumLODs
35 Записывает в Options->bCanImportToInstance значение InArgs._Component->IsA<UStaticMeshComponent>()
37 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
38 Объявляет — FDetailsViewArgs DetailsViewArgs;
39 Записывает в DetailsViewArgs.bAllowSearch значение false
40 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
41 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
42 Вызывает DetailsView->SetObject(Options)
44 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Import_CurrentFileTitle", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("VertexColorOptionWindow_Import", "Import")) .OnClicked(this, &SImportVertexColorOptions::OnImport) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("VertexColorOptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("VertexColorOptionWindow_Cancel_ToolTip", "Cancels importing Vertex Colors")) .OnClicked(this, &SImportVertexColorOptions::OnCancel) ] ] ]
```

<a id="sym-1060855"></a>

## UVertexColorImportOptions::UVertexColorImportOptions

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 20 · function

```
UVertexColorImportOptions::UVertexColorImportOptions()
```

AST · строки 20–20

```
20 Инициализирует — : UVIndex(0), LODIndex(0), bRed(true), bBlue(true), bGreen(true), bAlpha(true), bImportToInstance(true), NumLODs(0), bCanImportToInstance(false)
20 Пустое тело функции.
```

<a id="sym-1060856"></a>

## UVertexColorImportOptions::CreateColorMask

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 56 · function

```
FColor UVertexColorImportOptions::CreateColorMask() const
```

AST · строки 56–65

```
58 Объявляет — FColor Mask = FColor::Black;
59 Записывает в Mask.R значение bRed ? 255 : 0
60 Записывает в Mask.B значение bBlue ? 255 : 0
61 Записывает в Mask.G значение bGreen ? 255 : 0
62 Записывает в Mask.A значение bAlpha ? 255 : 0
64 Возвращает Mask
```

<a id="sym-1060857"></a>

## SImportVertexColorOptions::SLATE_BEGIN_ARGS

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 74 · function

```
SImportVertexColorOptions::SLATE_BEGIN_ARGS(SImportVertexColorOptions)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1060858"></a>

## SImportVertexColorOptions::Construct

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 81 · prototype

```
void SImportVertexColorOptions::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060854)

<a id="sym-1060859"></a>

## SImportVertexColorOptions::SupportsKeyboardFocus

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 82 · function

```
bool SImportVertexColorOptions::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-1060860"></a>

## SImportVertexColorOptions::OnImport

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 84 · function

```
FReply SImportVertexColorOptions::OnImport()
```

AST · строки 84–92

```
86 Записывает в bShouldImport значение true
87 Если (WidgetWindow.IsValid())
89   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
91 Возвращает FReply::Handled()
```

<a id="sym-1060861"></a>

## SImportVertexColorOptions::OnCancel

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 94 · function

```
FReply SImportVertexColorOptions::OnCancel()
```

AST · строки 94–102

```
96 Записывает в bShouldImport значение false
97 Если (WidgetWindow.IsValid())
99   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
101 Возвращает FReply::Handled()
```

<a id="sym-1060862"></a>

## SImportVertexColorOptions::OnKeyDown

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 104 · function

```
FReply SImportVertexColorOptions::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 104–112

```
106 Если (InKeyEvent.GetKey() == EKeys::Escape)
108   Возвращает OnCancel()
111 Возвращает FReply::Unhandled()
```

<a id="sym-1060863"></a>

## SImportVertexColorOptions::ShouldImport

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 114 · function

```
bool SImportVertexColorOptions::ShouldImport() const
```

AST · строки 114–117

```
116 Возвращает bShouldImport
```

<a id="sym-1060864"></a>

## SImportVertexColorOptions::GetOptions

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 119 · function

```
UVertexColorImportOptions * SImportVertexColorOptions::GetOptions() const
```

AST · строки 119–122

```
121 Возвращает Options
```

<a id="sym-1060865"></a>

## SImportVertexColorOptions::SImportVertexColorOptions

Source/Editor/MeshPaint/Private/SImportVertexColorOptions.h, строка 124 · function

```
SImportVertexColorOptions::SImportVertexColorOptions()
```

AST · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-1060866"></a>

## TexturePaintHelpers::CopyTextureToRenderTargetTexture

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 23 · function

```
void TexturePaintHelpers::CopyTextureToRenderTargetTexture(UTexture * SourceTexture,UTextureRenderTarget2D * RenderTargetTexture,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 23–105

```
25 Вызывает check(SourceTexture != nullptr)
26 Вызывает check(RenderTargetTexture != nullptr)
31 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTargetTexture->GameThread_GetRenderTargetResource();
32 Вызывает check(RenderTargetResource != nullptr)
35 Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, FGameTime(), FeatureLevel);
37 Объявляет — const uint32 Width = RenderTargetTexture->GetSurfaceWidth();
38 Объявляет — const uint32 Height = RenderTargetTexture->GetSurfaceHeight();
49 Объявляет — FTexture* TextureResource = nullptr;
50 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(SourceTexture);
51 Если (Texture2D != nullptr)
53   Записывает в TextureResource значение Texture2D->GetResource()
55 Иначе
57   Объявляет — UTextureRenderTarget2D* TextureRenderTarget2D = Cast<UTextureRenderTarget2D>(SourceTexture);
58   Записывает в TextureResource значение TextureRenderTarget2D->GameThread_GetRenderTargetResource()
60 Вызывает check(TextureResource != nullptr)
64 Объявляет — const float MinU = 0.0f;
65 Объявляет — const float MinV = 0.0f;
66 Объявляет — const float MaxU = 1.0f;
67 Объявляет — const float MaxV = 1.0f;
68 Объявляет — const float MinX = 0.0f;
69 Объявляет — const float MinY = 0.0f;
70 Объявляет — const float MaxX = Width;
71 Объявляет — const float MaxY = Height;
73 Объявляет — FCanvasUVTri Tri1;
74 Объявляет — FCanvasUVTri Tri2;
75 Записывает в Tri1.V0_Pos значение FVector2D(MinX, MinY)
76 Записывает в Tri1.V0_UV значение FVector2D(MinU, MinV)
77 Записывает в Tri1.V1_Pos значение FVector2D(MaxX, MinY)
78 Записывает в Tri1.V1_UV значение FVector2D(MaxU, MinV)
79 Записывает в Tri1.V2_Pos значение FVector2D(MaxX, MaxY)
80 Записывает в Tri1.V2_UV значение FVector2D(MaxU, MaxV)
82 Записывает в Tri2.V0_Pos значение FVector2D(MaxX, MaxY)
83 Записывает в Tri2.V0_UV значение FVector2D(MaxU, MaxV)
84 Записывает в Tri2.V1_Pos значение FVector2D(MinX, MaxY)
85 Записывает в Tri2.V1_UV значение FVector2D(MinU, MaxV)
86 Записывает в Tri2.V2_Pos значение FVector2D(MinX, MinY)
87 Записывает в Tri2.V2_UV значение FVector2D(MinU, MinV)
88 Записывает в Tri1.V0_Color значение Tri1.V1_Color = Tri1.V2_Color = Tri2.V0_Color = Tri2.V1_Color = Tri2.V2_Color = FLinearColor::White
89 Объявляет — TArray< FCanvasUVTri > List;
90 Вызывает List.Add(Tri1)
91 Вызывает List.Add(Tri2)
92 Объявляет — FCanvasTriangleItem TriItem(List, TextureResource);
93 Записывает в TriItem.BlendMode значение SE_BLEND_Opaque
94 Вызывает Canvas.DrawItem(TriItem)
98 Вызывает Canvas.Flush_GameThread(true)
100 Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {}); })
```

<a id="sym-1060867"></a>

## TexturePaintHelpers::CopyTextureToRenderTargetTexture::__anon3acff5ee0102

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 102 · function

```
TexturePaintHelpers::CopyTextureToRenderTargetTexture::__anon3acff5ee0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [RenderTargetResource]
103 Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {})
```

<a id="sym-1060868"></a>

## TexturePaintHelpers::GenerateSeamMask

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 107 · function

```
bool TexturePaintHelpers::GenerateSeamMask(UMeshComponent * MeshComponent,int32 UVSet,UTextureRenderTarget2D * SeamRenderTexture,UTexture2D * Texture,UTextureRenderTarget2D * RenderTargetTexture)
```

AST · строки 107–317

```
109 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
110 Если (StaticMeshComponent == nullptr)
112   Возвращает false
115 Объявляет — const int32 PaintingMeshLODIndex = 0;
117 Вызывает check(StaticMeshComponent != nullptr)
118 Вызывает check(StaticMeshComponent->GetStaticMesh() != nullptr)
119 Вызывает check(SeamRenderTexture != nullptr)
120 Вызывает check(StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[PaintingMeshLODIndex].VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() > (uint32)UVSet)
122 Объявляет — bool RetVal = false;
124 Объявляет — FStaticMeshLODResources& LODModel = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[PaintingMeshLODIndex];
126 Объявляет — const uint32 Width = SeamRenderTexture->GetSurfaceWidth();
127 Объявляет — const uint32 Height = SeamRenderTexture->GetSurfaceHeight();
132 Объявляет — FTextureRenderTargetResource* RenderTargetResource = SeamRenderTexture->GameThread_GetRenderTargetResource();
133 Вызывает check(RenderTargetResource != nullptr)
135 Объявляет — int32 NumElements = StaticMeshComponent->GetNumMaterials();
136 Объявляет — UTexture2D* TargetTexture2D = Texture;
140 Объявляет — TArray< bool > ElementUsesTargetTexture;
141 Вызывает ElementUsesTargetTexture.AddZeroed(NumElements)
142 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
144   Записывает в ElementUsesTargetTexture[ElementIndex] значение false
146   Объявляет — UMaterialInterface* ElementMat = StaticMeshComponent->GetMaterial(ElementIndex);
147   Если (ElementMat != nullptr)
149     Обновляет ElementUsesTargetTexture[ElementIndex] операцией |= с DoesMaterialUseTexture(ElementMat, TargetTexture2D)
151     Если (ElementUsesTargetTexture[ElementIndex] == false && RenderTargetTexture != nullptr)
155       Обновляет ElementUsesTargetTexture[ElementIndex] операцией |= с DoesMaterialUseTexture(ElementMat, RenderTargetTexture)
161 Объявляет — FIndexArrayView Indices = LODModel.IndexBuffer.GetArrayView();
162 Объявляет — const uint32 NumIndexBufferIndices = Indices.Num();
163 Вызывает check(NumIndexBufferIndices % 3 == 0)
164 Объявляет — const uint32 NumTriangles = NumIndexBufferIndices / 3;
166 Объявляет — static TArray< int32 > InfluencedTriangles;
167 Вызывает InfluencedTriangles.Empty(NumTriangles)
170 Цикл — for (uint32 TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
173   Объявляет — bool bAddTri = false;
176   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
179     Объявляет — FStaticMeshSection& Element = LODModel.Sections[ElementIndex];
182     Если ((TriIndex >= Element.FirstIndex / 3) && (TriIndex < Element.FirstIndex / 3 + Element.NumTriangles))
187       Если (TargetTexture2D != nullptr && ElementUsesTargetTexture[ElementIndex] == true)
189         Записывает в bAddTri значение true
193       Выходит из ближайшего цикла или switch — break;
198   Если (bAddTri)
200     Вызывает InfluencedTriangles.Add(TriIndex)
207 Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, FGameTime(), GEditor->GetEditorWorldContext().World()->GetFeatureLevel());
208 Вызывает Canvas.Clear(FLinearColor::White)
210 Объявляет — TArray<FCanvasUVTri> TriList;
211 Объявляет — FCanvasUVTri EachTri;
212 Записывает в EachTri.V0_Color значение FLinearColor::Black
213 Записывает в EachTri.V1_Color значение FLinearColor::Black
214 Записывает в EachTri.V2_Color значение FLinearColor::Black
216 Цикл — for (int32 CurIndex = 0; CurIndex < InfluencedTriangles.Num(); ++CurIndex)
218   Объявляет — const int32 TriIndex = InfluencedTriangles[CurIndex];
221   Объявляет — FVector2D TriUVs[3];
222   Объявляет — FVector2D UVMin(99999.9f, 99999.9f);
223   Объявляет — FVector2D UVMax(-99999.9f, -99999.9f);
224   Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
226     Объявляет — const int32 VertexIndex = Indices[TriIndex * 3 + TriVertexNum];
227     Записывает в TriUVs[TriVertexNum] значение FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVSet))
230     Объявляет — float U = TriUVs[TriVertexNum].X;
231     Объявляет — float V = TriUVs[TriVertexNum].Y;
233     Если (U < UVMin.X)
235       Записывает в UVMin.X значение U
237     Если (U > UVMax.X)
239       Записывает в UVMax.X значение U
241     Если (V < UVMin.Y)
243       Записывает в UVMin.Y значение V
245     Если (V > UVMax.Y)
247       Записывает в UVMax.Y значение V
253   Объявляет — FVector2D UVOffset(0.0f, 0.0f);
254   Если (UVMax.X > 1.0f)
256     Записывает в UVOffset.X значение -FMath::FloorToInt(UVMin.X)
258   Иначе
258     Если (UVMin.X < 0.0f)
260       Записывает в UVOffset.X значение 1.0f + FMath::FloorToInt(-UVMax.X)
263   Если (UVMax.Y > 1.0f)
265     Записывает в UVOffset.Y значение -FMath::FloorToInt(UVMin.Y)
267   Иначе
267     Если (UVMin.Y < 0.0f)
269       Записывает в UVOffset.Y значение 1.0f + FMath::FloorToInt(-UVMax.Y)
277   Объявляет — FVector2D TrianglePoints[3];
278   Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
280     Обновляет TriUVs[TriVertexNum].X операцией += с UVOffset.X
281     Обновляет TriUVs[TriVertexNum].Y операцией += с UVOffset.Y
283     Записывает в TrianglePoints[TriVertexNum].X значение TriUVs[TriVertexNum].X * Width
284     Записывает в TrianglePoints[TriVertexNum].Y значение TriUVs[TriVertexNum].Y * Height
287   Записывает в EachTri.V0_Pos значение TrianglePoints[0]
288   Записывает в EachTri.V0_UV значение TriUVs[0]
289   Записывает в EachTri.V0_Color значение FLinearColor::Black
290   Записывает в EachTri.V1_Pos значение TrianglePoints[1]
291   Записывает в EachTri.V1_UV значение TriUVs[1]
292   Записывает в EachTri.V1_Color значение FLinearColor::Black
293   Записывает в EachTri.V2_Pos значение TrianglePoints[2]
294   Записывает в EachTri.V2_UV значение TriUVs[2]
295   Записывает в EachTri.V2_Color значение FLinearColor::Black
296   Вызывает TriList.Add(EachTri)
299 Объявляет — FCanvasTriangleItem TriItem(TriList, RenderTargetResource);
300 Записывает в TriItem.BlendMode значение SE_BLEND_Opaque
302 Вызывает Canvas.DrawItem(TriItem)
304 Вызывает Canvas.Flush_GameThread(true)
309 Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand5)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {}); })
316 Возвращает RetVal
```

<a id="sym-1060869"></a>

## TexturePaintHelpers::GenerateSeamMask::__anon3acff5ee0202

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 311 · function

```
TexturePaintHelpers::GenerateSeamMask::__anon3acff5ee0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [RenderTargetResource]
312 Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {})
```

<a id="sym-1060870"></a>

## TexturePaintHelpers::GetMaxSupportedBytesPerPixelForPainting

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 319 · function

```
int32 TexturePaintHelpers::GetMaxSupportedBytesPerPixelForPainting()
```

AST · строки 319–322

```
321 Возвращает GPixelFormats[GetTempUncompressedTexturePixelFormat()].BlockBytes
```

<a id="sym-1060871"></a>

## TexturePaintHelpers::GetTempUncompressedTexturePixelFormat

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 324 · function

```
EPixelFormat TexturePaintHelpers::GetTempUncompressedTexturePixelFormat()
```

AST · строки 324–327

```
326 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-1060872"></a>

## TexturePaintHelpers::CreateTempUncompressedTexture

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 329 · function

```
UTexture2D * TexturePaintHelpers::CreateTempUncompressedTexture(UTexture2D * SourceTexture)
```

AST · строки 329–373

```
331 Вызывает check(SourceTexture->Source.IsValid())
334 Объявляет — TArray64<uint8> RawData;
335 Вызывает SourceTexture->Source.GetMipData(RawData, 0)
338 Объявляет — const int32 Width = SourceTexture->Source.GetSizeX();
339 Объявляет — const int32 Height = SourceTexture->Source.GetSizeY();
340 Объявляет — const bool bUseSRGB = SourceTexture->SRGB;
342 Вызывает check(Width > 0 && Height > 0 && RawData.Num() > 0)
345 Объявляет — UTexture2D* NewTexture2D = UTexture2D::CreateTransient(Width, Height, GetTempUncompressedTexturePixelFormat());
348 Объявляет — uint8* MipData = (uint8*)NewTexture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
349 Цикл — for (int32 y = 0; y < Height; y++)
351   Объявляет — uint8* DestPtr = &MipData[(Height - 1 - y) * Width * sizeof(FColor)];
352   Объявляет — const FColor* SrcPtr = &((FColor*)(RawData.GetData()))[(Height - 1 - y) * Width];
353   Цикл — for (int32 x = 0; x < Width; x++)
355     Записывает в *DestPtr++ значение SrcPtr->B
356     Записывает в *DestPtr++ значение SrcPtr->G
357     Записывает в *DestPtr++ значение SrcPtr->R
358     Записывает в *DestPtr++ значение SrcPtr->A
359     Операция — SrcPtr++
362 Вызывает NewTexture2D->GetPlatformData()->Mips[0].BulkData.Unlock()
365 Записывает в NewTexture2D->SRGB значение bUseSRGB
366 Записывает в NewTexture2D->CompressionNone значение true
367 Записывает в NewTexture2D->MipGenSettings значение TMGS_NoMipmaps
368 Записывает в NewTexture2D->CompressionSettings значение TC_Default
371 Вызывает NewTexture2D->UpdateResource()
372 Возвращает NewTexture2D
```

<a id="sym-1060873"></a>

## TexturePaintHelpers::SetupInitialRenderTargetData

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 375 · function

```
void TexturePaintHelpers::SetupInitialRenderTargetData(UTexture2D * InTextureSource,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 375–403

```
377 Вызывает check(InTextureSource != nullptr)
378 Вызывает check(InRenderTarget != nullptr)
380 Если (InTextureSource->Source.IsValid())
387   Объявляет — UTexture2D* TempSourceArtTexture = CreateTempUncompressedTexture(InTextureSource);
388   Вызывает check(TempSourceArtTexture != nullptr)
391   Вызывает CopyTextureToRenderTargetTexture(TempSourceArtTexture, InRenderTarget, GEditor->GetEditorWorldContext().World()->GetFeatureLevel())
396 Иначе
400   Вызывает check(InTextureSource->IsFullyStreamedIn())
401   Вызывает CopyTextureToRenderTargetTexture(InTextureSource, InRenderTarget, GEditor->GetEditorWorldContext().World()->GetFeatureLevel())
```

<a id="sym-1060874"></a>

## TexturePaintHelpers::FindMaterialIndicesUsingTexture

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 405 · function

```
void TexturePaintHelpers::FindMaterialIndicesUsingTexture(const UTexture * Texture,const UMeshComponent * MeshComponent,TArray<int32> & OutIndices)
```

AST · строки 405–422

```
407 Вызывает checkf(Texture && MeshComponent, TEXT("Invalid Texture of MeshComponent"))
409 Объявляет — const int32 NumMaterials = MeshComponent->GetNumMaterials();
410 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
412   Объявляет — const UMaterialInterface* MaterialInterface = MeshComponent->GetMaterial(MaterialIndex);
413   Если (MaterialInterface)
415     Объявляет — const bool bUsesTexture = DoesMaterialUseTexture(MaterialInterface, Texture);
416     Если (bUsesTexture)
418       Вызывает OutIndices.AddUnique(MaterialIndex)
```

<a id="sym-1060875"></a>

## TexturePaintHelpers::RetrieveMeshSectionsForTextures

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 424 · function

```
void TexturePaintHelpers::RetrieveMeshSectionsForTextures(const UMeshComponent * MeshComponent,int32 LODIndex,TArray<const UTexture * > Textures,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

AST · строки 424–437

```
427 Объявляет — TArray<int32> MaterialIndices;
428 Перебор — for (const UTexture* Texture : Textures)
430   Вызывает TexturePaintHelpers::FindMaterialIndicesUsingTexture(Texture, MeshComponent, MaterialIndices)
433 Если (MaterialIndices.Num())
435   Вызывает TexturePaintHelpers::RetrieveMeshSectionsForMaterialIndices(MeshComponent, LODIndex, MaterialIndices, OutSectionInfo)
```

<a id="sym-1060876"></a>

## TexturePaintHelpers::RetrieveMeshSectionsForMaterialIndices

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 439 · function

```
void TexturePaintHelpers::RetrieveMeshSectionsForMaterialIndices(const UMeshComponent * MeshComponent,int32 LODIndex,const TArray<int32> & MaterialIndices,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

AST · строки 439–482

```
441 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(MeshComponent))
443   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
445   Если (StaticMesh)
448     Вызывает check(StaticMeshComponent->GetStaticMesh()->GetNumLODs() > (int32)LODIndex)
449     Объявляет — const FStaticMeshLODResources& LODModel = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
450     Объявляет — const int32 NumSections = LODModel.Sections.Num();
452     Объявляет — FTexturePaintMeshSectionInfo Info;
453     Перебор — for ( const FStaticMeshSection& Section : LODModel.Sections)
455       Объявляет — const bool bSectionUsesTexture = MaterialIndices.Contains(Section.MaterialIndex);
456       Если (bSectionUsesTexture)
458         Записывает в Info.FirstIndex значение (Section.FirstIndex / 3)
459         Записывает в Info.LastIndex значение Info.FirstIndex + Section.NumTriangles
460         Вызывает OutSectionInfo.Add(Info)
465 Иначе
465   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<const USkeletalMeshComponent>(MeshComponent))
467     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
468     Если (SkeletalMesh)
470       Объявляет — const FSkeletalMeshRenderData* Resource = SkeletalMesh->GetResourceForRendering();
471       Вызывает checkf(Resource->LODRenderData.IsValidIndex(LODIndex), TEXT("Invalid index %i for LOD models in Skeletal Mesh"), LODIndex)
472       Объявляет — const FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[LODIndex];
473       Объявляет — FTexturePaintMeshSectionInfo Info;
474       Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
476         Записывает в Info.FirstIndex значение Section.BaseIndex
477         Записывает в Info.LastIndex значение (Section.BaseIndex / 3) + Section.NumTriangles
478         Вызывает OutSectionInfo.Add(Info)
```

<a id="sym-1060877"></a>

## TexturePaintHelpers::DoesMeshComponentUseTexture

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 484 · function

```
bool TexturePaintHelpers::DoesMeshComponentUseTexture(UMeshComponent * MeshComponent,UTexture * Texture)
```

AST · строки 484–489

```
486 Объявляет — TArray<UTexture*> UsedTextures;
487 Вызывает MeshComponent->GetUsedTextures(UsedTextures, EMaterialQualityLevel::High)
488 Возвращает UsedTextures.Contains(Texture)
```

<a id="sym-1060878"></a>

## TexturePaintHelpers::RetrieveTexturesForComponent

Source/Editor/MeshPaint/Private/TexturePaintHelpers.cpp, строка 491 · function

```
void TexturePaintHelpers::RetrieveTexturesForComponent(const UMeshComponent * Component,IMeshPaintGeometryAdapter * Adapter,TArray<FPaintableTexture> & OutTextures)
```

AST · строки 491–502

```
494 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
495 Вызывает Component->GetUsedMaterials(UsedMaterials)
497 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < UsedMaterials.Num(); ++MaterialIndex)
499   Объявляет — int32 OutDefaultIndex = 0;
500   Вызывает Adapter->QueryPaintableTextures(MaterialIndex, OutDefaultIndex, OutTextures)
```

<a id="sym-1060879"></a>

## FBaseMeshPaintGeometryAdapter::Initialize

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 21 · prototype

```
UE_API bool FBaseMeshPaintGeometryAdapter::Initialize()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060669)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-1060880"></a>

## FBaseMeshPaintGeometryAdapter::GetMeshVertices

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 22 · prototype

```
UE_API const TArray<FVector> & FBaseMeshPaintGeometryAdapter::GetMeshVertices() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060671)

<a id="sym-1060881"></a>

## FBaseMeshPaintGeometryAdapter::GetMeshIndices

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 23 · prototype

```
UE_API const TArray<uint32> & FBaseMeshPaintGeometryAdapter::GetMeshIndices() const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060672)

<a id="sym-1060882"></a>

## FBaseMeshPaintGeometryAdapter::GetVertexPosition

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 24 · prototype

```
UE_API void FBaseMeshPaintGeometryAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060673)

<a id="sym-1060883"></a>

## FBaseMeshPaintGeometryAdapter::SphereIntersectTriangles

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 25 · prototype

```
UE_API TArray<uint32> FBaseMeshPaintGeometryAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060674)

<a id="sym-1060884"></a>

## FBaseMeshPaintGeometryAdapter::GetInfluencedVertexIndices

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 26 · prototype

```
UE_API void FBaseMeshPaintGeometryAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060676)

<a id="sym-1060885"></a>

## FBaseMeshPaintGeometryAdapter::GetInfluencedVertexData

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 27 · prototype

```
UE_API void FBaseMeshPaintGeometryAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060677)

<a id="sym-1060886"></a>

## FBaseMeshPaintGeometryAdapter::SphereIntersectVertices

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 28 · prototype

```
UE_API TArray<FVector> FBaseMeshPaintGeometryAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-1061.md#sym-1060678)

<a id="sym-1060887"></a>

## FBaseMeshPaintGeometryAdapter::InitializeVertexData

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 31 · prototype

```
bool FBaseMeshPaintGeometryAdapter::InitializeVertexData()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060888"></a>

## FBaseMeshPaintGeometryAdapter::BuildOctree

Source/Editor/MeshPaint/Public/BaseMeshPaintGeometryAdapter.h, строка 33 · prototype

```
UE_API bool FBaseMeshPaintGeometryAdapter::BuildOctree()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060670)

<a id="sym-1060889"></a>

## IMeshPaintGeometryAdapter::Construct

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 20 · prototype

```
bool IMeshPaintGeometryAdapter::Construct(UMeshComponent * InComponent,int32 MeshLODIndex)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060890"></a>

## IMeshPaintGeometryAdapter::~IMeshPaintGeometryAdapter

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 23 · prototype

```
IMeshPaintGeometryAdapter::~IMeshPaintGeometryAdapter()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1060891"></a>

## IMeshPaintGeometryAdapter::Initialize

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 26 · prototype

```
bool IMeshPaintGeometryAdapter::Initialize()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060892"></a>

## IMeshPaintGeometryAdapter::OnAdded

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 29 · prototype

```
void IMeshPaintGeometryAdapter::OnAdded()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060893"></a>

## IMeshPaintGeometryAdapter::OnRemoved

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 32 · prototype

```
void IMeshPaintGeometryAdapter::OnRemoved()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060894"></a>

## IMeshPaintGeometryAdapter::IsValid

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 35 · prototype

```
bool IMeshPaintGeometryAdapter::IsValid() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060895"></a>

## IMeshPaintGeometryAdapter::SupportsTexturePaint

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 38 · prototype

```
bool IMeshPaintGeometryAdapter::SupportsTexturePaint() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060896"></a>

## IMeshPaintGeometryAdapter::SupportsVertexPaint

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 41 · prototype

```
bool IMeshPaintGeometryAdapter::SupportsVertexPaint() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060897"></a>

## IMeshPaintGeometryAdapter::LineTraceComponent

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 44 · prototype

```
bool IMeshPaintGeometryAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060898"></a>

## IMeshPaintGeometryAdapter::QueryPaintableTextures

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 47 · prototype

```
void IMeshPaintGeometryAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060899"></a>

## IMeshPaintGeometryAdapter::ApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 50 · prototype

```
void IMeshPaintGeometryAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060900"></a>

## IMeshPaintGeometryAdapter::AddReferencedObjects

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 53 · prototype

```
void IMeshPaintGeometryAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060901"></a>

## IMeshPaintGeometryAdapter::GetMeshVertices

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 56 · prototype

```
const TArray<FVector> & IMeshPaintGeometryAdapter::GetMeshVertices() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060902"></a>

## IMeshPaintGeometryAdapter::GetMeshIndices

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 59 · prototype

```
const TArray<uint32> & IMeshPaintGeometryAdapter::GetMeshIndices() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060903"></a>

## IMeshPaintGeometryAdapter::GetVertexPosition

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 62 · prototype

```
void IMeshPaintGeometryAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060904"></a>

## IMeshPaintGeometryAdapter::SetVertexColor

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 65 · prototype

```
void IMeshPaintGeometryAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060905"></a>

## IMeshPaintGeometryAdapter::GetTextureCoordinate

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 68 · prototype

```
void IMeshPaintGeometryAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060906"></a>

## IMeshPaintGeometryAdapter::GetVertexColor

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 71 · prototype

```
void IMeshPaintGeometryAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060907"></a>

## IMeshPaintGeometryAdapter::GetComponentToWorldMatrix

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 74 · prototype

```
FMatrix IMeshPaintGeometryAdapter::GetComponentToWorldMatrix() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060908"></a>

## IMeshPaintGeometryAdapter::PreEdit

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 77 · prototype

```
void IMeshPaintGeometryAdapter::PreEdit()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060909"></a>

## IMeshPaintGeometryAdapter::PostEdit

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 80 · prototype

```
void IMeshPaintGeometryAdapter::PostEdit()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060910"></a>

## IMeshPaintGeometryAdapter::DefaultApplyOrRemoveTextureOverride

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 83 · prototype

```
UE_API void IMeshPaintGeometryAdapter::DefaultApplyOrRemoveTextureOverride(UMeshComponent * InMeshComponent,UTexture * SourceTexture,UTexture * OverrideTexture)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060679)

Комментарий исходника

```
Default functionality for applying or remove a texture override
```

<a id="sym-1060911"></a>

## IMeshPaintGeometryAdapter::DefaultQueryPaintableTextures

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 86 · prototype

```
UE_API void IMeshPaintGeometryAdapter::DefaultQueryPaintableTextures(int32 MaterialIndex,const UMeshComponent * MeshComponent,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060680)

Комментарий исходника

```
Default functionality for querying textures from a mesh component which are suitable for texture painting
```

<a id="sym-1060912"></a>

## IMeshPaintGeometryAdapter::SphereIntersectTriangles

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 89 · prototype

```
TArray<uint32> IMeshPaintGeometryAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060913"></a>

## IMeshPaintGeometryAdapter::GetInfluencedVertexIndices

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 92 · prototype

```
void IMeshPaintGeometryAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060914"></a>

## IMeshPaintGeometryAdapter::GetInfluencedVertexData

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 95 · prototype

```
void IMeshPaintGeometryAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060915"></a>

## IMeshPaintGeometryAdapter::SphereIntersectVertices

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapter.h, строка 98 · prototype

```
TArray<FVector> IMeshPaintGeometryAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060916"></a>

## IMeshPaintGeometryAdapterFactory::Construct

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapterFactory.h, строка 17 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> IMeshPaintGeometryAdapterFactory::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060917"></a>

## IMeshPaintGeometryAdapterFactory::InitializeAdapterGlobals

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapterFactory.h, строка 18 · prototype

```
void IMeshPaintGeometryAdapterFactory::InitializeAdapterGlobals()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060918"></a>

## IMeshPaintGeometryAdapterFactory::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapterFactory.h, строка 19 · prototype

```
void IMeshPaintGeometryAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060919"></a>

## IMeshPaintGeometryAdapterFactory::CleanupGlobals

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapterFactory.h, строка 20 · prototype

```
void IMeshPaintGeometryAdapterFactory::CleanupGlobals()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060920"></a>

## IMeshPaintGeometryAdapterFactory::~IMeshPaintGeometryAdapterFactory

Source/Editor/MeshPaint/Public/IMeshPaintGeometryAdapterFactory.h, строка 21 · prototype

```
IMeshPaintGeometryAdapterFactory::~IMeshPaintGeometryAdapterFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1060921"></a>

## IMeshPaintEdMode::IMeshPaintEdMode

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 29 · prototype

```
UE_API IMeshPaintEdMode::IMeshPaintEdMode()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060682)

Комментарий исходника

```
Constructor
```

<a id="sym-1060922"></a>

## IMeshPaintEdMode::~IMeshPaintEdMode

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 32 · prototype

```
UE_API IMeshPaintEdMode::~IMeshPaintEdMode()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060683)

Комментарий исходника

```
Destructor
```

<a id="sym-1060923"></a>

## IMeshPaintEdMode::Initialize

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 34 · prototype

```
void IMeshPaintEdMode::Initialize()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060924"></a>

## IMeshPaintEdMode::GetToolkit

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 35 · prototype

```
TSharedPtr<class FModeToolkit> IMeshPaintEdMode::GetToolkit()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060925"></a>

## IMeshPaintEdMode::AddReferencedObjects

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 38 · prototype

```
UE_API void IMeshPaintEdMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060684)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1060926"></a>

## IMeshPaintEdMode::GetReferencerName

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 39 · function

```
FString IMeshPaintEdMode::GetReferencerName() const
```

AST · строки 39–42

```
41 Возвращает "IMeshPaintEdMode"
```

<a id="sym-1060927"></a>

## IMeshPaintEdMode::UsesToolkits

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 45 · function

```
bool IMeshPaintEdMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1060928"></a>

## IMeshPaintEdMode::Enter

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 46 · prototype

```
UE_API void IMeshPaintEdMode::Enter()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060685)

<a id="sym-1060929"></a>

## IMeshPaintEdMode::Exit

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 47 · prototype

```
UE_API void IMeshPaintEdMode::Exit()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060687)

<a id="sym-1060930"></a>

## IMeshPaintEdMode::ProcessCapturedMouseMoves

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 48 · prototype

```
UE_API bool IMeshPaintEdMode::ProcessCapturedMouseMoves(FEditorViewportClient * InViewportClient,FViewport * InViewport,const TArrayView<FIntPoint> & CapturedMouseMoves)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060688)

<a id="sym-1060931"></a>

## IMeshPaintEdMode::StartTracking

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 49 · function

```
bool IMeshPaintEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1060932"></a>

## IMeshPaintEdMode::EndTracking

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 50 · prototype

```
UE_API bool IMeshPaintEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060689)

<a id="sym-1060933"></a>

## IMeshPaintEdMode::InputKey

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 51 · prototype

```
UE_API bool IMeshPaintEdMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060690)

<a id="sym-1060934"></a>

## IMeshPaintEdMode::PostUndo

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 52 · prototype

```
UE_API void IMeshPaintEdMode::PostUndo()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060698)

<a id="sym-1060935"></a>

## IMeshPaintEdMode::Render

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 53 · prototype

```
UE_API void IMeshPaintEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060699)

<a id="sym-1060936"></a>

## IMeshPaintEdMode::Select

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 54 · prototype

```
UE_API bool IMeshPaintEdMode::Select(AActor * InActor,bool bInSelected)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060700)

<a id="sym-1060937"></a>

## IMeshPaintEdMode::ActorSelectionChangeNotify

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 55 · prototype

```
UE_API void IMeshPaintEdMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060701)

<a id="sym-1060938"></a>

## IMeshPaintEdMode::AllowWidgetMove

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 56 · function

```
bool IMeshPaintEdMode::AllowWidgetMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1060939"></a>

## IMeshPaintEdMode::ShouldDrawWidget

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 57 · function

```
bool IMeshPaintEdMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1060940"></a>

## IMeshPaintEdMode::UsesTransformWidget

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 58 · function

```
bool IMeshPaintEdMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1060941"></a>

## IMeshPaintEdMode::Tick

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 59 · prototype

```
UE_API void IMeshPaintEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060702)

<a id="sym-1060942"></a>

## IMeshPaintEdMode::ProcessEditDelete

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 60 · prototype

```
UE_API bool IMeshPaintEdMode::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060704)

<a id="sym-1060943"></a>

## IMeshPaintEdMode::GetMeshPainter

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 64 · prototype

```
UE_API IMeshPainter * IMeshPaintEdMode::GetMeshPainter()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060703)

Комментарий исходника

```
Returns the mesh painter for this mode
```

<a id="sym-1060944"></a>

## IMeshPaintEdMode::OnPreSaveWorld

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 67 · prototype

```
UE_API void IMeshPaintEdMode::OnPreSaveWorld(UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060691)

Комментарий исходника

```
Called prior to saving a level
```

<a id="sym-1060945"></a>

## IMeshPaintEdMode::OnPostSaveWorld

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 70 · prototype

```
UE_API void IMeshPaintEdMode::OnPostSaveWorld(UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060692)

Комментарий исходника

```
Called after saving a level
```

<a id="sym-1060946"></a>

## IMeshPaintEdMode::OnPostImportAsset

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 73 · prototype

```
UE_API void IMeshPaintEdMode::OnPostImportAsset(UFactory * Factory,UObject * Object)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060693)

Комментарий исходника

```
Called when an asset has just been imported
```

<a id="sym-1060947"></a>

## IMeshPaintEdMode::OnPostReimportAsset

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 76 · prototype

```
UE_API void IMeshPaintEdMode::OnPostReimportAsset(UObject * Object,bool bSuccess)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060694)

Комментарий исходника

```
Called when an asset has just been reimported
```

<a id="sym-1060948"></a>

## IMeshPaintEdMode::OnAssetRemoved

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 79 · prototype

```
UE_API void IMeshPaintEdMode::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060695)

Комментарий исходника

```
Called when an asset is deleted
```

<a id="sym-1060949"></a>

## IMeshPaintEdMode::OnVRAction

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 82 · prototype

```
UE_API void IMeshPaintEdMode::OnVRAction(FEditorViewportClient & ViewportClient,class UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

Комментарий исходника

```
Called when the user presses a button on their motion controller device
```

<a id="sym-1060950"></a>

## IMeshPaintEdMode::OnObjectsReplaced

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 86 · prototype

```
UE_API void IMeshPaintEdMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060696)

Комментарий исходника

```
Called when rerunning a construction script causes objects to be replaced
```

<a id="sym-1060951"></a>

## IMeshPaintEdMode::OnResetViewMode

Source/Editor/MeshPaint/Public/IMeshPaintMode.h, строка 88 · prototype

```
UE_API void IMeshPaintEdMode::OnResetViewMode()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060697)

<a id="sym-1060952"></a>

## IMeshPainter::IMeshPainter

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 32 · prototype

```
UE_API IMeshPainter::IMeshPainter()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060705)

<a id="sym-1060953"></a>

## IMeshPainter::~IMeshPainter

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 33 · prototype

```
UE_API IMeshPainter::~IMeshPainter()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060706)

<a id="sym-1060954"></a>

## IMeshPainter::Render

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 36 · prototype

```
void IMeshPainter::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060955"></a>

## IMeshPainter::Tick

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 39 · prototype

```
UE_API void IMeshPainter::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060708)

Комментарий исходника

```
Base ticking functionality, keeps track of time and caches VR interactors
```

<a id="sym-1060956"></a>

## IMeshPainter::IsPainting

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 42 · function

```
bool IMeshPainter::IsPainting()
```

AST · строки 42–42

```
42 Возвращает bArePainting
```

<a id="sym-1060957"></a>

## IMeshPainter::RegisterCommands

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 45 · prototype

```
UE_API void IMeshPainter::RegisterCommands(TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060712)

Комментарий исходника

```
Registers a base set of commands for altering UBrushSettings
```

<a id="sym-1060958"></a>

## IMeshPainter::UnregisterCommands

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 48 · prototype

```
UE_API void IMeshPainter::UnregisterCommands(TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060713)

Комментарий исходника

```
Unregisters a base set of commands
```

<a id="sym-1060959"></a>

## IMeshPainter::Paint

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 51 · prototype

```
UE_API bool IMeshPainter::Paint(FViewport * Viewport,const FVector & InCameraOrigin,const FVector & InRayOrigin,const FVector & InRayDirection)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060714)

Комментарий исходника

```
'Normal' painting functionality, called when the user tries to paint on a mesh using the mouse
```

<a id="sym-1060960"></a>

## IMeshPainter::Paint

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 54 · prototype

```
UE_API bool IMeshPainter::Paint(FViewport * Viewport,const FVector & InCameraOrigin,const TArrayView<TPair<FVector,FVector>> & Rays)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060715)

Комментарий исходника

```
'Normal' painting functionality, called when the user tries to paint on a mesh using the mouse
```

<a id="sym-1060961"></a>

## IMeshPainter::InputKey

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 57 · prototype

```
UE_API bool IMeshPainter::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060716)

Комментарий исходника

```
Allows painter to act on specific key actions
```

<a id="sym-1060962"></a>

## IMeshPainter::FinishPainting

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 60 · prototype

```
UE_API void IMeshPainter::FinishPainting()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060717)

Комментарий исходника

```
If painting is in progress will propagate changes and cleanup the painting state
```

<a id="sym-1060963"></a>

## IMeshPainter::ActorSelected

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 63 · prototype

```
void IMeshPainter::ActorSelected(AActor * Actor)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060964"></a>

## IMeshPainter::ActorDeselected

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 65 · prototype

```
void IMeshPainter::ActorDeselected(AActor * Actor)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060965"></a>

## IMeshPainter::GetMeshAdapterForComponent

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 68 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> IMeshPainter::GetMeshAdapterForComponent(const UMeshComponent * Component)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060966"></a>

## IMeshPainter::AddReferencedObjects

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 71 · prototype

```
void IMeshPainter::AddReferencedObjects(FReferenceCollector & Collector)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060967"></a>

## IMeshPainter::GetBrushSettings

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 74 · prototype

```
UPaintBrushSettings * IMeshPainter::GetBrushSettings()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060968"></a>

## IMeshPainter::GetPainterSettings

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 77 · prototype

```
UMeshPaintSettings * IMeshPainter::GetPainterSettings()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060969"></a>

## IMeshPainter::GetWidget

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 80 · prototype

```
TSharedPtr<class SWidget> IMeshPainter::GetWidget()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060970"></a>

## IMeshPainter::GetHitResult

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 83 · prototype

```
const FHitResult IMeshPainter::GetHitResult(const FVector & Origin,const FVector & Direction)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060971"></a>

## IMeshPainter::Refresh

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 86 · prototype

```
void IMeshPainter::Refresh()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060972"></a>

## IMeshPainter::Reset

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 89 · prototype

```
void IMeshPainter::Reset()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060973"></a>

## IMeshPainter::PaintInternal

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 92 · prototype

```
bool IMeshPainter::PaintInternal(const FVector & InCameraOrigin,const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintAction PaintAction,float PaintStrength)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1060974"></a>

## IMeshPainter::RenderInteractors

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 95 · prototype

```
UE_API void IMeshPainter::RenderInteractors(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI,bool bRenderVertices,ESceneDepthPriorityGroup DepthGroup=SDPG_World)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060707)

Комментарий исходника

```
Renders viewport interactor widget
```

<a id="sym-1060975"></a>

## IMeshPainter::RenderInteractorWidget

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 98 · prototype

```
UE_API void IMeshPainter::RenderInteractorWidget(const FVector & InCameraOrigin,const FVector & InRayOrigin,const FVector & InRayDirection,FPrimitiveDrawInterface * PDI,EMeshPaintAction PaintAction,bool bRenderVertices,ESceneDepthPriorityGroup DepthGroup=SDPG_World)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060718)

Комментарий исходника

```
Functionality for rendering the interactor widget given its positional information and paint action
```

<a id="sym-1060976"></a>

## IMeshPainter::BeginTransaction

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 117 · prototype

```
UE_API void IMeshPainter::BeginTransaction(const FText Description)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060719)

Комментарий исходника

```
Begins and keeps track of an Editor transaction with the given Description
```

<a id="sym-1060977"></a>

## IMeshPainter::EndTransaction

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 119 · prototype

```
UE_API void IMeshPainter::EndTransaction()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060720)

Комментарий исходника

```
Ends the current transaction
```

<a id="sym-1060978"></a>

## IMeshPainter::ChangeBrushRadius

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 126 · prototype

```
UE_API void IMeshPainter::ChangeBrushRadius(float Multiplier)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060709)

Комментарий исходника

```
Change the brush radius by a percentage, multiplied by the given value.
```

<a id="sym-1060979"></a>

## IMeshPainter::ChangeBrushStrength

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 129 · prototype

```
UE_API void IMeshPainter::ChangeBrushStrength(float Multiplier)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060710)

Комментарий исходника

```
Change the brush radius by one increment, multiplied by the given value
```

<a id="sym-1060980"></a>

## IMeshPainter::ChangeBrushFalloff

Source/Editor/MeshPaint/Public/IMeshPainter.h, строка 132 · prototype

```
UE_API void IMeshPainter::ChangeBrushFalloff(float Multiplier)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060711)

Комментарий исходника

```
Change the brush radius by one increment, multiplied by the given value
```

<a id="sym-1060981"></a>

## FMeshPaintAdapterFactory::CreateAdapterForMesh

Source/Editor/MeshPaint/Public/MeshPaintAdapterFactory.h, строка 23 · prototype

```
UE_API TSharedPtr<class IMeshPaintGeometryAdapter> FMeshPaintAdapterFactory::CreateAdapterForMesh(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060736)

<a id="sym-1060982"></a>

## FMeshPaintAdapterFactory::InitializeAdapterGlobals

Source/Editor/MeshPaint/Public/MeshPaintAdapterFactory.h, строка 24 · prototype

```
UE_API void FMeshPaintAdapterFactory::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060737)

<a id="sym-1060983"></a>

## FMeshPaintAdapterFactory::AddReferencedObjectsGlobals

Source/Editor/MeshPaint/Public/MeshPaintAdapterFactory.h, строка 25 · prototype

```
UE_API void FMeshPaintAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060738)

<a id="sym-1060984"></a>

## FMeshPaintAdapterFactory::CleanupGlobals

Source/Editor/MeshPaint/Public/MeshPaintAdapterFactory.h, строка 26 · prototype

```
UE_API void FMeshPaintAdapterFactory::CleanupGlobals()
```

[Разбор связанной реализации](symbols-1061.md#sym-1060739)

<a id="sym-1060985"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 43 · prototype

```
DECLARE_DELEGATE_TwoParams(FPerVertexPaintAction,FPerVertexPaintActionArgs &,int32)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FPerVertexPaintAction,FPerVertexPaintActionArgs &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1060986"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 44 · prototype

```
DECLARE_DELEGATE_ThreeParams(FPerTrianglePaintAction,IMeshPaintGeometryAdapter *,int32,const int32[3])
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FPerTrianglePaintAction,IMeshPaintGeometryAdapter *,int32,const int32[3]). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1060987"></a>

## MeshPaintHelpers::RemoveInstanceVertexColors

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 50 · prototype

```
UE_API void MeshPaintHelpers::RemoveInstanceVertexColors(UObject * Obj)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060741)

Комментарий исходника

```
Removes vertex colors associated with the object
```

<a id="sym-1060988"></a>

## MeshPaintHelpers::RemoveComponentInstanceVertexColors

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 53 · prototype

```
UE_API void MeshPaintHelpers::RemoveComponentInstanceVertexColors(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060742)

Комментарий исходника

```
Removes vertex colors associated with the static mesh component
```

<a id="sym-1060989"></a>

## MeshPaintHelpers::PropagateColorsToRawMesh

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 56 · prototype

```
UE_API bool MeshPaintHelpers::PropagateColorsToRawMesh(UStaticMesh * StaticMesh,int32 LODIndex,FStaticMeshComponentLODInfo & ComponentLODInfo)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060743)

Комментарий исходника

```
Propagates per-instance vertex colors to the underlying Static Mesh for the given LOD Index
```

<a id="sym-1060990"></a>

## MeshPaintHelpers::GetVertexColorBufferSize

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 59 · prototype

```
UE_API uint32 MeshPaintHelpers::GetVertexColorBufferSize(UMeshComponent * MeshComponent,int32 LODIndex,bool bInstance)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060752)

Комментарий исходника

```
Retrieves the Vertex Color buffer size for the given LOD level in the Static Mesh
```

<a id="sym-1060991"></a>

## MeshPaintHelpers::GetVerticesForLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 62 · prototype

```
UE_API TArray<FVector> MeshPaintHelpers::GetVerticesForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060753)

Комментарий исходника

```
Retrieves the vertex positions from the given LOD level in the Static Mesh
```

<a id="sym-1060992"></a>

## MeshPaintHelpers::GetColorDataForLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 65 · prototype

```
UE_API TArray<FColor> MeshPaintHelpers::GetColorDataForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060754)

Комментарий исходника

```
Retrieves the vertex colors from the given LOD level in the Static Mesh
```

<a id="sym-1060993"></a>

## MeshPaintHelpers::GetInstanceColorDataForLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 68 · prototype

```
UE_API TArray<FColor> MeshPaintHelpers::GetInstanceColorDataForLOD(const UStaticMeshComponent * MeshComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060755)

Комментарий исходника

```
Retrieves the per-instance vertex colors from the given LOD level in the StaticMeshComponent
```

<a id="sym-1060994"></a>

## MeshPaintHelpers::SetInstanceColorDataForLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 71 · prototype

```
UE_API void MeshPaintHelpers::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const TArray<FColor> & Colors)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060756)

Комментарий исходника

```
Sets the specific (LOD Index) per-instance vertex colors for the given StaticMeshComponent to the supplied Color array
```

<a id="sym-1060995"></a>

## MeshPaintHelpers::SetInstanceColorDataForLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 74 · prototype

```
UE_API void MeshPaintHelpers::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060757)

Комментарий исходника

```
Sets the specific (LOD Index) per-instance vertex colors for the given StaticMeshComponent to a single Color value
```

<a id="sym-1060996"></a>

## MeshPaintHelpers::FillStaticMeshVertexColors

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 77 · prototype

```
UE_API void MeshPaintHelpers::FillStaticMeshVertexColors(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060758)

Комментарий исходника

```
Fills all vertex colors for all LODs found in the given mesh component with Fill Color
```

<a id="sym-1060997"></a>

## MeshPaintHelpers::FillSkeletalMeshVertexColors

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 78 · prototype

```
UE_API void MeshPaintHelpers::FillSkeletalMeshVertexColors(USkeletalMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060759)

<a id="sym-1060998"></a>

## MeshPaintHelpers::SetColorDataForLOD

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 81 · prototype

```
UE_API void MeshPaintHelpers::SetColorDataForLOD(USkeletalMesh * SkeletalMesh,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060760)

Комментарий исходника

```
Sets all vertex colors for a specific LOD level in the SkeletalMesh to FillColor
```

<a id="sym-1060999"></a>

## MeshPaintHelpers::ApplyFillWithMask

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 83 · prototype

```
UE_API void MeshPaintHelpers::ApplyFillWithMask(FColor & InOutColor,const FColor & MaskColor,const FColor & FillColor)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060761)

<a id="sym-1061000"></a>

## MeshPaintHelpers::ImportVertexColorsFromTexture

Source/Editor/MeshPaint/Public/MeshPaintHelpers.h, строка 86 · prototype

```
UE_API void MeshPaintHelpers::ImportVertexColorsFromTexture(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-1061.md#sym-1060762)

Комментарий исходника

```
Helper function to import Vertex Colors from a Texture to the specified MeshComponent (makes use of SImportVertexColorsOptions Widget)
```

