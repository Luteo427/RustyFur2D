# Записи 399001–400000

[По модулям](README.md) · [Предыдущий том](symbols-0399.md) · [Следующий том](symbols-0401.md)

<a id="sym-399001"></a>

## UNiagaraStackFunctionInput::IsSemanticChild

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 359 · prototype

```
bool UNiagaraStackFunctionInput::IsSemanticChild() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391392)

<a id="sym-399002"></a>

## UNiagaraStackFunctionInput::SetSemanticChild

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 360 · prototype

```
void UNiagaraStackFunctionInput::SetSemanticChild(bool IsSemanticChild)
```

[Разбор связанной реализации](symbols-0392.md#sym-391393)

<a id="sym-399003"></a>

## UNiagaraStackFunctionInput::GetSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 363 · prototype

```
void UNiagaraStackFunctionInput::GetSearchItems(TArray<FStackSearchItem> & SearchItems) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391394)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399004"></a>

## UNiagaraStackFunctionInput::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 365 · prototype

```
const FCollectedUsageData & UNiagaraStackFunctionInput::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399005"></a>

## UNiagaraStackFunctionInput::GetInlineDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 367 · prototype

```
ENiagaraStackEntryInlineDisplayMode UNiagaraStackFunctionInput::GetInlineDisplayMode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391396)

<a id="sym-399006"></a>

## UNiagaraStackFunctionInput::SetInlineDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 369 · prototype

```
void UNiagaraStackFunctionInput::SetInlineDisplayMode(ENiagaraStackEntryInlineDisplayMode InlineDisplayMode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391397)

<a id="sym-399007"></a>

## UNiagaraStackFunctionInput::OpenSourceAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 371 · prototype

```
bool UNiagaraStackFunctionInput::OpenSourceAsset() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391417)

<a id="sym-399008"></a>

## UNiagaraStackFunctionInput::SupportsCustomExpressions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 373 · prototype

```
bool UNiagaraStackFunctionInput::SupportsCustomExpressions() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391418)

<a id="sym-399009"></a>

## UNiagaraStackFunctionInput::GetAvailableScriptUsagesForSharedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 376 · prototype

```
void UNiagaraStackFunctionInput::GetAvailableScriptUsagesForSharedParameters(TArray<ENiagaraScriptUsage> & OutUsages) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391419)

Комментарий исходника

```
Gets available target script usages which can be used to create shared linked parameters.
```

<a id="sym-399010"></a>

## UNiagaraStackFunctionInput::GetSharedLinkedValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 379 · prototype

```
UNiagaraStackFunctionInput * UNiagaraStackFunctionInput::GetSharedLinkedValueInput()
```

[Разбор связанной реализации](symbols-0392.md#sym-391421)

Комментарий исходника

```
Gets a stack function input to display and edit a linked value, when this input is linked to a shared linked parameter, otherwise returns null
```

<a id="sym-399011"></a>

## UNiagaraStackFunctionInput::GetIsSharedLinkedValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 382 · function

```
bool UNiagaraStackFunctionInput::GetIsSharedLinkedValueInput() const
```

AST · строки 382–382

```
382 Возвращает bIsSharedLinkedValueInput
```

<a id="sym-399012"></a>

## UNiagaraStackFunctionInput::MoveValueToLinkedSharedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 386 · prototype

```
void UNiagaraStackFunctionInput::MoveValueToLinkedSharedParameter(TOptional<ENiagaraScriptUsage> LinkedSharedParameterTargetUsage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391422)

Комментарий исходника

```
Moves the current value of this input, to a shared parameter and then changes the value of this input to link to that new parameter.  If a target usage is provided
the shared input parameter will be added to that script, otherwise the shared parameter will be added to a transient parameter in the current script.
```

<a id="sym-399013"></a>

## UNiagaraStackFunctionInput::UnlinkFromSharedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 389 · prototype

```
void UNiagaraStackFunctionInput::UnlinkFromSharedParameter()
```

[Разбор связанной реализации](symbols-0392.md#sym-391423)

Комментарий исходника

```
Breaks the link to a shared parameter and copies the value of the shared parameter this input.
```

<a id="sym-399014"></a>

## UNiagaraStackFunctionInput::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 393 · prototype

```
void UNiagaraStackFunctionInput::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391255)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399015"></a>

## UNiagaraStackFunctionInput::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 394 · prototype

```
void UNiagaraStackFunctionInput::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391301)

<a id="sym-399016"></a>

## UNiagaraStackFunctionInput::UpdateRapidIterationParametersForAffectedScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 396 · prototype

```
bool UNiagaraStackFunctionInput::UpdateRapidIterationParametersForAffectedScripts(const uint8 * Data)
```

[Разбор связанной реализации](symbols-0392.md#sym-391349)

<a id="sym-399017"></a>

## UNiagaraStackFunctionInput::RemoveRapidIterationParametersForAffectedScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 397 · prototype

```
bool UNiagaraStackFunctionInput::RemoveRapidIterationParametersForAffectedScripts(bool bUpdateGraphGuidsForAffected=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391350)

<a id="sym-399018"></a>

## UNiagaraStackFunctionInput::ResolveDisplayNameArgument

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 398 · prototype

```
FString UNiagaraStackFunctionInput::ResolveDisplayNameArgument(const FString & InArg) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391311)

<a id="sym-399019"></a>

## UNiagaraStackFunctionInput::GetMaterialDynamicParamDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 399 · prototype

```
TOptional<float> UNiagaraStackFunctionInput::GetMaterialDynamicParamDefaultValue() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391314)

<a id="sym-399020"></a>

## UNiagaraStackFunctionInput::GetUpgradeDynamicInputVersionFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 400 · prototype

```
FStackIssueFixDelegate UNiagaraStackFunctionInput::GetUpgradeDynamicInputVersionFix()
```

[Разбор связанной реализации](symbols-0392.md#sym-391297)

<a id="sym-399021"></a>

## UNiagaraStackFunctionInput::SetIsSharedLinkedValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 403 · function

```
void UNiagaraStackFunctionInput::SetIsSharedLinkedValueInput(bool bInIsSharedLinkedValueInput)
```

Выполняет присваивание bIsSharedLinkedValueInput из bInIsSharedLinkedValueInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–403

```
403 Записывает в bIsSharedLinkedValueInput значение bInIsSharedLinkedValueInput
```

<a id="sym-399022"></a>

## UNiagaraStackFunctionInput::FInputValues::FInputValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 408 · function

```
UNiagaraStackFunctionInput::FInputValues::FInputValues()
```

AST · строки 408–410

```
409 Пустое тело функции.
```

<a id="sym-399023"></a>

## UNiagaraStackFunctionInput::FInputValues::HasEditableData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 412 · function

```
bool UNiagaraStackFunctionInput::FInputValues::HasEditableData() const
```

AST · строки 412–415

```
414 Возвращает Mode != EValueMode::None && Mode != EValueMode::InvalidOverride && Mode != EValueMode::UnsupportedDefault
```

<a id="sym-399024"></a>

## UNiagaraStackFunctionInput::RefreshValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 430 · prototype

```
void UNiagaraStackFunctionInput::RefreshValues()
```

[Разбор связанной реализации](symbols-0392.md#sym-391315)

Комментарий исходника

```
Refreshes the current values for this input from the state of the graph.
```

<a id="sym-399025"></a>

## UNiagaraStackFunctionInput::RefreshFromMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 433 · prototype

```
void UNiagaraStackFunctionInput::RefreshFromMetaData(TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391316)

Комментарий исходника

```
Refreshes additional state for this input which comes from input metadata.
```

<a id="sym-399026"></a>

## UNiagaraStackFunctionInput::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 436 · prototype

```
void UNiagaraStackFunctionInput::OnGraphChanged(const struct FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0392.md#sym-391398)

Комментарий исходника

```
Called whenever the graph which generated this input changes.
```

<a id="sym-399027"></a>

## UNiagaraStackFunctionInput::OnRapidIterationParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 439 · prototype

```
void UNiagaraStackFunctionInput::OnRapidIterationParametersChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391399)

Комментарий исходника

```
Called whenever rapid iteration parameters are changed for the script that owns the function that owns this input.
```

<a id="sym-399028"></a>

## UNiagaraStackFunctionInput::OnScriptSourceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 442 · prototype

```
void UNiagaraStackFunctionInput::OnScriptSourceChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391400)

Комментарий исходника

```
Called whenever the script source that owns the function that owns this input changes.
```

<a id="sym-399029"></a>

## UNiagaraStackFunctionInput::GetOverrideNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 445 · prototype

```
UNiagaraNodeParameterMapSet * UNiagaraStackFunctionInput::GetOverrideNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391401)

Комментарий исходника

```
Gets the graph node which owns the local overrides for the module that owns this input if it exists.
```

<a id="sym-399030"></a>

## UNiagaraStackFunctionInput::GetOrCreateOverrideNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 449 · prototype

```
UNiagaraNodeParameterMapSet & UNiagaraStackFunctionInput::GetOrCreateOverrideNode()
```

[Разбор связанной реализации](symbols-0392.md#sym-391402)

Комментарий исходника

```
Gets the graph node which owns the local overrides for the module that owns this input this input.  
This will create the node and add it to the graph if it doesn't exist.
```

<a id="sym-399031"></a>

## UNiagaraStackFunctionInput::GetOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 452 · prototype

```
UEdGraphPin * UNiagaraStackFunctionInput::GetOverridePin() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391403)

Комментарий исходника

```
Gets the pin on the override node which is associated with this input if it exists.
```

<a id="sym-399032"></a>

## UNiagaraStackFunctionInput::GetOrCreateOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 456 · prototype

```
UEdGraphPin & UNiagaraStackFunctionInput::GetOrCreateOverridePin()
```

[Разбор связанной реализации](symbols-0392.md#sym-391404)

Комментарий исходника

```
Gets the pin on the override node which is associated with this input.  If either the override node or
pin don't exist, they will be created.
```

<a id="sym-399033"></a>

## UNiagaraStackFunctionInput::GetDefaultDataInterfaceValueFromDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 458 · prototype

```
void UNiagaraStackFunctionInput::GetDefaultDataInterfaceValueFromDefaultPin(UEdGraphPin * DefaultPin,UNiagaraStackFunctionInput::FInputValues & InInputValues) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391405)

<a id="sym-399034"></a>

## UNiagaraStackFunctionInput::GetDefaultObjectAssetValueFromDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 460 · prototype

```
void UNiagaraStackFunctionInput::GetDefaultObjectAssetValueFromDefaultPin(UEdGraphPin * DefaultPin,UNiagaraStackFunctionInput::FInputValues & InInputValues) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391406)

<a id="sym-399035"></a>

## UNiagaraStackFunctionInput::GetDefaultLocalValueFromDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 462 · prototype

```
void UNiagaraStackFunctionInput::GetDefaultLocalValueFromDefaultPin(UEdGraphPin * DefaultPin,UNiagaraStackFunctionInput::FInputValues & InInputValues) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391407)

<a id="sym-399036"></a>

## UNiagaraStackFunctionInput::GetDefaultLinkedParameterOrLinkedFunctionFromDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 464 · prototype

```
void UNiagaraStackFunctionInput::GetDefaultLinkedParameterOrLinkedFunctionFromDefaultPin(UEdGraphPin * DefaultPin,UNiagaraStackFunctionInput::FInputValues & InInputValues) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391408)

<a id="sym-399037"></a>

## UNiagaraStackFunctionInput::UpdateValuesFromScriptDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 466 · prototype

```
void UNiagaraStackFunctionInput::UpdateValuesFromScriptDefaults(FInputValues & InInputValues) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391409)

<a id="sym-399038"></a>

## UNiagaraStackFunctionInput::UpdateValuesFromOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 468 · prototype

```
void UNiagaraStackFunctionInput::UpdateValuesFromOverridePin(const FInputValues & OldInputValues,FInputValues & NewInputValues,UEdGraphPin & InOverridePin) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391413)

<a id="sym-399039"></a>

## UNiagaraStackFunctionInput::RemoveNodesForOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 471 · prototype

```
void UNiagaraStackFunctionInput::RemoveNodesForOverridePin(UEdGraphPin & OverridePin)
```

[Разбор связанной реализации](symbols-0392.md#sym-391415)

Комментарий исходника

```
Removes all nodes connected to the override pin which provide it's value.
```

<a id="sym-399040"></a>

## UNiagaraStackFunctionInput::RemoveOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 474 · prototype

```
void UNiagaraStackFunctionInput::RemoveOverridePin()
```

[Разбор связанной реализации](symbols-0392.md#sym-391416)

Комментарий исходника

```
Remove the override pin and all nodes connected to it.
```

<a id="sym-399041"></a>

## UNiagaraStackFunctionInput::IsRapidIterationCandidate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 477 · prototype

```
bool UNiagaraStackFunctionInput::IsRapidIterationCandidate() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391344)

Комментарий исходника

```
Determine if the values in this input are possibly under the control of the rapid iteration array on the script.
```

<a id="sym-399042"></a>

## UNiagaraStackFunctionInput::CreateRapidIterationVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 479 · prototype

```
FNiagaraVariable UNiagaraStackFunctionInput::CreateRapidIterationVariable(const FName & InName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391358)

<a id="sym-399043"></a>

## UNiagaraStackFunctionInput::OnMessageManagerRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 482 · prototype

```
void UNiagaraStackFunctionInput::OnMessageManagerRefresh(const TArray<TSharedRef<const INiagaraMessage>> & NewMessages)
```

[Разбор связанной реализации](symbols-0392.md#sym-391359)

Комментарий исходника

```
Handles the message manager refreshing messages.
```

<a id="sym-399044"></a>

## UNiagaraStackFunctionInput::GetCurrentChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 484 · prototype

```
void UNiagaraStackFunctionInput::GetCurrentChangeIds(FGuid & OutOwningGraphChangeId,FGuid & OutFunctionGraphChangeId) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391285)

<a id="sym-399045"></a>

## UNiagaraStackFunctionInput::FindConversionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 486 · prototype

```
UNiagaraScript * UNiagaraStackFunctionInput::FindConversionScript(const FNiagaraTypeDefinition & FromType,TMap<FNiagaraTypeDefinition,UNiagaraScript * > & ConversionScriptCache,bool bIncludeConversionScripts) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391327)

<a id="sym-399046"></a>

## UNiagaraStackFunctionInput::FilterInlineChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 488 · prototype

```
bool UNiagaraStackFunctionInput::FilterInlineChildren(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391286)

<a id="sym-399047"></a>

## UNiagaraStackFunctionInput::FilterForVisibleCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 489 · prototype

```
bool UNiagaraStackFunctionInput::FilterForVisibleCondition(const UNiagaraStackEntry & NiagaraStackEntry) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391287)

<a id="sym-399048"></a>

## UNiagaraStackFunctionInput::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 490 · prototype

```
bool UNiagaraStackFunctionInput::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391288)

<a id="sym-399049"></a>

## UNiagaraStackFunctionInput::FilterForIsInlineEditConditionToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 491 · prototype

```
bool UNiagaraStackFunctionInput::FilterForIsInlineEditConditionToggle(const UNiagaraStackEntry & NiagaraStackEntry) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391289)

<a id="sym-399050"></a>

## UNiagaraStackFunctionInput::ReportScriptVersionChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 493 · prototype

```
void UNiagaraStackFunctionInput::ReportScriptVersionChange() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391290)

<a id="sym-399051"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInput.h, строка 643 · function

```
uint32 GetTypeHash(const UNiagaraStackFunctionInput::FNiagaraAvailableParameterInfo & ParameterInfo)
```

Возвращает результат GetTypeHash с аргументами ParameterInfo.Variable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает GetTypeHash(ParameterInfo.Variable)
```

<a id="sym-399052"></a>

## FNiagaraStackFunctionInputCondition::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 16 · prototype

```
void FNiagaraStackFunctionInputCondition::Initialize(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391424)

<a id="sym-399053"></a>

## FNiagaraStackFunctionInputCondition::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 22 · prototype

```
void FNiagaraStackFunctionInputCondition::Refresh(const FNiagaraInputConditionMetadata & InputCondition,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391425)

<a id="sym-399054"></a>

## FNiagaraStackFunctionInputCondition::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 24 · prototype

```
bool FNiagaraStackFunctionInputCondition::IsValid() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391426)

<a id="sym-399055"></a>

## FNiagaraStackFunctionInputCondition::GetConditionIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 26 · prototype

```
bool FNiagaraStackFunctionInputCondition::GetConditionIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391427)

<a id="sym-399056"></a>

## FNiagaraStackFunctionInputCondition::CanSetConditionIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 28 · prototype

```
bool FNiagaraStackFunctionInputCondition::CanSetConditionIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391429)

<a id="sym-399057"></a>

## FNiagaraStackFunctionInputCondition::SetConditionIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 30 · prototype

```
void FNiagaraStackFunctionInputCondition::SetConditionIsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391430)

<a id="sym-399058"></a>

## FNiagaraStackFunctionInputCondition::GetConditionInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 32 · prototype

```
FName FNiagaraStackFunctionInputCondition::GetConditionInputName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391431)

<a id="sym-399059"></a>

## FNiagaraStackFunctionInputCondition::GetConditionInputType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 34 · prototype

```
FNiagaraTypeDefinition FNiagaraStackFunctionInputCondition::GetConditionInputType() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391432)

<a id="sym-399060"></a>

## FNiagaraStackFunctionInputCondition::GetConditionInputMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackFunctionInputCondition.h, строка 36 · prototype

```
TOptional<FNiagaraVariableMetaData> FNiagaraStackFunctionInputCondition::GetConditionInputMetaData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391433)

<a id="sym-399061"></a>

## FNiagaraStackGraphUtilities::MakeLinkTo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 42 · prototype

```
void FNiagaraStackGraphUtilities::MakeLinkTo(UEdGraphPin * PinA,UEdGraphPin * PinB)
```

[Разбор связанной реализации](symbols-0392.md#sym-391436)

<a id="sym-399062"></a>

## FNiagaraStackGraphUtilities::BreakAllPinLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 43 · prototype

```
void FNiagaraStackGraphUtilities::BreakAllPinLinks(UEdGraphPin * PinA)
```

[Разбор связанной реализации](symbols-0392.md#sym-391437)

<a id="sym-399063"></a>

## FNiagaraStackGraphUtilities::RelayoutGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 45 · prototype

```
void FNiagaraStackGraphUtilities::RelayoutGraph(UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-0392.md#sym-391438)

<a id="sym-399064"></a>

## FNiagaraStackGraphUtilities::ConnectPinToInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 47 · prototype

```
void FNiagaraStackGraphUtilities::ConnectPinToInputNode(UEdGraphPin & Pin,UNiagaraNodeInput & InputNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391439)

<a id="sym-399065"></a>

## FNiagaraStackGraphUtilities::GetParameterMapInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 49 · prototype

```
UEdGraphPin * FNiagaraStackGraphUtilities::GetParameterMapInputPin(UNiagaraNode & Node)
```

[Разбор связанной реализации](symbols-0392.md#sym-391442)

<a id="sym-399066"></a>

## FNiagaraStackGraphUtilities::GetParameterMapInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 51 · prototype

```
const UEdGraphPin * FNiagaraStackGraphUtilities::GetParameterMapInputPin(const UNiagaraNode & Node)
```

[Разбор связанной реализации](symbols-0392.md#sym-391443)

<a id="sym-399067"></a>

## FNiagaraStackGraphUtilities::GetParameterMapOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 53 · prototype

```
UEdGraphPin * FNiagaraStackGraphUtilities::GetParameterMapOutputPin(UNiagaraNode & Node)
```

[Разбор связанной реализации](symbols-0392.md#sym-391444)

<a id="sym-399068"></a>

## FNiagaraStackGraphUtilities::GetOrderedModuleNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 55 · prototype

```
void FNiagaraStackGraphUtilities::GetOrderedModuleNodes(UNiagaraNodeOutput & OutputNode,TArray<UNiagaraNodeFunctionCall * > & ModuleNodes)
```

[Разбор связанной реализации](symbols-0392.md#sym-391445)

<a id="sym-399069"></a>

## FNiagaraStackGraphUtilities::GetAllModuleNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 56 · prototype

```
TArray<UNiagaraNodeFunctionCall * > FNiagaraStackGraphUtilities::GetAllModuleNodes(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391446)

<a id="sym-399070"></a>

## FNiagaraStackGraphUtilities::GetAllModuleNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 57 · prototype

```
TArray<UNiagaraNodeFunctionCall * > FNiagaraStackGraphUtilities::GetAllModuleNodes(UNiagaraGraph * Graph)
```

[Разбор связанной реализации](symbols-0392.md#sym-391447)

<a id="sym-399071"></a>

## FNiagaraStackGraphUtilities::GetAllSimStagesModuleNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 59 · prototype

```
TArray<UNiagaraNodeFunctionCall * > FNiagaraStackGraphUtilities::GetAllSimStagesModuleNodes(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391448)

<a id="sym-399072"></a>

## FNiagaraStackGraphUtilities::GetAllEventHandlerModuleNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 60 · prototype

```
TArray<UNiagaraNodeFunctionCall * > FNiagaraStackGraphUtilities::GetAllEventHandlerModuleNodes(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391449)

<a id="sym-399073"></a>

## FNiagaraStackGraphUtilities::GetPreviousModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 62 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::GetPreviousModuleNode(UNiagaraNodeFunctionCall & CurrentNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391450)

<a id="sym-399074"></a>

## FNiagaraStackGraphUtilities::GetNextModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 64 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::GetNextModuleNode(UNiagaraNodeFunctionCall & CurrentNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391451)

<a id="sym-399075"></a>

## FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 66 · prototype

```
UNiagaraNodeOutput * FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(UNiagaraNode & StackNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391453)

<a id="sym-399076"></a>

## FNiagaraStackGraphUtilities::GetOutputNodeUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 68 · prototype

```
ENiagaraScriptUsage FNiagaraStackGraphUtilities::GetOutputNodeUsage(const UNiagaraNode & StackNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391454)

<a id="sym-399077"></a>

## FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 70 · prototype

```
const UNiagaraNodeOutput * FNiagaraStackGraphUtilities::GetEmitterOutputNodeForStackNode(const UNiagaraNode & StackNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391455)

<a id="sym-399078"></a>

## FNiagaraStackGraphUtilities::GetEmitterInputNodeForStackNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 72 · prototype

```
UNiagaraNodeInput * FNiagaraStackGraphUtilities::GetEmitterInputNodeForStackNode(UNiagaraNode & StackNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391458)

<a id="sym-399079"></a>

## FNiagaraStackGraphUtilities::CheckForDeprecatedScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 74 · prototype

```
void FNiagaraStackGraphUtilities::CheckForDeprecatedScriptVersion(UNiagaraNodeFunctionCall * InputFunctionCallNode,const FString & StackEditorDataKey,UNiagaraStackEntry::FStackIssueFixDelegate VersionUpgradeFix,TArray<UNiagaraStackEntry::FStackIssue> & OutIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391460)

<a id="sym-399080"></a>

## FNiagaraStackGraphUtilities::CheckForDeprecatedEmitterVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 75 · prototype

```
void FNiagaraStackGraphUtilities::CheckForDeprecatedEmitterVersion(TSharedPtr<FNiagaraEmitterViewModel> ViewModel,const FString & StackEditorDataKey,UNiagaraStackEntry::FStackIssueFixDelegate VersionUpgradeFix,TArray<UNiagaraStackEntry::FStackIssue> & OutIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391461)

<a id="sym-399081"></a>

## FNiagaraStackGraphUtilities::FStackNodeGroup::GetAllNodesInGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 81 · prototype

```
void FNiagaraStackGraphUtilities::FStackNodeGroup::GetAllNodesInGroup(TArray<UNiagaraNode * > & OutAllNodes) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391463)

<a id="sym-399082"></a>

## FNiagaraStackGraphUtilities::GetStackNodeGroups

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 84 · prototype

```
void FNiagaraStackGraphUtilities::GetStackNodeGroups(UNiagaraNode & StackNode,TArray<FStackNodeGroup> & OutStackNodeGroups)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-0388.md#sym-387167) · [строка 43](symbols-0388.md#sym-387627) · [строка 678](symbols-0390.md#sym-389654) · [строка 3510](symbols-0391.md#sym-390964)

<a id="sym-399083"></a>

## FNiagaraStackGraphUtilities::DisconnectStackNodeGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 86 · prototype

```
void FNiagaraStackGraphUtilities::DisconnectStackNodeGroup(const FStackNodeGroup & DisconnectGroup,const FStackNodeGroup & PreviousGroup,const FStackNodeGroup & NextGroup)
```

[Разбор связанной реализации](symbols-0392.md#sym-391465)

<a id="sym-399084"></a>

## FNiagaraStackGraphUtilities::ConnectStackNodeGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 88 · prototype

```
void FNiagaraStackGraphUtilities::ConnectStackNodeGroup(const FStackNodeGroup & ConnectGroup,const FStackNodeGroup & NewPreviousGroup,const FStackNodeGroup & NewNextGroup)
```

[Разбор связанной реализации](symbols-0392.md#sym-391466)

<a id="sym-399085"></a>

## FNiagaraStackGraphUtilities::InitializeStackFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 90 · prototype

```
void FNiagaraStackGraphUtilities::InitializeStackFunctionInputs(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel,UNiagaraStackEditorData & StackEditorData,UNiagaraNodeFunctionCall & ModuleNode,UNiagaraNodeFunctionCall & InputFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391469)

<a id="sym-399086"></a>

## FNiagaraStackGraphUtilities::InitializeStackFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 92 · prototype

```
void FNiagaraStackGraphUtilities::InitializeStackFunctionInput(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel,UNiagaraStackEditorData & StackEditorData,UNiagaraNodeFunctionCall & ModuleNode,UNiagaraNodeFunctionCall & InputFunctionCallNode,FName InputName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391470)

<a id="sym-399087"></a>

## FNiagaraStackGraphUtilities::StackKeys::GenerateStackFunctionInputEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 96 · prototype

```
FString FNiagaraStackGraphUtilities::StackKeys::GenerateStackFunctionInputEditorDataKey(const UNiagaraNodeFunctionCall & FunctionCallNode,FNiagaraParameterHandle InputParameterHandle)
```

[Разбор связанной реализации](symbols-0392.md#sym-391472)

<a id="sym-399088"></a>

## FNiagaraStackGraphUtilities::StackKeys::GenerateStackModuleEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 97 · prototype

```
FString FNiagaraStackGraphUtilities::StackKeys::GenerateStackModuleEditorDataKey(const UNiagaraNodeFunctionCall & ModuleNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391473)

<a id="sym-399089"></a>

## FNiagaraStackGraphUtilities::StackKeys::GenerateStackRendererEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 98 · prototype

```
FString FNiagaraStackGraphUtilities::StackKeys::GenerateStackRendererEditorDataKey(const UNiagaraRendererProperties & Renderer)
```

[Разбор связанной реализации](symbols-0392.md#sym-391474)

<a id="sym-399090"></a>

## FNiagaraStackGraphUtilities::StackContextResolution

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 102 · prototype

```
TArray<FName> FNiagaraStackGraphUtilities::StackContextResolution(FVersionedNiagaraEmitter OwningEmitter,UNiagaraNodeOutput * OutputNodeInChain)
```

[Разбор связанной реализации](symbols-0392.md#sym-391456)

<a id="sym-399091"></a>

## FNiagaraStackGraphUtilities::BuildParameterMapHistoryWithStackContextResolution

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 103 · prototype

```
void FNiagaraStackGraphUtilities::BuildParameterMapHistoryWithStackContextResolution(FVersionedNiagaraEmitter OwningEmitter,UNiagaraNodeOutput * OutputNodeInChain,UNiagaraNode * NodeToVisit,TArray<FNiagaraParameterMapHistory> & OutHistories,bool bRecursive=true,bool bFilterForCompilation=true)
```

[Разбор связанной реализации](symbols-0392.md#sym-391457)

<a id="sym-399092"></a>

## FNiagaraStackGraphUtilities::GatherInputRelationsForStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 115 · prototype

```
void FNiagaraStackGraphUtilities::GatherInputRelationsForStack(FInputDataCollection & State,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391484)

<a id="sym-399093"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputsLegacy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 124 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputsLegacy(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputVariables,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391478)

Комментарий исходника

```
Returns the input pins for the given function call node. Try not to use this method if possible and use the version that accepts a FCompileConstantResolver parameter. This method should only be used if the current context is completely outside of any system or emitter (e.g. inside the graph editor itself) and constants cannot be resolved at all.
```

<a id="sym-399094"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputsLegacy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 127 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputsLegacy(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputVariables,TSet<FNiagaraVariable> & OutHiddenVariables,FCompileConstantResolver ConstantResolver,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391476)

Комментарий исходника

```
Returns the input pins for the given function call node.
```

<a id="sym-399095"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputsLegacy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 128 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputsLegacy(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputVariables,FCompileConstantResolver ConstantResolver,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391477)

<a id="sym-399096"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 131 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputs(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputVariables,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391483)

Комментарий исходника

```
Returns the input pins for the given function call node. Try not to use this method if possible and use the version that accepts a FCompileConstantResolver parameter. This method should only be used if the current context is completely outside of any system or emitter (e.g. inside the graph editor itself) and constants cannot be resolved at all.
```

<a id="sym-399097"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 134 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputs(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputVariables,TSet<FNiagaraVariable> & OutHiddenVariables,FCompileConstantResolver ConstantResolver,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391481)

Комментарий исходника

```
Returns the input pins for the given function call node.
```

<a id="sym-399098"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 135 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputs(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<FNiagaraVariable> & OutInputVariables,FCompileConstantResolver ConstantResolver,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled=false)
```

[Разбор связанной реализации](symbols-0392.md#sym-391482)

<a id="sym-399099"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputPinsWithoutCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 138 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionInputPinsWithoutCache(const UNiagaraNodeFunctionCall & FunctionCallNode,TConstArrayView<FNiagaraVariable> StaticVars,TArray<const UEdGraphPin * > & OutInputPins,const FCompileConstantResolver & ConstantResolver,ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled,bool bFilterForCompilation)
```

[Разбор связанной реализации](symbols-0392.md#sym-391489)

Комментарий исходника

```
Returns the input pins for the given function call node.  Bypasses the module level caching of this data and generates it each call.
```

<a id="sym-399100"></a>

## FNiagaraStackGraphUtilities::ExtractInputPinsFromHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 147 · prototype

```
void FNiagaraStackGraphUtilities::ExtractInputPinsFromHistory(FNiagaraParameterMapHistory & History,UEdGraph * FunctionGraph,FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions Options,TArray<const UEdGraphPin * > & OutPins)
```

[Разбор связанной реализации](symbols-0392.md#sym-391475)

<a id="sym-399101"></a>

## FNiagaraStackGraphUtilities::GetAllOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 149 · prototype

```
TArray<UNiagaraNodeOutput * > FNiagaraStackGraphUtilities::GetAllOutputNodes(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391490)

<a id="sym-399102"></a>

## FNiagaraStackGraphUtilities::FInputDataCacheKey::FInputDataCacheKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 165 · function

```
FNiagaraStackGraphUtilities::FInputDataCacheKey::FInputDataCacheKey(FGuid InNodeGuid,FGuid InVariableGuid)
```

AST · строки 165–165

```
165 Инициализирует — : NodeGuid(InNodeGuid), VariableGuid(InVariableGuid)
165 Пустое тело функции.
```

<a id="sym-399103"></a>

## FNiagaraStackGraphUtilities::FInputDataCacheKey::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 170 · function

```
bool FNiagaraStackGraphUtilities::FInputDataCacheKey::operator ==(const FInputDataCacheKey & OtherKey) const
```

AST · строки 170–173

```
172 Возвращает NodeGuid == OtherKey.NodeGuid && VariableGuid == OtherKey.VariableGuid
```

<a id="sym-399104"></a>

## FNiagaraStackGraphUtilities::FInputDataCacheKey::operator !=

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 175 · function

```
bool FNiagaraStackGraphUtilities::FInputDataCacheKey::operator !=(const FInputDataCacheKey & OtherKey) const
```

AST · строки 175–178

```
177 Возвращает !(*this == OtherKey)
```

<a id="sym-399105"></a>

## FNiagaraStackGraphUtilities::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 181 · function

```
uint32 FNiagaraStackGraphUtilities::GetTypeHash(const FInputDataCacheKey & InputDataCacheKey)
```

AST · строки 181–187

```
183 Объявляет — uint32 Hash = 0;
184 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InputDataCacheKey.NodeGuid))
185 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InputDataCacheKey.VariableGuid))
186 Возвращает Hash
```

<a id="sym-399106"></a>

## FNiagaraStackGraphUtilities::FindModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 189 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::FindModuleNode(FGuid ModuleNodeGuid,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391491)

<a id="sym-399107"></a>

## FNiagaraStackGraphUtilities::FindAssignmentNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 190 · prototype

```
UNiagaraNodeAssignment * FNiagaraStackGraphUtilities::FindAssignmentNode(FGuid AssignmentNodeGuid,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391496)

<a id="sym-399108"></a>

## FNiagaraStackGraphUtilities::FindDynamicInputNodeForInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 191 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::FindDynamicInputNodeForInput(UNiagaraNodeFunctionCall & OwningFunctionNode,FName UnaliasedParameterName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391492)

<a id="sym-399109"></a>

## FNiagaraStackGraphUtilities::FindFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 193 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::FindFunctionCallNode(FGuid FunctionCallGuid,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391493)

Комментарий исходника

```
When you have the guid of the node available, we don't need to traverse pins and can just look up the correct node directly.
```

<a id="sym-399110"></a>

## FNiagaraStackGraphUtilities::FindModuleNodesForSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 194 · prototype

```
TArray<UNiagaraNodeFunctionCall * > FNiagaraStackGraphUtilities::FindModuleNodesForSimulationStage(UNiagaraSimulationStageBase & SimStage,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391494)

<a id="sym-399111"></a>

## FNiagaraStackGraphUtilities::FindModuleNodesForEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 195 · prototype

```
TArray<UNiagaraNodeFunctionCall * > FNiagaraStackGraphUtilities::FindModuleNodesForEventHandler(FNiagaraEventScriptProperties & EventScriptProperties,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0392.md#sym-391495)

<a id="sym-399112"></a>

## FNiagaraStackGraphUtilities::FindAssignmentInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 196 · prototype

```
TOptional<FMatchingFunctionInputData> FNiagaraStackGraphUtilities::FindAssignmentInputData(const UNiagaraNodeAssignment & AssignmentNode,FName VariableName,TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 789](symbols-0390.md#sym-389174)

<a id="sym-399113"></a>

## FNiagaraStackGraphUtilities::GetUnusedFunctionInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 199 · prototype

```
TArray<UEdGraphPin * > FNiagaraStackGraphUtilities::GetUnusedFunctionInputPins(const UNiagaraNodeFunctionCall & FunctionCallNode,FCompileConstantResolver ConstantResolver)
```

[Разбор связанной реализации](symbols-0392.md#sym-391498)

Комментарий исходника

```
Module script calls do not have direct inputs, but rely on the parameter map being initialized correctly. This utility function resolves which of the module's parameters are reachable during compilation and returns a list of pins on the parameter map node that do not have to be compiled.
```

<a id="sym-399114"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPinsLegacy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 201 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPinsLegacy(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<UEdGraphPin * > & OutInputPins,TSet<UEdGraphPin * > & OutHiddenPins,FCompileConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0392.md#sym-391499)

<a id="sym-399115"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 203 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionStaticSwitchPins(const UNiagaraNodeFunctionCall & FunctionCallNode,TArray<UEdGraphPin * > & OutInputPins,TSet<UEdGraphPin * > & OutHiddenPins,FCompileConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0392.md#sym-391500)

<a id="sym-399116"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionOutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 205 · prototype

```
void FNiagaraStackGraphUtilities::GetStackFunctionOutputVariables(UNiagaraNodeFunctionCall & FunctionCallNode,FCompileConstantResolver ConstantResolver,TArray<FNiagaraVariable> & OutOutputVariables,TArray<FNiagaraVariable> & OutOutputVariablesWithOriginalAliasesIntact)
```

[Разбор связанной реализации](symbols-0392.md#sym-391501)

<a id="sym-399117"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputAndOutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 208 · prototype

```
bool FNiagaraStackGraphUtilities::GetStackFunctionInputAndOutputVariables(UNiagaraNodeFunctionCall & FunctionCallNode,FCompileConstantResolver ConstantResolver,TArray<FNiagaraVariable> & OutVariables,TArray<FNiagaraVariable> & OutVariablesWithOriginalAliasesIntact)
```

[Разбор связанной реализации](symbols-0392.md#sym-391502)

Комментарий исходника

```
Gather a stack function's input and output variables. Returns false if stack function does not have valid parameter map history build (e.g. no parameter map pin connected to output node of dynamic input script.)
```

<a id="sym-399118"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionOverrideNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 210 · prototype

```
UNiagaraNodeParameterMapSet * FNiagaraStackGraphUtilities::GetStackFunctionOverrideNode(UNiagaraNodeFunctionCall & FunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391503)

<a id="sym-399119"></a>

## FNiagaraStackGraphUtilities::GetOrCreateStackFunctionOverrideNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 212 · prototype

```
UNiagaraNodeParameterMapSet & FNiagaraStackGraphUtilities::GetOrCreateStackFunctionOverrideNode(UNiagaraNodeFunctionCall & FunctionCallNode,const FGuid & PreferredOverrideNodeGuid=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391504)

<a id="sym-399120"></a>

## FNiagaraStackGraphUtilities::GetStackFunctionInputOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 214 · prototype

```
UEdGraphPin * FNiagaraStackGraphUtilities::GetStackFunctionInputOverridePin(UNiagaraNodeFunctionCall & StackFunctionCall,FNiagaraParameterHandle AliasedInputParameterHandle)
```

[Разбор связанной реализации](symbols-0392.md#sym-391505)

<a id="sym-399121"></a>

## FNiagaraStackGraphUtilities::GetOrCreateStackFunctionInputOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 216 · prototype

```
UEdGraphPin & FNiagaraStackGraphUtilities::GetOrCreateStackFunctionInputOverridePin(UNiagaraNodeFunctionCall & StackFunctionCall,FNiagaraParameterHandle AliasedInputParameterHandle,FNiagaraTypeDefinition InputType,const FGuid & InputScriptVariableId,const FGuid & PreferredOverrideNodeGuid)
```

[Разбор связанной реализации](symbols-0392.md#sym-391507)

<a id="sym-399122"></a>

## FNiagaraStackGraphUtilities::IsOverridePinForFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 218 · prototype

```
bool FNiagaraStackGraphUtilities::IsOverridePinForFunction(UEdGraphPin & OverridePin,UNiagaraNodeFunctionCall & FunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391508)

<a id="sym-399123"></a>

## FNiagaraStackGraphUtilities::GetOverridePinsForFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 220 · prototype

```
TArray<UEdGraphPin * > FNiagaraStackGraphUtilities::GetOverridePinsForFunction(UNiagaraNodeParameterMapSet & OverrideNode,UNiagaraNodeFunctionCall & FunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391509)

<a id="sym-399124"></a>

## FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 222 · prototype

```
void FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin(UEdGraphPin & StackFunctionInputOverridePin)
```

[Разбор связанной реализации](symbols-0392.md#sym-391510)

<a id="sym-399125"></a>

## FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 224 · prototype

```
void FNiagaraStackGraphUtilities::RemoveNodesForStackFunctionInputOverridePin(UEdGraphPin & StackFunctinoInputOverridePin,TArray<TWeakObjectPtr<UNiagaraDataInterface>> & OutRemovedDataObjects)
```

[Разбор связанной реализации](symbols-0392.md#sym-391511)

<a id="sym-399126"></a>

## FNiagaraStackGraphUtilities::GetLinkedValueHandleForFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 226 · prototype

```
UEdGraphPin * FNiagaraStackGraphUtilities::GetLinkedValueHandleForFunctionInput(const UEdGraphPin & OverridePin)
```

[Разбор связанной реализации](symbols-0392.md#sym-391512)

<a id="sym-399127"></a>

## FNiagaraStackGraphUtilities::GetParametersForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 228 · prototype

```
void FNiagaraStackGraphUtilities::GetParametersForContext(UEdGraph * Graph,UNiagaraSystem & System,TSet<FNiagaraVariableBase> & OutParameters)
```

[Разбор связанной реализации](symbols-0392.md#sym-391513)

<a id="sym-399128"></a>

## FNiagaraStackGraphUtilities::SetLinkedParameterValueForFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 229 · prototype

```
void FNiagaraStackGraphUtilities::SetLinkedParameterValueForFunctionInput(UEdGraphPin & OverridePin,const FNiagaraVariableBase & LinkedParameter,const TSet<FNiagaraVariableBase> & KnownParameters,ENiagaraDefaultMode DesiredDefaultMode=ENiagaraDefaultMode::FailIfPreviouslyNotSet,const FGuid & NewNodePersistentId=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391514)

<a id="sym-399129"></a>

## FNiagaraStackGraphUtilities::SetDataInterfaceValueForFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 231 · prototype

```
void FNiagaraStackGraphUtilities::SetDataInterfaceValueForFunctionInput(UEdGraphPin & OverridePin,UClass * DataObjectType,FString InputNodeInputName,UNiagaraDataInterface * & OutDataObject,const FGuid & NewNodePersistentId=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391515)

<a id="sym-399130"></a>

## FNiagaraStackGraphUtilities::SetObjectAssetValueForFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 233 · prototype

```
void FNiagaraStackGraphUtilities::SetObjectAssetValueForFunctionInput(UEdGraphPin & OverridePin,UClass * DataObjectType,FString InputNodeInputName,UObject * ObjectAsset,const FGuid & NewNodePersistentId=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391516)

<a id="sym-399131"></a>

## FNiagaraStackGraphUtilities::SetDynamicInputForFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 235 · prototype

```
void FNiagaraStackGraphUtilities::SetDynamicInputForFunctionInput(UEdGraphPin & OverridePin,UNiagaraScript * DynamicInput,UNiagaraNodeFunctionCall * & OutDynamicInputFunctionCall,const FGuid & NewNodePersistentId=FGuid (),FString SuggestedName=FString (),const FGuid & InScriptVersion=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391517)

<a id="sym-399132"></a>

## FNiagaraStackGraphUtilities::SetCustomExpressionForFunctionInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 237 · prototype

```
void FNiagaraStackGraphUtilities::SetCustomExpressionForFunctionInput(UEdGraphPin & OverridePin,const FString & CustomExpression,UNiagaraNodeCustomHlsl * & OutDynamicInputFunctionCall,const FGuid & NewNodePersistentId=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391518)

<a id="sym-399133"></a>

## FNiagaraStackGraphUtilities::RemoveModuleFromStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 239 · prototype

```
bool FNiagaraStackGraphUtilities::RemoveModuleFromStack(UNiagaraSystem & OwningSystem,FGuid OwningEmitterId,UNiagaraNodeFunctionCall & ModuleNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391519)

<a id="sym-399134"></a>

## FNiagaraStackGraphUtilities::RemoveModuleFromStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 241 · prototype

```
bool FNiagaraStackGraphUtilities::RemoveModuleFromStack(UNiagaraSystem & OwningSystem,FGuid OwningEmitterId,UNiagaraNodeFunctionCall & ModuleNode,TArray<TWeakObjectPtr<UNiagaraNodeInput>> & OutRemovedInputNodes)
```

[Разбор связанной реализации](symbols-0392.md#sym-391520)

<a id="sym-399135"></a>

## FNiagaraStackGraphUtilities::RemoveModuleFromStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 243 · prototype

```
bool FNiagaraStackGraphUtilities::RemoveModuleFromStack(UNiagaraScript & OwningScript,UNiagaraNodeFunctionCall & ModuleNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391521)

<a id="sym-399136"></a>

## FNiagaraStackGraphUtilities::RemoveModuleFromStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 245 · prototype

```
bool FNiagaraStackGraphUtilities::RemoveModuleFromStack(UNiagaraScript & OwningScript,UNiagaraNodeFunctionCall & ModuleNode,TArray<TWeakObjectPtr<UNiagaraNodeInput>> & OutRemovedInputNodes)
```

[Разбор связанной реализации](symbols-0392.md#sym-391522)

<a id="sym-399137"></a>

## FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs::FAddScriptModuleToStackArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 250 · function

```
FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs::FAddScriptModuleToStackArgs(FAssetData InModuleScriptAsset,UNiagaraNodeOutput & InTargetOutputNode)
```

AST · строки 250–253

```
251 Инициализирует — : ModuleScriptAsset(InModuleScriptAsset) , TargetOutputNode(&InTargetOutputNode)
253 Пустое тело функции.
```

<a id="sym-399138"></a>

## FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs::FAddScriptModuleToStackArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 255 · function

```
FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs::FAddScriptModuleToStackArgs(UNiagaraScript * InModuleScript,UNiagaraNodeOutput & InTargetOutputNode)
```

AST · строки 255–258

```
256 Инициализирует — : ModuleScript(InModuleScript) , TargetOutputNode(&InTargetOutputNode)
258 Пустое тело функции.
```

<a id="sym-399139"></a>

## FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs::FAddScriptModuleToStackArgs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 283 · prototype

```
FNiagaraStackGraphUtilities::FAddScriptModuleToStackArgs::FAddScriptModuleToStackArgs()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-399140"></a>

## FNiagaraStackGraphUtilities::AddScriptModuleToStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 286 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::AddScriptModuleToStack(const FAddScriptModuleToStackArgs & Args)
```

[Разбор связанной реализации](symbols-0392.md#sym-391526)

<a id="sym-399141"></a>

## FNiagaraStackGraphUtilities::AddScriptModuleToStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 288 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::AddScriptModuleToStack(FAssetData ModuleScriptAsset,UNiagaraNodeOutput & TargetOutputNode,int32 TargetIndex=INDEX_NONE,FString SuggestedName=FString ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391527)

<a id="sym-399142"></a>

## FNiagaraStackGraphUtilities::AddScriptModuleToStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 290 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackGraphUtilities::AddScriptModuleToStack(UNiagaraScript * ModuleScript,UNiagaraNodeOutput & TargetOutputNode,int32 TargetIndex=INDEX_NONE,FString SuggestedName=FString (),const FGuid & VersionGuid=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391528)

<a id="sym-399143"></a>

## FNiagaraStackGraphUtilities::FindScriptModulesInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 292 · prototype

```
bool FNiagaraStackGraphUtilities::FindScriptModulesInStack(FAssetData ModuleScriptAsset,UNiagaraNodeOutput & TargetOutputNode,TArray<UNiagaraNodeFunctionCall * > & OutFunctionCalls)
```

[Разбор связанной реализации](symbols-0392.md#sym-391525)

<a id="sym-399144"></a>

## FNiagaraStackGraphUtilities::AddParameterModuleToStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 294 · prototype

```
UNiagaraNodeAssignment * FNiagaraStackGraphUtilities::AddParameterModuleToStack(const TArray<FNiagaraVariable> & ParameterVariables,UNiagaraNodeOutput & TargetOutputNode,int32 TargetIndex,const TArray<FString> & InDefaultValues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391529)

<a id="sym-399145"></a>

## FNiagaraStackGraphUtilities::GetModuleIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 296 · prototype

```
TOptional<bool> FNiagaraStackGraphUtilities::GetModuleIsEnabled(UNiagaraNodeFunctionCall & FunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391532)

<a id="sym-399146"></a>

## FNiagaraStackGraphUtilities::SetModuleIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 298 · prototype

```
void FNiagaraStackGraphUtilities::SetModuleIsEnabled(UNiagaraNodeFunctionCall & FunctionCallNode,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391533)

<a id="sym-399147"></a>

## FNiagaraStackGraphUtilities::ValidateGraphForOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 300 · prototype

```
bool FNiagaraStackGraphUtilities::ValidateGraphForOutput(UNiagaraGraph & NiagaraGraph,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391534)

<a id="sym-399148"></a>

## FNiagaraStackGraphUtilities::ResetGraphForOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 302 · prototype

```
UNiagaraNodeOutput * FNiagaraStackGraphUtilities::ResetGraphForOutput(UNiagaraGraph & NiagaraGraph,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,const FGuid & PreferredOutputNodeGuid=FGuid (),const FGuid & PreferredInputNodeGuid=FGuid ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391535)

<a id="sym-399149"></a>

## FNiagaraStackGraphUtilities::IsRapidIterationType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 304 · prototype

```
bool FNiagaraStackGraphUtilities::IsRapidIterationType(const FNiagaraTypeDefinition & InputType)
```

[Разбор связанной реализации](symbols-0392.md#sym-391538)

<a id="sym-399150"></a>

## FNiagaraStackGraphUtilities::CreateRapidIterationParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 306 · prototype

```
FNiagaraVariable FNiagaraStackGraphUtilities::CreateRapidIterationParameter(const FString & UniqueEmitterName,ENiagaraScriptUsage ScriptUsage,const FName & AliasedInputName,const FNiagaraTypeDefinition & InputType)
```

[Разбор связанной реализации](symbols-0392.md#sym-391539)

<a id="sym-399151"></a>

## FNiagaraStackGraphUtilities::CleanUpStaleRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 308 · prototype

```
void FNiagaraStackGraphUtilities::CleanUpStaleRapidIterationParameters(UNiagaraScript & Script,FVersionedNiagaraEmitter OwningEmitter)
```

[Разбор связанной реализации](symbols-0392.md#sym-391540)

<a id="sym-399152"></a>

## FNiagaraStackGraphUtilities::CleanUpStaleRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 310 · prototype

```
void FNiagaraStackGraphUtilities::CleanUpStaleRapidIterationParameters(FVersionedNiagaraEmitter Emitter)
```

[Разбор связанной реализации](symbols-0392.md#sym-391541)

<a id="sym-399153"></a>

## FNiagaraStackGraphUtilities::GetNewParameterAvailableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 312 · prototype

```
void FNiagaraStackGraphUtilities::GetNewParameterAvailableTypes(TArray<FNiagaraTypeDefinition> & OutAvailableTypes,FName Namespace)
```

[Разбор связанной реализации](symbols-0392.md#sym-391542)

<a id="sym-399154"></a>

## FNiagaraStackGraphUtilities::GetNamespaceForScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 314 · prototype

```
TOptional<FName> FNiagaraStackGraphUtilities::GetNamespaceForScriptUsage(ENiagaraScriptUsage ScriptUsage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391544)

<a id="sym-399155"></a>

## FNiagaraStackGraphUtilities::GetNamespaceForOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 315 · prototype

```
TOptional<FName> FNiagaraStackGraphUtilities::GetNamespaceForOutputNode(const UNiagaraNodeOutput * OutputNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391543)

<a id="sym-399156"></a>

## FNiagaraStackGraphUtilities::IsValidDefaultDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 317 · prototype

```
bool FNiagaraStackGraphUtilities::IsValidDefaultDynamicInput(UNiagaraScript & OwningScript,UEdGraphPin & DefaultPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-399157"></a>

## FNiagaraStackGraphUtilities::CanWriteParameterFromUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 319 · prototype

```
bool FNiagaraStackGraphUtilities::CanWriteParameterFromUsage(FNiagaraVariable Parameter,ENiagaraScriptUsage Usage,const TOptional<FName> & StackContextOverride=TOptional<FName> (),const TArray<FName> & StackContextAllOverrides=TArray<FName> ())
```

[Разбор связанной реализации](symbols-0392.md#sym-391550)

<a id="sym-399158"></a>

## FNiagaraStackGraphUtilities::CanWriteParameterFromUsageViaOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 320 · prototype

```
bool FNiagaraStackGraphUtilities::CanWriteParameterFromUsageViaOutput(FNiagaraVariable Parameter,const UNiagaraNodeOutput * OutputNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391549)

<a id="sym-399159"></a>

## FNiagaraStackGraphUtilities::GetStackIssuesRecursively

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 322 · prototype

```
bool FNiagaraStackGraphUtilities::GetStackIssuesRecursively(const UNiagaraStackEntry * const Entry,TArray<UNiagaraStackErrorItem * > & OutIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391551)

<a id="sym-399160"></a>

## FNiagaraStackGraphUtilities::MoveModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 324 · prototype

```
void FNiagaraStackGraphUtilities::MoveModule(UNiagaraScript & SourceScript,UNiagaraNodeFunctionCall & ModuleToMove,UNiagaraSystem & TargetSystem,FGuid TargetEmitterHandleId,ENiagaraScriptUsage TargetUsage,FGuid TargetUsageId,int32 TargetModuleIndex,bool bForceCopy,UNiagaraNodeFunctionCall * & OutMovedModue)
```

[Разбор связанной реализации](symbols-0392.md#sym-391552)

<a id="sym-399161"></a>

## FNiagaraStackGraphUtilities::ParameterAllowedInExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 328 · prototype

```
bool FNiagaraStackGraphUtilities::ParameterAllowedInExecutionCategory(const FName InParameterName,const FName ExecutionCategory)
```

[Разбор связанной реализации](symbols-0392.md#sym-391558)

Комментарий исходника

```
Whether a parameter is allowed to be used in a certain execution category. 
Used to check if parameter can be dropped on a module or function stack entry.
```

<a id="sym-399162"></a>

## FNiagaraStackGraphUtilities::RebuildEmitterNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 330 · prototype

```
void FNiagaraStackGraphUtilities::RebuildEmitterNodes(UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0392.md#sym-391559)

<a id="sym-399163"></a>

## FNiagaraStackGraphUtilities::FindAffectedScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 332 · prototype

```
void FNiagaraStackGraphUtilities::FindAffectedScripts(UNiagaraSystem * System,FVersionedNiagaraEmitter Emitter,UNiagaraNodeFunctionCall & ModuleNode,TArray<TWeakObjectPtr<UNiagaraScript>> & OutAffectedScripts)
```

[Разбор связанной реализации](symbols-0392.md#sym-391560)

<a id="sym-399164"></a>

## FNiagaraStackGraphUtilities::RenameReferencingParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 334 · prototype

```
void FNiagaraStackGraphUtilities::RenameReferencingParameters(UNiagaraSystem * System,FVersionedNiagaraEmitter Emitter,UNiagaraNodeFunctionCall & FunctionCallNode,const FString & OldName,const FString & NewName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391563)

<a id="sym-399165"></a>

## FNiagaraStackGraphUtilities::GatherRenamedStackFunctionOutputVariableNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 336 · prototype

```
void FNiagaraStackGraphUtilities::GatherRenamedStackFunctionOutputVariableNames(FVersionedNiagaraEmitter Emitter,UNiagaraNodeFunctionCall & FunctionCallNode,const FString & OldFunctionName,const FString & NewFunctionName,TMap<FName,FName> & OutOldToNewNameMap)
```

[Разбор связанной реализации](symbols-0392.md#sym-391561)

<a id="sym-399166"></a>

## FNiagaraStackGraphUtilities::GatherRenamedStackFunctionInputAndOutputVariableNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 337 · prototype

```
void FNiagaraStackGraphUtilities::GatherRenamedStackFunctionInputAndOutputVariableNames(FVersionedNiagaraEmitter Emitter,UNiagaraNodeFunctionCall & FunctionCallNode,const FString & OldFunctionName,const FString & NewFunctionName,TMap<FName,FName> & OutOldToNewNameMap)
```

[Разбор связанной реализации](symbols-0392.md#sym-391562)

<a id="sym-399167"></a>

## FNiagaraStackGraphUtilities::GetNamespacesForNewReadParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 346 · prototype

```
void FNiagaraStackGraphUtilities::GetNamespacesForNewReadParameters(EStackEditContext EditContext,ENiagaraScriptUsage Usage,TArray<FName> & OutNamespacesForNewParameters)
```

[Разбор связанной реализации](symbols-0392.md#sym-391565)

Комментарий исходника

```
Gets the valid namespaces which new parameters for this usage can be read from.
```

<a id="sym-399168"></a>

## FNiagaraStackGraphUtilities::GetNamespacesForNewWriteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 349 · prototype

```
void FNiagaraStackGraphUtilities::GetNamespacesForNewWriteParameters(EStackEditContext EditContext,ENiagaraScriptUsage Usage,const TOptional<FName> & StackContextAlias,TArray<FName> & OutNamespacesForNewParameters)
```

[Разбор связанной реализации](symbols-0392.md#sym-391566)

Комментарий исходника

```
Gets the valid namespaces which new parameters for this usage can write to.
```

<a id="sym-399169"></a>

## FNiagaraStackGraphUtilities::TryRenameAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 351 · prototype

```
bool FNiagaraStackGraphUtilities::TryRenameAssignmentTarget(UNiagaraNodeAssignment & OwningAssignmentNode,FNiagaraVariable CurrentAssignmentTarget,FName NewAssignmentTargetName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391567)

<a id="sym-399170"></a>

## FNiagaraStackGraphUtilities::RenameAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 353 · prototype

```
void FNiagaraStackGraphUtilities::RenameAssignmentTarget(UNiagaraSystem & OwningSystem,FVersionedNiagaraEmitter OwningEmitter,UNiagaraScript & OwningScript,UNiagaraNodeAssignment & OwningAssignmentNode,FNiagaraVariable CurrentAssignmentTarget,FName NewAssignmentTargetName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391568)

<a id="sym-399171"></a>

## FNiagaraStackGraphUtilities::AddNewVariableToParameterMapNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 362 · prototype

```
void FNiagaraStackGraphUtilities::AddNewVariableToParameterMapNode(UNiagaraNodeParameterMapBase * MapBaseNode,bool bCreateInputPin,const FNiagaraVariable & NewVariable)
```

[Разбор связанной реализации](symbols-0392.md#sym-391569)

Комментарий исходника

```
Helper to add a new pin to a ParameterMapBaseNode, and conditionally add a new parameter to the underlying UNiagaraGraph if it does not yet exist.
```

<a id="sym-399172"></a>

## FNiagaraStackGraphUtilities::AddNewVariableToParameterMapNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 363 · prototype

```
void FNiagaraStackGraphUtilities::AddNewVariableToParameterMapNode(UNiagaraNodeParameterMapBase * MapBaseNode,bool bCreateInputPin,const UNiagaraScriptVariable * NewScriptVar)
```

[Разбор связанной реализации](symbols-0392.md#sym-391570)

<a id="sym-399173"></a>

## FNiagaraStackGraphUtilities::SynchronizeVariableToLibraryAndApplyToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 365 · prototype

```
void FNiagaraStackGraphUtilities::SynchronizeVariableToLibraryAndApplyToGraph(UNiagaraScriptVariable * ScriptVarToSync)
```

[Разбор связанной реализации](symbols-0392.md#sym-391571)

<a id="sym-399174"></a>

## FNiagaraStackGraphUtilities::PopulateFunctionCallNameBindings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 367 · prototype

```
void FNiagaraStackGraphUtilities::PopulateFunctionCallNameBindings(UNiagaraNodeFunctionCall & InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391578)

<a id="sym-399175"></a>

## FNiagaraStackGraphUtilities::SynchronizeReferencingMapPinsWithFunctionCall

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 369 · prototype

```
void FNiagaraStackGraphUtilities::SynchronizeReferencingMapPinsWithFunctionCall(UNiagaraNodeFunctionCall & InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391580)

<a id="sym-399176"></a>

## FNiagaraStackGraphUtilities::GetScriptVariableIdForLinkedModuleParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 371 · prototype

```
FGuid FNiagaraStackGraphUtilities::GetScriptVariableIdForLinkedModuleParameter(const FNiagaraVariableBase & LinkedParameter,UNiagaraGraph & TargetGraph)
```

[Разбор связанной реализации](symbols-0392.md#sym-391582)

<a id="sym-399177"></a>

## FNiagaraStackGraphUtilities::FixDynamicInputNodeOutputPinsFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 374 · prototype

```
void FNiagaraStackGraphUtilities::FixDynamicInputNodeOutputPinsFromExternalChanges(UNiagaraNodeFunctionCall & InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391586)

Комментарий исходника

```
Fixes orphaned and disconnected output pins on dynamic input nodes resulting from the underlying script changing and the pins being reallocated.
```

<a id="sym-399178"></a>

## FNiagaraStackGraphUtilities::GetEmitterHandleAndCompiledScriptsForStackNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 376 · prototype

```
void FNiagaraStackGraphUtilities::GetEmitterHandleAndCompiledScriptsForStackNode(const UNiagaraSystem & OwningSystem,UNiagaraNode & StackNode,const FNiagaraEmitterHandle * & OutEmitterHandle,TArray<const UNiagaraScript * > & OutCompiledScripts)
```

[Разбор связанной реализации](symbols-0392.md#sym-391587)

<a id="sym-399179"></a>

## FNiagaraStackGraphUtilities::DependencyUtilities::DoesStackModuleProvideDependency

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 380 · prototype

```
bool FNiagaraStackGraphUtilities::DependencyUtilities::DoesStackModuleProvideDependency(const FNiagaraStackModuleData & StackModuleData,const FNiagaraModuleDependency & SourceModuleRequiredDependency,const UNiagaraNodeOutput & SourceOutputNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391584)

<a id="sym-399180"></a>

## FNiagaraStackGraphUtilities::DependencyUtilities::GetModuleScriptAssetsByDependencyProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 382 · prototype

```
void FNiagaraStackGraphUtilities::DependencyUtilities::GetModuleScriptAssetsByDependencyProvided(FName DependencyName,TOptional<ENiagaraScriptUsage> RequiredUsage,TArray<FAssetData> & OutAssets)
```

[Разбор связанной реализации](symbols-0392.md#sym-391585)

<a id="sym-399181"></a>

## FNiagaraStackGraphUtilities::DependencyUtilities::FindBestIndexForModuleInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackGraphUtilities.h, строка 384 · prototype

```
int32 FNiagaraStackGraphUtilities::DependencyUtilities::FindBestIndexForModuleInStack(UNiagaraNodeFunctionCall & ModuleNode,const UNiagaraNodeOutput & TargetOutputNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391589)

<a id="sym-399182"></a>

## UNiagaraStackCategory::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 29 · prototype

```
void UNiagaraStackCategory::Initialize(FRequiredEntryData InRequiredEntryData,FString InOwningStackItemEditorDataKey,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391592)

<a id="sym-399183"></a>

## UNiagaraStackCategory::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 32 · prototype

```
FText UNiagaraStackCategory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391593)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399184"></a>

## UNiagaraStackCategory::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 33 · prototype

```
bool UNiagaraStackCategory::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391594)

<a id="sym-399185"></a>

## UNiagaraStackCategory::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 34 · prototype

```
EStackRowStyle UNiagaraStackCategory::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391595)

<a id="sym-399186"></a>

## UNiagaraStackCategory::GetSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 35 · prototype

```
void UNiagaraStackCategory::GetSearchItems(TArray<FStackSearchItem> & SearchItems) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391596)

<a id="sym-399187"></a>

## UNiagaraStackCategory::IsTopLevelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 37 · function

```
bool UNiagaraStackCategory::IsTopLevelCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-399188"></a>

## UNiagaraStackCategory::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 38 · prototype

```
int32 UNiagaraStackCategory::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391597)

<a id="sym-399189"></a>

## UNiagaraStackCategory::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 41 · prototype

```
void UNiagaraStackCategory::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391598)

<a id="sym-399190"></a>

## UNiagaraStackCategory::FilterForVisibleCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 44 · prototype

```
bool UNiagaraStackCategory::FilterForVisibleCondition(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391599)

<a id="sym-399191"></a>

## UNiagaraStackCategory::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 45 · prototype

```
bool UNiagaraStackCategory::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391600)

<a id="sym-399192"></a>

## UNiagaraStackCategory::FilterForIsInlineEditConditionToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 46 · prototype

```
bool UNiagaraStackCategory::FilterForIsInlineEditConditionToggle(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391601)

<a id="sym-399193"></a>

## UNiagaraStackScriptHierarchyCategory::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 60 · prototype

```
void UNiagaraStackScriptHierarchyCategory::Initialize(FRequiredEntryData InRequiredEntryData,const UHierarchyCategory & InHierarchyCategory,FString InOwningStackItemEditorDataKey,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391602)

<a id="sym-399194"></a>

## UNiagaraStackScriptHierarchyCategory::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 63 · function

```
bool UNiagaraStackScriptHierarchyCategory::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-399195"></a>

## UNiagaraStackScriptHierarchyCategory::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 64 · function

```
bool UNiagaraStackScriptHierarchyCategory::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-399196"></a>

## UNiagaraStackScriptHierarchyCategory::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 65 · prototype

```
void UNiagaraStackScriptHierarchyCategory::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391603)

<a id="sym-399197"></a>

## UNiagaraStackScriptHierarchyCategory::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 66 · prototype

```
void UNiagaraStackScriptHierarchyCategory::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391604)

<a id="sym-399198"></a>

## UNiagaraStackScriptHierarchyCategory::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 67 · prototype

```
bool UNiagaraStackScriptHierarchyCategory::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391605)

<a id="sym-399199"></a>

## UNiagaraStackScriptHierarchyCategory::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 68 · prototype

```
bool UNiagaraStackScriptHierarchyCategory::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391606)

<a id="sym-399200"></a>

## UNiagaraStackScriptHierarchyCategory::PasteFromClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 70 · prototype

```
void UNiagaraStackScriptHierarchyCategory::PasteFromClipboard(const UNiagaraClipboardContent * ClipboardContent)
```

[Разбор связанной реализации](symbols-0392.md#sym-391609)

<a id="sym-399201"></a>

## UNiagaraStackScriptHierarchyCategory::ToClipboardFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 71 · prototype

```
TArray<const UNiagaraClipboardFunctionInput * > UNiagaraStackScriptHierarchyCategory::ToClipboardFunctionInputs(UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391610)

<a id="sym-399202"></a>

## UNiagaraStackScriptHierarchyCategory::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 73 · prototype

```
FText UNiagaraStackScriptHierarchyCategory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391611)

<a id="sym-399203"></a>

## UNiagaraStackScriptHierarchyCategory::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 74 · prototype

```
FText UNiagaraStackScriptHierarchyCategory::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391612)

<a id="sym-399204"></a>

## UNiagaraStackScriptHierarchyCategory::SetOwningFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 76 · function

```
void UNiagaraStackScriptHierarchyCategory::SetOwningFunctionCallNode(UNiagaraNodeFunctionCall & InOnGetOwningFunctionCallNode)
```

AST · строки 76–76

```
76 Записывает в OwningFunctionCallNode значение &InOnGetOwningFunctionCallNode
```

<a id="sym-399205"></a>

## UNiagaraStackScriptHierarchyCategory::SetOwningModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 77 · function

```
void UNiagaraStackScriptHierarchyCategory::SetOwningModuleNode(UNiagaraNodeFunctionCall & InOnGetOwningModuleNode)
```

AST · строки 77–77

```
77 Записывает в OwningModuleNode значение &InOnGetOwningModuleNode
```

<a id="sym-399206"></a>

## UNiagaraStackScriptHierarchyCategory::SetScriptInstanceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 79 · function

```
void UNiagaraStackScriptHierarchyCategory::SetScriptInstanceData(const FNiagaraScriptInstanceData & InScriptInstanceData)
```

Выполняет присваивание ScriptInstanceData из InScriptInstanceData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в ScriptInstanceData значение InScriptInstanceData
```

<a id="sym-399207"></a>

## UNiagaraStackScriptHierarchyCategory::GetHierarchyCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 81 · function

```
const UHierarchyCategory * UNiagaraStackScriptHierarchyCategory::GetHierarchyCategory() const
```

Возвращает результат HierarchyCategory.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает HierarchyCategory.Get()
```

<a id="sym-399208"></a>

## UNiagaraStackScriptHierarchyCategory::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 83 · prototype

```
void UNiagaraStackScriptHierarchyCategory::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391613)

<a id="sym-399209"></a>

## UNiagaraStackScriptHierarchyCategory::IsTopLevelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 85 · function

```
bool UNiagaraStackScriptHierarchyCategory::IsTopLevelCategory() const
```

AST · строки 85–85

```
85 Возвращает HierarchyCategory->GetOuter()->IsA<UHierarchyRoot>()
```

<a id="sym-399210"></a>

## UNiagaraStackSummaryCategory::UNiagaraStackSummaryCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 101 · function

```
UNiagaraStackSummaryCategory::UNiagaraStackSummaryCategory()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-399211"></a>

## UNiagaraStackSummaryCategory::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 103 · prototype

```
void UNiagaraStackSummaryCategory::Initialize(FRequiredEntryData InRequiredEntryData,TSharedPtr<FHierarchyCategoryViewModel> InCategory,FString InOwnerStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391616)

<a id="sym-399212"></a>

## UNiagaraStackSummaryCategory::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 109 · prototype

```
FText UNiagaraStackSummaryCategory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391617)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399213"></a>

## UNiagaraStackSummaryCategory::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 110 · function

```
bool UNiagaraStackSummaryCategory::GetIsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-399214"></a>

## UNiagaraStackSummaryCategory::GetHierarchyCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 112 · function

```
TWeakPtr<FHierarchyCategoryViewModel> UNiagaraStackSummaryCategory::GetHierarchyCategory() const
```

AST · строки 112–112

```
112 Возвращает CategoryViewModelWeakPtr
```

<a id="sym-399215"></a>

## UNiagaraStackSummaryCategory::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 115 · prototype

```
void UNiagaraStackSummaryCategory::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391618)

<a id="sym-399216"></a>

## UNiagaraStackSummaryCategory::IsTopLevelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 116 · prototype

```
bool UNiagaraStackSummaryCategory::IsTopLevelCategory() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391637)

<a id="sym-399217"></a>

## UNiagaraStackSummaryCategory::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 117 · prototype

```
FText UNiagaraStackSummaryCategory::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391638)

<a id="sym-399218"></a>

## UNiagaraStackSummaryCategory::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackInputCategory.h, строка 118 · prototype

```
int32 UNiagaraStackSummaryCategory::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391639)

<a id="sym-399219"></a>

## INiagaraStackItemHeaderValueHandler::~INiagaraStackItemHeaderValueHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 25 · prototype

```
INiagaraStackItemHeaderValueHandler::~INiagaraStackItemHeaderValueHandler()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-399220"></a>

## INiagaraStackItemHeaderValueHandler::GetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 26 · prototype

```
EValueMode INiagaraStackItemHeaderValueHandler::GetMode() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399221"></a>

## INiagaraStackItemHeaderValueHandler::GetEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 27 · prototype

```
const UEnum * INiagaraStackItemHeaderValueHandler::GetEnum() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399222"></a>

## INiagaraStackItemHeaderValueHandler::GetLabelText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 28 · prototype

```
const FText & INiagaraStackItemHeaderValueHandler::GetLabelText() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399223"></a>

## INiagaraStackItemHeaderValueHandler::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 29 · prototype

```
const FSlateBrush * INiagaraStackItemHeaderValueHandler::GetIconBrush() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399224"></a>

## INiagaraStackItemHeaderValueHandler::GetHAlign

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 30 · prototype

```
const EHorizontalAlignment INiagaraStackItemHeaderValueHandler::GetHAlign() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399225"></a>

## INiagaraStackItemHeaderValueHandler::GetBoolValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 32 · prototype

```
bool INiagaraStackItemHeaderValueHandler::GetBoolValue() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399226"></a>

## INiagaraStackItemHeaderValueHandler::NotifyBoolValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 33 · prototype

```
void INiagaraStackItemHeaderValueHandler::NotifyBoolValueChanged(bool bInValue)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399227"></a>

## INiagaraStackItemHeaderValueHandler::GetEnumValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 35 · prototype

```
int32 INiagaraStackItemHeaderValueHandler::GetEnumValue() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399228"></a>

## INiagaraStackItemHeaderValueHandler::NotifyEnumValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 36 · prototype

```
void INiagaraStackItemHeaderValueHandler::NotifyEnumValueChanged(int32 bInValue)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399229"></a>

## UNiagaraStackItem::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 52 · prototype

```
UNiagaraStackItem::DECLARE_MULTICAST_DELEGATE(FOnModifiedGroupItems)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModifiedGroupItems). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-399230"></a>

## UNiagaraStackItem::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 53 · prototype

```
UNiagaraStackItem::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnRequestCanPaste,const UNiagaraClipboardContent *,FText &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRequestCanPaste,const UNiagaraClipboardContent *,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399231"></a>

## UNiagaraStackItem::DECLARE_DELEGATE_ThreeParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 54 · prototype

```
UNiagaraStackItem::DECLARE_DELEGATE_ThreeParams(FOnRequestPaste,const UNiagaraClipboardContent *,int32,FText &)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestPaste,const UNiagaraClipboardContent *,int32,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-399232"></a>

## UNiagaraStackItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 57 · prototype

```
void UNiagaraStackItem::Initialize(FRequiredEntryData InRequiredEntryData,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391640)

<a id="sym-399233"></a>

## UNiagaraStackItem::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 59 · prototype

```
EStackRowStyle UNiagaraStackItem::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391641)

<a id="sym-399234"></a>

## UNiagaraStackItem::OnModifiedGroupItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 61 · prototype

```
FOnModifiedGroupItems & UNiagaraStackItem::OnModifiedGroupItems()
```

[Разбор связанной реализации](symbols-0392.md#sym-391642)

<a id="sym-399235"></a>

## UNiagaraStackItem::SetOnRequestCanPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 63 · prototype

```
void UNiagaraStackItem::SetOnRequestCanPaste(FOnRequestCanPaste InOnRequestCanPaste)
```

[Разбор связанной реализации](symbols-0392.md#sym-391643)

<a id="sym-399236"></a>

## UNiagaraStackItem::SetOnRequestPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 64 · prototype

```
void UNiagaraStackItem::SetOnRequestPaste(FOnRequestPaste InOnRequestCanPaste)
```

[Разбор связанной реализации](symbols-0392.md#sym-391644)

<a id="sym-399237"></a>

## UNiagaraStackItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 66 · function

```
bool UNiagaraStackItem::SupportsChangeEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-399238"></a>

## UNiagaraStackItem::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 67 · prototype

```
void UNiagaraStackItem::SetIsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391645)

<a id="sym-399239"></a>

## UNiagaraStackItem::SupportsResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 69 · function

```
bool UNiagaraStackItem::SupportsResetToBase() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-399240"></a>

## UNiagaraStackItem::TestCanResetToBaseWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 70 · function

```
bool UNiagaraStackItem::TestCanResetToBaseWithMessage(FText & OutCanResetToBaseMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-399241"></a>

## UNiagaraStackItem::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 71 · function

```
void UNiagaraStackItem::ResetToBase()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-399242"></a>

## UNiagaraStackItem::SupportsStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 73 · function

```
bool UNiagaraStackItem::SupportsStackNotes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-399243"></a>

## UNiagaraStackItem::SupportsEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 75 · function

```
bool UNiagaraStackItem::SupportsEditMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-399244"></a>

## UNiagaraStackItem::OnEditButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 76 · function

```
void UNiagaraStackItem::OnEditButtonClicked()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-399245"></a>

## UNiagaraStackItem::GetEditModeButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 77 · function

```
TOptional<FText> UNiagaraStackItem::GetEditModeButtonText() const
```

AST · строки 77–77

```
77 Возвращает TOptional<FText>()
```

<a id="sym-399246"></a>

## UNiagaraStackItem::GetEditModeButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 78 · function

```
TOptional<FText> UNiagaraStackItem::GetEditModeButtonTooltip() const
```

AST · строки 78–78

```
78 Возвращает TOptional<FText>()
```

<a id="sym-399247"></a>

## UNiagaraStackItem::IsEditButtonVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 79 · function

```
EVisibility UNiagaraStackItem::IsEditButtonVisible() const
```

AST · строки 79–79

```
79 Возвращает SupportsEditMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-399248"></a>

## UNiagaraStackItem::SupportsHeaderValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 81 · function

```
bool UNiagaraStackItem::SupportsHeaderValues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-399249"></a>

## UNiagaraStackItem::GetHeaderValueHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 82 · function

```
void UNiagaraStackItem::GetHeaderValueHandlers(TArray<TSharedRef<INiagaraStackItemHeaderValueHandler>> & OutHeaderValueHandlers) const
```

Границы Ctags · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-399250"></a>

## UNiagaraStackItem::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 84 · function

```
bool UNiagaraStackItem::GetIsInherited() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-399251"></a>

## UNiagaraStackItem::SupportsDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 86 · function

```
bool UNiagaraStackItem::SupportsDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-399252"></a>

## UNiagaraStackItem::GetDebugDrawTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 87 · function

```
TOptional<FText> UNiagaraStackItem::GetDebugDrawTooltip() const
```

AST · строки 87–87

```
87 Возвращает {}
```

<a id="sym-399253"></a>

## UNiagaraStackItem::IsDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 88 · function

```
bool UNiagaraStackItem::IsDebugDrawEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-399254"></a>

## UNiagaraStackItem::SetDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 89 · function

```
void UNiagaraStackItem::SetDebugDrawEnabled(bool bInEnabled)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-399255"></a>

## UNiagaraStackItem::GetCustomIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 91 · function

```
TArray<FNiagaraStackItemCustomIcon> UNiagaraStackItem::GetCustomIcons() const
```

AST · строки 91–91

```
91 Возвращает {}
```

<a id="sym-399256"></a>

## UNiagaraStackItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 94 · prototype

```
void UNiagaraStackItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391646)

<a id="sym-399257"></a>

## UNiagaraStackItem::PostRefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 96 · prototype

```
void UNiagaraStackItem::PostRefreshChildrenInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391648)

<a id="sym-399258"></a>

## UNiagaraStackItem::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 98 · prototype

```
int32 UNiagaraStackItem::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391649)

<a id="sym-399259"></a>

## UNiagaraStackItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 100 · function

```
void UNiagaraStackItem::SetIsEnabledInternal(bool bInIsEnabled)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-399260"></a>

## UNiagaraStackItem::FilterAdvancedChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 103 · prototype

```
bool UNiagaraStackItem::FilterAdvancedChildren(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391650)

<a id="sym-399261"></a>

## UNiagaraStackItem::FilterHiddenChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 105 · prototype

```
bool UNiagaraStackItem::FilterHiddenChildren(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391651)

<a id="sym-399262"></a>

## UNiagaraStackItem::ToggleShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 107 · prototype

```
void UNiagaraStackItem::ToggleShowAdvanced()
```

[Разбор связанной реализации](symbols-0392.md#sym-391652)

<a id="sym-399263"></a>

## UNiagaraStackItem::ToggleShowAdvancedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 109 · prototype

```
void UNiagaraStackItem::ToggleShowAdvancedInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391653)

<a id="sym-399264"></a>

## UNiagaraStackItemContent::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 127 · prototype

```
void UNiagaraStackItemContent::Initialize(FRequiredEntryData InRequiredEntryData,FString InOwningStackItemEditorDataKey,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391654)

<a id="sym-399265"></a>

## UNiagaraStackItemContent::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 129 · prototype

```
EStackRowStyle UNiagaraStackItemContent::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391655)

<a id="sym-399266"></a>

## UNiagaraStackItemContent::GetIsAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 131 · prototype

```
bool UNiagaraStackItemContent::GetIsAdvanced() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391656)

<a id="sym-399267"></a>

## UNiagaraStackItemContent::GetIsHidden

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 133 · prototype

```
bool UNiagaraStackItemContent::GetIsHidden() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391657)

<a id="sym-399268"></a>

## UNiagaraStackItemContent::SetIsHidden

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 135 · prototype

```
void UNiagaraStackItemContent::SetIsHidden(bool bInIsHidden)
```

[Разбор связанной реализации](symbols-0392.md#sym-391658)

<a id="sym-399269"></a>

## UNiagaraStackItemContent::HasOverridenContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 138 · prototype

```
bool UNiagaraStackItemContent::HasOverridenContent() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391659)

Комментарий исходника

```
Returns true if this stack entry was changed by a user and differs from the default value
```

<a id="sym-399270"></a>

## UNiagaraStackItemContent::FilterHiddenChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 140 · prototype

```
bool UNiagaraStackItemContent::FilterHiddenChildren(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391663)

<a id="sym-399271"></a>

## UNiagaraStackItemContent::GetOwnerStackItemEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 142 · prototype

```
FString UNiagaraStackItemContent::GetOwnerStackItemEditorDataKey() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391660)

<a id="sym-399272"></a>

## UNiagaraStackItemContent::SetIsAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 144 · prototype

```
void UNiagaraStackItemContent::SetIsAdvanced(bool bInIsAdvanced)
```

[Разбор связанной реализации](symbols-0392.md#sym-391661)

<a id="sym-399273"></a>

## UNiagaraStackItemContent::FilterAdvancedChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 147 · prototype

```
bool UNiagaraStackItemContent::FilterAdvancedChildren(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391662)

<a id="sym-399274"></a>

## UNiagaraStackItemTextContent::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 161 · prototype

```
void UNiagaraStackItemTextContent::Initialize(FRequiredEntryData InRequiredEntryData,FText InDisplayText,FString InOwningStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391664)

<a id="sym-399275"></a>

## UNiagaraStackItemTextContent::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItem.h, строка 163 · prototype

```
FText UNiagaraStackItemTextContent::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391665)

<a id="sym-399276"></a>

## UNiagaraStackItemFooter::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 18 · prototype

```
UNiagaraStackItemFooter::DECLARE_DELEGATE(FOnToggleShowAdvanced)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnToggleShowAdvanced). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-399277"></a>

## UNiagaraStackItemFooter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 21 · prototype

```
void UNiagaraStackItemFooter::Initialize(FRequiredEntryData InRequiredEntryData,FString InOwnerStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391666)

<a id="sym-399278"></a>

## UNiagaraStackItemFooter::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 25 · prototype

```
bool UNiagaraStackItemFooter::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391667)

<a id="sym-399279"></a>

## UNiagaraStackItemFooter::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 26 · prototype

```
EStackRowStyle UNiagaraStackItemFooter::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391668)

<a id="sym-399280"></a>

## UNiagaraStackItemFooter::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 28 · prototype

```
bool UNiagaraStackItemFooter::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391669)

<a id="sym-399281"></a>

## UNiagaraStackItemFooter::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 29 · prototype

```
void UNiagaraStackItemFooter::SetIsEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391670)

<a id="sym-399282"></a>

## UNiagaraStackItemFooter::GetHasAdvancedContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 31 · prototype

```
bool UNiagaraStackItemFooter::GetHasAdvancedContent() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391671)

<a id="sym-399283"></a>

## UNiagaraStackItemFooter::SetHasAdvancedContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 32 · prototype

```
void UNiagaraStackItemFooter::SetHasAdvancedContent(bool bHInHasAdvancedRows,bool bHasChangedAdvancedContent)
```

[Разбор связанной реализации](symbols-0392.md#sym-391672)

<a id="sym-399284"></a>

## UNiagaraStackItemFooter::SetOnToggleShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 34 · prototype

```
void UNiagaraStackItemFooter::SetOnToggleShowAdvanced(FOnToggleShowAdvanced OnToggleShowAdvanced)
```

[Разбор связанной реализации](symbols-0392.md#sym-391673)

<a id="sym-399285"></a>

## UNiagaraStackItemFooter::GetShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 36 · prototype

```
bool UNiagaraStackItemFooter::GetShowAdvanced() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391674)

<a id="sym-399286"></a>

## UNiagaraStackItemFooter::ToggleShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 38 · prototype

```
void UNiagaraStackItemFooter::ToggleShowAdvanced()
```

[Разбор связанной реализации](symbols-0392.md#sym-391675)

<a id="sym-399287"></a>

## UNiagaraStackItemFooter::HasChangedAdvancedContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemFooter.h, строка 40 · function

```
bool UNiagaraStackItemFooter::HasChangedAdvancedContent() const
```

AST · строки 40–40

```
40 Возвращает bHasChangedAdvancedContent
```

<a id="sym-399288"></a>

## UNiagaraStackItemGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 20 · prototype

```
void UNiagaraStackItemGroup::Initialize(FRequiredEntryData InRequiredEntryData,FText InDisplayName,FText InToolTip,INiagaraStackItemGroupAddUtilities * InAddUtilities)
```

[Разбор связанной реализации](symbols-0392.md#sym-391676)

<a id="sym-399289"></a>

## UNiagaraStackItemGroup::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 23 · prototype

```
FText UNiagaraStackItemGroup::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391677)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399290"></a>

## UNiagaraStackItemGroup::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 24 · prototype

```
EStackRowStyle UNiagaraStackItemGroup::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391678)

<a id="sym-399291"></a>

## UNiagaraStackItemGroup::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 25 · prototype

```
FText UNiagaraStackItemGroup::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391679)

<a id="sym-399292"></a>

## UNiagaraStackItemGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 27 · function

```
bool UNiagaraStackItemGroup::GetCanExpandInOverview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-399293"></a>

## UNiagaraStackItemGroup::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 28 · prototype

```
bool UNiagaraStackItemGroup::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391680)

<a id="sym-399294"></a>

## UNiagaraStackItemGroup::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 29 · function

```
void UNiagaraStackItemGroup::SetIsEnabled(bool bEnabled)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-399295"></a>

## UNiagaraStackItemGroup::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 30 · function

```
bool UNiagaraStackItemGroup::SupportsChangeEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-399296"></a>

## UNiagaraStackItemGroup::SupportsSecondaryIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 32 · function

```
bool UNiagaraStackItemGroup::SupportsSecondaryIcon() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-399297"></a>

## UNiagaraStackItemGroup::GetSecondaryIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 33 · function

```
const FSlateBrush * UNiagaraStackItemGroup::GetSecondaryIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-399298"></a>

## UNiagaraStackItemGroup::GetAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 35 · prototype

```
INiagaraStackItemGroupAddUtilities * UNiagaraStackItemGroup::GetAddUtilities() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391681)

<a id="sym-399299"></a>

## UNiagaraStackItemGroup::GetRecursiveStackIssuesCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 37 · prototype

```
uint32 UNiagaraStackItemGroup::GetRecursiveStackIssuesCount() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391682)

<a id="sym-399300"></a>

## UNiagaraStackItemGroup::GetHighestStackIssueSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 38 · prototype

```
EStackIssueSeverity UNiagaraStackItemGroup::GetHighestStackIssueSeverity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391683)

<a id="sym-399301"></a>

## UNiagaraStackItemGroup::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 41 · prototype

```
void UNiagaraStackItemGroup::SetDisplayName(FText InDisplayName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391684)

<a id="sym-399302"></a>

## UNiagaraStackItemGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 43 · prototype

```
void UNiagaraStackItemGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391685)

<a id="sym-399303"></a>

## UNiagaraStackItemGroup::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 45 · prototype

```
int32 UNiagaraStackItemGroup::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391686)

<a id="sym-399304"></a>

## UNiagaraStackItemGroup::ChildStructureChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 47 · prototype

```
void UNiagaraStackItemGroup::ChildStructureChangedInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391687)

<a id="sym-399305"></a>

## UNiagaraStackItemGroup::FilterChildrenWithIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 50 · prototype

```
bool UNiagaraStackItemGroup::FilterChildrenWithIssues(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391688)

<a id="sym-399306"></a>

## UNiagaraStackItemGroupFooter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 75 · prototype

```
void UNiagaraStackItemGroupFooter::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391689)

<a id="sym-399307"></a>

## UNiagaraStackItemGroupFooter::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 77 · prototype

```
EStackRowStyle UNiagaraStackItemGroupFooter::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391690)

<a id="sym-399308"></a>

## UNiagaraStackItemGroupFooter::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackItemGroup.h, строка 79 · prototype

```
bool UNiagaraStackItemGroupFooter::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391691)

<a id="sym-399309"></a>

## UNiagaraStackModuleItem::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 25 · prototype

```
UNiagaraStackModuleItem::DECLARE_DELEGATE_OneParam(FOnRequestDeprecationRecommended,UNiagaraStackModuleItem *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestDeprecationRecommended,UNiagaraStackModuleItem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-399310"></a>

## UNiagaraStackModuleItem::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 26 · prototype

```
UNiagaraStackModuleItem::DECLARE_DELEGATE_OneParam(FOnNoteModeSet,bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNoteModeSet,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-399311"></a>

## UNiagaraStackModuleItem::UNiagaraStackModuleItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 28 · prototype

```
UNiagaraStackModuleItem::UNiagaraStackModuleItem()
```

[Разбор связанной реализации](symbols-0392.md#sym-391715)

<a id="sym-399312"></a>

## UNiagaraStackModuleItem::GetModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 30 · prototype

```
UNiagaraNodeFunctionCall & UNiagaraStackModuleItem::GetModuleNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391716)

<a id="sym-399313"></a>

## UNiagaraStackModuleItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 32 · prototype

```
void UNiagaraStackModuleItem::Initialize(FRequiredEntryData InRequiredEntryData,INiagaraStackItemGroupAddUtilities * GroupAddUtilities,UNiagaraNodeFunctionCall & InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391717)

<a id="sym-399314"></a>

## UNiagaraStackModuleItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 34 · prototype

```
FText UNiagaraStackModuleItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391718)

<a id="sym-399315"></a>

## UNiagaraStackModuleItem::GetDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 35 · prototype

```
UObject * UNiagaraStackModuleItem::GetDisplayedObject() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391719)

<a id="sym-399316"></a>

## UNiagaraStackModuleItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 36 · prototype

```
FText UNiagaraStackModuleItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391720)

<a id="sym-399317"></a>

## UNiagaraStackModuleItem::UsesCustomTooltipWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 37 · prototype

```
bool UNiagaraStackModuleItem::UsesCustomTooltipWidget() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391721)

<a id="sym-399318"></a>

## UNiagaraStackModuleItem::GetCustomTooltipWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 38 · prototype

```
TSharedPtr<IToolTip> UNiagaraStackModuleItem::GetCustomTooltipWidget() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391722)

<a id="sym-399319"></a>

## UNiagaraStackModuleItem::GetGroupAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 40 · prototype

```
INiagaraStackItemGroupAddUtilities * UNiagaraStackModuleItem::GetGroupAddUtilities()
```

[Разбор связанной реализации](symbols-0392.md#sym-391723)

<a id="sym-399320"></a>

## UNiagaraStackModuleItem::CanMoveAndDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 42 · prototype

```
bool UNiagaraStackModuleItem::CanMoveAndDelete() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391771)

<a id="sym-399321"></a>

## UNiagaraStackModuleItem::CanRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 43 · prototype

```
bool UNiagaraStackModuleItem::CanRefresh() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391772)

<a id="sym-399322"></a>

## UNiagaraStackModuleItem::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 44 · prototype

```
void UNiagaraStackModuleItem::Refresh()
```

[Разбор связанной реализации](symbols-0392.md#sym-391773)

<a id="sym-399323"></a>

## UNiagaraStackModuleItem::SupportsRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 46 · function

```
bool UNiagaraStackModuleItem::SupportsRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-399324"></a>

## UNiagaraStackModuleItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 48 · function

```
bool UNiagaraStackModuleItem::SupportsChangeEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-399325"></a>

## UNiagaraStackModuleItem::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 49 · prototype

```
bool UNiagaraStackModuleItem::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391774)

<a id="sym-399326"></a>

## UNiagaraStackModuleItem::GetModuleIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 51 · prototype

```
int32 UNiagaraStackModuleItem::GetModuleIndex() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391780)

<a id="sym-399327"></a>

## UNiagaraStackModuleItem::GetExternalAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 53 · prototype

```
UObject * UNiagaraStackModuleItem::GetExternalAsset() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391809)

<a id="sym-399328"></a>

## UNiagaraStackModuleItem::CanDrag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 55 · prototype

```
bool UNiagaraStackModuleItem::CanDrag() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391810)

<a id="sym-399329"></a>

## UNiagaraStackModuleItem::GetOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 58 · prototype

```
class:UNiagaraNodeOutput * UNiagaraStackModuleItem::GetOutputNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391781)

Комментарий исходника

```
Gets the output node of this module.
```

<a id="sym-399330"></a>

## UNiagaraStackModuleItem::CanAddInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 60 · prototype

```
bool UNiagaraStackModuleItem::CanAddInput(FNiagaraVariable InputParameter) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391782)

<a id="sym-399331"></a>

## UNiagaraStackModuleItem::AddInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 62 · prototype

```
void UNiagaraStackModuleItem::AddInput(FNiagaraVariable InputParameter)
```

[Разбор связанной реализации](symbols-0392.md#sym-391783)

<a id="sym-399332"></a>

## UNiagaraStackModuleItem::GetIsModuleScriptReassignmentPending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 65 · prototype

```
bool UNiagaraStackModuleItem::GetIsModuleScriptReassignmentPending() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391784)

Комментарий исходника

```
Gets whether or not a module script reassignment is pending.  This can happen when trying to fix modules which are missing their scripts.
```

<a id="sym-399333"></a>

## UNiagaraStackModuleItem::SetIsModuleScriptReassignmentPending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 68 · prototype

```
void UNiagaraStackModuleItem::SetIsModuleScriptReassignmentPending(bool bIsPending)
```

[Разбор связанной реализации](symbols-0392.md#sym-391785)

Комментарий исходника

```
Gets whether or not a module script reassignment should be be pending.
```

<a id="sym-399334"></a>

## UNiagaraStackModuleItem::ReassignModuleScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 71 · prototype

```
void UNiagaraStackModuleItem::ReassignModuleScript(UNiagaraScript * ModuleScript)
```

[Разбор связанной реализации](symbols-0392.md#sym-391786)

Комментарий исходника

```
Reassigns the function script for the module without resetting the inputs.
```

<a id="sym-399335"></a>

## UNiagaraStackModuleItem::ChangeScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 73 · prototype

```
void UNiagaraStackModuleItem::ChangeScriptVersion(FGuid NewScriptVersion)
```

[Разбор связанной реализации](symbols-0392.md#sym-391787)

<a id="sym-399336"></a>

## UNiagaraStackModuleItem::SetInputValuesFromClipboardFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 75 · prototype

```
void UNiagaraStackModuleItem::SetInputValuesFromClipboardFunctionInputs(const TArray<const UNiagaraClipboardFunctionInput * > & ClipboardFunctionInputs)
```

[Разбор связанной реализации](symbols-0392.md#sym-391790)

<a id="sym-399337"></a>

## UNiagaraStackModuleItem::GetParameterInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 77 · prototype

```
void UNiagaraStackModuleItem::GetParameterInputs(TArray<class UNiagaraStackFunctionInput * > & OutResult) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391791)

<a id="sym-399338"></a>

## UNiagaraStackModuleItem::GetInlineParameterInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 78 · prototype

```
TArray<class UNiagaraStackFunctionInput * > UNiagaraStackModuleItem::GetInlineParameterInputs() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391792)

<a id="sym-399339"></a>

## UNiagaraStackModuleItem::SupportsCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 80 · function

```
bool UNiagaraStackModuleItem::SupportsCut() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-399340"></a>

## UNiagaraStackModuleItem::TestCanCutWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 81 · prototype

```
bool UNiagaraStackModuleItem::TestCanCutWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391793)

<a id="sym-399341"></a>

## UNiagaraStackModuleItem::GetCutTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 82 · prototype

```
FText UNiagaraStackModuleItem::GetCutTransactionText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391794)

<a id="sym-399342"></a>

## UNiagaraStackModuleItem::CopyForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 83 · prototype

```
void UNiagaraStackModuleItem::CopyForCut(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391795)

<a id="sym-399343"></a>

## UNiagaraStackModuleItem::RemoveForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 84 · prototype

```
void UNiagaraStackModuleItem::RemoveForCut()
```

[Разбор связанной реализации](symbols-0392.md#sym-391796)

<a id="sym-399344"></a>

## UNiagaraStackModuleItem::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 86 · function

```
bool UNiagaraStackModuleItem::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-399345"></a>

## UNiagaraStackModuleItem::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 87 · prototype

```
bool UNiagaraStackModuleItem::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391797)

<a id="sym-399346"></a>

## UNiagaraStackModuleItem::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 88 · prototype

```
void UNiagaraStackModuleItem::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391798)

<a id="sym-399347"></a>

## UNiagaraStackModuleItem::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 90 · function

```
bool UNiagaraStackModuleItem::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-399348"></a>

## UNiagaraStackModuleItem::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 91 · prototype

```
bool UNiagaraStackModuleItem::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391799)

<a id="sym-399349"></a>

## UNiagaraStackModuleItem::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 92 · prototype

```
FText UNiagaraStackModuleItem::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391800)

<a id="sym-399350"></a>

## UNiagaraStackModuleItem::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 93 · prototype

```
void UNiagaraStackModuleItem::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391801)

<a id="sym-399351"></a>

## UNiagaraStackModuleItem::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 95 · function

```
bool UNiagaraStackModuleItem::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-399352"></a>

## UNiagaraStackModuleItem::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 96 · prototype

```
bool UNiagaraStackModuleItem::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391802)

<a id="sym-399353"></a>

## UNiagaraStackModuleItem::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 97 · prototype

```
FText UNiagaraStackModuleItem::GetDeleteTransactionText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391803)

<a id="sym-399354"></a>

## UNiagaraStackModuleItem::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 98 · prototype

```
void UNiagaraStackModuleItem::Delete()
```

[Разбор связанной реализации](symbols-0392.md#sym-391804)

<a id="sym-399355"></a>

## UNiagaraStackModuleItem::SupportsInheritance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 100 · function

```
bool UNiagaraStackModuleItem::SupportsInheritance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-399356"></a>

## UNiagaraStackModuleItem::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 101 · prototype

```
bool UNiagaraStackModuleItem::GetIsInherited() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391805)

<a id="sym-399357"></a>

## UNiagaraStackModuleItem::GetInheritanceMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 102 · prototype

```
FText UNiagaraStackModuleItem::GetInheritanceMessage() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391806)

<a id="sym-399358"></a>

## UNiagaraStackModuleItem::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 104 · function

```
bool UNiagaraStackModuleItem::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-399359"></a>

## UNiagaraStackModuleItem::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 105 · prototype

```
FHierarchyElementIdentity UNiagaraStackModuleItem::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391807)

<a id="sym-399360"></a>

## UNiagaraStackModuleItem::IsScratchModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 107 · prototype

```
bool UNiagaraStackModuleItem::IsScratchModule() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391808)

<a id="sym-399361"></a>

## UNiagaraStackModuleItem::SetOnRequestDeprecationRecommended

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 109 · function

```
void UNiagaraStackModuleItem::SetOnRequestDeprecationRecommended(FOnRequestDeprecationRecommended InOnRequest)
```

Выполняет присваивание DeprecationDelegate из InOnRequest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в DeprecationDelegate значение InOnRequest
```

<a id="sym-399362"></a>

## UNiagaraStackModuleItem::SetEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 114 · function

```
void UNiagaraStackModuleItem::SetEnabled(bool bEnabled)
```

Передаёт управление SetIsEnabledInternal с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает SetIsEnabledInternal(bEnabled)
```

<a id="sym-399363"></a>

## UNiagaraStackModuleItem::SupportsDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 119 · prototype

```
bool UNiagaraStackModuleItem::SupportsDebugDraw() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391776)

<a id="sym-399364"></a>

## UNiagaraStackModuleItem::GetDebugDrawTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 120 · prototype

```
TOptional<FText> UNiagaraStackModuleItem::GetDebugDrawTooltip() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391777)

<a id="sym-399365"></a>

## UNiagaraStackModuleItem::IsDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 121 · prototype

```
bool UNiagaraStackModuleItem::IsDebugDrawEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391778)

<a id="sym-399366"></a>

## UNiagaraStackModuleItem::SetDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 122 · prototype

```
void UNiagaraStackModuleItem::SetDebugDrawEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391779)

<a id="sym-399367"></a>

## UNiagaraStackModuleItem::OpenSourceAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 124 · prototype

```
bool UNiagaraStackModuleItem::OpenSourceAsset() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391811)

<a id="sym-399368"></a>

## UNiagaraStackModuleItem::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 129 · prototype

```
void UNiagaraStackModuleItem::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391724)

<a id="sym-399369"></a>

## UNiagaraStackModuleItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 130 · prototype

```
void UNiagaraStackModuleItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391725)

<a id="sym-399370"></a>

## UNiagaraStackModuleItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 131 · prototype

```
void UNiagaraStackModuleItem::SetIsEnabledInternal(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391775)

<a id="sym-399371"></a>

## UNiagaraStackModuleItem::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 133 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackModuleItem::CanDropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399372"></a>

## UNiagaraStackModuleItem::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 134 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackModuleItem::DropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399373"></a>

## UNiagaraStackModuleItem::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 136 · prototype

```
const FCollectedUsageData & UNiagaraStackModuleItem::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399374"></a>

## UNiagaraStackModuleItem::FilterOutputCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 139 · prototype

```
bool UNiagaraStackModuleItem::FilterOutputCollection(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391764)

<a id="sym-399375"></a>

## UNiagaraStackModuleItem::FilterOutputCollectionChild

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 140 · prototype

```
bool UNiagaraStackModuleItem::FilterOutputCollectionChild(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391765)

<a id="sym-399376"></a>

## UNiagaraStackModuleItem::FilterLinkedInputCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 141 · prototype

```
bool UNiagaraStackModuleItem::FilterLinkedInputCollection(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391766)

<a id="sym-399377"></a>

## UNiagaraStackModuleItem::FilterLinkedInputCollectionChild

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 142 · prototype

```
bool UNiagaraStackModuleItem::FilterLinkedInputCollectionChild(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391767)

<a id="sym-399378"></a>

## UNiagaraStackModuleItem::RefreshIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 143 · prototype

```
void UNiagaraStackModuleItem::RefreshIssues(TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391756)

<a id="sym-399379"></a>

## UNiagaraStackModuleItem::RefreshIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 144 · prototype

```
void UNiagaraStackModuleItem::RefreshIsEnabled()
```

[Разбор связанной реализации](symbols-0392.md#sym-391768)

<a id="sym-399380"></a>

## UNiagaraStackModuleItem::OnMessageManagerRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 145 · prototype

```
void UNiagaraStackModuleItem::OnMessageManagerRefresh(const TArray<TSharedRef<const INiagaraMessage>> & NewMessages)
```

[Разбор связанной реализации](symbols-0392.md#sym-391769)

<a id="sym-399381"></a>

## UNiagaraStackModuleItem::GetUpgradeVersionFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 146 · prototype

```
FStackIssueFixDelegate UNiagaraStackModuleItem::GetUpgradeVersionFix()
```

[Разбор связанной реализации](symbols-0392.md#sym-391751)

<a id="sym-399382"></a>

## UNiagaraStackModuleItem::ReportScriptVersionChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItem.h, строка 147 · prototype

```
void UNiagaraStackModuleItem::ReportScriptVersionChange() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391755)

<a id="sym-399383"></a>

## UNiagaraStackModuleItemLinkedInputCollection::UNiagaraStackModuleItemLinkedInputCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 16 · prototype

```
UNiagaraStackModuleItemLinkedInputCollection::UNiagaraStackModuleItemLinkedInputCollection()
```

[Разбор связанной реализации](symbols-0392.md#sym-391812)

<a id="sym-399384"></a>

## UNiagaraStackModuleItemLinkedInputCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 18 · prototype

```
void UNiagaraStackModuleItemLinkedInputCollection::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraNodeFunctionCall & InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391813)

<a id="sym-399385"></a>

## UNiagaraStackModuleItemLinkedInputCollection::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 21 · prototype

```
FText UNiagaraStackModuleItemLinkedInputCollection::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391814)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399386"></a>

## UNiagaraStackModuleItemLinkedInputCollection::IsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 22 · prototype

```
bool UNiagaraStackModuleItemLinkedInputCollection::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391815)

<a id="sym-399387"></a>

## UNiagaraStackModuleItemLinkedInputCollection::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 23 · prototype

```
bool UNiagaraStackModuleItemLinkedInputCollection::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391816)

<a id="sym-399388"></a>

## UNiagaraStackModuleItemLinkedInputCollection::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 24 · prototype

```
EStackRowStyle UNiagaraStackModuleItemLinkedInputCollection::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391817)

<a id="sym-399389"></a>

## UNiagaraStackModuleItemLinkedInputCollection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 25 · prototype

```
bool UNiagaraStackModuleItemLinkedInputCollection::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391818)

<a id="sym-399390"></a>

## UNiagaraStackModuleItemLinkedInputCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 28 · prototype

```
void UNiagaraStackModuleItemLinkedInputCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391819)

<a id="sym-399391"></a>

## UNiagaraStackModuleItemLinkedInputCollection::GetCurrentChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemLinkedInputCollection.h, строка 31 · prototype

```
void UNiagaraStackModuleItemLinkedInputCollection::GetCurrentChangeIds(FGuid & OutOwningGraphChangeId,FGuid & OutFunctionGraphChangeId) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391822)

<a id="sym-399392"></a>

## UNiagaraStackModuleItemOutput::UNiagaraStackModuleItemOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 19 · prototype

```
UNiagaraStackModuleItemOutput::UNiagaraStackModuleItemOutput()
```

[Разбор связанной реализации](symbols-0392.md#sym-391823)

<a id="sym-399393"></a>

## UNiagaraStackModuleItemOutput::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 26 · prototype

```
void UNiagaraStackModuleItemOutput::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraNodeFunctionCall & InFunctionCallNode,FName InOutputParameterHandle,FNiagaraTypeDefinition InOutputType)
```

[Разбор связанной реализации](symbols-0392.md#sym-391824)

Комментарий исходника

```
Sets the Output data for this entry.
@param InFunctionCallNode The function call node representing the module in the stack graph which owns this Output.
@param InOutputParameterHandle The Namespace.Name handle for the Output to the owning module.
```

<a id="sym-399394"></a>

## UNiagaraStackModuleItemOutput::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 29 · prototype

```
FText UNiagaraStackModuleItemOutput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391825)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399395"></a>

## UNiagaraStackModuleItemOutput::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 30 · prototype

```
FText UNiagaraStackModuleItemOutput::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391827)

<a id="sym-399396"></a>

## UNiagaraStackModuleItemOutput::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 31 · prototype

```
bool UNiagaraStackModuleItemOutput::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391828)

<a id="sym-399397"></a>

## UNiagaraStackModuleItemOutput::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 32 · prototype

```
EStackRowStyle UNiagaraStackModuleItemOutput::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391829)

<a id="sym-399398"></a>

## UNiagaraStackModuleItemOutput::GetSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 33 · prototype

```
void UNiagaraStackModuleItemOutput::GetSearchItems(TArray<FStackSearchItem> & SearchItems) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391830)

<a id="sym-399399"></a>

## UNiagaraStackModuleItemOutput::GetOutputParameterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 36 · prototype

```
const FNiagaraParameterHandle & UNiagaraStackModuleItemOutput::GetOutputParameterHandle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391831)

Комментарий исходника

```
Gets the parameter handle which defined this Output in the module.
```

<a id="sym-399400"></a>

## UNiagaraStackModuleItemOutput::GetOutputParameterHandleText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 39 · prototype

```
FText UNiagaraStackModuleItemOutput::GetOutputParameterHandleText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391832)

Комментарий исходника

```
Gets the assigned parameter handle as displayable text.
```

<a id="sym-399401"></a>

## UNiagaraStackModuleItemOutput::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutput.h, строка 41 · prototype

```
const FCollectedUsageData & UNiagaraStackModuleItemOutput::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399402"></a>

## UNiagaraStackModuleItemOutputCollection::UNiagaraStackModuleItemOutputCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 16 · prototype

```
UNiagaraStackModuleItemOutputCollection::UNiagaraStackModuleItemOutputCollection()
```

[Разбор связанной реализации](symbols-0392.md#sym-391833)

<a id="sym-399403"></a>

## UNiagaraStackModuleItemOutputCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 18 · prototype

```
void UNiagaraStackModuleItemOutputCollection::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraNodeFunctionCall & InFunctionCallNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391834)

<a id="sym-399404"></a>

## UNiagaraStackModuleItemOutputCollection::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 21 · prototype

```
FText UNiagaraStackModuleItemOutputCollection::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391835)

Комментарий исходника

```
~ UNiagaraStackEntry interface
```

<a id="sym-399405"></a>

## UNiagaraStackModuleItemOutputCollection::IsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 22 · prototype

```
bool UNiagaraStackModuleItemOutputCollection::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391836)

<a id="sym-399406"></a>

## UNiagaraStackModuleItemOutputCollection::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 23 · prototype

```
bool UNiagaraStackModuleItemOutputCollection::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391837)

<a id="sym-399407"></a>

## UNiagaraStackModuleItemOutputCollection::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 24 · prototype

```
EStackRowStyle UNiagaraStackModuleItemOutputCollection::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391838)

<a id="sym-399408"></a>

## UNiagaraStackModuleItemOutputCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 27 · prototype

```
void UNiagaraStackModuleItemOutputCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391839)

<a id="sym-399409"></a>

## UNiagaraStackModuleItemOutputCollection::GetCurrentChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackModuleItemOutputCollection.h, строка 30 · prototype

```
void UNiagaraStackModuleItemOutputCollection::GetCurrentChangeIds(FGuid & OutOwningGraphChangeId,FGuid & OutFunctionGraphChangeId) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391842)

<a id="sym-399410"></a>

## UNiagaraStackNote::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 20 · prototype

```
void UNiagaraStackNote::Initialize(FRequiredEntryData InRequiredEntryData,FString InTargetStackEntryKey)
```

[Разбор связанной реализации](symbols-0392.md#sym-391843)

<a id="sym-399411"></a>

## UNiagaraStackNote::GetTargetStackEntryKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 22 · prototype

```
FString UNiagaraStackNote::GetTargetStackEntryKey() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391844)

<a id="sym-399412"></a>

## UNiagaraStackNote::GetTargetStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 23 · prototype

```
TOptional<FNiagaraStackNoteData> UNiagaraStackNote::GetTargetStackNoteData() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391845)

<a id="sym-399413"></a>

## UNiagaraStackNote::RequestEditHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 25 · function

```
void UNiagaraStackNote::RequestEditHeader() const
```

Передаёт управление OnRequestEditHeaderDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает OnRequestEditHeaderDelegate.ExecuteIfBound()
```

<a id="sym-399414"></a>

## UNiagaraStackNote::ToggleInlineDisplay

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 26 · prototype

```
void UNiagaraStackNote::ToggleInlineDisplay()
```

[Разбор связанной реализации](symbols-0392.md#sym-391846)

<a id="sym-399415"></a>

## UNiagaraStackNote::DeleteTargetStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 27 · prototype

```
void UNiagaraStackNote::DeleteTargetStackNote()
```

[Разбор связанной реализации](symbols-0392.md#sym-391847)

<a id="sym-399416"></a>

## UNiagaraStackNote::UpdateNoteColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 28 · prototype

```
void UNiagaraStackNote::UpdateNoteColor(FLinearColor LinearColor)
```

[Разбор связанной реализации](symbols-0392.md#sym-391848)

<a id="sym-399417"></a>

## UNiagaraStackNote::OnRequestEditHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 30 · function

```
FSimpleDelegate & UNiagaraStackNote::OnRequestEditHeader()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnRequestEditHeaderDelegate
```

<a id="sym-399418"></a>

## UNiagaraStackNote::OnNoteChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 33 · function

```
FOnNoteChanged & UNiagaraStackNote::OnNoteChanged()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnNoteChangedDelegate
```

<a id="sym-399419"></a>

## UNiagaraStackNote::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 35 · prototype

```
bool UNiagaraStackNote::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391849)

<a id="sym-399420"></a>

## UNiagaraStackNote::GetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 37 · prototype

```
FLinearColor UNiagaraStackNote::GetColor() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391855)

<a id="sym-399421"></a>

## UNiagaraStackNote::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 39 · function

```
bool UNiagaraStackNote::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-399422"></a>

## UNiagaraStackNote::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 40 · prototype

```
EStackRowStyle UNiagaraStackNote::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391850)

<a id="sym-399423"></a>

## UNiagaraStackNote::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 41 · function

```
bool UNiagaraStackNote::GetCanExpand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-399424"></a>

## UNiagaraStackNote::KeepExpanderIndentation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 42 · function

```
bool UNiagaraStackNote::KeepExpanderIndentation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-399425"></a>

## UNiagaraStackNote::SupportsRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 44 · function

```
bool UNiagaraStackNote::SupportsRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-399426"></a>

## UNiagaraStackNote::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 45 · function

```
bool UNiagaraStackNote::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-399427"></a>

## UNiagaraStackNote::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 46 · function

```
bool UNiagaraStackNote::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-399428"></a>

## UNiagaraStackNote::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 48 · prototype

```
void UNiagaraStackNote::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391851)

<a id="sym-399429"></a>

## UNiagaraStackNote::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 49 · prototype

```
void UNiagaraStackNote::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391852)

<a id="sym-399430"></a>

## UNiagaraStackNote::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 51 · prototype

```
bool UNiagaraStackNote::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391853)

<a id="sym-399431"></a>

## UNiagaraStackNote::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackNote.h, строка 52 · prototype

```
bool UNiagaraStackNote::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391854)

<a id="sym-399432"></a>

## UNiagaraStackObject::UNiagaraStackObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 24 · prototype

```
UNiagaraStackObject::UNiagaraStackObject()
```

[Разбор связанной реализации](symbols-0392.md#sym-391856)

<a id="sym-399433"></a>

## UNiagaraStackObject::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 32 · prototype

```
void UNiagaraStackObject::Initialize(FRequiredEntryData InRequiredEntryData,UObject * InObject,bool bInIsTopLevelObject,bool bInHideTopLevelCategories,FString InOwnerStackItemEditorDataKey,UNiagaraNode * InOwningNiagaraNode=nullptr)
```

[Разбор связанной реализации](symbols-0392.md#sym-391857)

Комментарий исходника

```
Initialized an entry for displaying a UObject in the niagara stack. 
@param InRequiredEntryData Struct with required data for all stack entries.
@param InObject The object to be displayed in the stack.
@param bInIsTopLevelObject Whether or not the object being displayed should be treated as a top level object shown in the root of the stack.  This can be used to make layout decisions such as category styling.
@param InOwnerStackItemEditorDataKey The stack editor data key of the owning stack entry. 
@param InOwningNiagaraNode An optional niagara node which owns this object.
```

<a id="sym-399434"></a>

## UNiagaraStackObject::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 48 · prototype

```
void UNiagaraStackObject::Initialize(FRequiredEntryData InRequiredEntryData,UObject * InOwningObject,TSharedRef<FStructOnScope> InDisplayedStruct,const FString & InStructName,bool bInIsTopLevelStruct,bool bInHideTopLevelCategories,FString InOwnerStackItemEditorDataKey,UNiagaraNode * InOwningNiagaraNode=nullptr)
```

[Разбор связанной реализации](symbols-0392.md#sym-391858)

Комментарий исходника

```
Initializes an entry for displaying a UStruct in the niagara stack.
@param InRequiredEntryData Struct with required data for all stack entries.
@param InOwningObject The object which owns the struct being displayed in the stack.
@param InStruct The struct which will be displayed in the stack.
@param InStructName A unique name for the struct which is used for identification and for generating the stack editor data key.
@param bInIsTopLevelStruct Whether or not the struct being displayed should be treated as a top level object shown in the root of the stack.  This can be used to make layout decisions such as category styling.
@param InOwnerStackItemEditorDataKey The stack editor data key of the owning stack entry.
@param InOwningNiagaraNode An optional niagara node which owns the displayed struct.
```

<a id="sym-399435"></a>

## UNiagaraStackObject::SetOnFilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 64 · prototype

```
void UNiagaraStackObject::SetOnFilterDetailNodes(FNiagaraStackObjectShared::FOnFilterDetailNodes InOnFilterDetailNodes,EDetailNodeFilterMode FilterMode=EDetailNodeFilterMode::FilterRootNodesOnly)
```

[Разбор связанной реализации](symbols-0392.md#sym-391859)

<a id="sym-399436"></a>

## UNiagaraStackObject::RegisterInstancedCustomPropertyLayout

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 66 · prototype

```
void UNiagaraStackObject::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-0392.md#sym-391860)

<a id="sym-399437"></a>

## UNiagaraStackObject::RegisterInstancedCustomPropertyTypeLayout

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 67 · prototype

```
void UNiagaraStackObject::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

[Разбор связанной реализации](symbols-0392.md#sym-391861)

<a id="sym-399438"></a>

## UNiagaraStackObject::GetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 69 · function

```
UObject * UNiagaraStackObject::GetObject() const
```

Возвращает результат WeakObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает WeakObject.Get()
```

<a id="sym-399439"></a>

## UNiagaraStackObject::GetDisplayedStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 70 · function

```
TSharedPtr<FStructOnScope> UNiagaraStackObject::GetDisplayedStruct() const
```

AST · строки 70–70

```
70 Возвращает DisplayedStruct
```

<a id="sym-399440"></a>

## UNiagaraStackObject::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 73 · prototype

```
void UNiagaraStackObject::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0392.md#sym-391862)

Комментарий исходника

```
~ FNotifyHook interface
```

<a id="sym-399441"></a>

## UNiagaraStackObject::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 74 · prototype

```
void UNiagaraStackObject::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0392.md#sym-391863)

<a id="sym-399442"></a>

## UNiagaraStackObject::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 77 · prototype

```
bool UNiagaraStackObject::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391864)

Комментарий исходника

```
~ UNiagaraStackEntry interface+
```

<a id="sym-399443"></a>

## UNiagaraStackObject::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 78 · prototype

```
bool UNiagaraStackObject::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391865)

<a id="sym-399444"></a>

## UNiagaraStackObject::GetDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 79 · prototype

```
UObject * UNiagaraStackObject::GetDisplayedObject() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391866)

<a id="sym-399445"></a>

## UNiagaraStackObject::SetObjectGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 81 · function

```
void UNiagaraStackObject::SetObjectGuid(FGuid InGuid)
```

Выполняет присваивание ObjectGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в ObjectGuid значение InGuid
```

<a id="sym-399446"></a>

## UNiagaraStackObject::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 82 · function

```
bool UNiagaraStackObject::SupportsSummaryView() const
```

AST · строки 82–82

```
82 Возвращает ObjectGuid.IsSet() && ObjectGuid->IsValid()
```

<a id="sym-399447"></a>

## UNiagaraStackObject::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 83 · prototype

```
FHierarchyElementIdentity UNiagaraStackObject::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391867)

<a id="sym-399448"></a>

## UNiagaraStackObject::GetCustomName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 86 · function

```
FName UNiagaraStackObject::GetCustomName() const
```

AST · строки 86–86

```
86 Возвращает CustomName
```

<a id="sym-399449"></a>

## UNiagaraStackObject::SetCustomName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 89 · function

```
void UNiagaraStackObject::SetCustomName(FName InCustomName)
```

Выполняет присваивание CustomName из InCustomName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в CustomName значение InCustomName
```

<a id="sym-399450"></a>

## UNiagaraStackObject::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 92 · prototype

```
void UNiagaraStackObject::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391868)

<a id="sym-399451"></a>

## UNiagaraStackObject::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 94 · prototype

```
void UNiagaraStackObject::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391869)

<a id="sym-399452"></a>

## UNiagaraStackObject::PostRefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 95 · prototype

```
void UNiagaraStackObject::PostRefreshChildrenInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391873)

<a id="sym-399453"></a>

## UNiagaraStackObject::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 97 · prototype

```
bool UNiagaraStackObject::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391874)

<a id="sym-399454"></a>

## UNiagaraStackObject::PropertyRowsRefreshed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 99 · prototype

```
void UNiagaraStackObject::PropertyRowsRefreshed()
```

[Разбор связанной реализации](symbols-0392.md#sym-391875)

<a id="sym-399455"></a>

## UNiagaraStackObject::OnMessageManagerRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObject.h, строка 100 · prototype

```
void UNiagaraStackObject::OnMessageManagerRefresh(const TArray<TSharedRef<const INiagaraMessage>> & NewMessages)
```

[Разбор связанной реализации](symbols-0392.md#sym-391876)

<a id="sym-399456"></a>

## INiagaraStackObjectIssueGenerator::~INiagaraStackObjectIssueGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObjectIssueGenerator.h, строка 12 · prototype

```
INiagaraStackObjectIssueGenerator::~INiagaraStackObjectIssueGenerator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-399457"></a>

## INiagaraStackObjectIssueGenerator::GenerateIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObjectIssueGenerator.h, строка 13 · prototype

```
void INiagaraStackObjectIssueGenerator::GenerateIssues(void * Object,UNiagaraStackObject * StackObject,TArray<UNiagaraStackEntry::FStackIssue> & NewIssues)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-399458"></a>

## FNiagaraPlatformSetIssueGenerator::GenerateIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObjectIssueGenerator.h, строка 19 · prototype

```
void FNiagaraPlatformSetIssueGenerator::GenerateIssues(void * Object,UNiagaraStackObject * StackObject,TArray<UNiagaraStackEntry::FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391878)

<a id="sym-399459"></a>

## FNiagaraPlatformSetIssueGenerator::FixIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObjectIssueGenerator.h, строка 21 · prototype

```
void FNiagaraPlatformSetIssueGenerator::FixIssue(FNiagaraPlatformSet * PlatformSet,TWeakObjectPtr<UObject> WeakObject,FName CVarName)
```

[Разбор связанной реализации](symbols-0392.md#sym-391879)

<a id="sym-399460"></a>

## FNiagaraStackObjectShared::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackObjectShared.h, строка 11 · prototype

```
FNiagaraStackObjectShared::DECLARE_DELEGATE_TwoParams(FOnFilterDetailNodes,const TArray<TSharedRef<IDetailTreeNode>> &,TArray<TSharedRef<IDetailTreeNode>> &)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFilterDetailNodes,const TArray<TSharedRef<IDetailTreeNode>> &,TArray<TSharedRef<IDetailTreeNode>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-399461"></a>

## UNiagaraStackPropertyRow::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 19 · prototype

```
void UNiagaraStackPropertyRow::Initialize(FRequiredEntryData InRequiredEntryData,TSharedRef<IDetailTreeNode> InDetailTreeNode,bool bInIsTopLevelProperty,bool bInHideTopLevelCategories,FString InOwnerStackItemEditorDataKey,FString InOwnerStackEditorDataKey,UNiagaraNode * InOwningNiagaraNode)
```

[Разбор связанной реализации](symbols-0392.md#sym-391881)

<a id="sym-399462"></a>

## UNiagaraStackPropertyRow::SetOnFilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 28 · function

```
void UNiagaraStackPropertyRow::SetOnFilterDetailNodes(FNiagaraStackObjectShared::FOnFilterDetailNodes InOnFilterDetailNodes)
```

Выполняет присваивание OnFilterDetailNodes из InOnFilterDetailNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в OnFilterDetailNodes значение InOnFilterDetailNodes
```

<a id="sym-399463"></a>

## UNiagaraStackPropertyRow::SetPropertyCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 30 · prototype

```
void UNiagaraStackPropertyRow::SetPropertyCustomization(TSharedPtr<const FNiagaraStackObjectPropertyCustomization> Customization)
```

[Разбор связанной реализации](symbols-0392.md#sym-391884)

<a id="sym-399464"></a>

## UNiagaraStackPropertyRow::GetCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 31 · function

```
TSharedPtr<const FNiagaraStackObjectPropertyCustomization> UNiagaraStackPropertyRow::GetCustomization() const
```

AST · строки 31–31

```
31 Возвращает PropertyCustomization
```

<a id="sym-399465"></a>

## UNiagaraStackPropertyRow::GetStackRowStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 33 · prototype

```
EStackRowStyle UNiagaraStackPropertyRow::GetStackRowStyle() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391885)

<a id="sym-399466"></a>

## UNiagaraStackPropertyRow::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 35 · prototype

```
bool UNiagaraStackPropertyRow::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391886)

<a id="sym-399467"></a>

## UNiagaraStackPropertyRow::GetDetailTreeNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 37 · prototype

```
TSharedRef<IDetailTreeNode> UNiagaraStackPropertyRow::GetDetailTreeNode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391882)

<a id="sym-399468"></a>

## UNiagaraStackPropertyRow::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 39 · prototype

```
bool UNiagaraStackPropertyRow::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391883)

<a id="sym-399469"></a>

## UNiagaraStackPropertyRow::HasOverridenContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 41 · prototype

```
bool UNiagaraStackPropertyRow::HasOverridenContent() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391887)

<a id="sym-399470"></a>

## UNiagaraStackPropertyRow::IsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 43 · prototype

```
bool UNiagaraStackPropertyRow::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391888)

<a id="sym-399471"></a>

## UNiagaraStackPropertyRow::SupportsStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 45 · function

```
bool UNiagaraStackPropertyRow::SupportsStackNotes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-399472"></a>

## UNiagaraStackPropertyRow::CanDrag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 47 · prototype

```
bool UNiagaraStackPropertyRow::CanDrag() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391889)

<a id="sym-399473"></a>

## UNiagaraStackPropertyRow::SetOwnerGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 49 · function

```
void UNiagaraStackPropertyRow::SetOwnerGuid(TOptional<FGuid> InGuid)
```

Выполняет присваивание OwnerGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в OwnerGuid значение InGuid
```

<a id="sym-399474"></a>

## UNiagaraStackPropertyRow::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 51 · prototype

```
bool UNiagaraStackPropertyRow::SupportsCopy() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391890)

<a id="sym-399475"></a>

## UNiagaraStackPropertyRow::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 53 · prototype

```
bool UNiagaraStackPropertyRow::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391891)

<a id="sym-399476"></a>

## UNiagaraStackPropertyRow::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 55 · prototype

```
void UNiagaraStackPropertyRow::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391892)

<a id="sym-399477"></a>

## UNiagaraStackPropertyRow::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 57 · prototype

```
bool UNiagaraStackPropertyRow::SupportsPaste() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391893)

<a id="sym-399478"></a>

## UNiagaraStackPropertyRow::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 59 · prototype

```
bool UNiagaraStackPropertyRow::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391894)

<a id="sym-399479"></a>

## UNiagaraStackPropertyRow::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 61 · prototype

```
FText UNiagaraStackPropertyRow::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391895)

<a id="sym-399480"></a>

## UNiagaraStackPropertyRow::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 63 · prototype

```
void UNiagaraStackPropertyRow::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391896)

<a id="sym-399481"></a>

## UNiagaraStackPropertyRow::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 66 · prototype

```
void UNiagaraStackPropertyRow::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391897)

<a id="sym-399482"></a>

## UNiagaraStackPropertyRow::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 68 · prototype

```
void UNiagaraStackPropertyRow::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391898)

<a id="sym-399483"></a>

## UNiagaraStackPropertyRow::RefreshCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 69 · prototype

```
void UNiagaraStackPropertyRow::RefreshCustomization()
```

[Разбор связанной реализации](symbols-0392.md#sym-391900)

<a id="sym-399484"></a>

## UNiagaraStackPropertyRow::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 71 · prototype

```
int32 UNiagaraStackPropertyRow::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391901)

<a id="sym-399485"></a>

## UNiagaraStackPropertyRow::GetSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 73 · prototype

```
void UNiagaraStackPropertyRow::GetSearchItems(TArray<FStackSearchItem> & SearchItems) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391902)

<a id="sym-399486"></a>

## UNiagaraStackPropertyRow::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 75 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackPropertyRow::CanDropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399487"></a>

## UNiagaraStackPropertyRow::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 77 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackPropertyRow::DropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399488"></a>

## UNiagaraStackPropertyRow::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 79 · prototype

```
bool UNiagaraStackPropertyRow::SupportsSummaryView() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391906)

<a id="sym-399489"></a>

## UNiagaraStackPropertyRow::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 80 · prototype

```
FHierarchyElementIdentity UNiagaraStackPropertyRow::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391907)

<a id="sym-399490"></a>

## UNiagaraStackPropertyRow::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackPropertyRow.h, строка 82 · prototype

```
bool UNiagaraStackPropertyRow::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391908)

<a id="sym-399491"></a>

## UNiagaraStackRenderItemGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 19 · prototype

```
void UNiagaraStackRenderItemGroup::Initialize(FRequiredEntryData InRequiredEntryData,TSharedPtr<INiagaraStackRenderersOwner> InRenderersOwner)
```

[Разбор связанной реализации](symbols-0392.md#sym-391923)

<a id="sym-399492"></a>

## UNiagaraStackRenderItemGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 21 · prototype

```
UNiagaraStackEntry::EIconMode UNiagaraStackRenderItemGroup::GetSupportedIconMode() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391924)

<a id="sym-399493"></a>

## UNiagaraStackRenderItemGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 22 · prototype

```
const FSlateBrush * UNiagaraStackRenderItemGroup::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391925)

<a id="sym-399494"></a>

## UNiagaraStackRenderItemGroup::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 23 · prototype

```
FText UNiagaraStackRenderItemGroup::GetIconText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391926)

<a id="sym-399495"></a>

## UNiagaraStackRenderItemGroup::GetRenderersOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 25 · function

```
TSharedPtr<INiagaraStackRenderersOwner> UNiagaraStackRenderItemGroup::GetRenderersOwner() const
```

AST · строки 25–25

```
25 Возвращает RenderersOwner
```

<a id="sym-399496"></a>

## UNiagaraStackRenderItemGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 27 · prototype

```
bool UNiagaraStackRenderItemGroup::GetCanExpandInOverview() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391927)

<a id="sym-399497"></a>

## UNiagaraStackRenderItemGroup::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 29 · function

```
bool UNiagaraStackRenderItemGroup::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-399498"></a>

## UNiagaraStackRenderItemGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 30 · prototype

```
bool UNiagaraStackRenderItemGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391928)

<a id="sym-399499"></a>

## UNiagaraStackRenderItemGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 31 · prototype

```
FText UNiagaraStackRenderItemGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391929)

<a id="sym-399500"></a>

## UNiagaraStackRenderItemGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 32 · prototype

```
void UNiagaraStackRenderItemGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391930)

<a id="sym-399501"></a>

## UNiagaraStackRenderItemGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 35 · prototype

```
void UNiagaraStackRenderItemGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391931)

<a id="sym-399502"></a>

## UNiagaraStackRenderItemGroup::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 36 · prototype

```
void UNiagaraStackRenderItemGroup::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391937)

<a id="sym-399503"></a>

## UNiagaraStackRenderItemGroup::OwnerRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 38 · prototype

```
void UNiagaraStackRenderItemGroup::OwnerRenderersChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391933)

<a id="sym-399504"></a>

## UNiagaraStackRenderItemGroup::ChildRequestCanPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 40 · prototype

```
bool UNiagaraStackRenderItemGroup::ChildRequestCanPaste(const UNiagaraClipboardContent * ClipboardContent,FText & OutCanPasteMessage)
```

[Разбор связанной реализации](symbols-0392.md#sym-391934)

<a id="sym-399505"></a>

## UNiagaraStackRenderItemGroup::ChildRequestPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 41 · prototype

```
void UNiagaraStackRenderItemGroup::ChildRequestPaste(const UNiagaraClipboardContent * ClipboardContent,int32 PasteIndex,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391935)

<a id="sym-399506"></a>

## UNiagaraStackRenderItemGroup::OnRendererAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRenderItemGroup.h, строка 44 · prototype

```
void UNiagaraStackRenderItemGroup::OnRendererAdded(UNiagaraRendererProperties * RendererProperties) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391936)

<a id="sym-399507"></a>

## UNiagaraStackRendererItem::UNiagaraStackRendererItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 22 · prototype

```
UNiagaraStackRendererItem::UNiagaraStackRendererItem()
```

[Разбор связанной реализации](symbols-0392.md#sym-391938)

<a id="sym-399508"></a>

## UNiagaraStackRendererItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 24 · prototype

```
void UNiagaraStackRendererItem::Initialize(FRequiredEntryData InRequiredEntryData,TSharedPtr<INiagaraStackRenderersOwner> InRenderersOwner,UNiagaraRendererProperties * InRendererProperties)
```

[Разбор связанной реализации](symbols-0392.md#sym-391939)

<a id="sym-399509"></a>

## UNiagaraStackRendererItem::GetRendererProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 26 · prototype

```
UNiagaraRendererProperties * UNiagaraStackRendererItem::GetRendererProperties()
```

[Разбор связанной реализации](symbols-0392.md#sym-391951)

<a id="sym-399510"></a>

## UNiagaraStackRendererItem::GetRendererProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 27 · prototype

```
const UNiagaraRendererProperties * UNiagaraStackRendererItem::GetRendererProperties() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391952)

<a id="sym-399511"></a>

## UNiagaraStackRendererItem::OpenSourceCodeLocation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 29 · prototype

```
void UNiagaraStackRendererItem::OpenSourceCodeLocation() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391953)

<a id="sym-399512"></a>

## UNiagaraStackRendererItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 31 · prototype

```
FText UNiagaraStackRendererItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391954)

<a id="sym-399513"></a>

## UNiagaraStackRendererItem::SupportsCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 33 · function

```
bool UNiagaraStackRendererItem::SupportsCut() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-399514"></a>

## UNiagaraStackRendererItem::TestCanCutWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 34 · prototype

```
bool UNiagaraStackRendererItem::TestCanCutWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391955)

<a id="sym-399515"></a>

## UNiagaraStackRendererItem::GetCutTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 35 · prototype

```
FText UNiagaraStackRendererItem::GetCutTransactionText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391956)

<a id="sym-399516"></a>

## UNiagaraStackRendererItem::CopyForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 36 · prototype

```
void UNiagaraStackRendererItem::CopyForCut(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391957)

<a id="sym-399517"></a>

## UNiagaraStackRendererItem::RemoveForCut

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 37 · prototype

```
void UNiagaraStackRendererItem::RemoveForCut()
```

[Разбор связанной реализации](symbols-0392.md#sym-391958)

<a id="sym-399518"></a>

## UNiagaraStackRendererItem::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 39 · function

```
bool UNiagaraStackRendererItem::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-399519"></a>

## UNiagaraStackRendererItem::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 40 · prototype

```
bool UNiagaraStackRendererItem::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391959)

<a id="sym-399520"></a>

## UNiagaraStackRendererItem::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 41 · prototype

```
void UNiagaraStackRendererItem::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391960)

<a id="sym-399521"></a>

## UNiagaraStackRendererItem::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 43 · function

```
bool UNiagaraStackRendererItem::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-399522"></a>

## UNiagaraStackRendererItem::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 44 · prototype

```
bool UNiagaraStackRendererItem::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391961)

<a id="sym-399523"></a>

## UNiagaraStackRendererItem::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 45 · prototype

```
FText UNiagaraStackRendererItem::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391962)

<a id="sym-399524"></a>

## UNiagaraStackRendererItem::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 46 · prototype

```
void UNiagaraStackRendererItem::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0392.md#sym-391963)

<a id="sym-399525"></a>

## UNiagaraStackRendererItem::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 48 · function

```
bool UNiagaraStackRendererItem::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-399526"></a>

## UNiagaraStackRendererItem::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 49 · prototype

```
bool UNiagaraStackRendererItem::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391964)

<a id="sym-399527"></a>

## UNiagaraStackRendererItem::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 50 · prototype

```
FText UNiagaraStackRendererItem::GetDeleteTransactionText() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391965)

<a id="sym-399528"></a>

## UNiagaraStackRendererItem::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 51 · prototype

```
void UNiagaraStackRendererItem::Delete()
```

[Разбор связанной реализации](symbols-0392.md#sym-391966)

<a id="sym-399529"></a>

## UNiagaraStackRendererItem::SupportsInheritance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 53 · function

```
bool UNiagaraStackRendererItem::SupportsInheritance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-399530"></a>

## UNiagaraStackRendererItem::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 54 · prototype

```
bool UNiagaraStackRendererItem::GetIsInherited() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391967)

<a id="sym-399531"></a>

## UNiagaraStackRendererItem::GetInheritanceMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 55 · prototype

```
FText UNiagaraStackRendererItem::GetInheritanceMessage() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391968)

<a id="sym-399532"></a>

## UNiagaraStackRendererItem::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 57 · function

```
bool UNiagaraStackRendererItem::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-399533"></a>

## UNiagaraStackRendererItem::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 58 · prototype

```
FHierarchyElementIdentity UNiagaraStackRendererItem::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391969)

<a id="sym-399534"></a>

## UNiagaraStackRendererItem::SupportsRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 60 · function

```
bool UNiagaraStackRendererItem::SupportsRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-399535"></a>

## UNiagaraStackRendererItem::SupportsStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 62 · function

```
bool UNiagaraStackRendererItem::SupportsStackNotes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-399536"></a>

## UNiagaraStackRendererItem::HasBaseRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 64 · prototype

```
bool UNiagaraStackRendererItem::HasBaseRenderer() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391970)

<a id="sym-399537"></a>

## UNiagaraStackRendererItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 66 · function

```
bool UNiagaraStackRendererItem::SupportsChangeEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-399538"></a>

## UNiagaraStackRendererItem::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 67 · prototype

```
bool UNiagaraStackRendererItem::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391974)

<a id="sym-399539"></a>

## UNiagaraStackRendererItem::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 69 · function

```
EIconMode UNiagaraStackRendererItem::GetSupportedIconMode() const
```

AST · строки 69–69

```
69 Возвращает EIconMode::Brush
```

<a id="sym-399540"></a>

## UNiagaraStackRendererItem::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 70 · prototype

```
const FSlateBrush * UNiagaraStackRendererItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391976)

<a id="sym-399541"></a>

## UNiagaraStackRendererItem::SupportsResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 72 · function

```
bool UNiagaraStackRendererItem::SupportsResetToBase() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-399542"></a>

## UNiagaraStackRendererItem::TestCanResetToBaseWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 73 · prototype

```
bool UNiagaraStackRendererItem::TestCanResetToBaseWithMessage(FText & OutCanResetToBaseMessage) const
```

[Разбор связанной реализации](symbols-0392.md#sym-391971)

<a id="sym-399543"></a>

## UNiagaraStackRendererItem::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 74 · prototype

```
void UNiagaraStackRendererItem::ResetToBase()
```

[Разбор связанной реализации](symbols-0392.md#sym-391972)

<a id="sym-399544"></a>

## UNiagaraStackRendererItem::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 76 · prototype

```
bool UNiagaraStackRendererItem::GetShouldShowInOverview() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391973)

<a id="sym-399545"></a>

## UNiagaraStackRendererItem::GetMissingVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 78 · prototype

```
TArray<FNiagaraVariable> UNiagaraStackRendererItem::GetMissingVariables(UNiagaraRendererProperties * RendererProperties,const FVersionedNiagaraEmitterData * EmitterData)
```

[Разбор связанной реализации](symbols-0392.md#sym-391946)

<a id="sym-399546"></a>

## UNiagaraStackRendererItem::AddMissingVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 79 · prototype

```
bool UNiagaraStackRendererItem::AddMissingVariable(const FVersionedNiagaraEmitterData * EmitterData,const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0392.md#sym-391948)

<a id="sym-399547"></a>

## UNiagaraStackRendererItem::IsExcludedFromScalability

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 81 · prototype

```
bool UNiagaraStackRendererItem::IsExcludedFromScalability() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391949)

<a id="sym-399548"></a>

## UNiagaraStackRendererItem::IsOwningEmitterExcludedFromScalability

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 82 · prototype

```
bool UNiagaraStackRendererItem::IsOwningEmitterExcludedFromScalability() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391950)

<a id="sym-399549"></a>

## UNiagaraStackRendererItem::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 84 · prototype

```
const FCollectedUsageData & UNiagaraStackRendererItem::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399550"></a>

## UNiagaraStackRendererItem::CanMoveRendererUp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 86 · prototype

```
bool UNiagaraStackRendererItem::CanMoveRendererUp() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391942)

<a id="sym-399551"></a>

## UNiagaraStackRendererItem::MoveRendererUp

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 87 · prototype

```
void UNiagaraStackRendererItem::MoveRendererUp() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391943)

<a id="sym-399552"></a>

## UNiagaraStackRendererItem::CanMoveRendererDown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 88 · prototype

```
bool UNiagaraStackRendererItem::CanMoveRendererDown() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391944)

<a id="sym-399553"></a>

## UNiagaraStackRendererItem::MoveRendererDown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 89 · prototype

```
void UNiagaraStackRendererItem::MoveRendererDown() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391945)

<a id="sym-399554"></a>

## UNiagaraStackRendererItem::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 91 · prototype

```
void UNiagaraStackRendererItem::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0392.md#sym-391940)

<a id="sym-399555"></a>

## UNiagaraStackRendererItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 93 · prototype

```
void UNiagaraStackRendererItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391977)

<a id="sym-399556"></a>

## UNiagaraStackRendererItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 95 · prototype

```
void UNiagaraStackRendererItem::SetIsEnabledInternal(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391975)

<a id="sym-399557"></a>

## UNiagaraStackRendererItem::RendererChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 98 · prototype

```
void UNiagaraStackRendererItem::RendererChanged()
```

[Разбор связанной реализации](symbols-0392.md#sym-391983)

<a id="sym-399558"></a>

## UNiagaraStackRendererItem::RefreshIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 99 · prototype

```
void UNiagaraStackRendererItem::RefreshIssues(TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391980)

<a id="sym-399559"></a>

## UNiagaraStackRendererItem::ProcessRendererIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 100 · prototype

```
void UNiagaraStackRendererItem::ProcessRendererIssues(const TArray<FNiagaraRendererFeedback> & InIssues,EStackIssueSeverity Severity,TArray<FStackIssue> & OutIssues)
```

[Разбор связанной реализации](symbols-0392.md#sym-391978)

<a id="sym-399560"></a>

## UNiagaraStackRendererItem::SupportsDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 102 · prototype

```
bool UNiagaraStackRendererItem::SupportsDebugDraw() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391984)

<a id="sym-399561"></a>

## UNiagaraStackRendererItem::GetDebugDrawTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 103 · prototype

```
TOptional<FText> UNiagaraStackRendererItem::GetDebugDrawTooltip() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391985)

<a id="sym-399562"></a>

## UNiagaraStackRendererItem::IsDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 104 · prototype

```
bool UNiagaraStackRendererItem::IsDebugDrawEnabled() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391986)

<a id="sym-399563"></a>

## UNiagaraStackRendererItem::SetDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 105 · prototype

```
void UNiagaraStackRendererItem::SetDebugDrawEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0392.md#sym-391987)

<a id="sym-399564"></a>

## UNiagaraStackRendererItem::GetCustomIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRendererItem.h, строка 107 · prototype

```
TArray<FNiagaraStackItemCustomIcon> UNiagaraStackRendererItem::GetCustomIcons() const
```

[Разбор связанной реализации](symbols-0392.md#sym-391988)

<a id="sym-399565"></a>

## UNiagaraStackRoot::UNiagaraStackRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 27 · prototype

```
UNiagaraStackRoot::UNiagaraStackRoot()
```

[Разбор связанной реализации](symbols-0393.md#sym-392065)

<a id="sym-399566"></a>

## UNiagaraStackRoot::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 29 · prototype

```
void UNiagaraStackRoot::Initialize(FRequiredEntryData InRequiredEntryData,bool bInIncludeSystemInformation,bool bInIncludeEmitterInformation)
```

[Разбор связанной реализации](symbols-0393.md#sym-392066)

<a id="sym-399567"></a>

## UNiagaraStackRoot::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 30 · prototype

```
void UNiagaraStackRoot::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392067)

<a id="sym-399568"></a>

## UNiagaraStackRoot::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 32 · prototype

```
bool UNiagaraStackRoot::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392068)

<a id="sym-399569"></a>

## UNiagaraStackRoot::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 33 · prototype

```
bool UNiagaraStackRoot::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392069)

<a id="sym-399570"></a>

## UNiagaraStackRoot::GetRenderGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 35 · prototype

```
UNiagaraStackRenderItemGroup * UNiagaraStackRoot::GetRenderGroup() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392070)

<a id="sym-399571"></a>

## UNiagaraStackRoot::GetCommentCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 36 · prototype

```
UNiagaraStackCommentCollection * UNiagaraStackRoot::GetCommentCollection() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392071)

<a id="sym-399572"></a>

## UNiagaraStackRoot::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 39 · prototype

```
void UNiagaraStackRoot::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392072)

<a id="sym-399573"></a>

## UNiagaraStackRoot::EmitterArraysChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 42 · prototype

```
void UNiagaraStackRoot::EmitterArraysChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392095)

<a id="sym-399574"></a>

## UNiagaraStackRoot::OnSummaryViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 43 · prototype

```
void UNiagaraStackRoot::OnSummaryViewStateChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392096)

<a id="sym-399575"></a>

## UNiagaraStackRoot::RefreshSystemChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 45 · prototype

```
void UNiagaraStackRoot::RefreshSystemChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392073)

<a id="sym-399576"></a>

## UNiagaraStackRoot::RefreshEmitterFullChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 46 · prototype

```
void UNiagaraStackRoot::RefreshEmitterFullChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392074)

<a id="sym-399577"></a>

## UNiagaraStackRoot::RefreshEmitterSummaryChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 47 · prototype

```
void UNiagaraStackRoot::RefreshEmitterSummaryChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392075)

<a id="sym-399578"></a>

## UNiagaraStackRoot::RefreshEmitterStatelessChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 48 · prototype

```
void UNiagaraStackRoot::RefreshEmitterStatelessChildren(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392076)

<a id="sym-399579"></a>

## UNiagaraStackRoot::GetOrCreateSystemPropertiesGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 50 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateSystemPropertiesGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392077)

<a id="sym-399580"></a>

## UNiagaraStackRoot::GetOrCreateSystemUserParametersGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 51 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateSystemUserParametersGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392078)

<a id="sym-399581"></a>

## UNiagaraStackRoot::GetOrCreateSystemCommentCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 52 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateSystemCommentCollection(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392079)

<a id="sym-399582"></a>

## UNiagaraStackRoot::GetOrCreateEmitterPropertiesGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 54 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateEmitterPropertiesGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392080)

<a id="sym-399583"></a>

## UNiagaraStackRoot::GetOrCreateEmitterSummaryGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 55 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateEmitterSummaryGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren)
```

[Разбор связанной реализации](symbols-0393.md#sym-392081)

<a id="sym-399584"></a>

## UNiagaraStackRoot::GetOrCreateEmitterRendererGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 56 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateEmitterRendererGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<INiagaraStackRenderersOwner> RenderersOwner)
```

[Разбор связанной реализации](symbols-0393.md#sym-392082)

<a id="sym-399585"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 58 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateStatelessEmitterGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392084)

<a id="sym-399586"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterSpawnGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 59 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateStatelessEmitterSpawnGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392086)

<a id="sym-399587"></a>

## UNiagaraStackRoot::GetOrCreateStatelessEmitterSimulateGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 60 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetOrCreateStatelessEmitterSimulateGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392088)

<a id="sym-399588"></a>

## UNiagaraStackRoot::GetCurrentScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 62 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::GetCurrentScriptGroup(const TArray<UNiagaraStackEntry * > & CurrentChildren,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392090)

<a id="sym-399589"></a>

## UNiagaraStackRoot::CreateScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 64 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::CreateScriptGroup(TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId,UNiagaraStackEditorData & InStackEditorData,FName InExecutionCategoryName,FName InExecutionSubcategoryName,FText InDisplayName,FText InToolTip)
```

[Разбор связанной реализации](symbols-0393.md#sym-392092)

<a id="sym-399590"></a>

## UNiagaraStackRoot::CreateEventScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 74 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::CreateEventScriptGroup(FGuid SourceEmitterId,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,FGuid InScriptUsageId,UNiagaraStackEditorData & InStackEditorData)
```

[Разбор связанной реализации](symbols-0393.md#sym-392093)

<a id="sym-399591"></a>

## UNiagaraStackRoot::CreateSimulationStageScriptGroup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackRoot.h, строка 80 · prototype

```
UNiagaraStackEntry * UNiagaraStackRoot::CreateSimulationStageScriptGroup(UNiagaraSimulationStageBase * InSimulationStage,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,UNiagaraStackEditorData & InStackEditorData)
```

[Разбор связанной реализации](symbols-0393.md#sym-392094)

<a id="sym-399592"></a>

## FNiagaraScriptInstanceData::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 26 · prototype

```
void FNiagaraScriptInstanceData::Reset()
```

[Разбор связанной реализации](symbols-0393.md#sym-392097)

<a id="sym-399593"></a>

## UNiagaraStackScriptHierarchyRoot::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 51 · prototype

```
void UNiagaraStackScriptHierarchyRoot::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraNodeFunctionCall & InModuleNode,UNiagaraNodeFunctionCall & InInputFunctionCallNode,FString InOwnerStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0393.md#sym-392098)

<a id="sym-399594"></a>

## UNiagaraStackScriptHierarchyRoot::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 57 · prototype

```
void UNiagaraStackScriptHierarchyRoot::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392099)

<a id="sym-399595"></a>

## UNiagaraStackScriptHierarchyRoot::GetOwningModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 59 · function

```
UNiagaraNodeFunctionCall & UNiagaraStackScriptHierarchyRoot::GetOwningModuleNode() const
```

Границы Ctags · строки 59–59

```
59 Возвращает *ModuleNode.Get()
```

<a id="sym-399596"></a>

## UNiagaraStackScriptHierarchyRoot::GetOwningFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 60 · function

```
UNiagaraNodeFunctionCall & UNiagaraStackScriptHierarchyRoot::GetOwningFunctionCallNode() const
```

Границы Ctags · строки 60–60

```
60 Возвращает *OwningFunctionCallNode.Get()
```

<a id="sym-399597"></a>

## UNiagaraStackScriptHierarchyRoot::GetScriptParameterHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 61 · prototype

```
UHierarchyRoot * UNiagaraStackScriptHierarchyRoot::GetScriptParameterHierarchyRoot() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392103)

<a id="sym-399598"></a>

## UNiagaraStackScriptHierarchyRoot::GerHierarchySectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 63 · prototype

```
TConstArrayView<const TObjectPtr<UHierarchySection>> UNiagaraStackScriptHierarchyRoot::GerHierarchySectionData() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392100)

<a id="sym-399599"></a>

## UNiagaraStackScriptHierarchyRoot::GetActiveHierarchySection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 64 · prototype

```
const UHierarchySection * UNiagaraStackScriptHierarchyRoot::GetActiveHierarchySection() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392101)

<a id="sym-399600"></a>

## UNiagaraStackScriptHierarchyRoot::SetActiveHierarchySection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 65 · prototype

```
void UNiagaraStackScriptHierarchyRoot::SetActiveHierarchySection(const UHierarchySection * InActiveSection)
```

[Разбор связанной реализации](symbols-0393.md#sym-392102)

<a id="sym-399601"></a>

## UNiagaraStackScriptHierarchyRoot::SetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 67 · prototype

```
void UNiagaraStackScriptHierarchyRoot::SetShouldDisplayLabel(bool bInShouldDisplayLabel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392104)

<a id="sym-399602"></a>

## UNiagaraStackScriptHierarchyRoot::GetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 68 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::GetShouldDisplayLabel() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392124)

<a id="sym-399603"></a>

## UNiagaraStackScriptHierarchyRoot::ToClipboardFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 70 · prototype

```
void UNiagaraStackScriptHierarchyRoot::ToClipboardFunctionInputs(UObject * InOuter,TArray<const UNiagaraClipboardFunctionInput * > & OutClipboardFunctionInputs) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392125)

<a id="sym-399604"></a>

## UNiagaraStackScriptHierarchyRoot::SetValuesFromClipboardFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 71 · prototype

```
void UNiagaraStackScriptHierarchyRoot::SetValuesFromClipboardFunctionInputs(const TArray<const UNiagaraClipboardFunctionInput * > & ClipboardFunctionInputs)
```

[Разбор связанной реализации](symbols-0393.md#sym-392126)

<a id="sym-399605"></a>

## UNiagaraStackScriptHierarchyRoot::GetChildInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 73 · prototype

```
void UNiagaraStackScriptHierarchyRoot::GetChildInputs(TArray<UNiagaraStackFunctionInput * > & OutInputs) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392128)

<a id="sym-399606"></a>

## UNiagaraStackScriptHierarchyRoot::GetInlineParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 74 · prototype

```
TArray<UNiagaraStackFunctionInput * > UNiagaraStackScriptHierarchyRoot::GetInlineParameters() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392129)

<a id="sym-399607"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshInstanceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 81 · prototype

```
void UNiagaraStackScriptHierarchyRoot::RefreshInstanceData()
```

[Разбор связанной реализации](symbols-0393.md#sym-392105)

Комментарий исходника

```
This will populate the data the active instance is using;
a lot of information is static (categories, sorting etc.), whereas visibility is determined by the active configuration
```

<a id="sym-399608"></a>

## UNiagaraStackScriptHierarchyRoot::FindSectionByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 83 · prototype

```
const UHierarchySection * UNiagaraStackScriptHierarchyRoot::FindSectionByName(FName SectionName)
```

[Разбор связанной реализации](symbols-0393.md#sym-392114)

<a id="sym-399609"></a>

## UNiagaraStackScriptHierarchyRoot::FilterByActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 84 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::FilterByActiveSection(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392116)

<a id="sym-399610"></a>

## UNiagaraStackScriptHierarchyRoot::FilterForVisibleCondition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 85 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::FilterForVisibleCondition(const UNiagaraStackEntry & NiagaraStackEntry) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392117)

<a id="sym-399611"></a>

## UNiagaraStackScriptHierarchyRoot::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 86 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392118)

<a id="sym-399612"></a>

## UNiagaraStackScriptHierarchyRoot::FilterForIsInlineEditConditionToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 87 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::FilterForIsInlineEditConditionToggle(const UNiagaraStackEntry & NiagaraStackEntry) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392119)

<a id="sym-399613"></a>

## UNiagaraStackScriptHierarchyRoot::GetScriptInstanceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 89 · function

```
const FNiagaraScriptInstanceData & UNiagaraStackScriptHierarchyRoot::GetScriptInstanceData() const
```

Границы Ctags · строки 89–89

```
89 Возвращает ScriptInstanceData
```

<a id="sym-399614"></a>

## UNiagaraStackScriptHierarchyRoot::GetPerInputInstanceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 90 · function

```
const TMap<FGuid,FNiagaraFunctionInputInstanceData> & UNiagaraStackScriptHierarchyRoot::GetPerInputInstanceData() const
```

Границы Ctags · строки 90–90

```
90 Возвращает ScriptInstanceData.PerInputInstanceData
```

<a id="sym-399615"></a>

## UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 94 · prototype

```
void UNiagaraStackScriptHierarchyRoot::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392109)

Комментарий исходника

```
NiagaraStackEntry
```

<a id="sym-399616"></a>

## UNiagaraStackScriptHierarchyRoot::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 95 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392120)

<a id="sym-399617"></a>

## UNiagaraStackScriptHierarchyRoot::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 96 · prototype

```
bool UNiagaraStackScriptHierarchyRoot::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392121)

<a id="sym-399618"></a>

## UNiagaraStackScriptHierarchyRoot::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 97 · prototype

```
int32 UNiagaraStackScriptHierarchyRoot::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392122)

<a id="sym-399619"></a>

## UNiagaraStackScriptHierarchyRoot::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptHierarchyRoot.h, строка 99 · prototype

```
void UNiagaraStackScriptHierarchyRoot::OnScriptApplied(UNiagaraScript * NiagaraScript,FGuid Guid)
```

[Разбор связанной реализации](symbols-0393.md#sym-392123)

<a id="sym-399620"></a>

## UNiagaraStackScriptItemGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 22 · prototype

```
void UNiagaraStackScriptItemGroup::Initialize(FRequiredEntryData InRequiredEntryData,FText InDisplayName,FText InToolTip,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,ENiagaraScriptUsage InScriptUsage,FGuid InScriptUsageId=FGuid ())
```

[Разбор связанной реализации](symbols-0393.md#sym-392165)

<a id="sym-399621"></a>

## UNiagaraStackScriptItemGroup::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 30 · function

```
ENiagaraScriptUsage UNiagaraStackScriptItemGroup::GetScriptUsage() const
```

AST · строки 30–30

```
30 Возвращает ScriptUsage
```

<a id="sym-399622"></a>

## UNiagaraStackScriptItemGroup::GetScriptUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 31 · function

```
FGuid UNiagaraStackScriptItemGroup::GetScriptUsageId() const
```

AST · строки 31–31

```
31 Возвращает ScriptUsageId
```

<a id="sym-399623"></a>

## UNiagaraStackScriptItemGroup::GetScriptOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 32 · prototype

```
UNiagaraNodeOutput * UNiagaraStackScriptItemGroup::GetScriptOutputNode() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392166)

<a id="sym-399624"></a>

## UNiagaraStackScriptItemGroup::GetDisplayedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 34 · prototype

```
UObject * UNiagaraStackScriptItemGroup::GetDisplayedObject() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392167)

<a id="sym-399625"></a>

## UNiagaraStackScriptItemGroup::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 36 · function

```
bool UNiagaraStackScriptItemGroup::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-399626"></a>

## UNiagaraStackScriptItemGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 37 · prototype

```
bool UNiagaraStackScriptItemGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392169)

<a id="sym-399627"></a>

## UNiagaraStackScriptItemGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 38 · prototype

```
FText UNiagaraStackScriptItemGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392170)

<a id="sym-399628"></a>

## UNiagaraStackScriptItemGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 39 · prototype

```
void UNiagaraStackScriptItemGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392171)

<a id="sym-399629"></a>

## UNiagaraStackScriptItemGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 42 · prototype

```
void UNiagaraStackScriptItemGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392172)

<a id="sym-399630"></a>

## UNiagaraStackScriptItemGroup::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 44 · prototype

```
void UNiagaraStackScriptItemGroup::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392168)

<a id="sym-399631"></a>

## UNiagaraStackScriptItemGroup::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 46 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399632"></a>

## UNiagaraStackScriptItemGroup::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 48 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::DropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399633"></a>

## UNiagaraStackScriptItemGroup::ChildRequestCanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 50 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::ChildRequestCanDropInternal(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399634"></a>

## UNiagaraStackScriptItemGroup::ChildRequestDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 52 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::ChildRequestDropInternal(const UNiagaraStackEntry & TargetChild,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399635"></a>

## UNiagaraStackScriptItemGroup::ItemAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 55 · prototype

```
void UNiagaraStackScriptItemGroup::ItemAdded(UNiagaraNodeFunctionCall * AddedModule)
```

[Разбор связанной реализации](symbols-0393.md#sym-392197)

<a id="sym-399636"></a>

## UNiagaraStackScriptItemGroup::ChildModifiedGroupItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 57 · prototype

```
void UNiagaraStackScriptItemGroup::ChildModifiedGroupItems()
```

[Разбор связанной реализации](symbols-0393.md#sym-392198)

<a id="sym-399637"></a>

## UNiagaraStackScriptItemGroup::ChildRequestCanPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 59 · prototype

```
bool UNiagaraStackScriptItemGroup::ChildRequestCanPaste(const UNiagaraClipboardContent * ClipboardContent,FText & OutCanPasteMessage)
```

[Разбор связанной реализации](symbols-0393.md#sym-392199)

<a id="sym-399638"></a>

## UNiagaraStackScriptItemGroup::ChildRequestPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 61 · prototype

```
void UNiagaraStackScriptItemGroup::ChildRequestPaste(const UNiagaraClipboardContent * ClipboardContent,int32 PasteIndex,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392200)

<a id="sym-399639"></a>

## UNiagaraStackScriptItemGroup::ChildRequestDeprecatedRecommendation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 63 · prototype

```
void UNiagaraStackScriptItemGroup::ChildRequestDeprecatedRecommendation(class UNiagaraStackModuleItem * TargetChild)
```

[Разбор связанной реализации](symbols-0393.md#sym-392201)

<a id="sym-399640"></a>

## UNiagaraStackScriptItemGroup::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 65 · prototype

```
void UNiagaraStackScriptItemGroup::OnScriptGraphChanged(const struct FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0393.md#sym-392202)

<a id="sym-399641"></a>

## UNiagaraStackScriptItemGroup::OnSystemScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 67 · prototype

```
void UNiagaraStackScriptItemGroup::OnSystemScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0393.md#sym-392203)

<a id="sym-399642"></a>

## UNiagaraStackScriptItemGroup::OnParticleScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 69 · prototype

```
void UNiagaraStackScriptItemGroup::OnParticleScriptCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0393.md#sym-392204)

<a id="sym-399643"></a>

## UNiagaraStackScriptItemGroup::CanDropOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 71 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 977](symbols-0393.md#sym-392180) · [строка 987](symbols-0393.md#sym-392182)

<a id="sym-399644"></a>

## UNiagaraStackScriptItemGroup::CanDropEntriesOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 73 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropEntriesOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 999](symbols-0393.md#sym-392184)

<a id="sym-399645"></a>

## UNiagaraStackScriptItemGroup::CanDropAssetsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 75 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropAssetsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1003](symbols-0393.md#sym-392184)

<a id="sym-399646"></a>

## UNiagaraStackScriptItemGroup::CanDropScriptsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 77 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropScriptsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-0393.md#sym-392184)

<a id="sym-399647"></a>

## UNiagaraStackScriptItemGroup::CanDropParameterOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 79 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::CanDropParameterOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1007](symbols-0393.md#sym-392184)

<a id="sym-399648"></a>

## UNiagaraStackScriptItemGroup::DropOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 81 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::DropOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 982](symbols-0393.md#sym-392181) · [строка 992](symbols-0393.md#sym-392183)

<a id="sym-399649"></a>

## UNiagaraStackScriptItemGroup::DropEntriesOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 83 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::DropEntriesOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1286](symbols-0393.md#sym-392191)

<a id="sym-399650"></a>

## UNiagaraStackScriptItemGroup::DropAssetsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 85 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::DropAssetsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1290](symbols-0393.md#sym-392191)

<a id="sym-399651"></a>

## UNiagaraStackScriptItemGroup::DropScriptsOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 87 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::DropScriptsOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1298](symbols-0393.md#sym-392191)

<a id="sym-399652"></a>

## UNiagaraStackScriptItemGroup::DropParameterOnTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 89 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackScriptItemGroup::DropParameterOnTarget(const UNiagaraStackEntry & TargetEntry,const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1294](symbols-0393.md#sym-392191)

<a id="sym-399653"></a>

## UNiagaraStackScriptItemGroup::RefreshIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 93 · prototype

```
void UNiagaraStackScriptItemGroup::RefreshIssues(TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392174)

<a id="sym-399654"></a>

## UNiagaraStackScriptItemGroup::PasteModules

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackScriptItemGroup.h, строка 96 · prototype

```
void UNiagaraStackScriptItemGroup::PasteModules(const UNiagaraClipboardContent * ClipboardContent,int32 PasteIndex,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392207)

<a id="sym-399655"></a>

## UNiagaraStackSelection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSelection.h, строка 14 · prototype

```
void UNiagaraStackSelection::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0393.md#sym-392209)

<a id="sym-399656"></a>

## UNiagaraStackSelection::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSelection.h, строка 16 · prototype

```
bool UNiagaraStackSelection::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392210)

<a id="sym-399657"></a>

## UNiagaraStackSelection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSelection.h, строка 18 · prototype

```
bool UNiagaraStackSelection::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392211)

<a id="sym-399658"></a>

## UNiagaraStackSelection::SetSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSelection.h, строка 20 · prototype

```
void UNiagaraStackSelection::SetSelectedEntries(const TArray<UNiagaraStackEntry * > & InSelectedEntries)
```

[Разбор связанной реализации](symbols-0393.md#sym-392212)

<a id="sym-399659"></a>

## UNiagaraStackSelection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSelection.h, строка 23 · prototype

```
void UNiagaraStackSelection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392213)

<a id="sym-399660"></a>

## UNiagaraStackSimulationStagePropertiesItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 22 · prototype

```
void UNiagaraStackSimulationStagePropertiesItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraSimulationStageBase * InSimulationStage)
```

[Разбор связанной реализации](symbols-0393.md#sym-392214)

<a id="sym-399661"></a>

## UNiagaraStackSimulationStagePropertiesItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 24 · prototype

```
FText UNiagaraStackSimulationStagePropertiesItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392216)

<a id="sym-399662"></a>

## UNiagaraStackSimulationStagePropertiesItem::SupportsResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 26 · function

```
bool UNiagaraStackSimulationStagePropertiesItem::SupportsResetToBase() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-399663"></a>

## UNiagaraStackSimulationStagePropertiesItem::TestCanResetToBaseWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 27 · prototype

```
bool UNiagaraStackSimulationStagePropertiesItem::TestCanResetToBaseWithMessage(FText & OutCanResetToBaseMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392217)

<a id="sym-399664"></a>

## UNiagaraStackSimulationStagePropertiesItem::ResetToBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 28 · prototype

```
void UNiagaraStackSimulationStagePropertiesItem::ResetToBase()
```

[Разбор связанной реализации](symbols-0393.md#sym-392218)

<a id="sym-399665"></a>

## UNiagaraStackSimulationStagePropertiesItem::SetSimulationStageEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 30 · prototype

```
void UNiagaraStackSimulationStagePropertiesItem::SetSimulationStageEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0393.md#sym-392224)

<a id="sym-399666"></a>

## UNiagaraStackSimulationStagePropertiesItem::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 32 · function

```
TWeakObjectPtr<UNiagaraSimulationStageBase> UNiagaraStackSimulationStagePropertiesItem::GetSimulationStage() const
```

AST · строки 32–32

```
32 Возвращает SimulationStage
```

<a id="sym-399667"></a>

## UNiagaraStackSimulationStagePropertiesItem::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 34 · prototype

```
void UNiagaraStackSimulationStagePropertiesItem::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392215)

<a id="sym-399668"></a>

## UNiagaraStackSimulationStagePropertiesItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 36 · prototype

```
void UNiagaraStackSimulationStagePropertiesItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392219)

<a id="sym-399669"></a>

## UNiagaraStackSimulationStagePropertiesItem::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 38 · function

```
bool UNiagaraStackSimulationStagePropertiesItem::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-399670"></a>

## UNiagaraStackSimulationStagePropertiesItem::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 39 · prototype

```
FHierarchyElementIdentity UNiagaraStackSimulationStagePropertiesItem::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392221)

<a id="sym-399671"></a>

## UNiagaraStackSimulationStagePropertiesItem::SimulationStagePropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 41 · prototype

```
void UNiagaraStackSimulationStagePropertiesItem::SimulationStagePropertiesChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392222)

<a id="sym-399672"></a>

## UNiagaraStackSimulationStagePropertiesItem::HasBaseSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 43 · prototype

```
bool UNiagaraStackSimulationStagePropertiesItem::HasBaseSimulationStage() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392223)

<a id="sym-399673"></a>

## UNiagaraStackSimulationStageGroup::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 63 · prototype

```
UNiagaraStackSimulationStageGroup::DECLARE_DELEGATE(FOnModifiedSimulationStages)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModifiedSimulationStages). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-399674"></a>

## UNiagaraStackSimulationStageGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 66 · prototype

```
void UNiagaraStackSimulationStageGroup::Initialize(FRequiredEntryData InRequiredEntryData,TSharedRef<FNiagaraScriptViewModel> InScriptViewModel,UNiagaraSimulationStageBase * InSimulationStage)
```

[Разбор связанной реализации](symbols-0393.md#sym-392225)

<a id="sym-399675"></a>

## UNiagaraStackSimulationStageGroup::GetSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 71 · prototype

```
UNiagaraSimulationStageBase * UNiagaraStackSimulationStageGroup::GetSimulationStage() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392226)

<a id="sym-399676"></a>

## UNiagaraStackSimulationStageGroup::GetSimulationStagePropertiesItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 72 · function

```
const TObjectPtr<UNiagaraStackSimulationStagePropertiesItem> & UNiagaraStackSimulationStageGroup::GetSimulationStagePropertiesItem() const
```

Границы Ctags · строки 72–72

```
72 Возвращает SimulationStageProperties
```

<a id="sym-399677"></a>

## UNiagaraStackSimulationStageGroup::SetOnModifiedSimulationStages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 73 · prototype

```
void UNiagaraStackSimulationStageGroup::SetOnModifiedSimulationStages(FOnModifiedSimulationStages OnModifiedSimulationStages)
```

[Разбор связанной реализации](symbols-0393.md#sym-392243)

<a id="sym-399678"></a>

## UNiagaraStackSimulationStageGroup::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 75 · function

```
bool UNiagaraStackSimulationStageGroup::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-399679"></a>

## UNiagaraStackSimulationStageGroup::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 76 · prototype

```
bool UNiagaraStackSimulationStageGroup::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392235)

<a id="sym-399680"></a>

## UNiagaraStackSimulationStageGroup::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 77 · prototype

```
void UNiagaraStackSimulationStageGroup::Delete()
```

[Разбор связанной реализации](symbols-0393.md#sym-392236)

<a id="sym-399681"></a>

## UNiagaraStackSimulationStageGroup::SupportsInheritance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 79 · function

```
bool UNiagaraStackSimulationStageGroup::SupportsInheritance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-399682"></a>

## UNiagaraStackSimulationStageGroup::GetIsInherited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 80 · prototype

```
bool UNiagaraStackSimulationStageGroup::GetIsInherited() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392237)

<a id="sym-399683"></a>

## UNiagaraStackSimulationStageGroup::GetInheritanceMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 81 · prototype

```
FText UNiagaraStackSimulationStageGroup::GetInheritanceMessage() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392238)

<a id="sym-399684"></a>

## UNiagaraStackSimulationStageGroup::SupportsStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 83 · function

```
bool UNiagaraStackSimulationStageGroup::SupportsStackNotes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-399685"></a>

## UNiagaraStackSimulationStageGroup::CanDrag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 85 · function

```
bool UNiagaraStackSimulationStageGroup::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-399686"></a>

## UNiagaraStackSimulationStageGroup::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 87 · prototype

```
bool UNiagaraStackSimulationStageGroup::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392227)

<a id="sym-399687"></a>

## UNiagaraStackSimulationStageGroup::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 88 · prototype

```
void UNiagaraStackSimulationStageGroup::SetIsEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0393.md#sym-392228)

<a id="sym-399688"></a>

## UNiagaraStackSimulationStageGroup::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 89 · function

```
bool UNiagaraStackSimulationStageGroup::SupportsChangeEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-399689"></a>

## UNiagaraStackSimulationStageGroup::GetEmitterStageAddUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 91 · prototype

```
INiagaraStackItemGroupAddUtilities * UNiagaraStackSimulationStageGroup::GetEmitterStageAddUtilities() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392229)

<a id="sym-399690"></a>

## UNiagaraStackSimulationStageGroup::GetStageIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 93 · prototype

```
int32 UNiagaraStackSimulationStageGroup::GetStageIndex() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392230)

<a id="sym-399691"></a>

## UNiagaraStackSimulationStageGroup::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 96 · prototype

```
void UNiagaraStackSimulationStageGroup::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392231)

<a id="sym-399692"></a>

## UNiagaraStackSimulationStageGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 98 · prototype

```
void UNiagaraStackSimulationStageGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392232)

<a id="sym-399693"></a>

## UNiagaraStackSimulationStageGroup::CanDropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 100 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackSimulationStageGroup::CanDropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399694"></a>

## UNiagaraStackSimulationStageGroup::DropInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 102 · prototype

```
TOptional<FDropRequestResponse> UNiagaraStackSimulationStageGroup::DropInternal(const FDropRequest & DropRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-399695"></a>

## UNiagaraStackSimulationStageGroup::SupportsSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 104 · function

```
bool UNiagaraStackSimulationStageGroup::SupportsSummaryView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-399696"></a>

## UNiagaraStackSimulationStageGroup::DetermineSummaryIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 105 · prototype

```
FHierarchyElementIdentity UNiagaraStackSimulationStageGroup::DetermineSummaryIdentity() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392239)

<a id="sym-399697"></a>

## UNiagaraStackSimulationStageGroup::SimulationStagePropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 107 · prototype

```
void UNiagaraStackSimulationStageGroup::SimulationStagePropertiesChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392240)

<a id="sym-399698"></a>

## UNiagaraStackSimulationStageGroup::HasBaseSimulationStage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 109 · prototype

```
bool UNiagaraStackSimulationStageGroup::HasBaseSimulationStage() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392241)

<a id="sym-399699"></a>

## UNiagaraStackSimulationStageGroup::StageAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSimulationStageGroup.h, строка 111 · prototype

```
void UNiagaraStackSimulationStageGroup::StageAdded(FGuid AddedEventHandlerId,UNiagaraSimulationStageBase * AddedSimulationStage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392242)

<a id="sym-399700"></a>

## UNiagaraStackStatelessEmitterGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 20 · prototype

```
void UNiagaraStackStatelessEmitterGroup::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter)
```

[Разбор связанной реализации](symbols-0393.md#sym-392246)

<a id="sym-399701"></a>

## UNiagaraStackStatelessEmitterGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 22 · function

```
EIconMode UNiagaraStackStatelessEmitterGroup::GetSupportedIconMode() const
```

AST · строки 22–22

```
22 Возвращает EIconMode::Brush
```

<a id="sym-399702"></a>

## UNiagaraStackStatelessEmitterGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 23 · prototype

```
const FSlateBrush * UNiagaraStackStatelessEmitterGroup::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392247)

<a id="sym-399703"></a>

## UNiagaraStackStatelessEmitterGroup::SupportsSecondaryIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 25 · prototype

```
bool UNiagaraStackStatelessEmitterGroup::SupportsSecondaryIcon() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392248)

<a id="sym-399704"></a>

## UNiagaraStackStatelessEmitterGroup::GetSecondaryIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 26 · prototype

```
const FSlateBrush * UNiagaraStackStatelessEmitterGroup::GetSecondaryIconBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392249)

<a id="sym-399705"></a>

## UNiagaraStackStatelessEmitterGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 28 · function

```
bool UNiagaraStackStatelessEmitterGroup::GetCanExpandInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-399706"></a>

## UNiagaraStackStatelessEmitterGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 29 · function

```
bool UNiagaraStackStatelessEmitterGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-399707"></a>

## UNiagaraStackStatelessEmitterGroup::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 31 · function

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessEmitterGroup::GetStatelessEmitter() const
```

Возвращает результат StatelessEmitterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает StatelessEmitterWeak.Get()
```

<a id="sym-399708"></a>

## UNiagaraStackStatelessEmitterGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 34 · prototype

```
void UNiagaraStackStatelessEmitterGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392250)

<a id="sym-399709"></a>

## UNiagaraStackStatelessEmitterGroup::FilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 37 · prototype

```
void UNiagaraStackStatelessEmitterGroup::FilterDetailNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

[Разбор связанной реализации](symbols-0393.md#sym-392251)

<a id="sym-399710"></a>

## UNiagaraStackStatelessEmitterObjectItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 51 · prototype

```
void UNiagaraStackStatelessEmitterObjectItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter,FText InDisplayName,bool bInIsExpandedByDefault,FNiagaraStackObjectShared::FOnFilterDetailNodes InOnFilterDetailNodes)
```

[Разбор связанной реализации](symbols-0393.md#sym-392252)

<a id="sym-399711"></a>

## UNiagaraStackStatelessEmitterObjectItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 53 · function

```
FText UNiagaraStackStatelessEmitterObjectItem::GetDisplayName() const
```

AST · строки 53–53

```
53 Возвращает DisplayName
```

<a id="sym-399712"></a>

## UNiagaraStackStatelessEmitterObjectItem::IsExpandedByDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 54 · function

```
bool UNiagaraStackStatelessEmitterObjectItem::IsExpandedByDefault() const
```

AST · строки 54–54

```
54 Возвращает bIsExpandedByDefault
```

<a id="sym-399713"></a>

## UNiagaraStackStatelessEmitterObjectItem::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 55 · function

```
bool UNiagaraStackStatelessEmitterObjectItem::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-399714"></a>

## UNiagaraStackStatelessEmitterObjectItem::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 57 · function

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessEmitterObjectItem::GetStatelessEmitter() const
```

Возвращает результат StatelessEmitterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает StatelessEmitterWeak.Get()
```

<a id="sym-399715"></a>

## UNiagaraStackStatelessEmitterObjectItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterGroup.h, строка 60 · prototype

```
void UNiagaraStackStatelessEmitterObjectItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392253)

<a id="sym-399716"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 23 · prototype

```
void UNiagaraStackStatelessEmitterSimulateGroup::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter)
```

[Разбор связанной реализации](symbols-0393.md#sym-392271)

<a id="sym-399717"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 25 · function

```
EIconMode UNiagaraStackStatelessEmitterSimulateGroup::GetSupportedIconMode() const
```

AST · строки 25–25

```
25 Возвращает EIconMode::Brush
```

<a id="sym-399718"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 26 · prototype

```
const FSlateBrush * UNiagaraStackStatelessEmitterSimulateGroup::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392272)

<a id="sym-399719"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 28 · function

```
bool UNiagaraStackStatelessEmitterSimulateGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-399720"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 30 · function

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessEmitterSimulateGroup::GetStatelessEmitter() const
```

Возвращает результат StatelessEmitterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает StatelessEmitterWeak.Get()
```

<a id="sym-399721"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 32 · function

```
bool UNiagaraStackStatelessEmitterSimulateGroup::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-399722"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 33 · prototype

```
bool UNiagaraStackStatelessEmitterSimulateGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392273)

<a id="sym-399723"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 34 · prototype

```
FText UNiagaraStackStatelessEmitterSimulateGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392274)

<a id="sym-399724"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 35 · prototype

```
void UNiagaraStackStatelessEmitterSimulateGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392275)

<a id="sym-399725"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::OnTemplateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 38 · prototype

```
void UNiagaraStackStatelessEmitterSimulateGroup::OnTemplateChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392276)

<a id="sym-399726"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 39 · prototype

```
void UNiagaraStackStatelessEmitterSimulateGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392277)

<a id="sym-399727"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::ModuleAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 42 · prototype

```
void UNiagaraStackStatelessEmitterSimulateGroup::ModuleAdded(UNiagaraStatelessModule * StatelessModule)
```

[Разбор связанной реализации](symbols-0393.md#sym-392279)

<a id="sym-399728"></a>

## UNiagaraStackStatelessEmitterSimulateGroup::ModuleModifiedGroupItems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 43 · prototype

```
void UNiagaraStackStatelessEmitterSimulateGroup::ModuleModifiedGroupItems()
```

[Разбор связанной реализации](symbols-0393.md#sym-392280)

<a id="sym-399729"></a>

## UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 56 · prototype

```
FString UNiagaraStackStatelessModuleItem::GenerateStackEditorDataKey(const UNiagaraStatelessModule * InStatelessModule)
```

[Разбор связанной реализации](symbols-0393.md#sym-392281)

<a id="sym-399730"></a>

## UNiagaraStackStatelessModuleItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 58 · prototype

```
void UNiagaraStackStatelessModuleItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessModule * InStatelessModule)
```

[Разбор связанной реализации](symbols-0393.md#sym-392282)

<a id="sym-399731"></a>

## UNiagaraStackStatelessModuleItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 60 · function

```
FText UNiagaraStackStatelessModuleItem::GetDisplayName() const
```

AST · строки 60–60

```
60 Возвращает DisplayName
```

<a id="sym-399732"></a>

## UNiagaraStackStatelessModuleItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 61 · prototype

```
FText UNiagaraStackStatelessModuleItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392283)

<a id="sym-399733"></a>

## UNiagaraStackStatelessModuleItem::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 63 · function

```
bool UNiagaraStackStatelessModuleItem::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-399734"></a>

## UNiagaraStackStatelessModuleItem::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 64 · prototype

```
bool UNiagaraStackStatelessModuleItem::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392284)

<a id="sym-399735"></a>

## UNiagaraStackStatelessModuleItem::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 65 · prototype

```
void UNiagaraStackStatelessModuleItem::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392285)

<a id="sym-399736"></a>

## UNiagaraStackStatelessModuleItem::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 67 · function

```
bool UNiagaraStackStatelessModuleItem::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-399737"></a>

## UNiagaraStackStatelessModuleItem::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 68 · prototype

```
bool UNiagaraStackStatelessModuleItem::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392286)

<a id="sym-399738"></a>

## UNiagaraStackStatelessModuleItem::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 69 · prototype

```
FText UNiagaraStackStatelessModuleItem::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392287)

<a id="sym-399739"></a>

## UNiagaraStackStatelessModuleItem::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 70 · prototype

```
void UNiagaraStackStatelessModuleItem::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392288)

<a id="sym-399740"></a>

## UNiagaraStackStatelessModuleItem::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 72 · function

```
bool UNiagaraStackStatelessModuleItem::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-399741"></a>

## UNiagaraStackStatelessModuleItem::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 73 · prototype

```
bool UNiagaraStackStatelessModuleItem::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392289)

<a id="sym-399742"></a>

## UNiagaraStackStatelessModuleItem::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 74 · prototype

```
FText UNiagaraStackStatelessModuleItem::GetDeleteTransactionText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392290)

<a id="sym-399743"></a>

## UNiagaraStackStatelessModuleItem::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 75 · prototype

```
void UNiagaraStackStatelessModuleItem::Delete()
```

[Разбор связанной реализации](symbols-0393.md#sym-392291)

<a id="sym-399744"></a>

## UNiagaraStackStatelessModuleItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 77 · prototype

```
bool UNiagaraStackStatelessModuleItem::SupportsChangeEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392292)

<a id="sym-399745"></a>

## UNiagaraStackStatelessModuleItem::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 78 · prototype

```
bool UNiagaraStackStatelessModuleItem::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392293)

<a id="sym-399746"></a>

## UNiagaraStackStatelessModuleItem::SupportsHeaderValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 80 · function

```
bool UNiagaraStackStatelessModuleItem::SupportsHeaderValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-399747"></a>

## UNiagaraStackStatelessModuleItem::GetHeaderValueHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 81 · prototype

```
void UNiagaraStackStatelessModuleItem::GetHeaderValueHandlers(TArray<TSharedRef<INiagaraStackItemHeaderValueHandler>> & OutHeaderValueHandlers) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392297)

<a id="sym-399748"></a>

## UNiagaraStackStatelessModuleItem::SupportsDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 83 · prototype

```
bool UNiagaraStackStatelessModuleItem::SupportsDebugDraw() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392298)

<a id="sym-399749"></a>

## UNiagaraStackStatelessModuleItem::GetDebugDrawTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 84 · prototype

```
TOptional<FText> UNiagaraStackStatelessModuleItem::GetDebugDrawTooltip() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392299)

<a id="sym-399750"></a>

## UNiagaraStackStatelessModuleItem::IsDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 85 · prototype

```
bool UNiagaraStackStatelessModuleItem::IsDebugDrawEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392300)

<a id="sym-399751"></a>

## UNiagaraStackStatelessModuleItem::SetDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 86 · prototype

```
void UNiagaraStackStatelessModuleItem::SetDebugDrawEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0393.md#sym-392301)

<a id="sym-399752"></a>

## UNiagaraStackStatelessModuleItem::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 88 · prototype

```
const FCollectedUsageData & UNiagaraStackStatelessModuleItem::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399753"></a>

## UNiagaraStackStatelessModuleItem::GetStatelessModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 90 · function

```
UNiagaraStatelessModule * UNiagaraStackStatelessModuleItem::GetStatelessModule() const
```

Возвращает результат StatelessModuleWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает StatelessModuleWeak.Get()
```

<a id="sym-399754"></a>

## UNiagaraStackStatelessModuleItem::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 91 · prototype

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessModuleItem::GetStatelessEmitter() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392294)

<a id="sym-399755"></a>

## UNiagaraStackStatelessModuleItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 94 · prototype

```
void UNiagaraStackStatelessModuleItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392295)

<a id="sym-399756"></a>

## UNiagaraStackStatelessModuleItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 96 · prototype

```
void UNiagaraStackStatelessModuleItem::SetIsEnabledInternal(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0393.md#sym-392296)

<a id="sym-399757"></a>

## UNiagaraStackStatelessModuleItem::FilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 99 · prototype

```
void UNiagaraStackStatelessModuleItem::FilterDetailNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

[Разбор связанной реализации](symbols-0393.md#sym-392304)

<a id="sym-399758"></a>

## UNiagaraStackStatelessModuleItem::OnHeaderValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 101 · prototype

```
void UNiagaraStackStatelessModuleItem::OnHeaderValueChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392305)

<a id="sym-399759"></a>

## UNiagaraStackStatelessModuleItem::GetDebugDrawProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSimulateGroup.h, строка 103 · prototype

```
FBoolProperty * UNiagaraStackStatelessModuleItem::GetDebugDrawProperty() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392306)

<a id="sym-399760"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 25 · prototype

```
void UNiagaraStackStatelessEmitterSpawnGroup::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter)
```

[Разбор связанной реализации](symbols-0393.md#sym-392325)

<a id="sym-399761"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 27 · function

```
EIconMode UNiagaraStackStatelessEmitterSpawnGroup::GetSupportedIconMode() const
```

AST · строки 27–27

```
27 Возвращает EIconMode::Brush
```

<a id="sym-399762"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 28 · prototype

```
const FSlateBrush * UNiagaraStackStatelessEmitterSpawnGroup::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392326)

<a id="sym-399763"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 30 · function

```
bool UNiagaraStackStatelessEmitterSpawnGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-399764"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 32 · function

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessEmitterSpawnGroup::GetStatelessEmitter() const
```

Возвращает результат StatelessEmitterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает StatelessEmitterWeak.Get()
```

<a id="sym-399765"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 34 · function

```
bool UNiagaraStackStatelessEmitterSpawnGroup::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-399766"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 35 · prototype

```
bool UNiagaraStackStatelessEmitterSpawnGroup::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392331)

<a id="sym-399767"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 36 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnGroup::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392332)

<a id="sym-399768"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 37 · prototype

```
void UNiagaraStackStatelessEmitterSpawnGroup::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392333)

<a id="sym-399769"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 40 · prototype

```
void UNiagaraStackStatelessEmitterSpawnGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392327)

<a id="sym-399770"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::OnSpawnInfoAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 43 · prototype

```
void UNiagaraStackStatelessEmitterSpawnGroup::OnSpawnInfoAdded(FGuid AddedItemId)
```

[Разбор связанной реализации](symbols-0393.md#sym-392329)

<a id="sym-399771"></a>

## UNiagaraStackStatelessEmitterSpawnGroup::OnChildRequestDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 44 · prototype

```
void UNiagaraStackStatelessEmitterSpawnGroup::OnChildRequestDelete(FGuid DeleteItemId)
```

[Разбор связанной реализации](symbols-0393.md#sym-392330)

<a id="sym-399772"></a>

## UNiagaraStackStatelessEmitterSpawnItem::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 57 · prototype

```
UNiagaraStackStatelessEmitterSpawnItem::DECLARE_DELEGATE_OneParam(FOnRequestDelete,FGuid)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestDelete,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-399773"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 60 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::Initialize(FRequiredEntryData InRequiredEntryData,UNiagaraStatelessEmitter * InStatelessEmitter,int32 InIndex)
```

[Разбор связанной реализации](symbols-0393.md#sym-392334)

<a id="sym-399774"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 62 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392337)

<a id="sym-399775"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 63 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392338)

<a id="sym-399776"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetSelectionId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 64 · prototype

```
FGuid UNiagaraStackStatelessEmitterSpawnItem::GetSelectionId() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392339)

<a id="sym-399777"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SupportsCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 66 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::SupportsCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-399778"></a>

## UNiagaraStackStatelessEmitterSpawnItem::TestCanCopyWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 67 · prototype

```
bool UNiagaraStackStatelessEmitterSpawnItem::TestCanCopyWithMessage(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392340)

<a id="sym-399779"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Copy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 68 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::Copy(UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392341)

<a id="sym-399780"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SupportsPaste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 70 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::SupportsPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-399781"></a>

## UNiagaraStackStatelessEmitterSpawnItem::TestCanPasteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 71 · prototype

```
bool UNiagaraStackStatelessEmitterSpawnItem::TestCanPasteWithMessage(const UNiagaraClipboardContent * ClipboardContent,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392342)

<a id="sym-399782"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetPasteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 72 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetPasteTransactionText(const UNiagaraClipboardContent * ClipboardContent) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392343)

<a id="sym-399783"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Paste

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 73 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::Paste(const UNiagaraClipboardContent * ClipboardContent,FText & OutPasteWarning)
```

[Разбор связанной реализации](symbols-0393.md#sym-392344)

<a id="sym-399784"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SupportsDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 75 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::SupportsDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-399785"></a>

## UNiagaraStackStatelessEmitterSpawnItem::TestCanDeleteWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 76 · prototype

```
bool UNiagaraStackStatelessEmitterSpawnItem::TestCanDeleteWithMessage(FText & OutCanDeleteMessage) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392345)

<a id="sym-399786"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetDeleteTransactionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 77 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetDeleteTransactionText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392346)

<a id="sym-399787"></a>

## UNiagaraStackStatelessEmitterSpawnItem::Delete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 78 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::Delete()
```

[Разбор связанной реализации](symbols-0393.md#sym-392347)

<a id="sym-399788"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SupportsChangeEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 80 · prototype

```
bool UNiagaraStackStatelessEmitterSpawnItem::SupportsChangeEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392348)

<a id="sym-399789"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 81 · prototype

```
bool UNiagaraStackStatelessEmitterSpawnItem::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392349)

<a id="sym-399790"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SupportsHeaderValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 83 · function

```
bool UNiagaraStackStatelessEmitterSpawnItem::SupportsHeaderValues() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-399791"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetHeaderValueHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 84 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::GetHeaderValueHandlers(TArray<TSharedRef<INiagaraStackItemHeaderValueHandler>> & OutHeaderValueHandlers) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392350)

<a id="sym-399792"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetCollectedUsageData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 86 · prototype

```
const FCollectedUsageData & UNiagaraStackStatelessEmitterSpawnItem::GetCollectedUsageData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399793"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 88 · function

```
UNiagaraStatelessEmitter * UNiagaraStackStatelessEmitterSpawnItem::GetStatelessEmitter() const
```

Возвращает результат StatelessEmitterWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает StatelessEmitterWeak.Get()
```

<a id="sym-399794"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 89 · function

```
int32 UNiagaraStackStatelessEmitterSpawnItem::GetIndex() const
```

AST · строки 89–89

```
89 Возвращает Index
```

<a id="sym-399795"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetSourceId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 90 · function

```
const FGuid & UNiagaraStackStatelessEmitterSpawnItem::GetSourceId() const
```

Границы Ctags · строки 90–90

```
90 Возвращает SourceId
```

<a id="sym-399796"></a>

## UNiagaraStackStatelessEmitterSpawnItem::OnRequestDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 92 · function

```
FOnRequestDelete & UNiagaraStackStatelessEmitterSpawnItem::OnRequestDelete()
```

Границы Ctags · строки 92–92

```
92 Возвращает OnRequestDeleteDelegate
```

<a id="sym-399797"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 94 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetDisplayName(ENiagaraStatelessSpawnInfoType SpawnInfoType)
```

[Разбор связанной реализации](symbols-0393.md#sym-392335)

<a id="sym-399798"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 95 · prototype

```
FText UNiagaraStackStatelessEmitterSpawnItem::GetTooltipText(ENiagaraStatelessSpawnInfoType SpawnInfoType)
```

[Разбор связанной реализации](symbols-0393.md#sym-392336)

<a id="sym-399799"></a>

## UNiagaraStackStatelessEmitterSpawnItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 98 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392353)

<a id="sym-399800"></a>

## UNiagaraStackStatelessEmitterSpawnItem::SetIsEnabledInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 100 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::SetIsEnabledInternal(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0393.md#sym-392354)

<a id="sym-399801"></a>

## UNiagaraStackStatelessEmitterSpawnItem::GetSpawnInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 103 · prototype

```
FNiagaraStatelessSpawnInfo * UNiagaraStackStatelessEmitterSpawnItem::GetSpawnInfo() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392355)

<a id="sym-399802"></a>

## UNiagaraStackStatelessEmitterSpawnItem::FilterDetailNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 105 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::FilterDetailNodes(const TArray<TSharedRef<IDetailTreeNode>> & InSourceNodes,TArray<TSharedRef<IDetailTreeNode>> & OutFilteredNodes)
```

[Разбор связанной реализации](symbols-0393.md#sym-392356)

<a id="sym-399803"></a>

## UNiagaraStackStatelessEmitterSpawnItem::OnHeaderValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 107 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::OnHeaderValueChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392357)

<a id="sym-399804"></a>

## UNiagaraStackStatelessEmitterSpawnItem::OnSpawnInfoModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackStatelessEmitterSpawnGroup.h, строка 108 · prototype

```
void UNiagaraStackStatelessEmitterSpawnItem::OnSpawnInfoModified(TArray<UObject * > Objects,ENiagaraDataObjectChange ChangeType)
```

[Разбор связанной реализации](symbols-0393.md#sym-392358)

<a id="sym-399805"></a>

## UNiagaraStackSummaryViewCollection::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 16 · prototype

```
UNiagaraStackSummaryViewCollection::DECLARE_DELEGATE_TwoParams(FOnSelectRootNodes,TArray<TSharedRef<IDetailTreeNode>>,TArray<TSharedRef<IDetailTreeNode>> *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectRootNodes,TArray<TSharedRef<IDetailTreeNode>>,TArray<TSharedRef<IDetailTreeNode>> *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-399806"></a>

## UNiagaraStackSummaryViewCollection::UNiagaraStackSummaryViewCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 19 · function

```
UNiagaraStackSummaryViewCollection::UNiagaraStackSummaryViewCollection()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-399807"></a>

## UNiagaraStackSummaryViewCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 21 · prototype

```
void UNiagaraStackSummaryViewCollection::Initialize(FRequiredEntryData InRequiredEntryData,FVersionedNiagaraEmitterWeakPtr InEmitter,FString InOwningStackItemEditorDataKey)
```

[Разбор связанной реализации](symbols-0393.md#sym-392359)

<a id="sym-399808"></a>

## UNiagaraStackSummaryViewCollection::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 22 · prototype

```
void UNiagaraStackSummaryViewCollection::FinalizeInternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392360)

<a id="sym-399809"></a>

## UNiagaraStackSummaryViewCollection::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 24 · prototype

```
FText UNiagaraStackSummaryViewCollection::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392361)

<a id="sym-399810"></a>

## UNiagaraStackSummaryViewCollection::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 25 · prototype

```
bool UNiagaraStackSummaryViewCollection::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392362)

<a id="sym-399811"></a>

## UNiagaraStackSummaryViewCollection::RefreshForAdvancedToggle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 27 · prototype

```
void UNiagaraStackSummaryViewCollection::RefreshForAdvancedToggle()
```

[Разбор связанной реализации](symbols-0393.md#sym-392363)

<a id="sym-399812"></a>

## UNiagaraStackSummaryViewCollection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 29 · prototype

```
bool UNiagaraStackSummaryViewCollection::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392364)

<a id="sym-399813"></a>

## UNiagaraStackSummaryViewCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 30 · prototype

```
void UNiagaraStackSummaryViewCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392365)

<a id="sym-399814"></a>

## UNiagaraStackSummaryViewCollection::GetSectionsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 32 · prototype

```
void UNiagaraStackSummaryViewCollection::GetSectionsInternal(TArray<FNiagaraStackSection> & OutStackSections) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392385)

<a id="sym-399815"></a>

## UNiagaraStackSummaryViewCollection::GetHierarchySections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 33 · prototype

```
TConstArrayView<const TObjectPtr<UHierarchySection>> UNiagaraStackSummaryViewCollection::GetHierarchySections() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392386)

<a id="sym-399816"></a>

## UNiagaraStackSummaryViewCollection::FilterByActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 35 · prototype

```
bool UNiagaraStackSummaryViewCollection::FilterByActiveSection(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392387)

<a id="sym-399817"></a>

## UNiagaraStackSummaryViewCollection::FilterOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 36 · prototype

```
bool UNiagaraStackSummaryViewCollection::FilterOnlyModified(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392388)

<a id="sym-399818"></a>

## UNiagaraStackSummaryViewCollection::OnViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 38 · prototype

```
void UNiagaraStackSummaryViewCollection::OnViewStateChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392389)

<a id="sym-399819"></a>

## UNiagaraStackSummaryViewCollection::OnHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSummaryViewInputCollection.h, строка 39 · prototype

```
void UNiagaraStackSummaryViewCollection::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

[Разбор связанной реализации](symbols-0393.md#sym-392390)

<a id="sym-399820"></a>

## UNiagaraStackSystemPropertiesItem::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemPropertiesItem.h, строка 17 · prototype

```
void UNiagaraStackSystemPropertiesItem::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0393.md#sym-392392)

<a id="sym-399821"></a>

## UNiagaraStackSystemPropertiesItem::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemPropertiesItem.h, строка 19 · prototype

```
FText UNiagaraStackSystemPropertiesItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392393)

<a id="sym-399822"></a>

## UNiagaraStackSystemPropertiesItem::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemPropertiesItem.h, строка 21 · prototype

```
FText UNiagaraStackSystemPropertiesItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392394)

<a id="sym-399823"></a>

## UNiagaraStackSystemPropertiesItem::GetShouldShowInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemPropertiesItem.h, строка 23 · function

```
bool UNiagaraStackSystemPropertiesItem::GetShouldShowInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-399824"></a>

## UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemPropertiesItem.h, строка 26 · prototype

```
void UNiagaraStackSystemPropertiesItem::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392395)

<a id="sym-399825"></a>

## UNiagaraStackSystemPropertiesItem::SystemPropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemPropertiesItem.h, строка 29 · prototype

```
void UNiagaraStackSystemPropertiesItem::SystemPropertiesChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392398)

<a id="sym-399826"></a>

## UNiagaraStackSystemPropertiesGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 20 · prototype

```
void UNiagaraStackSystemPropertiesGroup::Initialize(FRequiredEntryData InRequiredEntryData)
```

[Разбор связанной реализации](symbols-0393.md#sym-392413)

<a id="sym-399827"></a>

## UNiagaraStackSystemPropertiesGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 22 · function

```
EIconMode UNiagaraStackSystemPropertiesGroup::GetSupportedIconMode() const
```

AST · строки 22–22

```
22 Возвращает UNiagaraStackEntry::EIconMode::Brush
```

<a id="sym-399828"></a>

## UNiagaraStackSystemPropertiesGroup::GetIconBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 23 · prototype

```
const FSlateBrush * UNiagaraStackSystemPropertiesGroup::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392414)

<a id="sym-399829"></a>

## UNiagaraStackSystemPropertiesGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 24 · function

```
bool UNiagaraStackSystemPropertiesGroup::GetCanExpandInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-399830"></a>

## UNiagaraStackSystemPropertiesGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 25 · function

```
bool UNiagaraStackSystemPropertiesGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-399831"></a>

## UNiagaraStackSystemPropertiesGroup::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 28 · prototype

```
void UNiagaraStackSystemPropertiesGroup::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392415)

<a id="sym-399832"></a>

## UNiagaraStackSystemUserParametersGroup::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 37 · prototype

```
void UNiagaraStackSystemUserParametersGroup::Initialize(FRequiredEntryData InRequiredEntryData,UObject * InOwner,FNiagaraParameterStore * InParameterStore)
```

[Разбор связанной реализации](symbols-0393.md#sym-392417)

<a id="sym-399833"></a>

## UNiagaraStackSystemUserParametersGroup::GetSupportedIconMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 39 · function

```
EIconMode UNiagaraStackSystemUserParametersGroup::GetSupportedIconMode() const
```

AST · строки 39–39

```
39 Возвращает UNiagaraStackEntry::EIconMode::Text
```

<a id="sym-399834"></a>

## UNiagaraStackSystemUserParametersGroup::GetIconText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 40 · prototype

```
FText UNiagaraStackSystemUserParametersGroup::GetIconText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392418)

<a id="sym-399835"></a>

## UNiagaraStackSystemUserParametersGroup::GetCanExpandInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 41 · function

```
bool UNiagaraStackSystemUserParametersGroup::GetCanExpandInOverview() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-399836"></a>

## UNiagaraStackSystemUserParametersGroup::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackSystemSettingsGroup.h, строка 42 · function

```
bool UNiagaraStackSystemUserParametersGroup::GetShouldShowInStack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-399837"></a>

## UNiagaraStackValueCollection::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 23 · prototype

```
void UNiagaraStackValueCollection::Initialize(FRequiredEntryData InRequiredEntryData,FString InOwningStackItemEditorDataKey,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0393.md#sym-392420)

<a id="sym-399838"></a>

## UNiagaraStackValueCollection::GetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 25 · function

```
bool UNiagaraStackValueCollection::GetShouldDisplayLabel() const
```

AST · строки 25–25

```
25 Возвращает bShouldDisplayLabel
```

<a id="sym-399839"></a>

## UNiagaraStackValueCollection::SetShouldDisplayLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 26 · prototype

```
void UNiagaraStackValueCollection::SetShouldDisplayLabel(bool bInShouldShowLabel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392421)

<a id="sym-399840"></a>

## UNiagaraStackValueCollection::GetSections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 28 · prototype

```
const TArray<FText> & UNiagaraStackValueCollection::GetSections() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392422)

<a id="sym-399841"></a>

## UNiagaraStackValueCollection::GetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 30 · prototype

```
FText UNiagaraStackValueCollection::GetActiveSection() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392423)

<a id="sym-399842"></a>

## UNiagaraStackValueCollection::SetActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 32 · prototype

```
void UNiagaraStackValueCollection::SetActiveSection(FText InActiveSection)
```

[Разбор связанной реализации](symbols-0393.md#sym-392424)

<a id="sym-399843"></a>

## UNiagaraStackValueCollection::GetTooltipForSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 34 · prototype

```
FText UNiagaraStackValueCollection::GetTooltipForSection(FString Section) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392425)

<a id="sym-399844"></a>

## UNiagaraStackValueCollection::CacheLastActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 36 · prototype

```
void UNiagaraStackValueCollection::CacheLastActiveSection()
```

[Разбор связанной реализации](symbols-0393.md#sym-392426)

<a id="sym-399845"></a>

## UNiagaraStackValueCollection::RefreshChildrenInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 42 · prototype

```
void UNiagaraStackValueCollection::RefreshChildrenInternal(const TArray<UNiagaraStackEntry * > & CurrentChildren,TArray<UNiagaraStackEntry * > & NewChildren,TArray<FStackIssue> & NewIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392429)

<a id="sym-399846"></a>

## UNiagaraStackValueCollection::GetSectionsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 43 · function

```
void UNiagaraStackValueCollection::GetSectionsInternal(TArray<FNiagaraStackSection> & OutStackSections) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-399847"></a>

## UNiagaraStackValueCollection::UpdateCachedSectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 44 · prototype

```
void UNiagaraStackValueCollection::UpdateCachedSectionData() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392433)

<a id="sym-399848"></a>

## UNiagaraStackValueCollection::FilterByActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 45 · prototype

```
bool UNiagaraStackValueCollection::FilterByActiveSection(const UNiagaraStackEntry & Child) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392431)

<a id="sym-399849"></a>

## UNiagaraStackValueCollection::GetCanExpand

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 47 · prototype

```
bool UNiagaraStackValueCollection::GetCanExpand() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392427)

<a id="sym-399850"></a>

## UNiagaraStackValueCollection::GetShouldShowInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 48 · prototype

```
bool UNiagaraStackValueCollection::GetShouldShowInStack() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392428)

<a id="sym-399851"></a>

## UNiagaraStackValueCollection::GetChildIndentLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackValueCollection.h, строка 49 · prototype

```
int32 UNiagaraStackValueCollection::GetChildIndentLevel() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392430)

<a id="sym-399852"></a>

## FNiagaraStackViewModelOptions::FNiagaraStackViewModelOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 18 · function

```
FNiagaraStackViewModelOptions::FNiagaraStackViewModelOptions()
```

AST · строки 18–22

```
19 Инициализирует — : bIncludeSystemInformation(false) , bIncludeEmitterInformation(false)
21 Пустое тело функции.
```

<a id="sym-399853"></a>

## FNiagaraStackViewModelOptions::FNiagaraStackViewModelOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 24 · function

```
FNiagaraStackViewModelOptions::FNiagaraStackViewModelOptions(bool bInIncludeSystemInformation,bool bInIncludeEmitterInformation)
```

AST · строки 24–28

```
25 Инициализирует — : bIncludeSystemInformation(bInIncludeSystemInformation) , bIncludeEmitterInformation(bInIncludeEmitterInformation)
27 Пустое тело функции.
```

<a id="sym-399854"></a>

## FNiagaraStackViewModelOptions::GetIncludeSystemInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 30 · function

```
bool FNiagaraStackViewModelOptions::GetIncludeSystemInformation()
```

AST · строки 30–30

```
30 Возвращает bIncludeSystemInformation
```

<a id="sym-399855"></a>

## FNiagaraStackViewModelOptions::GetIncludeEmitterInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 31 · function

```
bool FNiagaraStackViewModelOptions::GetIncludeEmitterInformation()
```

AST · строки 31–31

```
31 Возвращает bIncludeEmitterInformation
```

<a id="sym-399856"></a>

## UNiagaraStackViewModel::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 56 · prototype

```
UNiagaraStackViewModel::DECLARE_DELEGATE_OneParam(FOnChangeSearchTextExternal,FText)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChangeSearchTextExternal,FText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-399857"></a>

## UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 59 · prototype

```
UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE(FOnExpansionChanged)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExpansionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-399858"></a>

## UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 60 · prototype

```
UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStructureChanged,ENiagaraStructureChangedFlags)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStructureChanged,ENiagaraStructureChangedFlags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-399859"></a>

## UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 61 · prototype

```
UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSearchCompleted,const FNiagaraStackSearchConfig & SearchConfig)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSearchCompleted,const FNiagaraStackSearchConfig & SearchConfig). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-399860"></a>

## UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 62 · prototype

```
UNiagaraStackViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDataObjectChanged,TArray<UObject * >,ENiagaraDataObjectChange)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataObjectChanged,TArray<UObject * >,ENiagaraDataObjectChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-399861"></a>

## UNiagaraStackViewModel::FSearchResult::GetEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 68 · function

```
UNiagaraStackEntry * UNiagaraStackViewModel::FSearchResult::GetEntry() const
```

AST · строки 68–73

```
70 Возвращает EntryPath.Num() > 0 ? EntryPath[EntryPath.Num() - 1] : nullptr
```

<a id="sym-399862"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 78 · prototype

```
UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel(TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392436)

<a id="sym-399863"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 80 · prototype

```
UNiagaraStackViewModel::FTopLevelViewModel::FTopLevelViewModel(TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0393.md#sym-392437)

<a id="sym-399864"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 82 · prototype

```
bool UNiagaraStackViewModel::FTopLevelViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392438)

<a id="sym-399865"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::GetStackEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 84 · prototype

```
UNiagaraStackEditorData * UNiagaraStackViewModel::FTopLevelViewModel::GetStackEditorData() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392439)

<a id="sym-399866"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::GetMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 86 · prototype

```
void UNiagaraStackViewModel::FTopLevelViewModel::GetMessageStores(TArray<FNiagaraMessageSourceAndStore> & OutMessageStores)
```

[Разбор связанной реализации](symbols-0393.md#sym-392440)

<a id="sym-399867"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 88 · prototype

```
FText UNiagaraStackViewModel::FTopLevelViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392441)

<a id="sym-399868"></a>

## UNiagaraStackViewModel::FTopLevelViewModel::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 90 · prototype

```
bool UNiagaraStackViewModel::FTopLevelViewModel::operator ==(const FTopLevelViewModel & Other) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392442)

<a id="sym-399869"></a>

## UNiagaraStackViewModel::InitializeWithViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 98 · prototype

```
void UNiagaraStackViewModel::InitializeWithViewModels(TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel,TSharedPtr<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel,FNiagaraStackViewModelOptions InOptions)
```

[Разбор связанной реализации](symbols-0393.md#sym-392445)

<a id="sym-399870"></a>

## UNiagaraStackViewModel::InitializeWithRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 99 · prototype

```
void UNiagaraStackViewModel::InitializeWithRootEntry(UNiagaraStackEntry * Root)
```

[Разбор связанной реализации](symbols-0393.md#sym-392446)

<a id="sym-399871"></a>

## UNiagaraStackViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 101 · prototype

```
void UNiagaraStackViewModel::Finalize()
```

[Разбор связанной реализации](symbols-0393.md#sym-392450)

<a id="sym-399872"></a>

## UNiagaraStackViewModel::BeginDestroy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 103 · prototype

```
void UNiagaraStackViewModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-0393.md#sym-392451)

<a id="sym-399873"></a>

## UNiagaraStackViewModel::GetRootEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 105 · prototype

```
UNiagaraStackEntry * UNiagaraStackViewModel::GetRootEntry()
```

[Разбор связанной реализации](symbols-0393.md#sym-392477)

<a id="sym-399874"></a>

## UNiagaraStackViewModel::GetRootEntryAsArray

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 107 · prototype

```
TArray<UNiagaraStackEntry * > & UNiagaraStackViewModel::GetRootEntryAsArray()
```

[Разбор связанной реализации](symbols-0393.md#sym-392478)

<a id="sym-399875"></a>

## UNiagaraStackViewModel::OnChangeSearchTextExternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 109 · prototype

```
FOnChangeSearchTextExternal & UNiagaraStackViewModel::OnChangeSearchTextExternal()
```

[Разбор связанной реализации](symbols-0393.md#sym-392479)

<a id="sym-399876"></a>

## UNiagaraStackViewModel::OnExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 111 · prototype

```
FOnExpansionChanged & UNiagaraStackViewModel::OnExpansionChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392480)

<a id="sym-399877"></a>

## UNiagaraStackViewModel::OnExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 112 · prototype

```
FOnExpansionChanged & UNiagaraStackViewModel::OnExpansionInOverviewChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392481)

<a id="sym-399878"></a>

## UNiagaraStackViewModel::OnStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 113 · prototype

```
FOnStructureChanged & UNiagaraStackViewModel::OnStructureChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392482)

<a id="sym-399879"></a>

## UNiagaraStackViewModel::OnSearchCompleted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 114 · prototype

```
FOnSearchCompleted & UNiagaraStackViewModel::OnSearchCompleted()
```

[Разбор связанной реализации](symbols-0393.md#sym-392483)

<a id="sym-399880"></a>

## UNiagaraStackViewModel::OnDataObjectChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 115 · prototype

```
FOnDataObjectChanged & UNiagaraStackViewModel::OnDataObjectChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392484)

<a id="sym-399881"></a>

## UNiagaraStackViewModel::OnStackEntrySelectionRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 116 · prototype

```
FOnStackEntrySelectionRequested & UNiagaraStackViewModel::OnStackEntrySelectionRequested()
```

[Разбор связанной реализации](symbols-0393.md#sym-392485)

<a id="sym-399882"></a>

## UNiagaraStackViewModel::GetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 118 · prototype

```
bool UNiagaraStackViewModel::GetShowOnlyModified() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392486)

<a id="sym-399883"></a>

## UNiagaraStackViewModel::SetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 119 · prototype

```
void UNiagaraStackViewModel::SetShowOnlyModified(bool bInShowOnlyModified)
```

[Разбор связанной реализации](symbols-0393.md#sym-392487)

<a id="sym-399884"></a>

## UNiagaraStackViewModel::GetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 121 · prototype

```
bool UNiagaraStackViewModel::GetShowAllAdvanced() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392488)

<a id="sym-399885"></a>

## UNiagaraStackViewModel::SetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 122 · prototype

```
void UNiagaraStackViewModel::SetShowAllAdvanced(bool bInShowAllAdvanced)
```

[Разбор связанной реализации](symbols-0393.md#sym-392489)

<a id="sym-399886"></a>

## UNiagaraStackViewModel::GetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 124 · prototype

```
bool UNiagaraStackViewModel::GetShowOutputs() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392490)

<a id="sym-399887"></a>

## UNiagaraStackViewModel::SetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 125 · prototype

```
void UNiagaraStackViewModel::SetShowOutputs(bool bInShowOutputs)
```

[Разбор связанной реализации](symbols-0393.md#sym-392491)

<a id="sym-399888"></a>

## UNiagaraStackViewModel::GetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 127 · prototype

```
bool UNiagaraStackViewModel::GetShowLinkedInputs() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392492)

<a id="sym-399889"></a>

## UNiagaraStackViewModel::SetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 128 · prototype

```
void UNiagaraStackViewModel::SetShowLinkedInputs(bool bInShowLinkedInputs)
```

[Разбор связанной реализации](symbols-0393.md#sym-392493)

<a id="sym-399890"></a>

## UNiagaraStackViewModel::GetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 130 · prototype

```
bool UNiagaraStackViewModel::GetShowOnlyIssues() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392494)

<a id="sym-399891"></a>

## UNiagaraStackViewModel::SetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 131 · prototype

```
void UNiagaraStackViewModel::SetShowOnlyIssues(bool bInShowOnlyIssues)
```

[Разбор связанной реализации](symbols-0393.md#sym-392495)

<a id="sym-399892"></a>

## UNiagaraStackViewModel::GetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 133 · prototype

```
double UNiagaraStackViewModel::GetLastScrollPosition() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392496)

<a id="sym-399893"></a>

## UNiagaraStackViewModel::SetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 134 · prototype

```
void UNiagaraStackViewModel::SetLastScrollPosition(double InLastScrollPosition)
```

[Разбор связанной реализации](symbols-0393.md#sym-392497)

<a id="sym-399894"></a>

## UNiagaraStackViewModel::SelectStackEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 137 · prototype

```
void UNiagaraStackViewModel::SelectStackEntry(UNiagaraStackEntry * StackEntryToSelect,FNiagaraStackEntrySelectionConfig Config) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392498)

Комментарий исходника

```
Select a stack entry. This selection is distinct from the Selection from the FNiagaraSystemSelectionViewModel which changes the root stack selection.
```

<a id="sym-399895"></a>

## UNiagaraStackViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 139 · prototype

```
void UNiagaraStackViewModel::Tick()
```

[Разбор связанной реализации](symbols-0393.md#sym-392452)

<a id="sym-399896"></a>

## UNiagaraStackViewModel::ResetSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 141 · prototype

```
void UNiagaraStackViewModel::ResetSearchText()
```

[Разбор связанной реализации](symbols-0393.md#sym-392453)

Комментарий исходника

```
~ stack search stuff
```

<a id="sym-399897"></a>

## UNiagaraStackViewModel::GetCurrentSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 142 · function

```
FText UNiagaraStackViewModel::GetCurrentSearchText() const
```

AST · строки 142–142

```
142 Возвращает CurrentSearchText
```

<a id="sym-399898"></a>

## UNiagaraStackViewModel::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 143 · prototype

```
void UNiagaraStackViewModel::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0393.md#sym-392455)

<a id="sym-399899"></a>

## UNiagaraStackViewModel::SetSearchTextExternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 144 · prototype

```
void UNiagaraStackViewModel::SetSearchTextExternal(const FText & NewSearchText)
```

[Разбор связанной реализации](symbols-0393.md#sym-392454)

<a id="sym-399900"></a>

## UNiagaraStackViewModel::IsSearching

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 145 · prototype

```
bool UNiagaraStackViewModel::IsSearching()
```

[Разбор связанной реализации](symbols-0393.md#sym-392456)

<a id="sym-399901"></a>

## UNiagaraStackViewModel::GetCurrentSearchResults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 146 · prototype

```
const TArray<FSearchResult> & UNiagaraStackViewModel::GetCurrentSearchResults()
```

Реализация для этой записи пока не установлена.

<a id="sym-399902"></a>

## UNiagaraStackViewModel::GetCurrentFocusedEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 147 · prototype

```
UNiagaraStackEntry * UNiagaraStackViewModel::GetCurrentFocusedEntry() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392458)

<a id="sym-399903"></a>

## UNiagaraStackViewModel::GetCurrentFocusedEntryIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 148 · prototype

```
int32 UNiagaraStackViewModel::GetCurrentFocusedEntryIndex() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392459)

<a id="sym-399904"></a>

## UNiagaraStackViewModel::AddSearchScrollOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 149 · prototype

```
void UNiagaraStackViewModel::AddSearchScrollOffset(int NumberOfSteps)
```

[Разбор связанной реализации](symbols-0393.md#sym-392460)

<a id="sym-399905"></a>

## UNiagaraStackViewModel::OnCycleThroughIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 151 · prototype

```
void UNiagaraStackViewModel::OnCycleThroughIssues(TSharedPtr<FTopLevelViewModel> TopLevelToCycle)
```

Реализация для этой записи пока не установлена.

<a id="sym-399906"></a>

## UNiagaraStackViewModel::GetCurrentFocusedIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 152 · prototype

```
UNiagaraStackEntry * UNiagaraStackViewModel::GetCurrentFocusedIssue() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392510)

<a id="sym-399907"></a>

## UNiagaraStackViewModel::GetPathForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 154 · prototype

```
void UNiagaraStackViewModel::GetPathForEntry(UNiagaraStackEntry * Entry,TArray<UNiagaraStackEntry * > & EntryPath) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392470)

<a id="sym-399908"></a>

## UNiagaraStackViewModel::CollapseToHeaders

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 157 · prototype

```
void UNiagaraStackViewModel::CollapseToHeaders()
```

[Разбор связанной реализации](symbols-0393.md#sym-392461)

Комментарий исходника

```
Starts recursing through all entries to expand all groups and collapse all items.
```

<a id="sym-399909"></a>

## UNiagaraStackViewModel::UndismissAllIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 159 · prototype

```
void UNiagaraStackViewModel::UndismissAllIssues()
```

[Разбор связанной реализации](symbols-0393.md#sym-392462)

<a id="sym-399910"></a>

## UNiagaraStackViewModel::HasDismissedStackIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 160 · prototype

```
bool UNiagaraStackViewModel::HasDismissedStackIssues()
```

[Разбор связанной реализации](symbols-0393.md#sym-392463)

<a id="sym-399911"></a>

## UNiagaraStackViewModel::GetTopLevelViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 162 · prototype

```
const TArray<TSharedRef<FTopLevelViewModel>> & UNiagaraStackViewModel::GetTopLevelViewModels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-399912"></a>

## UNiagaraStackViewModel::GetTopLevelViewModelForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 164 · prototype

```
TSharedPtr<FTopLevelViewModel> UNiagaraStackViewModel::GetTopLevelViewModelForEntry(UNiagaraStackEntry & InEntry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-399913"></a>

## UNiagaraStackViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 166 · prototype

```
void UNiagaraStackViewModel::Reset()
```

[Разбор связанной реализации](symbols-0393.md#sym-392447)

<a id="sym-399914"></a>

## UNiagaraStackViewModel::HasIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 167 · prototype

```
bool UNiagaraStackViewModel::HasIssues() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392448)

<a id="sym-399915"></a>

## UNiagaraStackViewModel::RequestRefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 168 · prototype

```
void UNiagaraStackViewModel::RequestRefreshDeferred()
```

[Разбор связанной реализации](symbols-0393.md#sym-392504)

<a id="sym-399916"></a>

## UNiagaraStackViewModel::RequestValidationUpdate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 169 · function

```
void UNiagaraStackViewModel::RequestValidationUpdate()
```

Выполняет присваивание bValidatorUpdatePending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–169

```
169 Записывает в bValidatorUpdatePending значение true
```

<a id="sym-399917"></a>

## UNiagaraStackViewModel::ShouldHideDisabledModules

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 171 · prototype

```
bool UNiagaraStackViewModel::ShouldHideDisabledModules() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392468)

<a id="sym-399918"></a>

## UNiagaraStackViewModel::InvalidateCachedParameterUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 173 · prototype

```
void UNiagaraStackViewModel::InvalidateCachedParameterUsage()
```

[Разбор связанной реализации](symbols-0393.md#sym-392449)

<a id="sym-399919"></a>

## UNiagaraStackViewModel::CollapseToHeadersRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 177 · prototype

```
void UNiagaraStackViewModel::CollapseToHeadersRecursive(TArray<UNiagaraStackEntry * > Entries)
```

[Разбор связанной реализации](symbols-0393.md#sym-392469)

Комментарий исходника

```
Recursively Expands all groups and collapses all items in the stack.
```

<a id="sym-399920"></a>

## UNiagaraStackViewModel::FSearchWorkItem::GetEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 182 · function

```
UNiagaraStackEntry * UNiagaraStackViewModel::FSearchWorkItem::GetEntry()
```

AST · строки 182–187

```
184 Возвращает EntryPath.Num() > 0 ? EntryPath[EntryPath.Num() - 1] : nullptr
```

<a id="sym-399921"></a>

## UNiagaraStackViewModel::EntryExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 190 · prototype

```
void UNiagaraStackViewModel::EntryExpansionChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392499)

<a id="sym-399922"></a>

## UNiagaraStackViewModel::EntryExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 191 · prototype

```
void UNiagaraStackViewModel::EntryExpansionInOverviewChanged()
```

[Разбор связанной реализации](symbols-0393.md#sym-392500)

<a id="sym-399923"></a>

## UNiagaraStackViewModel::EntryStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 192 · prototype

```
void UNiagaraStackViewModel::EntryStructureChanged(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0393.md#sym-392501)

<a id="sym-399924"></a>

## UNiagaraStackViewModel::EntryDataObjectModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 193 · prototype

```
void UNiagaraStackViewModel::EntryDataObjectModified(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange ChangeType)
```

[Разбор связанной реализации](symbols-0393.md#sym-392502)

<a id="sym-399925"></a>

## UNiagaraStackViewModel::EntryRequestFullRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 194 · prototype

```
void UNiagaraStackViewModel::EntryRequestFullRefresh()
```

[Разбор связанной реализации](symbols-0393.md#sym-392503)

<a id="sym-399926"></a>

## UNiagaraStackViewModel::RefreshTopLevelViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 195 · prototype

```
void UNiagaraStackViewModel::RefreshTopLevelViewModels()
```

[Разбор связанной реализации](symbols-0393.md#sym-392505)

<a id="sym-399927"></a>

## UNiagaraStackViewModel::RefreshHasIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 196 · prototype

```
void UNiagaraStackViewModel::RefreshHasIssues()
```

[Разбор связанной реализации](symbols-0393.md#sym-392509)

<a id="sym-399928"></a>

## UNiagaraStackViewModel::EmitterParentRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 197 · prototype

```
void UNiagaraStackViewModel::EmitterParentRemoved()
```

[Разбор связанной реализации](symbols-0393.md#sym-392471)

<a id="sym-399929"></a>

## UNiagaraStackViewModel::SearchTick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 199 · prototype

```
void UNiagaraStackViewModel::SearchTick()
```

[Разбор связанной реализации](symbols-0393.md#sym-392472)

Комментарий исходника

```
Called by the tick function to perform partial search
```

<a id="sym-399930"></a>

## UNiagaraStackViewModel::GenerateTraversalEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 200 · prototype

```
void UNiagaraStackViewModel::GenerateTraversalEntries(UNiagaraStackEntry * Root,TArray<UNiagaraStackEntry * > ParentChain,TArray<FSearchWorkItem> & TraversedArray)
```

[Разбор связанной реализации](symbols-0393.md#sym-392473)

<a id="sym-399931"></a>

## UNiagaraStackViewModel::ItemMatchesSearchCriteria

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 202 · prototype

```
bool UNiagaraStackViewModel::ItemMatchesSearchCriteria(UNiagaraStackEntry::FStackSearchItem SearchItem)
```

[Разбор связанной реализации](symbols-0393.md#sym-392474)

<a id="sym-399932"></a>

## UNiagaraStackViewModel::GeneratePathForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 203 · prototype

```
void UNiagaraStackViewModel::GeneratePathForEntry(UNiagaraStackEntry * Root,UNiagaraStackEntry * Entry,TArray<UNiagaraStackEntry * > CurrentPath,TArray<UNiagaraStackEntry * > & EntryPath) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392475)

<a id="sym-399933"></a>

## UNiagaraStackViewModel::RestartSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 205 · prototype

```
void UNiagaraStackViewModel::RestartSearch(const FNiagaraStackSearchConfig & InConfig)
```

[Разбор связанной реализации](symbols-0393.md#sym-392476)

<a id="sym-399934"></a>

## UNiagaraStackViewModel::UpdateStackWithValidationResults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/Stack/NiagaraStackViewModel.h, строка 206 · prototype

```
void UNiagaraStackViewModel::UpdateStackWithValidationResults()
```

[Разбор связанной реализации](symbols-0393.md#sym-392443)

<a id="sym-399935"></a>

## TNiagaraViewModelManager::Handle::Handle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 21 · function

```
TNiagaraViewModelManager::Handle::Handle()
```

AST · строки 21–24

```
21 Инициализирует — : Model(nullptr), ViewModel(nullptr)
22 Пустое тело функции.
```

<a id="sym-399936"></a>

## TNiagaraViewModelManager::Handle::Handle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 25 · function

```
TNiagaraViewModelManager::Handle::Handle(ObjectType * InModel,ViewModelType * InViewModel)
```

AST · строки 25–27

```
25 Инициализирует — : Model(InModel), ViewModel(InViewModel)
26 Пустое тело функции.
```

<a id="sym-399937"></a>

## TNiagaraViewModelManager::RegisterViewModelWithMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 34 · function

```
Handle TNiagaraViewModelManager::RegisterViewModelWithMap(ObjectType * Model,ViewModelType * ViewModel)
```

AST · строки 34–55

```
36 Если (Model == nullptr)
38   Возвращает Handle(nullptr, nullptr)
41 Объявляет — TArray<ViewModelType*>* FoundItem = ObjectsToViewModels.Find(Model);
42 Объявляет — Handle NewHandle(Model, ViewModel);
43 Если (FoundItem != nullptr)
45   Вызывает check(FoundItem->Contains(ViewModel) == false)
46   Вызывает FoundItem->Add(ViewModel)
48 Иначе
50   Объявляет — TArray<ViewModelType*> Values;
51   Вызывает Values.Add(ViewModel)
52   Вызывает ObjectsToViewModels.Add(Model, Values)
54 Возвращает NewHandle
```

<a id="sym-399938"></a>

## TNiagaraViewModelManager::UnregisterViewModelWithMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 58 · function

```
void TNiagaraViewModelManager::UnregisterViewModelWithMap(Handle InHandle)
```

AST · строки 58–71

```
60 Если (InHandle.Model != nullptr)
62   Объявляет — TArray<ViewModelType*>* FoundItem = ObjectsToViewModels.Find(InHandle.Model);
63   Если (FoundItem != nullptr && FoundItem->Remove(InHandle.ViewModel))
65     Если (FoundItem->Num() == 0)
67       Вызывает ObjectsToViewModels.Remove(InHandle.Model)
```

<a id="sym-399939"></a>

## TNiagaraViewModelManager::GetExistingViewModelForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 75 · function

```
TSharedPtr<ViewModelType> TNiagaraViewModelManager::GetExistingViewModelForObject(ObjectType * Object,int32 WhichIdx=0)
```

AST · строки 75–91

```
77 Объявляет — TArray<ViewModelType*>* FoundItem = ObjectsToViewModels.Find(Object);
78 Если (FoundItem == nullptr)
80   Возвращает TSharedPtr<ViewModelType>()
83 Если (FoundItem->Num() > WhichIdx && WhichIdx >= 0)
85   Возвращает StaticCastSharedRef<ViewModelType>((*FoundItem)[WhichIdx]->AsShared())
87 Иначе
89   Возвращает TSharedPtr<ViewModelType>()
```

<a id="sym-399940"></a>

## TNiagaraViewModelManager::GetAllViewModelsForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 93 · function

```
bool TNiagaraViewModelManager::GetAllViewModelsForObject(ObjectType * Object,TArray<TSharedPtr<ViewModelType>> & OutViewModels)
```

AST · строки 93–105

```
95 Объявляет — TArray<ViewModelType*>* FoundItem = ObjectsToViewModels.Find(Object);
96 Если (FoundItem)
98   Перебор — for (ViewModelType* ViewModel : *FoundItem)
100     Вызывает OutViewModels.Add(ViewModel->AsShared())
102   Возвращает OutViewModels.Num() > 0
104 Возвращает false
```

<a id="sym-399941"></a>

## TNiagaraViewModelManager::GetAllViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 107 · function

```
void TNiagaraViewModelManager::GetAllViewModels(TArray<TSharedRef<ViewModelType>> & OutViewModels)
```

AST · строки 107–121

```
109 Объявляет — TArray<TArray<ViewModelType*>> ObjectsToViewModelsValues;
110 Вызывает ObjectsToViewModels.GenerateValueArray(ObjectsToViewModelsValues)
111 Перебор — for (const TArray<ViewModelType*>& ViewModelsByObject : ObjectsToViewModelsValues)
113   Перебор — for (ViewModelType* ViewModel : ViewModelsByObject)
115     Если (ViewModel != nullptr)
117       Вызывает OutViewModels.Add(ViewModel->AsShared())
```

<a id="sym-399942"></a>

## TNiagaraViewModelManager::CleanAll

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ViewModels/TNiagaraViewModelManager.h, строка 124 · function

```
void TNiagaraViewModelManager::CleanAll()
```

AST · строки 124–128

```
126 Вызывает check(ObjectsToViewModels.Num() == 0)
127 Вызывает ObjectsToViewModels.Empty()
```

<a id="sym-399943"></a>

## UVolumeCacheFactory::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/VolumeCacheFactory.h, строка 19 · prototype

```
FText UVolumeCacheFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392513)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-399944"></a>

## UVolumeCacheFactory::ConfigureProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/VolumeCacheFactory.h, строка 20 · prototype

```
bool UVolumeCacheFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0393.md#sym-392514)

<a id="sym-399945"></a>

## UVolumeCacheFactory::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/VolumeCacheFactory.h, строка 21 · prototype

```
UObject * UVolumeCacheFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0393.md#sym-392515)

<a id="sym-399946"></a>

## FFrontendFilter_NiagaraEmitterInheritance::FFrontendFilter_NiagaraEmitterInheritance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 14 · function

```
FFrontendFilter_NiagaraEmitterInheritance::FFrontendFilter_NiagaraEmitterInheritance(bool bInRequiredInheritanceState,TSharedPtr<FFrontendFilterCategory> Category)
```

AST · строки 14–15

```
14 Инициализирует — : FFrontendFilter(Category), bRequiredInheritanceState(bInRequiredInheritanceState)
15 Пустое тело функции.
```

<a id="sym-399947"></a>

## FFrontendFilter_NiagaraEmitterInheritance::GetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 17 · function

```
FLinearColor FFrontendFilter_NiagaraEmitterInheritance::GetColor() const
```

AST · строки 17–17

```
17 Возвращает FLinearColor::Red
```

<a id="sym-399948"></a>

## FFrontendFilter_NiagaraEmitterInheritance::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 18 · function

```
FString FFrontendFilter_NiagaraEmitterInheritance::GetName() const
```

AST · строки 18–18

```
18 Возвращает FString::Printf(TEXT("Inheritance: %s"), bRequiredInheritanceState ? TEXT("Yes") : TEXT("No"))
```

<a id="sym-399949"></a>

## FFrontendFilter_NiagaraEmitterInheritance::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 19 · prototype

```
FText FFrontendFilter_NiagaraEmitterInheritance::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392516)

<a id="sym-399950"></a>

## FFrontendFilter_NiagaraEmitterInheritance::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 21 · prototype

```
FText FFrontendFilter_NiagaraEmitterInheritance::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392517)

<a id="sym-399951"></a>

## FFrontendFilter_NiagaraEmitterInheritance::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 23 · prototype

```
bool FFrontendFilter_NiagaraEmitterInheritance::PassesFilter(const FContentBrowserItem & InItem) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392518)

<a id="sym-399952"></a>

## FFrontendFilter_NiagaraSystemEffectType::FFrontendFilter_NiagaraSystemEffectType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 31 · function

```
FFrontendFilter_NiagaraSystemEffectType::FFrontendFilter_NiagaraSystemEffectType(bool bInRequiresEffectType,TSharedPtr<FFrontendFilterCategory> Category)
```

AST · строки 31–32

```
31 Инициализирует — : FFrontendFilter(Category), bRequiresEffectType(bInRequiresEffectType)
32 Пустое тело функции.
```

<a id="sym-399953"></a>

## FFrontendFilter_NiagaraSystemEffectType::GetColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 34 · function

```
FLinearColor FFrontendFilter_NiagaraSystemEffectType::GetColor() const
```

AST · строки 34–34

```
34 Возвращает FLinearColor::Red
```

<a id="sym-399954"></a>

## FFrontendFilter_NiagaraSystemEffectType::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 35 · function

```
FString FFrontendFilter_NiagaraSystemEffectType::GetName() const
```

AST · строки 35–35

```
35 Возвращает FString::Printf(TEXT("Effect Type: %s"), bRequiresEffectType ? TEXT("Yes") : TEXT("No"))
```

<a id="sym-399955"></a>

## FFrontendFilter_NiagaraSystemEffectType::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 36 · prototype

```
FText FFrontendFilter_NiagaraSystemEffectType::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392519)

<a id="sym-399956"></a>

## FFrontendFilter_NiagaraSystemEffectType::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 38 · prototype

```
FText FFrontendFilter_NiagaraSystemEffectType::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392520)

<a id="sym-399957"></a>

## FFrontendFilter_NiagaraSystemEffectType::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 40 · prototype

```
bool FFrontendFilter_NiagaraSystemEffectType::PassesFilter(const FContentBrowserItem & InItem) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392521)

<a id="sym-399958"></a>

## SNiagaraAddEmitterToSystemWindow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 48 · function

```
SNiagaraAddEmitterToSystemWindow::SLATE_BEGIN_ARGS(SNiagaraAddEmitterToSystemWindow)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-399959"></a>

## SNiagaraAddEmitterToSystemWindow::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 51 · prototype

```
SNiagaraAddEmitterToSystemWindow::SLATE_ARGUMENT(STaggedAssetBrowserWindow::FArguments,AssetBrowserWindowArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-399960"></a>

## SNiagaraAddEmitterToSystemWindow::CheckValidArguments

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 57 · prototype

```
bool SNiagaraAddEmitterToSystemWindow::CheckValidArguments(const FArguments & InArgs) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392522)

<a id="sym-399961"></a>

## SNiagaraAddEmitterToSystemWindow::OnAssetsActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 60 · prototype

```
void SNiagaraAddEmitterToSystemWindow::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type)
```

[Разбор связанной реализации](symbols-0393.md#sym-392524)

Комментарий исходника

```
The function that will be called by our buttons or by the asset picker itself if double-clicking, hitting enter etc.
```

<a id="sym-399962"></a>

## SNiagaraAddEmitterToSystemWindow::AddMinimalEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 62 · prototype

```
FReply SNiagaraAddEmitterToSystemWindow::AddMinimalEmitter()
```

[Разбор связанной реализации](symbols-0393.md#sym-392525)

<a id="sym-399963"></a>

## SNiagaraAddEmitterToSystemWindow::AddSelectedEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 63 · prototype

```
FReply SNiagaraAddEmitterToSystemWindow::AddSelectedEmitters()
```

[Разбор связанной реализации](symbols-0393.md#sym-392526)

<a id="sym-399964"></a>

## SNiagaraAddEmitterToSystemWindow::Cancel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 64 · prototype

```
FReply SNiagaraAddEmitterToSystemWindow::Cancel()
```

[Разбор связанной реализации](symbols-0393.md#sym-392527)

<a id="sym-399965"></a>

## SNiagaraAddEmitterToSystemWindow::GetAddButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/AssetBrowser/SNiagaraAddEmitterToSystemWindow.h, строка 66 · prototype

```
FText SNiagaraAddEmitterToSystemWindow::GetAddButtonTooltip() const
```

[Разбор связанной реализации](symbols-0393.md#sym-392528)

<a id="sym-399966"></a>

## FNiagaraHLSLSyntaxHighlighter::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/NiagaraHLSLSyntaxHighlighter.h, строка 14 · prototype

```
TSharedRef<FNiagaraHLSLSyntaxHighlighter> FNiagaraHLSLSyntaxHighlighter::Create(const FSyntaxTextStyle & InSyntaxTextStyle=GetSyntaxTextStyle ())
```

[Разбор связанной реализации](symbols-0393.md#sym-392683)

<a id="sym-399967"></a>

## FNiagaraHLSLSyntaxHighlighter::GetSyntaxTextStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/NiagaraHLSLSyntaxHighlighter.h, строка 15 · prototype

```
FSyntaxTextStyle FNiagaraHLSLSyntaxHighlighter::GetSyntaxTextStyle()
```

[Разбор связанной реализации](symbols-0393.md#sym-392684)

<a id="sym-399968"></a>

## FNiagaraHLSLSyntaxHighlighter::FNiagaraHLSLSyntaxHighlighter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/NiagaraHLSLSyntaxHighlighter.h, строка 18 · prototype

```
FNiagaraHLSLSyntaxHighlighter::FNiagaraHLSLSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0393.md#sym-392685)

<a id="sym-399969"></a>

## SDynamicLayoutBox::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 11 · prototype

```
SDynamicLayoutBox::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateNamedWidget,FName)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateNamedWidget,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399970"></a>

## SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 16 · prototype

```
SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider()
```

[Разбор связанной реализации](symbols-0393.md#sym-392747)

<a id="sym-399971"></a>

## SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 17 · prototype

```
SDynamicLayoutBox::FNamedWidgetProvider::FNamedWidgetProvider(FOnGenerateNamedWidget InGeneratedNamedWidget)
```

Реализация для этой записи пока не установлена.

<a id="sym-399972"></a>

## SDynamicLayoutBox::FNamedWidgetProvider::GetNamedWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 19 · prototype

```
TSharedRef<SWidget> SDynamicLayoutBox::FNamedWidgetProvider::GetNamedWidget(FName InWidgetName) const
```

[Разбор связанной реализации](symbols-0393.md#sym-392749)

<a id="sym-399973"></a>

## SDynamicLayoutBox::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 26 · prototype

```
SDynamicLayoutBox::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FOnGenerateNamedLayout,FName,const FNamedWidgetProvider &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateNamedLayout,FName,const FNamedWidgetProvider &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399974"></a>

## SDynamicLayoutBox::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 28 · prototype

```
SDynamicLayoutBox::DECLARE_DELEGATE_RetVal(FName,FOnChooseLayout)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FOnChooseLayout). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-399975"></a>

## SDynamicLayoutBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 31 · function

```
SDynamicLayoutBox::SLATE_BEGIN_ARGS(SDynamicLayoutBox)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-399976"></a>

## SDynamicLayoutBox::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 33 · prototype

```
SDynamicLayoutBox::SLATE_EVENT(FOnGenerateNamedWidget,GenerateNamedWidget)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-399977"></a>

## SDynamicLayoutBox::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 36 · prototype

```
SDynamicLayoutBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-399978"></a>

## SDynamicLayoutBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 38 · prototype

```
void SDynamicLayoutBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0393.md#sym-392750)

<a id="sym-399979"></a>

## SDynamicLayoutBox::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SDynamicLayoutBox.h, строка 40 · prototype

```
void SDynamicLayoutBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0393.md#sym-392751)

<a id="sym-399980"></a>

## DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 13 · prototype

```
DECLARE_DELEGATE(FRefreshItemSelectorDelegate)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FRefreshItemSelectorDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-399981"></a>

## SItemSelector::FSectionData::FSectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 34 · function

```
SItemSelector::FSectionData::FSectionData()
```

AST · строки 34–38

```
36 Записывает в Type значение ESectionType::Tree
37 Записывает в bHideSectionIfEmpty значение true
```

<a id="sym-399982"></a>

## SItemSelector::FSectionData::FSectionData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 40 · function

```
SItemSelector::FSectionData::FSectionData(ESectionType InType,bool bInHideSectionIfEmpty)
```

AST · строки 40–45

```
41 Инициализирует — : Type(InType) , bHideSectionIfEmpty(bInHideSectionIfEmpty)
43 Пустое тело функции.
```

<a id="sym-399983"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 51 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(TArray<CategoryType>,FOnGetCategoriesForItem,const ItemType &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<CategoryType>,FOnGetCategoriesForItem,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399984"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 52 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(TArray<SectionType>,FOnGetSectionsForItem,const ItemType &)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<SectionType>,FOnGetSectionsForItem,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399985"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 53 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(int32,FOnGetItemWeight,const ItemType &,const TArray<FString> &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnGetItemWeight,const ItemType &,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399986"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 54 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCompareSectionsForEquality,const SectionType &,const SectionType &)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCompareSectionsForEquality,const SectionType &,const SectionType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399987"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 55 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCompareSectionsForSorting,const SectionType &,const SectionType &)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCompareSectionsForSorting,const SectionType &,const SectionType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399988"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 56 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCompareCategoriesForEquality,const CategoryType &,const CategoryType &)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCompareCategoriesForEquality,const CategoryType &,const CategoryType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399989"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 57 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCompareCategoriesForSorting,const CategoryType &,const CategoryType &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCompareCategoriesForSorting,const CategoryType &,const CategoryType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399990"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 58 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCompareItemsForEquality,const ItemType &,const ItemType &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCompareItemsForEquality,const ItemType &,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399991"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 59 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCompareItemsForSorting,const ItemType &,const ItemType &)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCompareItemsForSorting,const ItemType &,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399992"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 60 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnDoesItemMatchFilterText,const FText &,const ItemType &)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDoesItemMatchFilterText,const FText &,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-399993"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 61 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateWidgetForSection,const SectionType &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetForSection,const SectionType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399994"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 62 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateWidgetForCategory,const CategoryType &)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetForCategory,const CategoryType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399995"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 63 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnGenerateWidgetForItem,const ItemType &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetForItem,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399996"></a>

## SItemSelector::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 64 · prototype

```
SItemSelector::DECLARE_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-399997"></a>

## SItemSelector::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 65 · prototype

```
SItemSelector::DECLARE_DELEGATE_TwoParams(FOnCategoryExpansionChanged,const CategoryType &,bool)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCategoryExpansionChanged,const CategoryType &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-399998"></a>

## SItemSelector::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 66 · prototype

```
SItemSelector::DECLARE_DELEGATE_RetVal_OneParam(FSectionData,FOnGetSectionData,const SectionType &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FSectionData,FOnGetSectionData,const SectionType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-399999"></a>

## SItemSelector::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 67 · prototype

```
SItemSelector::DECLARE_DELEGATE_OneParam(FOnItemActivated,const ItemType &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemActivated,const ItemType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-400000"></a>

## SItemSelector::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Widgets/SItemSelector.h, строка 68 · prototype

```
SItemSelector::DECLARE_DELEGATE_OneParam(FOnCategoryActivated,const CategoryType &)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCategoryActivated,const CategoryType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

