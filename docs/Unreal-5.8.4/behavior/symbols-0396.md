# Записи 395001–396000

[По модулям](README.md) · [Предыдущий том](symbols-0395.md) · [Следующий том](symbols-0397.md)

<a id="sym-395001"></a>

## INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 465 · function

```
void INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context,const FNiagaraFunctionSignature & Signature)
```

AST · строки 465–471

```
467 Если (TUniquePtr<INiagaraDataInterfaceNodeActionProvider>* Provider = RegisteredActionProviders.Find(DIClass::StaticClass()->GetFName()))
469   Вызывает (*Provider)->GetNodeContextMenuActionsImpl(Menu, Context, Signature)
```

<a id="sym-395002"></a>

## INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 474 · function

```
void INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin)
```

AST · строки 474–480

```
476 Если (TUniquePtr<INiagaraDataInterfaceNodeActionProvider>* Provider = RegisteredActionProviders.Find(DIClass::StaticClass()->GetFName()))
478   Вызывает (*Provider)->CollectAddPinActionsImpl(Collector, AddPin)
```

<a id="sym-395003"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::GetNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 490 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::GetNodeContextMenuActionsImpl(UToolMenu * Menu,UGraphNodeContextMenuContext * Context,const FNiagaraFunctionSignature & Signature) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382234)

<a id="sym-395004"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::CollectAddPinActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 491 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::CollectAddPinActionsImpl(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382238)

<a id="sym-395005"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::GetInlineNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 492 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::GetInlineNodeContextMenuActionsImpl(UToolMenu * ToolMenu) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382240)

<a id="sym-395006"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::GetInlineMenuDisplayOptionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 493 · prototype

```
FInlineMenuDisplayOptions FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::GetInlineMenuDisplayOptionsImpl(UClass * DIClass,UEdGraphNode * Source) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382241)

<a id="sym-395007"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::AddDataChannelInitActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 496 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelWrite::AddDataChannelInitActions(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0383.md#sym-382242)

<a id="sym-395008"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 503 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetNodeContextMenuActionsImpl(UToolMenu * Menu,UGraphNodeContextMenuContext * Context,const FNiagaraFunctionSignature & Signature) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382245)

<a id="sym-395009"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetInlineNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 504 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetInlineNodeContextMenuActionsImpl(UToolMenu * ToolMenu) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382247)

<a id="sym-395010"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetInlineMenuDisplayOptionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 505 · prototype

```
FInlineMenuDisplayOptions FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetInlineMenuDisplayOptionsImpl(UClass * DIClass,UEdGraphNode * Source) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382248)

<a id="sym-395011"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::CollectAddPinActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 506 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::CollectAddPinActionsImpl(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382249)

<a id="sym-395012"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetCustomFunctionSpecifierWidgetImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 507 · prototype

```
TSharedPtr<SWidget> FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::GetCustomFunctionSpecifierWidgetImpl(UNiagaraNodeFunctionCall * FunctionCallNode) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382254)

<a id="sym-395013"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::AddDataChannelInitActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 510 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataChannelRead::AddDataChannelInitActions(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0383.md#sym-382251)

<a id="sym-395014"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataTable::GetInlineNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 516 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataTable::GetInlineNodeContextMenuActionsImpl(UToolMenu * ToolMenu) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382255)

<a id="sym-395015"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataTable::GetInlineMenuDisplayOptionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 517 · prototype

```
FInlineMenuDisplayOptions FNiagaraDataInterfaceNodeActionProvider_DataTable::GetInlineMenuDisplayOptionsImpl(UClass * DIClass,UEdGraphNode * Source) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382256)

<a id="sym-395016"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataTable::AddInitializeActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 520 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataTable::AddInitializeActions(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0383.md#sym-382257)

<a id="sym-395017"></a>

## FNiagaraDataInterfaceNodeActionProvider_DataTable::AllocateNodePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 521 · prototype

```
void FNiagaraDataInterfaceNodeActionProvider_DataTable::AllocateNodePins(FSoftObjectPath DataTablePath,TWeakObjectPtr<UNiagaraNodeFunctionCall> WeakFunctionNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382258)

<a id="sym-395018"></a>

## UNiagaraClipboardFunctionInput::CreateLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 42 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateLocalValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType,TOptional<bool> bInEditConditionValue,TArray<uint8> & InLocalValueData)
```

[Разбор связанной реализации](symbols-0383.md#sym-382491)

<a id="sym-395019"></a>

## UNiagaraClipboardFunctionInput::CreateLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 44 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateLinkedValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType,TOptional<bool> bInEditConditionValue,const FNiagaraVariableBase & InLinkedValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382492)

<a id="sym-395020"></a>

## UNiagaraClipboardFunctionInput::CreateDataValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 46 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateDataValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType,TOptional<bool> bInEditConditionValue,UNiagaraDataInterface * InDataValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382493)

<a id="sym-395021"></a>

## UNiagaraClipboardFunctionInput::CreateObjectAssetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 48 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateObjectAssetValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType,TOptional<bool> bInEditConditionValue,UObject * InObject)
```

[Разбор связанной реализации](symbols-0383.md#sym-382494)

<a id="sym-395022"></a>

## UNiagaraClipboardFunctionInput::CreateExpressionValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 50 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateExpressionValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType,TOptional<bool> bInEditConditionValue,const FString & InExpressionValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382495)

<a id="sym-395023"></a>

## UNiagaraClipboardFunctionInput::CreateDynamicValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 52 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateDynamicValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType,TOptional<bool> bInEditConditionValue,FString InDynamicValueName,UNiagaraScript * InDynamicValue,const FGuid & InScriptVersion)
```

[Разбор связанной реализации](symbols-0383.md#sym-382496)

<a id="sym-395024"></a>

## UNiagaraClipboardFunctionInput::CreateDefaultInputValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 54 · prototype

```
const UNiagaraClipboardFunctionInput * UNiagaraClipboardFunctionInput::CreateDefaultInputValue(UObject * InOuter,FName InInputName,FNiagaraTypeDefinition InInputType)
```

[Разбор связанной реализации](symbols-0383.md#sym-382497)

<a id="sym-395025"></a>

## UNiagaraClipboardFunctionInput::CopyValuesFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 92 · prototype

```
bool UNiagaraClipboardFunctionInput::CopyValuesFrom(const UNiagaraClipboardFunctionInput * InOther)
```

[Разбор связанной реализации](symbols-0383.md#sym-382498)

<a id="sym-395026"></a>

## UNiagaraClipboardFunctionInput::GetTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 94 · function

```
const FNiagaraTypeDefinition & UNiagaraClipboardFunctionInput::GetTypeDef() const
```

Границы Ctags · строки 94–94

```
94 Возвращает InputType
```

<a id="sym-395027"></a>

## UNiagaraClipboardRenderer::CreateRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 104 · prototype

```
const UNiagaraClipboardRenderer * UNiagaraClipboardRenderer::CreateRenderer(UObject * InOuter,UNiagaraRendererProperties * Renderer,TOptional<FNiagaraStackNoteData> StackNoteData=TOptional<FNiagaraStackNoteData> (),TOptional<FText> AlternateDisplayName=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-0383.md#sym-382499)

<a id="sym-395028"></a>

## UNiagaraClipboardFunction::DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 129 · prototype

```
UNiagaraClipboardFunction::DECLARE_DYNAMIC_DELEGATE_OneParam(FOnPastedFunctionCallNode,UNiagaraNodeFunctionCall *,PastedFunctionCall)
```

Явное объявление · строки 129–129

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPastedFunctionCallNode,UNiagaraNodeFunctionCall *,PastedFunctionCall). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-395029"></a>

## UNiagaraClipboardFunction::CreateScriptFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 131 · prototype

```
UNiagaraClipboardFunction * UNiagaraClipboardFunction::CreateScriptFunction(UObject * InOuter,FString InFunctionName,UNiagaraScript * InScript,const FGuid & InScriptVersion=FGuid (),const TOptional<FNiagaraStackNoteData> & InStackNote=TOptional<FNiagaraStackNoteData> ())
```

[Разбор связанной реализации](symbols-0383.md#sym-382500)

<a id="sym-395030"></a>

## UNiagaraClipboardFunction::CreateAssignmentFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 133 · prototype

```
UNiagaraClipboardFunction * UNiagaraClipboardFunction::CreateAssignmentFunction(UObject * InOuter,FString InFunctionName,const TArray<FNiagaraVariable> & InAssignmentTargets,const TArray<FString> & InAssignmentDefaults,TOptional<FNiagaraStackNoteData> InStackNoteData=TOptional<FNiagaraStackNoteData> ())
```

[Разбор связанной реализации](symbols-0383.md#sym-382501)

<a id="sym-395031"></a>

## FNiagaraClipboardScriptVariable::FNiagaraClipboardScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 171 · function

```
FNiagaraClipboardScriptVariable::FNiagaraClipboardScriptVariable()
```

AST · строки 171–172

```
171 Инициализирует — : ScriptVariable(nullptr)
172 Пустое тело функции.
```

<a id="sym-395032"></a>

## FNiagaraClipboardScriptVariable::FNiagaraClipboardScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 173 · function

```
FNiagaraClipboardScriptVariable::FNiagaraClipboardScriptVariable(const UNiagaraScriptVariable & InScriptVariable)
```

AST · строки 173–174

```
173 Инициализирует — : ScriptVariable(&InScriptVariable), OriginalChangeId(InScriptVariable.GetChangeId())
174 Пустое тело функции.
```

<a id="sym-395033"></a>

## FNiagaraClipboardScriptVariable::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 186 · function

```
bool FNiagaraClipboardScriptVariable::operator ==(const FNiagaraClipboardScriptVariable & OtherVariable) const
```

Результат определяет оператор == для левого операнда OriginalChangeId и правого операнда OtherVariable.OriginalChangeId.

AST · строки 186–189

```
188 Возвращает OriginalChangeId == OtherVariable.OriginalChangeId
```

<a id="sym-395034"></a>

## FNiagaraClipboardPortableValue::FErrorPipe::FErrorPipe

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 212 · function

```
FNiagaraClipboardPortableValue::FErrorPipe::FErrorPipe()
```

AST · строки 212–216

```
213 Инициализирует — : FOutputDevice() , NumErrors(0)
215 Пустое тело функции.
```

<a id="sym-395035"></a>

## FNiagaraClipboardPortableValue::FErrorPipe::Serialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 218 · function

```
void FNiagaraClipboardPortableValue::FErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 218–221

```
220 Операция — NumErrors++
```

<a id="sym-395036"></a>

## FNiagaraClipboardPortableValue::FNiagaraClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 224 · function

```
FNiagaraClipboardPortableValue::FNiagaraClipboardPortableValue()
```

AST · строки 224–227

```
225 Инициализирует — : ValueString(FString())
226 Пустое тело функции.
```

<a id="sym-395037"></a>

## FNiagaraClipboardPortableValue::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 229 · function

```
bool FNiagaraClipboardPortableValue::IsValid() const
```

AST · строки 229–229

```
229 Возвращает ValueString.IsEmpty() == false
```

<a id="sym-395038"></a>

## FNiagaraClipboardPortableValue::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 231 · function

```
void FNiagaraClipboardPortableValue::Reset()
```

AST · строки 231–234

```
233 Записывает в *this значение FNiagaraClipboardPortableValue()
```

<a id="sym-395039"></a>

## FNiagaraClipboardPortableValue::CreateFromStructValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 236 · prototype

```
FNiagaraClipboardPortableValue FNiagaraClipboardPortableValue::CreateFromStructValue(const UScriptStruct & TargetStruct,uint8 * StructMemory)
```

[Разбор связанной реализации](symbols-0383.md#sym-382502)

<a id="sym-395040"></a>

## FNiagaraClipboardPortableValue::CreateFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 237 · prototype

```
FNiagaraClipboardPortableValue FNiagaraClipboardPortableValue::CreateFromTypedValue(const FNiagaraTypeDefinition & InType,const FNiagaraVariant & InValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382503)

<a id="sym-395041"></a>

## FNiagaraClipboardPortableValue::CreateFromPropertyHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 238 · prototype

```
FNiagaraClipboardPortableValue FNiagaraClipboardPortableValue::CreateFromPropertyHandle(const IPropertyHandle & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0383.md#sym-382504)

<a id="sym-395042"></a>

## FNiagaraClipboardPortableValue::CreateFromStructValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 241 · function

```
FNiagaraClipboardPortableValue FNiagaraClipboardPortableValue::CreateFromStructValue(const StructType & InStructValue)
```

AST · строки 241–244

```
243 Возвращает CreateFromStructValue(*StructType::StaticStruct(), (uint8*)&InStructValue)
```

<a id="sym-395043"></a>

## FNiagaraClipboardPortableValue::TryUpdateStructValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 246 · prototype

```
bool FNiagaraClipboardPortableValue::TryUpdateStructValue(const UScriptStruct & TargetStruct,uint8 * StructMemory) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382506)

<a id="sym-395044"></a>

## FNiagaraClipboardPortableValue::CanUpdateTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 247 · prototype

```
bool FNiagaraClipboardPortableValue::CanUpdateTypedValue(const FNiagaraTypeDefinition & InTargetInputType) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382505)

<a id="sym-395045"></a>

## FNiagaraClipboardPortableValue::TryUpdateTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 248 · prototype

```
bool FNiagaraClipboardPortableValue::TryUpdateTypedValue(const FNiagaraTypeDefinition & InTargetInputType,FNiagaraVariant & InValue) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382507)

<a id="sym-395046"></a>

## FNiagaraClipboardPortableValue::TryUpdatePropertyHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 249 · prototype

```
bool FNiagaraClipboardPortableValue::TryUpdatePropertyHandle(IPropertyHandle & InTargetPropertyHandle) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382508)

<a id="sym-395047"></a>

## FNiagaraClipboardPortableValue::TryUpdateStructValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 252 · function

```
bool FNiagaraClipboardPortableValue::TryUpdateStructValue(StructType & OutStructValue) const
```

AST · строки 252–255

```
254 Возвращает TryUpdateStructValue(*StructType::StaticStruct(), (uint8*)&OutStructValue)
```

<a id="sym-395048"></a>

## UNiagaraClipboardContent::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 267 · prototype

```
UNiagaraClipboardContent * UNiagaraClipboardContent::Create()
```

[Разбор связанной реализации](symbols-0383.md#sym-382509)

<a id="sym-395049"></a>

## FNiagaraClipboard::FNiagaraClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 305 · prototype

```
FNiagaraClipboard::FNiagaraClipboard()
```

[Разбор связанной реализации](symbols-0383.md#sym-382510)

<a id="sym-395050"></a>

## FNiagaraClipboard::SetClipboardContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 307 · prototype

```
void FNiagaraClipboard::SetClipboardContent(UNiagaraClipboardContent * ClipboardContent)
```

[Разбор связанной реализации](symbols-0383.md#sym-382511)

<a id="sym-395051"></a>

## FNiagaraClipboard::GetClipboardContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 309 · prototype

```
const UNiagaraClipboardContent * FNiagaraClipboard::GetClipboardContent() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382512)

<a id="sym-395052"></a>

## FNiagaraClipboard::ClipboardContentToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 311 · prototype

```
FString FNiagaraClipboard::ClipboardContentToString(UNiagaraClipboardContent * ClipboardContent)
```

[Разбор связанной реализации](symbols-0383.md#sym-382513)

<a id="sym-395053"></a>

## FNiagaraClipboard::ClipboardContentFromString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 313 · prototype

```
UNiagaraClipboardContent * FNiagaraClipboard::ClipboardContentFromString(const FString & ClipboardText)
```

[Разбор связанной реализации](symbols-0383.md#sym-382514)

<a id="sym-395054"></a>

## UNiagaraClipboardEditorScriptingUtilities::TryGetInputByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 323 · prototype

```
void UNiagaraClipboardEditorScriptingUtilities::TryGetInputByName(const TArray<UNiagaraClipboardFunctionInput * > & InInputs,FName InInputName,bool & bOutSucceeded,UNiagaraClipboardFunctionInput * & OutInput)
```

[Разбор связанной реализации](symbols-0383.md#sym-382515)

<a id="sym-395055"></a>

## UNiagaraClipboardEditorScriptingUtilities::TryGetLocalValueAsFloat

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 326 · prototype

```
void UNiagaraClipboardEditorScriptingUtilities::TryGetLocalValueAsFloat(const UNiagaraClipboardFunctionInput * InInput,bool & bOutSucceeded,float & OutValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382516)

<a id="sym-395056"></a>

## UNiagaraClipboardEditorScriptingUtilities::TryGetLocalValueAsInt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 329 · prototype

```
void UNiagaraClipboardEditorScriptingUtilities::TryGetLocalValueAsInt(const UNiagaraClipboardFunctionInput * InInput,bool & bOutSucceeded,int32 & OutValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382517)

<a id="sym-395057"></a>

## UNiagaraClipboardEditorScriptingUtilities::TrySetLocalValueAsInt

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 332 · prototype

```
void UNiagaraClipboardEditorScriptingUtilities::TrySetLocalValueAsInt(UNiagaraClipboardFunctionInput * InInput,bool & bOutSucceeded,int32 InValue,bool bLooseTyping=true)
```

[Разбор связанной реализации](symbols-0383.md#sym-382518)

<a id="sym-395058"></a>

## UNiagaraClipboardEditorScriptingUtilities::GetTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 335 · prototype

```
FName UNiagaraClipboardEditorScriptingUtilities::GetTypeName(const UNiagaraClipboardFunctionInput * InInput)
```

[Разбор связанной реализации](symbols-0383.md#sym-382519)

<a id="sym-395059"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateColorLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 338 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateColorLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,FLinearColor InColorValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382522)

<a id="sym-395060"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateFloatLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 341 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateFloatLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,float InLocalValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382523)

<a id="sym-395061"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateMatrixLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 344 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateMatrixLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,FMatrix44f InMatrixValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382524)

<a id="sym-395062"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateQuatLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 347 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateQuatLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,FQuat4f InQuatValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382525)

<a id="sym-395063"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateVec2LocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 350 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateVec2LocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,FVector2D InVec2Value)
```

[Разбор связанной реализации](symbols-0383.md#sym-382526)

<a id="sym-395064"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateVec3LocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 353 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateVec3LocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,FVector InVec3Value)
```

[Разбор связанной реализации](symbols-0383.md#sym-382527)

<a id="sym-395065"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateVec4LocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 356 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateVec4LocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,FVector4f InVec4Value)
```

[Разбор связанной реализации](symbols-0383.md#sym-382528)

<a id="sym-395066"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateIntLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 359 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateIntLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,int32 InLocalValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382529)

<a id="sym-395067"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateBoolLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 362 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateBoolLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,bool InBoolValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382530)

<a id="sym-395068"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateStructLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 365 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateStructLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,UUserDefinedStruct * InStructValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382531)

<a id="sym-395069"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateEnumLocalValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 368 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateEnumLocalValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditCoditionValue,UUserDefinedEnum * InEnumType,int32 InEnumValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382532)

<a id="sym-395070"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateEnumLinkedValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 371 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateEnumLinkedValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditCoditionValue,UUserDefinedEnum * InEnumType,FName InLinkedValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382533)

<a id="sym-395071"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateLinkedValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 374 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateLinkedValueInput(UObject * InOuter,FName InInputName,FName InInputTypeName,bool bInHasEditCondition,bool bInEditConditionValue,FName InLinkedValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382534)

<a id="sym-395072"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateDataValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 377 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateDataValueInput(UObject * InOuter,FName InInputName,bool bInHasEditCondition,bool bInEditConditionValue,UNiagaraDataInterface * InDataValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382535)

<a id="sym-395073"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateExpressionValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 380 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateExpressionValueInput(UObject * InOuter,FName InInputName,FName InInputTypeName,bool bInHasEditCondition,bool bInEditConditionValue,const FString & InExpressionValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382536)

<a id="sym-395074"></a>

## UNiagaraClipboardEditorScriptingUtilities::CreateDynamicValueInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 383 · prototype

```
UNiagaraClipboardFunctionInput * UNiagaraClipboardEditorScriptingUtilities::CreateDynamicValueInput(UObject * InOuter,FName InInputName,FName InInputTypeName,bool bInHasEditCondition,bool bInEditConditionValue,FString InDynamicValueName,UNiagaraScript * InDynamicValue)
```

[Разбор связанной реализации](symbols-0383.md#sym-382537)

<a id="sym-395075"></a>

## UNiagaraClipboardEditorScriptingUtilities::GetRegisteredTypeDefinitionByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraClipboard.h, строка 385 · prototype

```
FNiagaraTypeDefinition UNiagaraClipboardEditorScriptingUtilities::GetRegisteredTypeDefinitionByName(FName InTypeName)
```

[Разбор связанной реализации](symbols-0383.md#sym-382521)

<a id="sym-395076"></a>

## FNiagaraCompilationGraphBridge::FParameterCollectionStore::Append

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 115 · prototype

```
void FNiagaraCompilationGraphBridge::FParameterCollectionStore::Append(const FParameterCollectionStore & Other)
```

[Разбор связанной реализации](symbols-0383.md#sym-382638)

<a id="sym-395077"></a>

## FNiagaraCompilationGraphBridge::FParameterCollectionStore::Add

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 116 · prototype

```
void FNiagaraCompilationGraphBridge::FParameterCollectionStore::Add(UNiagaraParameterCollection * Collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-395078"></a>

## FNiagaraCompilationGraphBridge::FAvailableParameterCollections::FindCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 127 · prototype

```
UNiagaraParameterCollection * FNiagaraCompilationGraphBridge::FAvailableParameterCollections::FindCollection(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382725)

<a id="sym-395079"></a>

## FNiagaraCompilationGraphBridge::FAvailableParameterCollections::FindMatchingCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 128 · prototype

```
UNiagaraParameterCollection * FNiagaraCompilationGraphBridge::FAvailableParameterCollections::FindMatchingCollection(FName VariableName,bool bAllowPartialMatch,FNiagaraVariable & OutVar) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382726)

<a id="sym-395080"></a>

## FNiagaraCompilationGraphBridge::FBuilderExtraData::FBuilderExtraData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 136 · prototype

```
FNiagaraCompilationGraphBridge::FBuilderExtraData::FBuilderExtraData()
```

[Разбор связанной реализации](symbols-0383.md#sym-382637)

<a id="sym-395081"></a>

## FNiagaraCompilationGraphBridge::GetGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 140 · prototype

```
const FGraph * FNiagaraCompilationGraphBridge::GetGraph(const FCompilationCopy * CompilationCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-395082"></a>

## FNiagaraCompilationGraphBridge::GetOwningNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 141 · prototype

```
const FNode * FNiagaraCompilationGraphBridge::GetOwningNode(const FPin * Pin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395083"></a>

## FNiagaraCompilationGraphBridge::GetMutableOwningNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 142 · prototype

```
FNode * FNiagaraCompilationGraphBridge::GetMutableOwningNode(const FPin * Pin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395084"></a>

## FNiagaraCompilationGraphBridge::GetOwningGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 143 · prototype

```
const FGraph * FNiagaraCompilationGraphBridge::GetOwningGraph(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395085"></a>

## FNiagaraCompilationGraphBridge::CustomHlslReferencesTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 144 · prototype

```
bool FNiagaraCompilationGraphBridge::CustomHlslReferencesTokens(const FCustomHlslNode * CustomNode,TConstArrayView<FStringView> TokenStrings)
```

[Разбор связанной реализации](symbols-0383.md#sym-382643)

<a id="sym-395086"></a>

## FNiagaraCompilationGraphBridge::CustomHlslReferencesTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 145 · prototype

```
void FNiagaraCompilationGraphBridge::CustomHlslReferencesTokens(const FCustomHlslNode * CustomNode,TConstArrayView<FName> TokenStrings,TArrayView<bool> Results)
```

[Разбор связанной реализации](symbols-0383.md#sym-382645)

<a id="sym-395087"></a>

## FNiagaraCompilationGraphBridge::GetCustomHlslUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 146 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationGraphBridge::GetCustomHlslUsage(const FCustomHlslNode * CustomNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382647)

<a id="sym-395088"></a>

## FNiagaraCompilationGraphBridge::GetCustomHlslString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 147 · prototype

```
FString FNiagaraCompilationGraphBridge::GetCustomHlslString(const FCustomHlslNode * CustomNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382648)

<a id="sym-395089"></a>

## FNiagaraCompilationGraphBridge::GetCustomHlslIncludePaths

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 148 · prototype

```
void FNiagaraCompilationGraphBridge::GetCustomHlslIncludePaths(const FCustomHlslNode * CustomNode,TArray<FNiagaraCustomHlslInclude> & Includes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382649)

<a id="sym-395090"></a>

## FNiagaraCompilationGraphBridge::GetConvertConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 149 · prototype

```
const TArray<FConvertConnection> & FNiagaraCompilationGraphBridge::GetConvertConnections(const FConvertNode * ConvertNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-395091"></a>

## FNiagaraCompilationGraphBridge::AsFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 152 · prototype

```
const FFunctionCallNode * FNiagaraCompilationGraphBridge::AsFunctionCallNode(const FNode * Node)
```

Комментарий исходника

```
various cast functions
```

<a id="sym-395092"></a>

## FNiagaraCompilationGraphBridge::AsInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 153 · prototype

```
const FInputNode * FNiagaraCompilationGraphBridge::AsInputNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395093"></a>

## FNiagaraCompilationGraphBridge::AsParamMapGetNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 154 · prototype

```
const FParamMapGetNode * FNiagaraCompilationGraphBridge::AsParamMapGetNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395094"></a>

## FNiagaraCompilationGraphBridge::AsCustomHlslNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 155 · prototype

```
const FCustomHlslNode * FNiagaraCompilationGraphBridge::AsCustomHlslNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395095"></a>

## FNiagaraCompilationGraphBridge::AsParamMapSetNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 156 · prototype

```
const FParamMapSetNode * FNiagaraCompilationGraphBridge::AsParamMapSetNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395096"></a>

## FNiagaraCompilationGraphBridge::GraphHasParametersOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 158 · prototype

```
bool FNiagaraCompilationGraphBridge::GraphHasParametersOfType(const FGraph * Graph,const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0383.md#sym-382656)

<a id="sym-395097"></a>

## FNiagaraCompilationGraphBridge::GraphGetStaticSwitchInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 159 · prototype

```
TArray<FNiagaraVariableBase> FNiagaraCompilationGraphBridge::GraphGetStaticSwitchInputs(const FGraph * Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382658)

<a id="sym-395098"></a>

## FNiagaraCompilationGraphBridge::FindOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 160 · prototype

```
void FNiagaraCompilationGraphBridge::FindOutputNodes(const FGraph * Graph,ENiagaraScriptUsage ScriptUsage,TArray<const FOutputNode * > & OutputNodes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382660)

<a id="sym-395099"></a>

## FNiagaraCompilationGraphBridge::FindOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 161 · prototype

```
void FNiagaraCompilationGraphBridge::FindOutputNodes(const FGraph * Graph,TArray<const FOutputNode * > & OutputNodes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382662)

<a id="sym-395100"></a>

## FNiagaraCompilationGraphBridge::FindOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 162 · prototype

```
const FOutputNode * FNiagaraCompilationGraphBridge::FindOutputNode(const FGraph * Graph,ENiagaraScriptUsage ScriptUsage,const FGuid & UsageId)
```

Реализация для этой записи пока не установлена.

<a id="sym-395101"></a>

## FNiagaraCompilationGraphBridge::BuildTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 163 · prototype

```
void FNiagaraCompilationGraphBridge::BuildTraversal(const FGraph * Graph,const FNode * OutputNode,TArray<const FNode * > & TraversedNodes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382666)

<a id="sym-395102"></a>

## FNiagaraCompilationGraphBridge::GetEmitterGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 164 · prototype

```
const FGraph * FNiagaraCompilationGraphBridge::GetEmitterGraph(const FEmitterNode * EmitterNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-395103"></a>

## FNiagaraCompilationGraphBridge::GetEmitterUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 165 · prototype

```
FString FNiagaraCompilationGraphBridge::GetEmitterUniqueName(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382670)

<a id="sym-395104"></a>

## FNiagaraCompilationGraphBridge::GetEmitterID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 166 · prototype

```
FNiagaraEmitterID FNiagaraCompilationGraphBridge::GetEmitterID(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382669)

<a id="sym-395105"></a>

## FNiagaraCompilationGraphBridge::GetEmitterUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 167 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationGraphBridge::GetEmitterUsage(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382671)

<a id="sym-395106"></a>

## FNiagaraCompilationGraphBridge::GetEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 168 · prototype

```
FString FNiagaraCompilationGraphBridge::GetEmitterName(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382672)

<a id="sym-395107"></a>

## FNiagaraCompilationGraphBridge::GetEmitterPathName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 169 · prototype

```
FString FNiagaraCompilationGraphBridge::GetEmitterPathName(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382673)

<a id="sym-395108"></a>

## FNiagaraCompilationGraphBridge::GetEmitterHandleIdString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 170 · prototype

```
FString FNiagaraCompilationGraphBridge::GetEmitterHandleIdString(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382674)

<a id="sym-395109"></a>

## FNiagaraCompilationGraphBridge::GetFunctionNodeGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 171 · prototype

```
const FGraph * FNiagaraCompilationGraphBridge::GetFunctionNodeGraph(const FFunctionCallNode * FunctionCall)
```

Реализация для этой записи пока не установлена.

<a id="sym-395110"></a>

## FNiagaraCompilationGraphBridge::GetFunctionFullName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 172 · prototype

```
FString FNiagaraCompilationGraphBridge::GetFunctionFullName(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382676)

<a id="sym-395111"></a>

## FNiagaraCompilationGraphBridge::GetFunctionScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 173 · prototype

```
FString FNiagaraCompilationGraphBridge::GetFunctionScriptName(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382677)

<a id="sym-395112"></a>

## FNiagaraCompilationGraphBridge::GetFunctionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 174 · prototype

```
FString FNiagaraCompilationGraphBridge::GetFunctionName(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382678)

<a id="sym-395113"></a>

## FNiagaraCompilationGraphBridge::GetFunctionUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 175 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationGraphBridge::GetFunctionUsage(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382679)

<a id="sym-395114"></a>

## FNiagaraCompilationGraphBridge::GetGraphDefaultMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 176 · prototype

```
TOptional<ENiagaraDefaultMode> FNiagaraCompilationGraphBridge::GetGraphDefaultMode(const FGraph * Graph,const FNiagaraVariable & Variable,FNiagaraScriptVariableBinding & Binding)
```

[Разбор связанной реализации](symbols-0383.md#sym-382680)

<a id="sym-395115"></a>

## FNiagaraCompilationGraphBridge::GetDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 177 · prototype

```
const FInputPin * FNiagaraCompilationGraphBridge::GetDefaultPin(const FParamMapGetNode * GetNode,const FOutputPin * OutputPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395116"></a>

## FNiagaraCompilationGraphBridge::IsStaticPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 178 · prototype

```
bool FNiagaraCompilationGraphBridge::IsStaticPin(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382682)

<a id="sym-395117"></a>

## FNiagaraCompilationGraphBridge::GetInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 180 · prototype

```
TArray<const FInputPin * > FNiagaraCompilationGraphBridge::GetInputPins(const FNode * Node)
```

Комментарий исходника

```
retrieves all input pins (excluding any add pins that may be present)
```

<a id="sym-395118"></a>

## FNiagaraCompilationGraphBridge::GetOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 182 · prototype

```
TArray<const FOutputPin * > FNiagaraCompilationGraphBridge::GetOutputPins(const FNode * Node)
```

Комментарий исходника

```
retrieves all output pins (excluding both orphaned pins and add pins)
```

<a id="sym-395119"></a>

## FNiagaraCompilationGraphBridge::GetPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 184 · prototype

```
TArray<const FPin * > FNiagaraCompilationGraphBridge::GetPins(const FNode * Node)
```

Комментарий исходника

```
gets all pins assoicated with the node
```

<a id="sym-395120"></a>

## FNiagaraCompilationGraphBridge::GetPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 185 · prototype

```
FNiagaraTypeDefinition FNiagaraCompilationGraphBridge::GetPinType(const FPin * Pin,ENiagaraStructConversion Conversion)
```

[Разбор связанной реализации](symbols-0383.md#sym-382687)

<a id="sym-395121"></a>

## FNiagaraCompilationGraphBridge::GetPinFriendlyName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 186 · prototype

```
FText FNiagaraCompilationGraphBridge::GetPinFriendlyName(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382688)

<a id="sym-395122"></a>

## FNiagaraCompilationGraphBridge::GetPinDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 187 · prototype

```
FText FNiagaraCompilationGraphBridge::GetPinDisplayName(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382689)

<a id="sym-395123"></a>

## FNiagaraCompilationGraphBridge::GetPinVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 188 · prototype

```
FNiagaraVariable FNiagaraCompilationGraphBridge::GetPinVariable(const FPin * Pin,bool bNeedsValue,ENiagaraStructConversion Conversion)
```

[Разбор связанной реализации](symbols-0383.md#sym-382690)

<a id="sym-395124"></a>

## FNiagaraCompilationGraphBridge::GetPinAsInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 189 · prototype

```
const FInputPin * FNiagaraCompilationGraphBridge::GetPinAsInput(const FPin * Pin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395125"></a>

## FNiagaraCompilationGraphBridge::GetInputVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 190 · prototype

```
FNiagaraVariable FNiagaraCompilationGraphBridge::GetInputVariable(const FInputNode * InputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382692)

<a id="sym-395126"></a>

## FNiagaraCompilationGraphBridge::GetOutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 191 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraCompilationGraphBridge::GetOutputVariables(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382693)

<a id="sym-395127"></a>

## FNiagaraCompilationGraphBridge::GetGraphOutputNodeVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 192 · prototype

```
TArray<FNiagaraVariable> FNiagaraCompilationGraphBridge::GetGraphOutputNodeVariables(const FGraph * Graph,ENiagaraScriptUsage Usage)
```

[Разбор связанной реализации](symbols-0383.md#sym-382694)

<a id="sym-395128"></a>

## FNiagaraCompilationGraphBridge::GetGraphInputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 193 · prototype

```
TArray<const FInputNode * > FNiagaraCompilationGraphBridge::GetGraphInputNodes(const FGraph * Graph,const FNiagaraFindInputNodeOptions & Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-395129"></a>

## FNiagaraCompilationGraphBridge::GetLinkedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 194 · prototype

```
const FOutputPin * FNiagaraCompilationGraphBridge::GetLinkedOutputPin(const FInputPin * InputPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395130"></a>

## FNiagaraCompilationGraphBridge::CanCreateConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 195 · prototype

```
bool FNiagaraCompilationGraphBridge::CanCreateConnection(const FOutputPin * OutputPin,const FInputPin * InputPin,FText & FailureMessage)
```

[Разбор связанной реализации](symbols-0383.md#sym-382698)

<a id="sym-395131"></a>

## FNiagaraCompilationGraphBridge::GetOutputNodeUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 196 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationGraphBridge::GetOutputNodeUsage(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382699)

<a id="sym-395132"></a>

## FNiagaraCompilationGraphBridge::GetOutputNodeUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 197 · prototype

```
FGuid FNiagaraCompilationGraphBridge::GetOutputNodeUsageId(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382700)

<a id="sym-395133"></a>

## FNiagaraCompilationGraphBridge::GetOutputNodeScriptType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 198 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationGraphBridge::GetOutputNodeScriptType(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382701)

<a id="sym-395134"></a>

## FNiagaraCompilationGraphBridge::GetOutputNodeScriptTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 199 · prototype

```
FGuid FNiagaraCompilationGraphBridge::GetOutputNodeScriptTypeId(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382702)

<a id="sym-395135"></a>

## FNiagaraCompilationGraphBridge::IsGraphEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 200 · prototype

```
bool FNiagaraCompilationGraphBridge::IsGraphEmpty(const FGraph * Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382703)

<a id="sym-395136"></a>

## FNiagaraCompilationGraphBridge::AddCollectionPaths

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 201 · prototype

```
void FNiagaraCompilationGraphBridge::AddCollectionPaths(const FParamMapHistory & History,TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-0383.md#sym-382704)

<a id="sym-395137"></a>

## FNiagaraCompilationGraphBridge::NodeIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 202 · prototype

```
bool FNiagaraCompilationGraphBridge::NodeIsEnabled(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382705)

<a id="sym-395138"></a>

## FNiagaraCompilationGraphBridge::GraphGetDefaultMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 203 · prototype

```
TOptional<ENiagaraDefaultMode> FNiagaraCompilationGraphBridge::GraphGetDefaultMode(const FGraph * Graph,const FNiagaraVariableBase & Variable,FNiagaraScriptVariableBinding & Binding)
```

[Разбор связанной реализации](symbols-0383.md#sym-382706)

<a id="sym-395139"></a>

## FNiagaraCompilationGraphBridge::GetSelectOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 204 · prototype

```
const FOutputPin * FNiagaraCompilationGraphBridge::GetSelectOutputPin(const FSelectNode * SelectNode,const FNiagaraVariableBase & Variable)
```

Реализация для этой записи пока не установлена.

<a id="sym-395140"></a>

## FNiagaraCompilationGraphBridge::GetNodeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 205 · prototype

```
FString FNiagaraCompilationGraphBridge::GetNodeName(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382708)

<a id="sym-395141"></a>

## FNiagaraCompilationGraphBridge::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 206 · prototype

```
FString FNiagaraCompilationGraphBridge::GetNodeTitle(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382709)

<a id="sym-395142"></a>

## FNiagaraCompilationGraphBridge::GetInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 207 · prototype

```
const FInputPin * FNiagaraCompilationGraphBridge::GetInputPin(const FNode * Node,int32 PinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-395143"></a>

## FNiagaraCompilationGraphBridge::GetPinIndexById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 208 · prototype

```
int32 FNiagaraCompilationGraphBridge::GetPinIndexById(TConstArrayView<const FPin * > Pins,const FGuid & PinId)
```

[Разбор связанной реализации](symbols-0383.md#sym-382711)

<a id="sym-395144"></a>

## FNiagaraCompilationGraphBridge::GetCollectionFullName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 209 · prototype

```
FString FNiagaraCompilationGraphBridge::GetCollectionFullName(FParameterCollection Collection)
```

[Разбор связанной реализации](symbols-0383.md#sym-382712)

<a id="sym-395145"></a>

## FNiagaraCompilationGraphBridge::IsCollectionValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 210 · prototype

```
bool FNiagaraCompilationGraphBridge::IsCollectionValid(FParameterCollection Collection)
```

[Разбор связанной реализации](symbols-0383.md#sym-382713)

<a id="sym-395146"></a>

## FNiagaraCompilationGraphBridge::GetCollectionDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 211 · prototype

```
UNiagaraDataInterface * FNiagaraCompilationGraphBridge::GetCollectionDataInterface(FParameterCollection Collection,const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382714)

<a id="sym-395147"></a>

## FNiagaraCompilationGraphBridge::GetCollectionUObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 212 · prototype

```
TObjectPtr<UObject> FNiagaraCompilationGraphBridge::GetCollectionUObject(FParameterCollection Collection,const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382715)

<a id="sym-395148"></a>

## FNiagaraCompilationGraphBridge::IsParameterCollectionParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 213 · prototype

```
FParameterCollection FNiagaraCompilationGraphBridge::IsParameterCollectionParameter(const FParamMapHistory & ParamMapHistory,const FNiagaraVariable & InVar,bool & bMissingParameter)
```

[Разбор связанной реализации](symbols-0383.md#sym-382716)

<a id="sym-395149"></a>

## FNiagaraCompilationGraphBridge::AsOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 215 · prototype

```
const FOutputNode * FNiagaraCompilationGraphBridge::AsOutputNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395150"></a>

## FNiagaraCompilationGraphBridge::IsParameterMapGet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 216 · prototype

```
bool FNiagaraCompilationGraphBridge::IsParameterMapGet(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382718)

<a id="sym-395151"></a>

## FNiagaraCompilationGraphBridge::GetOutputNodeStackContextOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 217 · prototype

```
TOptional<FName> FNiagaraCompilationGraphBridge::GetOutputNodeStackContextOverride(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382719)

<a id="sym-395152"></a>

## FNiagaraCompilationGraphBridge::GetNodeClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 218 · prototype

```
FString FNiagaraCompilationGraphBridge::GetNodeClassName(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382720)

<a id="sym-395153"></a>

## FNiagaraCompilationGraphBridge::IsParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 219 · prototype

```
bool FNiagaraCompilationGraphBridge::IsParameterMapPin(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382721)

<a id="sym-395154"></a>

## FNiagaraCompilationGraphBridge::GetGraphReferencesStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 220 · prototype

```
bool FNiagaraCompilationGraphBridge::GetGraphReferencesStaticVariables(const FGraph * Graph,FNiagaraStaticVariableSearchContext & StaticVariableContext)
```

[Разбор связанной реализации](symbols-0383.md#sym-382722)

<a id="sym-395155"></a>

## FNiagaraCompilationGraphBridge::GetNodeAsEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 221 · prototype

```
const FEmitterNode * FNiagaraCompilationGraphBridge::GetNodeAsEmitter(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395156"></a>

## FNiagaraCompilationGraphBridge::GetCustomNodeUsesImpureFunctions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 223 · prototype

```
bool FNiagaraCompilationGraphBridge::GetCustomNodeUsesImpureFunctions(const FCustomHlslNode * CustomNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-395157"></a>

## FNiagaraCompilationDigestBridge::FParameterCollectionStore::Append

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 258 · prototype

```
void FNiagaraCompilationDigestBridge::FParameterCollectionStore::Append(const FParameterCollectionStore & Other)
```

[Разбор связанной реализации](symbols-0383.md#sym-382622)

<a id="sym-395158"></a>

## FNiagaraCompilationDigestBridge::FBuilderExtraData::FBuilderExtraData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 267 · prototype

```
FNiagaraCompilationDigestBridge::FBuilderExtraData::FBuilderExtraData()
```

[Разбор связанной реализации](symbols-0383.md#sym-382621)

<a id="sym-395159"></a>

## FNiagaraCompilationDigestBridge::GetGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 272 · prototype

```
const FGraph * FNiagaraCompilationDigestBridge::GetGraph(const FCompilationCopy * CompilationCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-395160"></a>

## FNiagaraCompilationDigestBridge::GetOwningNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 273 · prototype

```
const FNode * FNiagaraCompilationDigestBridge::GetOwningNode(const FPin * Pin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395161"></a>

## FNiagaraCompilationDigestBridge::GetMutableOwningNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 274 · prototype

```
FNode * FNiagaraCompilationDigestBridge::GetMutableOwningNode(const FPin * Pin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395162"></a>

## FNiagaraCompilationDigestBridge::GetOwningGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 275 · prototype

```
const FGraph * FNiagaraCompilationDigestBridge::GetOwningGraph(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395163"></a>

## FNiagaraCompilationDigestBridge::CustomHlslReferencesTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 276 · prototype

```
bool FNiagaraCompilationDigestBridge::CustomHlslReferencesTokens(const FCustomHlslNode * CustomNode,TConstArrayView<FStringView> TokenStrings)
```

[Разбор связанной реализации](symbols-0383.md#sym-382554)

<a id="sym-395164"></a>

## FNiagaraCompilationDigestBridge::CustomHlslReferencesTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 277 · prototype

```
void FNiagaraCompilationDigestBridge::CustomHlslReferencesTokens(const FCustomHlslNode * CustomNode,TConstArrayView<FName> TokenStrings,TArrayView<bool> Results)
```

[Разбор связанной реализации](symbols-0383.md#sym-382556)

<a id="sym-395165"></a>

## FNiagaraCompilationDigestBridge::GetCustomHlslUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 278 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationDigestBridge::GetCustomHlslUsage(const FCustomHlslNode * CustomNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382557)

<a id="sym-395166"></a>

## FNiagaraCompilationDigestBridge::GetCustomHlslString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 279 · prototype

```
FString FNiagaraCompilationDigestBridge::GetCustomHlslString(const FCustomHlslNode * CustomNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382558)

<a id="sym-395167"></a>

## FNiagaraCompilationDigestBridge::GetCustomHlslIncludePaths

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 280 · prototype

```
void FNiagaraCompilationDigestBridge::GetCustomHlslIncludePaths(const FCustomHlslNode * CustomNode,TArray<FNiagaraCustomHlslInclude> & Includes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382559)

<a id="sym-395168"></a>

## FNiagaraCompilationDigestBridge::GetConvertConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 281 · prototype

```
const TArray<FConvertConnection> & FNiagaraCompilationDigestBridge::GetConvertConnections(const FConvertNode * ConvertNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-395169"></a>

## FNiagaraCompilationDigestBridge::AsFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 284 · prototype

```
const FFunctionCallNode * FNiagaraCompilationDigestBridge::AsFunctionCallNode(const FNode * Node)
```

Комментарий исходника

```
various cast functions
```

<a id="sym-395170"></a>

## FNiagaraCompilationDigestBridge::AsInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 285 · prototype

```
const FInputNode * FNiagaraCompilationDigestBridge::AsInputNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395171"></a>

## FNiagaraCompilationDigestBridge::AsParamMapGetNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 286 · prototype

```
const FParamMapGetNode * FNiagaraCompilationDigestBridge::AsParamMapGetNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395172"></a>

## FNiagaraCompilationDigestBridge::AsCustomHlslNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 287 · prototype

```
const FCustomHlslNode * FNiagaraCompilationDigestBridge::AsCustomHlslNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395173"></a>

## FNiagaraCompilationDigestBridge::AsParamMapSetNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 288 · prototype

```
const FParamMapSetNode * FNiagaraCompilationDigestBridge::AsParamMapSetNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395174"></a>

## FNiagaraCompilationDigestBridge::GraphHasParametersOfType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 290 · prototype

```
bool FNiagaraCompilationDigestBridge::GraphHasParametersOfType(const FGraph * Graph,const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0383.md#sym-382566)

<a id="sym-395175"></a>

## FNiagaraCompilationDigestBridge::GraphGetStaticSwitchInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 291 · prototype

```
TArray<FNiagaraVariableBase> FNiagaraCompilationDigestBridge::GraphGetStaticSwitchInputs(const FGraph * Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382567)

<a id="sym-395176"></a>

## FNiagaraCompilationDigestBridge::FindOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 292 · prototype

```
void FNiagaraCompilationDigestBridge::FindOutputNodes(const FGraph * Graph,ENiagaraScriptUsage ScriptUsage,TArray<const FOutputNode * > & OutputNodes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382568)

<a id="sym-395177"></a>

## FNiagaraCompilationDigestBridge::FindOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 293 · prototype

```
void FNiagaraCompilationDigestBridge::FindOutputNodes(const FGraph * Graph,TArray<const FOutputNode * > & OutputNodes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382570)

<a id="sym-395178"></a>

## FNiagaraCompilationDigestBridge::FindOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 294 · prototype

```
const FOutputNode * FNiagaraCompilationDigestBridge::FindOutputNode(const FGraph * Graph,ENiagaraScriptUsage ScriptUsage,const FGuid & UsageId)
```

Реализация для этой записи пока не установлена.

<a id="sym-395179"></a>

## FNiagaraCompilationDigestBridge::BuildTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 295 · prototype

```
void FNiagaraCompilationDigestBridge::BuildTraversal(const FGraph * Graph,const FNode * OutputNode,TArray<const FNode * > & TraversedNodes)
```

[Разбор связанной реализации](symbols-0383.md#sym-382571)

<a id="sym-395180"></a>

## FNiagaraCompilationDigestBridge::GetEmitterGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 296 · prototype

```
const FGraph * FNiagaraCompilationDigestBridge::GetEmitterGraph(const FEmitterNode * EmitterNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-395181"></a>

## FNiagaraCompilationDigestBridge::GetEmitterID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 297 · prototype

```
FNiagaraEmitterID FNiagaraCompilationDigestBridge::GetEmitterID(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382573)

<a id="sym-395182"></a>

## FNiagaraCompilationDigestBridge::GetEmitterUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 298 · prototype

```
FString FNiagaraCompilationDigestBridge::GetEmitterUniqueName(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382574)

<a id="sym-395183"></a>

## FNiagaraCompilationDigestBridge::GetEmitterUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 299 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationDigestBridge::GetEmitterUsage(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382575)

<a id="sym-395184"></a>

## FNiagaraCompilationDigestBridge::GetEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 300 · prototype

```
FString FNiagaraCompilationDigestBridge::GetEmitterName(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382577)

<a id="sym-395185"></a>

## FNiagaraCompilationDigestBridge::GetEmitterPathName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 301 · prototype

```
FString FNiagaraCompilationDigestBridge::GetEmitterPathName(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382578)

<a id="sym-395186"></a>

## FNiagaraCompilationDigestBridge::GetEmitterHandleIdString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 302 · prototype

```
FString FNiagaraCompilationDigestBridge::GetEmitterHandleIdString(const FEmitterNode * EmitterNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382576)

<a id="sym-395187"></a>

## FNiagaraCompilationDigestBridge::GetFunctionNodeGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 303 · prototype

```
const FGraph * FNiagaraCompilationDigestBridge::GetFunctionNodeGraph(const FFunctionCallNode * FunctionCall)
```

Реализация для этой записи пока не установлена.

<a id="sym-395188"></a>

## FNiagaraCompilationDigestBridge::GetFunctionFullName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 304 · prototype

```
FString FNiagaraCompilationDigestBridge::GetFunctionFullName(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382580)

<a id="sym-395189"></a>

## FNiagaraCompilationDigestBridge::GetFunctionScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 305 · prototype

```
FString FNiagaraCompilationDigestBridge::GetFunctionScriptName(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382582)

<a id="sym-395190"></a>

## FNiagaraCompilationDigestBridge::GetFunctionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 306 · prototype

```
FString FNiagaraCompilationDigestBridge::GetFunctionName(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382581)

<a id="sym-395191"></a>

## FNiagaraCompilationDigestBridge::GetFunctionUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 307 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationDigestBridge::GetFunctionUsage(const FFunctionCallNode * FunctionCall)
```

[Разбор связанной реализации](symbols-0383.md#sym-382583)

<a id="sym-395192"></a>

## FNiagaraCompilationDigestBridge::GetGraphDefaultMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 308 · prototype

```
TOptional<ENiagaraDefaultMode> FNiagaraCompilationDigestBridge::GetGraphDefaultMode(const FGraph * Graph,const FNiagaraVariable & Variable,FNiagaraScriptVariableBinding & Binding)
```

[Разбор связанной реализации](symbols-0383.md#sym-382585)

<a id="sym-395193"></a>

## FNiagaraCompilationDigestBridge::GetDefaultPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 309 · prototype

```
const FInputPin * FNiagaraCompilationDigestBridge::GetDefaultPin(const FParamMapGetNode * GetNode,const FOutputPin * OutputPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395194"></a>

## FNiagaraCompilationDigestBridge::IsStaticPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 310 · prototype

```
bool FNiagaraCompilationDigestBridge::IsStaticPin(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382623)

<a id="sym-395195"></a>

## FNiagaraCompilationDigestBridge::GetInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 312 · prototype

```
TArray<const FInputPin * > FNiagaraCompilationDigestBridge::GetInputPins(const FNode * Node)
```

Комментарий исходника

```
retrieves all input pins (excluding any add pins that may be present)
```

<a id="sym-395196"></a>

## FNiagaraCompilationDigestBridge::GetOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 314 · prototype

```
TArray<const FOutputPin * > FNiagaraCompilationDigestBridge::GetOutputPins(const FNode * Node)
```

Комментарий исходника

```
retrieves all output pins (excluding both orphaned pins and add pins)
```

<a id="sym-395197"></a>

## FNiagaraCompilationDigestBridge::GetPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 316 · prototype

```
TArray<const FPin * > FNiagaraCompilationDigestBridge::GetPins(const FNode * Node)
```

Комментарий исходника

```
gets all pins assoicated with the node
```

<a id="sym-395198"></a>

## FNiagaraCompilationDigestBridge::GetPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 317 · prototype

```
FNiagaraTypeDefinition FNiagaraCompilationDigestBridge::GetPinType(const FPin * Pin,ENiagaraStructConversion Conversion)
```

[Разбор связанной реализации](symbols-0383.md#sym-382593)

<a id="sym-395199"></a>

## FNiagaraCompilationDigestBridge::GetPinFriendlyName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 318 · prototype

```
FText FNiagaraCompilationDigestBridge::GetPinFriendlyName(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382594)

<a id="sym-395200"></a>

## FNiagaraCompilationDigestBridge::GetPinDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 319 · prototype

```
FText FNiagaraCompilationDigestBridge::GetPinDisplayName(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382595)

<a id="sym-395201"></a>

## FNiagaraCompilationDigestBridge::GetPinVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 320 · prototype

```
FNiagaraVariable FNiagaraCompilationDigestBridge::GetPinVariable(const FPin * Pin,bool bNeedsValue,ENiagaraStructConversion Conversion)
```

[Разбор связанной реализации](symbols-0383.md#sym-382596)

<a id="sym-395202"></a>

## FNiagaraCompilationDigestBridge::GetPinAsInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 321 · prototype

```
const FInputPin * FNiagaraCompilationDigestBridge::GetPinAsInput(const FPin * Pin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395203"></a>

## FNiagaraCompilationDigestBridge::GetInputVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 322 · prototype

```
FNiagaraVariable FNiagaraCompilationDigestBridge::GetInputVariable(const FInputNode * InputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382597)

<a id="sym-395204"></a>

## FNiagaraCompilationDigestBridge::GetOutputVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 323 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraCompilationDigestBridge::GetOutputVariables(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382598)

<a id="sym-395205"></a>

## FNiagaraCompilationDigestBridge::GetGraphOutputNodeVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 324 · prototype

```
TArray<FNiagaraVariable> FNiagaraCompilationDigestBridge::GetGraphOutputNodeVariables(const FGraph * Graph,ENiagaraScriptUsage Usage)
```

[Разбор связанной реализации](symbols-0383.md#sym-382599)

<a id="sym-395206"></a>

## FNiagaraCompilationDigestBridge::GetGraphInputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 325 · prototype

```
TArray<const FInputNode * > FNiagaraCompilationDigestBridge::GetGraphInputNodes(const FGraph * Graph,const FNiagaraFindInputNodeOptions & Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-395207"></a>

## FNiagaraCompilationDigestBridge::GetLinkedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 326 · prototype

```
const FOutputPin * FNiagaraCompilationDigestBridge::GetLinkedOutputPin(const FInputPin * InputPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-395208"></a>

## FNiagaraCompilationDigestBridge::CanCreateConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 327 · prototype

```
bool FNiagaraCompilationDigestBridge::CanCreateConnection(const FOutputPin * OutputPin,const FInputPin * InputPin,FText & FailureMessage)
```

[Разбор связанной реализации](symbols-0383.md#sym-382603)

<a id="sym-395209"></a>

## FNiagaraCompilationDigestBridge::GetOutputNodeUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 328 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationDigestBridge::GetOutputNodeUsage(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382626)

<a id="sym-395210"></a>

## FNiagaraCompilationDigestBridge::GetOutputNodeUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 329 · prototype

```
FGuid FNiagaraCompilationDigestBridge::GetOutputNodeUsageId(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382602)

<a id="sym-395211"></a>

## FNiagaraCompilationDigestBridge::GetOutputNodeScriptType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 330 · prototype

```
ENiagaraScriptUsage FNiagaraCompilationDigestBridge::GetOutputNodeScriptType(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382604)

<a id="sym-395212"></a>

## FNiagaraCompilationDigestBridge::GetOutputNodeScriptTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 331 · prototype

```
FGuid FNiagaraCompilationDigestBridge::GetOutputNodeScriptTypeId(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382605)

<a id="sym-395213"></a>

## FNiagaraCompilationDigestBridge::IsGraphEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 332 · prototype

```
bool FNiagaraCompilationDigestBridge::IsGraphEmpty(const FGraph * Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382606)

<a id="sym-395214"></a>

## FNiagaraCompilationDigestBridge::AddCollectionPaths

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 333 · prototype

```
void FNiagaraCompilationDigestBridge::AddCollectionPaths(const FParamMapHistory & History,TArray<FString> & Paths)
```

[Разбор связанной реализации](symbols-0383.md#sym-382607)

<a id="sym-395215"></a>

## FNiagaraCompilationDigestBridge::NodeIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 334 · prototype

```
bool FNiagaraCompilationDigestBridge::NodeIsEnabled(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382608)

<a id="sym-395216"></a>

## FNiagaraCompilationDigestBridge::GraphGetDefaultMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 335 · prototype

```
TOptional<ENiagaraDefaultMode> FNiagaraCompilationDigestBridge::GraphGetDefaultMode(const FGraph * Graph,const FNiagaraVariableBase & Variable,FNiagaraScriptVariableBinding & Binding)
```

[Разбор связанной реализации](symbols-0383.md#sym-382609)

<a id="sym-395217"></a>

## FNiagaraCompilationDigestBridge::GetSelectOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 336 · prototype

```
const FOutputPin * FNiagaraCompilationDigestBridge::GetSelectOutputPin(const FSelectNode * SelectNode,const FNiagaraVariableBase & Variable)
```

Реализация для этой записи пока не установлена.

<a id="sym-395218"></a>

## FNiagaraCompilationDigestBridge::GetNodeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 337 · prototype

```
FString FNiagaraCompilationDigestBridge::GetNodeName(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382611)

<a id="sym-395219"></a>

## FNiagaraCompilationDigestBridge::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 338 · prototype

```
FString FNiagaraCompilationDigestBridge::GetNodeTitle(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382612)

<a id="sym-395220"></a>

## FNiagaraCompilationDigestBridge::GetInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 339 · prototype

```
const FInputPin * FNiagaraCompilationDigestBridge::GetInputPin(const FNode * Node,int32 PinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-395221"></a>

## FNiagaraCompilationDigestBridge::GetPinIndexById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 340 · prototype

```
int32 FNiagaraCompilationDigestBridge::GetPinIndexById(TConstArrayView<const FInputPin * > Pins,const FGuid & PinId)
```

[Разбор связанной реализации](symbols-0383.md#sym-382614)

<a id="sym-395222"></a>

## FNiagaraCompilationDigestBridge::GetPinIndexById

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 341 · prototype

```
int32 FNiagaraCompilationDigestBridge::GetPinIndexById(TConstArrayView<const FOutputPin * > Pins,const FGuid & PinId)
```

[Разбор связанной реализации](symbols-0383.md#sym-382615)

<a id="sym-395223"></a>

## FNiagaraCompilationDigestBridge::GetCollectionFullName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 342 · prototype

```
FString FNiagaraCompilationDigestBridge::GetCollectionFullName(FParameterCollection Collection)
```

[Разбор связанной реализации](symbols-0383.md#sym-382616)

<a id="sym-395224"></a>

## FNiagaraCompilationDigestBridge::IsCollectionValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 343 · prototype

```
bool FNiagaraCompilationDigestBridge::IsCollectionValid(FParameterCollection Collection)
```

[Разбор связанной реализации](symbols-0383.md#sym-382617)

<a id="sym-395225"></a>

## FNiagaraCompilationDigestBridge::GetCollectionDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 344 · prototype

```
UNiagaraDataInterface * FNiagaraCompilationDigestBridge::GetCollectionDataInterface(FParameterCollection Collection,const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382618)

<a id="sym-395226"></a>

## FNiagaraCompilationDigestBridge::GetCollectionUObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 345 · prototype

```
UObject * FNiagaraCompilationDigestBridge::GetCollectionUObject(FParameterCollection Collection,const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382619)

<a id="sym-395227"></a>

## FNiagaraCompilationDigestBridge::IsParameterCollectionParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 346 · prototype

```
FParameterCollection FNiagaraCompilationDigestBridge::IsParameterCollectionParameter(const FParamMapHistory & ParamMapHistory,const FNiagaraVariable & InVar,bool & bMissingParameter)
```

[Разбор связанной реализации](symbols-0383.md#sym-382620)

<a id="sym-395228"></a>

## FNiagaraCompilationDigestBridge::AsOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 348 · prototype

```
const FOutputNode * FNiagaraCompilationDigestBridge::AsOutputNode(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395229"></a>

## FNiagaraCompilationDigestBridge::IsParameterMapGet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 349 · prototype

```
bool FNiagaraCompilationDigestBridge::IsParameterMapGet(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382625)

<a id="sym-395230"></a>

## FNiagaraCompilationDigestBridge::GetOutputNodeStackContextOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 350 · prototype

```
TOptional<FName> FNiagaraCompilationDigestBridge::GetOutputNodeStackContextOverride(const FOutputNode * OutputNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382627)

<a id="sym-395231"></a>

## FNiagaraCompilationDigestBridge::GetNodeClassName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 351 · prototype

```
FString FNiagaraCompilationDigestBridge::GetNodeClassName(const FNode * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382628)

<a id="sym-395232"></a>

## FNiagaraCompilationDigestBridge::IsParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 352 · prototype

```
bool FNiagaraCompilationDigestBridge::IsParameterMapPin(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382629)

<a id="sym-395233"></a>

## FNiagaraCompilationDigestBridge::GetGraphReferencesStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 353 · prototype

```
bool FNiagaraCompilationDigestBridge::GetGraphReferencesStaticVariables(const FGraph * Graph,FNiagaraStaticVariableSearchContext & StaticVariableContext)
```

[Разбор связанной реализации](symbols-0383.md#sym-382630)

<a id="sym-395234"></a>

## FNiagaraCompilationDigestBridge::GetNodeAsEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 354 · prototype

```
const FEmitterNode * FNiagaraCompilationDigestBridge::GetNodeAsEmitter(const FNode * Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-395235"></a>

## FNiagaraCompilationDigestBridge::GetCustomNodeUsesImpureFunctions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraCompilationBridge.h, строка 356 · prototype

```
bool FNiagaraCompilationDigestBridge::GetCustomNodeUsesImpureFunctions(const FCustomHlslNode * CustomNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-395236"></a>

## UNiagaraDataChannelAssetFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraDataChannelAssetFactoryNew.h, строка 16 · prototype

```
UObject * UNiagaraDataChannelAssetFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0384.md#sym-383032)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-395237"></a>

## UNiagaraDataChannelAssetFactoryNew::CanCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraDataChannelAssetFactoryNew.h, строка 18 · prototype

```
bool UNiagaraDataChannelAssetFactoryNew::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383033)

<a id="sym-395238"></a>

## FNiagaraEditorCommands::FNiagaraEditorCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommands.h, строка 15 · function

```
FNiagaraEditorCommands::FNiagaraEditorCommands()
```

AST · строки 15–23

```
16 Инициализирует — : TCommands<FNiagaraEditorCommands> ( TEXT("NiagaraEditor"), NSLOCTEXT("Contexts", "NiagaraEditor", "Niagara Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
23 Пустое тело функции.
```

<a id="sym-395239"></a>

## FNiagaraEditorCommands::RegisterCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommands.h, строка 25 · prototype

```
void FNiagaraEditorCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-395240"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNiagaraEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-395241"></a>

## FNiagaraOpInfo::FNiagaraOpInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 24 · function

```
FNiagaraOpInfo::FNiagaraOpInfo()
```

AST · строки 24–32

```
25 Инициализирует — : Keywords(FText()) , NumericOuputTypeSelectionMode(ENiagaraNumericOutputTypeSelectionMode::Largest) , bSupportsAddedInputs(false) , bNumericsCanBeIntegers(true) , bNumericsCanBeFloats(true) , bShowPinNamesInCompactMode(false) , bSupportsStaticResolution(false)
32 Пустое тело функции.
```

<a id="sym-395242"></a>

## FNiagaraOpInfo::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 75 · prototype

```
void FNiagaraOpInfo::Init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1532](symbols-0384.md#sym-383255)

<a id="sym-395243"></a>

## FNiagaraOpInfo::GetOpInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 76 · prototype

```
const FNiagaraOpInfo * FNiagaraOpInfo::GetOpInfo(FName OpName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383149)

<a id="sym-395244"></a>

## FNiagaraOpInfo::GetOpInfoArray

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 77 · prototype

```
const TArray<FNiagaraOpInfo> & FNiagaraOpInfo::GetOpInfoArray()
```

[Разбор связанной реализации](symbols-0384.md#sym-383150)

<a id="sym-395245"></a>

## FNiagaraOpInfo::BuildName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 79 · prototype

```
void FNiagaraOpInfo::BuildName(FString InName,FString InCategory)
```

[Разбор связанной реализации](symbols-0384.md#sym-383151)

<a id="sym-395246"></a>

## FNiagaraOpInfo::CreateHlslForAddedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 81 · prototype

```
bool FNiagaraOpInfo::CreateHlslForAddedInputs(int32 InputCount,FString & HlslResult) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383153)

<a id="sym-395247"></a>

## FNiagaraOpInfo::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 83 · prototype

```
FNiagaraOpInfo::DECLARE_DELEGATE_RetVal_OneParam(int32,FStaticVariableResolve,const TArray<int32> &)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FStaticVariableResolve,const TArray<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395248"></a>

## FNiagaraOpInfo::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 84 · prototype

```
FNiagaraOpInfo::DECLARE_DELEGATE_RetVal_TwoParams(bool,FInputTypeValidation,const TArray<FNiagaraTypeDefinition> &,FText &)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInputTypeValidation,const TArray<FNiagaraTypeDefinition> &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-395249"></a>

## FNiagaraOpInfo::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 85 · prototype

```
FNiagaraOpInfo::DECLARE_DELEGATE_RetVal_OneParam(FNiagaraTypeDefinition,FCustomNumericResolve,TConstArrayView<FNiagaraTypeDefinition>)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FNiagaraTypeDefinition,FCustomNumericResolve,TConstArrayView<FNiagaraTypeDefinition>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395250"></a>

## INiagaraScriptGraphFocusInfo::INiagaraScriptGraphFocusInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 106 · function

```
INiagaraScriptGraphFocusInfo::INiagaraScriptGraphFocusInfo(const ENiagaraScriptGraphFocusInfoType InFocusType)
```

AST · строки 106–109

```
107 Инициализирует — : FocusType(InFocusType)
108 Пустое тело функции.
```

<a id="sym-395251"></a>

## INiagaraScriptGraphFocusInfo::GetFocusType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 111 · function

```
const ENiagaraScriptGraphFocusInfoType & INiagaraScriptGraphFocusInfo::GetFocusType() const
```

Границы Ctags · строки 111–111

```
111 Возвращает FocusType
```

<a id="sym-395252"></a>

## INiagaraScriptGraphFocusInfo::~INiagaraScriptGraphFocusInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 113 · prototype

```
INiagaraScriptGraphFocusInfo::~INiagaraScriptGraphFocusInfo()
```

[Разбор связанной реализации](symbols-0384.md#sym-383195)

<a id="sym-395253"></a>

## FNiagaraScriptGraphNodeToFocusInfo::FNiagaraScriptGraphNodeToFocusInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 122 · function

```
FNiagaraScriptGraphNodeToFocusInfo::FNiagaraScriptGraphNodeToFocusInfo(const FGuid & InNodeGuidToFocus)
```

AST · строки 122–126

```
123 Инициализирует — : INiagaraScriptGraphFocusInfo(ENiagaraScriptGraphFocusInfoType::Node) , NodeGuidToFocus(InNodeGuidToFocus)
125 Пустое тело функции.
```

<a id="sym-395254"></a>

## FNiagaraScriptGraphNodeToFocusInfo::GetNodeGuidToFocus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 128 · function

```
const FGuid & FNiagaraScriptGraphNodeToFocusInfo::GetNodeGuidToFocus() const
```

Границы Ctags · строки 128–128

```
128 Возвращает NodeGuidToFocus
```

<a id="sym-395255"></a>

## FNiagaraScriptGraphPinToFocusInfo::FNiagaraScriptGraphPinToFocusInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 137 · function

```
FNiagaraScriptGraphPinToFocusInfo::FNiagaraScriptGraphPinToFocusInfo(const FGuid & InPinGuidToFocus)
```

AST · строки 137–141

```
138 Инициализирует — : INiagaraScriptGraphFocusInfo(ENiagaraScriptGraphFocusInfoType::Pin) , PinGuidToFocus(InPinGuidToFocus)
140 Пустое тело функции.
```

<a id="sym-395256"></a>

## FNiagaraScriptGraphPinToFocusInfo::GetPinGuidToFocus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 143 · function

```
const FGuid & FNiagaraScriptGraphPinToFocusInfo::GetPinGuidToFocus() const
```

Границы Ctags · строки 143–143

```
143 Возвращает PinGuidToFocus
```

<a id="sym-395257"></a>

## FNiagaraScriptIDAndGraphFocusInfo::FNiagaraScriptIDAndGraphFocusInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 152 · function

```
FNiagaraScriptIDAndGraphFocusInfo::FNiagaraScriptIDAndGraphFocusInfo(const uint32 & InScriptUniqueAssetID,const TSharedPtr<INiagaraScriptGraphFocusInfo> & InScriptGraphFocusInfo)
```

AST · строки 152–156

```
153 Инициализирует — : ScriptUniqueAssetID(InScriptUniqueAssetID) , ScriptGraphFocusInfo(InScriptGraphFocusInfo)
155 Пустое тело функции.
```

<a id="sym-395258"></a>

## FNiagaraScriptIDAndGraphFocusInfo::GetScriptUniqueAssetID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 158 · function

```
const uint32 & FNiagaraScriptIDAndGraphFocusInfo::GetScriptUniqueAssetID() const
```

Границы Ctags · строки 158–158

```
158 Возвращает ScriptUniqueAssetID
```

<a id="sym-395259"></a>

## FNiagaraScriptIDAndGraphFocusInfo::GetScriptGraphFocusInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 160 · function

```
const TSharedPtr<INiagaraScriptGraphFocusInfo> & FNiagaraScriptIDAndGraphFocusInfo::GetScriptGraphFocusInfo() const
```

Границы Ctags · строки 160–160

```
160 Возвращает ScriptGraphFocusInfo
```

<a id="sym-395260"></a>

## FFunctionInputSummaryViewKey::FFunctionInputSummaryViewKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 216 · function

```
FFunctionInputSummaryViewKey::FFunctionInputSummaryViewKey()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-395261"></a>

## FFunctionInputSummaryViewKey::FFunctionInputSummaryViewKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 218 · function

```
FFunctionInputSummaryViewKey::FFunctionInputSummaryViewKey(const FGuid & InFunctionGuid,const FGuid & InInputGuid)
```

AST · строки 218–223

```
219 Инициализирует — : FunctionGuid(InFunctionGuid), InputGuid(InInputGuid)
221 Вызывает check(InFunctionGuid.IsValid())
222 Вызывает check(InInputGuid.IsValid())
```

<a id="sym-395262"></a>

## FFunctionInputSummaryViewKey::FFunctionInputSummaryViewKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 225 · function

```
FFunctionInputSummaryViewKey::FFunctionInputSummaryViewKey(const FGuid & InFunctionGuid,const FName & InInputName)
```

AST · строки 225–230

```
226 Инициализирует — : FunctionGuid(InFunctionGuid), InputName(InInputName)
228 Вызывает check(InFunctionGuid.IsValid())
229 Вызывает check(!InputName.IsNone())
```

<a id="sym-395263"></a>

## FFunctionInputSummaryViewKey::GetFunctionGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 232 · function

```
FGuid FFunctionInputSummaryViewKey::GetFunctionGuid() const
```

AST · строки 232–232

```
232 Возвращает FunctionGuid
```

<a id="sym-395264"></a>

## FFunctionInputSummaryViewKey::GetInputGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 233 · function

```
FGuid FFunctionInputSummaryViewKey::GetInputGuid() const
```

AST · строки 233–233

```
233 Возвращает InputGuid
```

<a id="sym-395265"></a>

## FFunctionInputSummaryViewKey::GetInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 234 · function

```
FName FFunctionInputSummaryViewKey::GetInputName() const
```

AST · строки 234–234

```
234 Возвращает InputName
```

<a id="sym-395266"></a>

## FFunctionInputSummaryViewKey::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 236 · function

```
bool FFunctionInputSummaryViewKey::operator ==(const FFunctionInputSummaryViewKey & Other) const
```

AST · строки 236–239

```
238 Возвращает FunctionGuid == Other.FunctionGuid && InputGuid == Other.InputGuid && InputName == Other.InputName
```

<a id="sym-395267"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 241 · function

```
uint32 GetTypeHash(const FFunctionInputSummaryViewKey & Key)
```

AST · строки 241–246

```
243 Возвращает HashCombine( GetTypeHash(Key.FunctionGuid), Key.InputGuid.IsValid()? GetTypeHash(Key.InputGuid) : GetTypeHash(Key.InputName))
```

<a id="sym-395268"></a>

## FFunctionInputSummaryViewMetadata::FFunctionInputSummaryViewMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 264 · function

```
FFunctionInputSummaryViewMetadata::FFunctionInputSummaryViewMetadata()
```

AST · строки 264–268

```
265 Инициализирует — : bVisible(false) , SortIndex(INDEX_NONE)
267 Пустое тело функции.
```

<a id="sym-395269"></a>

## FFunctionInputSummaryViewMetadata::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorCommon.h, строка 270 · function

```
bool FFunctionInputSummaryViewMetadata::operator ==(const FFunctionInputSummaryViewMetadata & Other) const
```

AST · строки 270–277

```
272 Возвращает bVisible == Other.bVisible && DisplayName == Other.DisplayName && Category == Other.Category && SortIndex == Other.SortIndex
```

<a id="sym-395270"></a>

## UNiagaraEditorParametersAdapter::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorData.h, строка 24 · prototype

```
void UNiagaraEditorParametersAdapter::PostLoad()
```

[Разбор связанной реализации](symbols-0384.md#sym-383196)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-395271"></a>

## UNiagaraEditorParametersAdapter::SynchronizeParametersWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorData.h, строка 37 · prototype

```
TArray<TTuple<FName,FName>> UNiagaraEditorParametersAdapter::SynchronizeParametersWithParameterDefinitions(const TArray<UNiagaraParameterDefinitionsBase * > TargetDefinitions,const TArray<UNiagaraParameterDefinitionsBase * > AllDefinitions,const TSet<FGuid> & AllDefinitionsParameterIds,INiagaraParameterDefinitionsSubscriber * Subscriber,FSynchronizeWithParameterDefinitionsArgs Args)
```

[Разбор связанной реализации](symbols-0384.md#sym-383197)

Комментарий исходника

```
Synchronize all source script variables that have been changed or removed from the parameter definitions to all eligible destination script variables owned by the editor data.

 @param TargetDefinitions			The set of parameter definitions that will be synchronized with the editor only parameters.
@param AllDefinitions				All parameter definitions in the project. Used to add new subscriptions to definitions if specified in Args.
 @param AllDefinitionsParameterIds	All unique Ids of all parameter definitions.
@param Subscriber					The INiagaraParameterDefinitionsSubscriber that owns the editor data. Used to add new subscriptions to definitions if specified in Args.
@param Args							Additional arguments that specify how to perform the synchronization.
@return								Returns an array of name pairs representing old names of script vars that were synced and the new names they inherited, respectively.
```

<a id="sym-395272"></a>

## UNiagaraEditorParametersAdapter::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorData.h, строка 47 · function

```
TArray<TObjectPtr<UNiagaraScriptVariable>> & UNiagaraEditorParametersAdapter::GetParameters()
```

Границы Ctags · строки 47–47

```
47 Возвращает EditorOnlyScriptVars
```

<a id="sym-395273"></a>

## UNiagaraEditorParametersAdapter::SynchronizeEditorOnlyScriptVar

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorData.h, строка 50 · prototype

```
TOptional<TTuple<FName,FName>> UNiagaraEditorParametersAdapter::SynchronizeEditorOnlyScriptVar(const UNiagaraScriptVariable * SourceScriptVar,UNiagaraScriptVariable * DestScriptVar=nullptr)
```

[Разбор связанной реализации](symbols-0384.md#sym-383203)

Комментарий исходника

```
Synchronize a specific dest UNiagaraScriptVariable directly owned by the editor data with a specific source UNiagaraScriptVariable.
```

<a id="sym-395274"></a>

## UNiagaraEditorParametersAdapter::SynchronizeParameterDefinitionsScriptVariableRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorData.h, строка 53 · prototype

```
bool UNiagaraEditorParametersAdapter::SynchronizeParameterDefinitionsScriptVariableRemoved(const FGuid & RemovedScriptVarId)
```

[Разбор связанной реализации](symbols-0384.md#sym-383205)

Комментарий исходника

```
Find a script variable with the same key as RemovedScriptVarId and unmark it as being sourced from a parameter definitions.
```

<a id="sym-395275"></a>

## INiagaraEditorWidgetProvider::CreateStackView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 91 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateStackView(UNiagaraStackViewModel & StackViewModel) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395276"></a>

## INiagaraEditorWidgetProvider::CreateSystemOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 92 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateSystemOverview(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,const FAssetData & EditedAsset) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395277"></a>

## INiagaraEditorWidgetProvider::CreateStackIssueIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 93 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateStackIssueIcon(UNiagaraStackViewModel & StackViewModel,UNiagaraStackEntry & StackEntry) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395278"></a>

## INiagaraEditorWidgetProvider::CreateScriptScratchPadManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 95 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateScriptScratchPadManager(UNiagaraScratchPadViewModel & ScriptScratchPadViewModel) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395279"></a>

## INiagaraEditorWidgetProvider::CreateCurveOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 96 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateCurveOverview(TSharedRef<FNiagaraSystemViewModel> SystemViewModel) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395280"></a>

## INiagaraEditorWidgetProvider::CreateCurveKeySelector

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 97 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateCurveKeySelector(TSharedPtr<FCurveEditor> InCurveEditor,const TArray<FCurveEditorTreeItemID> & InCurveTreeItemIds,TSharedPtr<SCurveEditorTree> InCurveEditorTree) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395281"></a>

## INiagaraEditorWidgetProvider::CreateCurveThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 98 · prototype

```
TSharedRef<SWidget> INiagaraEditorWidgetProvider::CreateCurveThumbnail(const FRichCurve & Curve) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395282"></a>

## INiagaraEditorWidgetProvider::GetColorForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 100 · prototype

```
FLinearColor INiagaraEditorWidgetProvider::GetColorForExecutionCategory(FName ExecutionCategory) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395283"></a>

## FReservedParameter::FReservedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 110 · function

```
FReservedParameter::FReservedParameter()
```

AST · строки 110–113

```
111 Инициализирует — : Parameter(FNiagaraVariableBase()) , ReservingDefinitionsAsset(nullptr)
113 Пустое тело функции.
```

<a id="sym-395284"></a>

## FReservedParameter::FReservedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 115 · function

```
FReservedParameter::FReservedParameter(const FNiagaraVariableBase & InParameter,const UNiagaraParameterDefinitions * InReservingDefinitionsAsset)
```

AST · строки 115–118

```
116 Инициализирует — : Parameter(InParameter) , ReservingDefinitionsAsset(const_cast<UNiagaraParameterDefinitions*>(InReservingDefinitionsAsset))
118 Пустое тело функции.
```

<a id="sym-395285"></a>

## FReservedParameter::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 120 · function

```
bool FReservedParameter::operator ==(const FReservedParameter & Other) const
```

AST · строки 120–120

```
120 Возвращает Parameter == Other.GetParameter() && ReservingDefinitionsAsset == Other.GetReservingDefinitionsAsset()
```

<a id="sym-395286"></a>

## FReservedParameter::GetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 122 · function

```
const FNiagaraVariableBase & FReservedParameter::GetParameter() const
```

Границы Ctags · строки 122–122

```
122 Возвращает Parameter
```

<a id="sym-395287"></a>

## FReservedParameter::GetReservingDefinitionsAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 123 · function

```
const UNiagaraParameterDefinitions * FReservedParameter::GetReservingDefinitionsAsset() const
```

AST · строки 123–123

```
123 Возвращает ReservingDefinitionsAsset
```

<a id="sym-395288"></a>

## FNiagaraRendererCreationInfo::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 136 · prototype

```
FNiagaraRendererCreationInfo::DECLARE_DELEGATE_RetVal_OneParam(UNiagaraRendererProperties *,FRendererFactory,UObject * OuterEmitter)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (UNiagaraRendererProperties *,FRendererFactory,UObject * OuterEmitter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395289"></a>

## FNiagaraRendererCreationInfo::FNiagaraRendererCreationInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 140 · prototype

```
FNiagaraRendererCreationInfo::FNiagaraRendererCreationInfo()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395290"></a>

## FNiagaraRendererCreationInfo::FNiagaraRendererCreationInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 141 · function

```
FNiagaraRendererCreationInfo::FNiagaraRendererCreationInfo(FText InDisplayName,const FTopLevelAssetPath & InRendererClassPath,FRendererFactory InFactory)
```

AST · строки 141–142

```
141 Инициализирует — : DisplayName(InDisplayName), RendererClassPath(InRendererClassPath), RendererFactory(InFactory)
142 Пустое тело функции.
```

<a id="sym-395291"></a>

## FNiagaraRendererCreationInfo::FNiagaraRendererCreationInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 144 · function

```
FNiagaraRendererCreationInfo::FNiagaraRendererCreationInfo(FText InDisplayName,FText InDescription,const FTopLevelAssetPath & InRendererClassPath,FRendererFactory InFactory)
```

AST · строки 144–145

```
144 Инициализирует — : DisplayName(InDisplayName), Description(InDescription), RendererClassPath(InRendererClassPath), RendererFactory(InFactory)
145 Пустое тело функции.
```

<a id="sym-395292"></a>

## FNiagaraStackObjectCustomizationRegistry::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 161 · prototype

```
FNiagaraStackObjectCustomizationRegistry::DECLARE_DELEGATE_RetVal(TSharedRef<FNiagaraStackObjectPropertyCustomization>,FOnGetStackObjectCustomizationInstance)
```

Явное объявление · строки 161–161

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FNiagaraStackObjectPropertyCustomization>,FOnGetStackObjectCustomizationInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-395293"></a>

## FNiagaraStackObjectCustomizationRegistry::RegisterStackObjectCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 163 · prototype

```
void FNiagaraStackObjectCustomizationRegistry::RegisterStackObjectCustomization(UClass & Class,FOnGetStackObjectCustomizationInstance Customization)
```

[Разбор связанной реализации](symbols-0384.md#sym-383226)

<a id="sym-395294"></a>

## FNiagaraStackObjectCustomizationRegistry::UnregisterStackObjectCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 164 · prototype

```
void FNiagaraStackObjectCustomizationRegistry::UnregisterStackObjectCustomization(UClass & Class)
```

[Разбор связанной реализации](symbols-0384.md#sym-383227)

<a id="sym-395295"></a>

## FNiagaraStackObjectCustomizationRegistry::GetCustomizationForStackObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 166 · prototype

```
TSharedPtr<const FNiagaraStackObjectPropertyCustomization> FNiagaraStackObjectCustomizationRegistry::GetCustomizationForStackObject(UNiagaraStackObject & StackObject)
```

[Разбор связанной реализации](symbols-0384.md#sym-383228)

<a id="sym-395296"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 171 · function

```
uint32 GetTypeHash(const FReservedParameter & ReservedParameter)
```

AST · строки 171–171

```
171 Возвращает GetTypeHash(ReservedParameter.GetParameter().GetName())
```

<a id="sym-395297"></a>

## FNiagaraEditorModule::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 178 · prototype

```
FNiagaraEditorModule::DECLARE_DELEGATE_RetVal_OneParam(UMovieSceneNiagaraParameterTrack *,FOnCreateMovieSceneTrackForParameter,FNiagaraVariable)
```

Явное объявление · строки 178–178

```
Объявляет одноадресный делегат. Аргументы объявления — (UMovieSceneNiagaraParameterTrack *,FOnCreateMovieSceneTrackForParameter,FNiagaraVariable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395298"></a>

## FNiagaraEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 179 · prototype

```
FNiagaraEditorModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCheckScriptToolkitsShouldFocusGraphElement,const FNiagaraScriptIDAndGraphFocusInfo *)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCheckScriptToolkitsShouldFocusGraphElement,const FNiagaraScriptIDAndGraphFocusInfo *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-395299"></a>

## FNiagaraEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 180 · prototype

```
FNiagaraEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnScriptApplied,UNiagaraScript *,FGuid)
```

Явное объявление · строки 180–180

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptApplied,UNiagaraScript *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-395300"></a>

## FNiagaraEditorModule::FNiagaraEditorModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 183 · prototype

```
FNiagaraEditorModule::FNiagaraEditorModule()
```

[Разбор связанной реализации](symbols-0384.md#sym-383229)

<a id="sym-395301"></a>

## FNiagaraEditorModule::StartupModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 186 · prototype

```
void FNiagaraEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0384.md#sym-383255)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-395302"></a>

## FNiagaraEditorModule::ShutdownModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 187 · prototype

```
void FNiagaraEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0384.md#sym-383288)

<a id="sym-395303"></a>

## FNiagaraEditorModule::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 190 · prototype

```
FNiagaraEditorModule & FNiagaraEditorModule::Get()
```

[Разбор связанной реализации](symbols-0384.md#sym-383293)

Комментарий исходника

```
Get the instance of this module.
```

<a id="sym-395304"></a>

## FNiagaraEditorModule::GetRecentsManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 192 · prototype

```
FNiagaraRecentAndFavoritesManager * FNiagaraEditorModule::GetRecentsManager()
```

[Разбор связанной реализации](symbols-0384.md#sym-383294)

<a id="sym-395305"></a>

## FNiagaraEditorModule::CompileScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 195 · prototype

```
int32 FNiagaraEditorModule::CompileScript(const FNiagaraCompileRequestDataBase * InCompileRequest,const FNiagaraCompileRequestDuplicateDataBase * InCompileRequestDuplicate,const FNiagaraCompileOptions & InCompileOptions)
```

[Разбор связанной реализации](symbols-0383.md#sym-382980)

Комментарий исходника

```
Start the compilation of the specified script.
```

<a id="sym-395306"></a>

## FNiagaraEditorModule::GetCompilationResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 196 · prototype

```
TSharedPtr<FNiagaraVMExecutableData> FNiagaraEditorModule::GetCompilationResult(int32 JobID,bool bWait,FNiagaraScriptCompileMetrics & ScriptMetrics)
```

[Разбор связанной реализации](symbols-0383.md#sym-382983)

<a id="sym-395307"></a>

## FNiagaraEditorModule::Precompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 198 · prototype

```
TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> FNiagaraEditorModule::Precompile(UObject * InObj,FGuid Version)
```

[Разбор связанной реализации](symbols-0383.md#sym-382976)

<a id="sym-395308"></a>

## FNiagaraEditorModule::PrecompileDuplicate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 199 · prototype

```
TSharedPtr<FNiagaraCompileRequestDuplicateDataBase,ESPMode::ThreadSafe> FNiagaraEditorModule::PrecompileDuplicate(const FNiagaraCompileRequestDataBase * OwningSystemRequestData,UNiagaraSystem * OwningSystem,UNiagaraEmitter * OwningEmitter,UNiagaraScript * TargetScript,FGuid TargetVersion)
```

[Разбор связанной реализации](symbols-0383.md#sym-382978)

<a id="sym-395309"></a>

## FNiagaraEditorModule::CacheGraphTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 205 · prototype

```
TSharedPtr<FNiagaraGraphCachedDataBase,ESPMode::ThreadSafe> FNiagaraEditorModule::CacheGraphTraversal(const UObject * Obj,FGuid Version)
```

[Разбор связанной реализации](symbols-0383.md#sym-382981)

<a id="sym-395310"></a>

## FNiagaraEditorModule::RequestCompileSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 207 · prototype

```
FNiagaraCompilationTaskHandle FNiagaraEditorModule::RequestCompileSystem(UNiagaraSystem * System,bool bForce,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0387.md#sym-386800)

<a id="sym-395311"></a>

## FNiagaraEditorModule::PollSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 208 · prototype

```
bool FNiagaraEditorModule::PollSystemCompile(FNiagaraCompilationTaskHandle,FNiagaraSystemAsyncCompileResults &,bool,bool)
```

[Разбор связанной реализации](symbols-0387.md#sym-386801)

<a id="sym-395312"></a>

## FNiagaraEditorModule::AbortSystemCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 209 · prototype

```
void FNiagaraEditorModule::AbortSystemCompile(FNiagaraCompilationTaskHandle)
```

[Разбор связанной реализации](symbols-0387.md#sym-386802)

<a id="sym-395313"></a>

## FNiagaraEditorModule::GetMenuExtensibilityManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 212 · function

```
TSharedPtr<FExtensibilityManager> FNiagaraEditorModule::GetMenuExtensibilityManager()
```

AST · строки 212–212

```
212 Возвращает MenuExtensibilityManager
```

<a id="sym-395314"></a>

## FNiagaraEditorModule::GetToolBarExtensibilityManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 213 · function

```
TSharedPtr<FExtensibilityManager> FNiagaraEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 213–213

```
213 Возвращает ToolBarExtensibilityManager
```

<a id="sym-395315"></a>

## FNiagaraEditorModule::RegisterTypeUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 216 · prototype

```
void FNiagaraEditorModule::RegisterTypeUtilities(FNiagaraTypeDefinition Type,TSharedRef<INiagaraEditorTypeUtilities,ESPMode::ThreadSafe> EditorUtilities)
```

[Разбор связанной реализации](symbols-0384.md#sym-383296)

Комментарий исходника

```
Registers niagara editor type utilities for a specific type.
```

<a id="sym-395316"></a>

## FNiagaraEditorModule::RegisterPropertyUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 219 · prototype

```
void FNiagaraEditorModule::RegisterPropertyUtilities(const UScriptStruct * InStruct,TSharedRef<INiagaraEditorPropertyUtilities,ESPMode::ThreadSafe> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0384.md#sym-383297)

Комментарий исходника

```
Registers niagara editor property utilities for a specific struct type.
```

<a id="sym-395317"></a>

## FNiagaraEditorModule::RegisterExternalObjectUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 222 · prototype

```
void FNiagaraEditorModule::RegisterExternalObjectUtilities(const UClass & InClass,bool bHandleSubclasses,TSharedRef<INiagaraEditorExternalObjectUtilities,ESPMode::ThreadSafe> ExternalObjectUtilities)
```

[Разбор связанной реализации](symbols-0384.md#sym-383298)

Комментарий исходника

```
Registers niagara editor external object utilities for a specific class type, optionally allowing handling subtypes.
```

<a id="sym-395318"></a>

## FNiagaraEditorModule::RegisterModuleWizards

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 225 · prototype

```
void FNiagaraEditorModule::RegisterModuleWizards(TSharedRef<UE::Niagara::Wizard::FModuleWizardGenerator> WizardGenerator)
```

[Разбор связанной реализации](symbols-0384.md#sym-383300)

Комментарий исходника

```
Registers niagara wizards that can be used to add generated modules to the stack.
```

<a id="sym-395319"></a>

## FNiagaraEditorModule::GetModuleWizards

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 226 · function

```
TConstArrayView<TSharedRef<UE::Niagara::Wizard::FModuleWizardGenerator>> FNiagaraEditorModule::GetModuleWizards() const
```

AST · строки 226–226

```
226 Возвращает ModuleWizards
```

<a id="sym-395320"></a>

## FNiagaraEditorModule::RegisterSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 229 · prototype

```
void FNiagaraEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0384.md#sym-383339)

Комментарий исходника

```
Register/unregister niagara editor settings.
```

<a id="sym-395321"></a>

## FNiagaraEditorModule::UnregisterSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 230 · prototype

```
void FNiagaraEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0384.md#sym-383340)

<a id="sym-395322"></a>

## FNiagaraEditorModule::InitializeTaggedAssetBrowserDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 232 · prototype

```
void FNiagaraEditorModule::InitializeTaggedAssetBrowserDetails()
```

[Разбор связанной реализации](symbols-0384.md#sym-383341)

<a id="sym-395323"></a>

## FNiagaraEditorModule::GetTypeUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 235 · prototype

```
TSharedPtr<INiagaraEditorTypeUtilities,ESPMode::ThreadSafe> FNiagaraEditorModule::GetTypeUtilities(const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383301)

Комментарий исходника

```
Gets Niagara editor type utilities for a specific type if there are any registered.
```

<a id="sym-395324"></a>

## FNiagaraEditorModule::GetPropertyUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 238 · prototype

```
TSharedPtr<INiagaraEditorPropertyUtilities,ESPMode::ThreadSafe> FNiagaraEditorModule::GetPropertyUtilities(const UScriptStruct & Struct) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383302)

Комментарий исходника

```
Gets Niagara editor property utilities for a specific struct if there are any registered.
```

<a id="sym-395325"></a>

## FNiagaraEditorModule::GetExternalObjectUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 241 · prototype

```
TSharedPtr<const INiagaraEditorExternalObjectUtilities,ESPMode::ThreadSafe> FNiagaraEditorModule::GetExternalObjectUtilities(const UClass & Class) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383303)

Комментарий исходника

```
Gets Niagara editor external object utilities for a specific class if there are any registered.
```

<a id="sym-395326"></a>

## FNiagaraEditorModule::RegisterWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 243 · prototype

```
void FNiagaraEditorModule::RegisterWidgetProvider(TSharedRef<INiagaraEditorWidgetProvider> InWidgetProvider)
```

[Разбор связанной реализации](symbols-0384.md#sym-383305)

<a id="sym-395327"></a>

## FNiagaraEditorModule::UnregisterWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 244 · prototype

```
void FNiagaraEditorModule::UnregisterWidgetProvider(TSharedRef<INiagaraEditorWidgetProvider> InWidgetProvider)
```

[Разбор связанной реализации](symbols-0384.md#sym-383306)

<a id="sym-395328"></a>

## FNiagaraEditorModule::GetWidgetProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 246 · prototype

```
TSharedRef<INiagaraEditorWidgetProvider> FNiagaraEditorModule::GetWidgetProvider() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383307)

<a id="sym-395329"></a>

## FNiagaraEditorModule::RegisterDataInterfaceCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 249 · prototype

```
void FNiagaraEditorModule::RegisterDataInterfaceCacheVisualizer(UClass * DataInterfaceClass,TSharedRef<INiagaraDataInterfaceSimCacheVisualizer> InCacheVisualizer)
```

[Разбор связанной реализации](symbols-0384.md#sym-383308)

<a id="sym-395330"></a>

## FNiagaraEditorModule::UnregisterDataInterfaceCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 250 · prototype

```
void FNiagaraEditorModule::UnregisterDataInterfaceCacheVisualizer(UClass * DataInterfaceClass,TSharedRef<INiagaraDataInterfaceSimCacheVisualizer> InCacheVisualizer)
```

[Разбор связанной реализации](symbols-0384.md#sym-383309)

<a id="sym-395331"></a>

## FNiagaraEditorModule::FindDataInterfaceCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 251 · prototype

```
TArrayView<TSharedRef<INiagaraDataInterfaceSimCacheVisualizer>> FNiagaraEditorModule::FindDataInterfaceCacheVisualizer(UClass * DataInterfaceClass)
```

[Разбор связанной реализации](symbols-0384.md#sym-383310)

<a id="sym-395332"></a>

## FNiagaraEditorModule::GetScriptMergeManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 253 · prototype

```
TSharedRef<FNiagaraScriptMergeManager> FNiagaraEditorModule::GetScriptMergeManager() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383311)

<a id="sym-395333"></a>

## FNiagaraEditorModule::GetPooledDuplicateObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 256 · prototype

```
UObject * FNiagaraEditorModule::GetPooledDuplicateObject(UObject * Source,EFieldIteratorFlags::SuperClassFlags CopySuperProperties=EFieldIteratorFlags::ExcludeSuper)
```

[Разбор связанной реализации](symbols-0384.md#sym-383312)

Комментарий исходника

```
Object pooling methods used to prevent unnecessary object allocation during compiles
```

<a id="sym-395334"></a>

## FNiagaraEditorModule::ReleaseObjectToPool

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 257 · prototype

```
void FNiagaraEditorModule::ReleaseObjectToPool(UObject * Obj)
```

[Разбор связанной реализации](symbols-0384.md#sym-383313)

<a id="sym-395335"></a>

## FNiagaraEditorModule::ClearObjectPool

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 258 · prototype

```
void FNiagaraEditorModule::ClearObjectPool()
```

[Разбор связанной реализации](symbols-0384.md#sym-383314)

<a id="sym-395336"></a>

## FNiagaraEditorModule::RegisterRendererCreationInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 261 · prototype

```
void FNiagaraEditorModule::RegisterRendererCreationInfo(FNiagaraRendererCreationInfo RendererCreationInfo)
```

[Разбор связанной реализации](symbols-0384.md#sym-383315)

Комментарий исходника

```
Registers a new renderer creation delegate with the display name it's going to use for the UI.
```

<a id="sym-395337"></a>

## FNiagaraEditorModule::GetRendererCreationInfos

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 262 · function

```
const TArray<FNiagaraRendererCreationInfo> & FNiagaraEditorModule::GetRendererCreationInfos() const
```

Границы Ctags · строки 262–262

```
262 Возвращает RendererCreationInfo
```

<a id="sym-395338"></a>

## FNiagaraEditorModule::RegisterParameterTrackCreatorForType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 264 · prototype

```
void FNiagaraEditorModule::RegisterParameterTrackCreatorForType(const UScriptStruct & StructType,FOnCreateMovieSceneTrackForParameter CreateTrack)
```

[Разбор связанной реализации](symbols-0384.md#sym-383316)

<a id="sym-395339"></a>

## FNiagaraEditorModule::UnregisterParameterTrackCreatorForType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 265 · prototype

```
void FNiagaraEditorModule::UnregisterParameterTrackCreatorForType(const UScriptStruct & StructType)
```

[Разбор связанной реализации](symbols-0384.md#sym-383317)

<a id="sym-395340"></a>

## FNiagaraEditorModule::CanCreateParameterTrackForType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 266 · prototype

```
bool FNiagaraEditorModule::CanCreateParameterTrackForType(const UScriptStruct & StructType)
```

[Разбор связанной реализации](symbols-0384.md#sym-383318)

<a id="sym-395341"></a>

## FNiagaraEditorModule::CreateParameterTrackForType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 267 · prototype

```
UMovieSceneNiagaraParameterTrack * FNiagaraEditorModule::CreateParameterTrackForType(const UScriptStruct & StructType,FNiagaraVariable Parameter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383319)

<a id="sym-395342"></a>

## FNiagaraEditorModule::Commands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 276 · prototype

```
const class FNiagaraEditorCommands & FNiagaraEditorModule::Commands()
```

[Разбор связанной реализации](symbols-0384.md#sym-383320)

Комментарий исходника

```
Get the niagara UI commands.
```

<a id="sym-395343"></a>

## FNiagaraEditorModule::GetOnScriptToolkitsShouldFocusGraphElement

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 278 · function

```
FOnCheckScriptToolkitsShouldFocusGraphElement & FNiagaraEditorModule::GetOnScriptToolkitsShouldFocusGraphElement()
```

Границы Ctags · строки 278–278

```
278 Возвращает OnCheckScriptToolkitsShouldFocusGraphElement
```

<a id="sym-395344"></a>

## FNiagaraEditorModule::GetExistingViewModelForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 280 · prototype

```
TSharedPtr<FNiagaraSystemViewModel> FNiagaraEditorModule::GetExistingViewModelForSystem(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0384.md#sym-383321)

<a id="sym-395345"></a>

## FNiagaraEditorModule::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 282 · prototype

```
const FNiagaraEditorCommands & FNiagaraEditorModule::GetCommands() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383322)

<a id="sym-395346"></a>

## FNiagaraEditorModule::InvalidateCachedScriptAssetData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 284 · prototype

```
void FNiagaraEditorModule::InvalidateCachedScriptAssetData()
```

[Разбор связанной реализации](symbols-0384.md#sym-383323)

<a id="sym-395347"></a>

## FNiagaraEditorModule::GetStackObjectCustomizationRegistry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 286 · function

```
FNiagaraStackObjectCustomizationRegistry & FNiagaraEditorModule::GetStackObjectCustomizationRegistry()
```

Границы Ctags · строки 286–286

```
286 Возвращает StackObjectCustomizationRegistry
```

<a id="sym-395348"></a>

## FNiagaraEditorModule::GetCachedTypeConversionScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 288 · prototype

```
const TArray<UNiagaraScript * > & FNiagaraEditorModule::GetCachedTypeConversionScripts() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383324)

<a id="sym-395349"></a>

## FNiagaraEditorModule::GetClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 290 · prototype

```
FNiagaraClipboard & FNiagaraEditorModule::GetClipboard() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383325)

<a id="sym-395350"></a>

## FNiagaraEditorModule::EnqueueObjectForDeferredDestruction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 293 · function

```
void FNiagaraEditorModule::EnqueueObjectForDeferredDestruction(TSharedRef<T> InObjectToDestruct)
```

AST · строки 293–297

```
295 Объявляет — TDeferredDestructionContainer<T>* ObjectInContainer = new TDeferredDestructionContainer<T>(InObjectToDestruct);
296 Вызывает EnqueueObjectForDeferredDestructionInternal(ObjectInContainer)
```

<a id="sym-395351"></a>

## FNiagaraEditorModule::FindStackObjectIssueGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 299 · function

```
INiagaraStackObjectIssueGenerator * FNiagaraEditorModule::FindStackObjectIssueGenerator(FName StructName)
```

AST · строки 299–306

```
301 Если (INiagaraStackObjectIssueGenerator** FoundGenerator = StackIssueGenerators.Find(StructName))
303   Возвращает *FoundGenerator
305 Возвращает nullptr
```

<a id="sym-395352"></a>

## FNiagaraEditorModule::GetDebugger

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 309 · function

```
TSharedPtr<FNiagaraDebugger> FNiagaraEditorModule::GetDebugger()
```

AST · строки 309–309

```
309 Возвращает Debugger
```

<a id="sym-395353"></a>

## FNiagaraEditorModule::GetCachedParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 312 · prototype

```
const TArray<TWeakObjectPtr<UNiagaraParameterDefinitions>> & FNiagaraEditorModule::GetCachedParameterDefinitionsAssets()
```

[Разбор связанной реализации](symbols-0384.md#sym-383328)

<a id="sym-395354"></a>

## FNiagaraEditorModule::GetCachedParameterCollectionAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 313 · prototype

```
const TArray<TWeakObjectPtr<UNiagaraParameterCollection>> & FNiagaraEditorModule::GetCachedParameterCollectionAssets()
```

[Разбор связанной реализации](symbols-0384.md#sym-383329)

<a id="sym-395355"></a>

## FNiagaraEditorModule::GetTargetSystemAndEmitterForDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 315 · prototype

```
void FNiagaraEditorModule::GetTargetSystemAndEmitterForDataInterface(UNiagaraDataInterface * InDataInterface,UNiagaraSystem * & OutOwningSystem,FVersionedNiagaraEmitter & OutOwningEmitter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383330)

<a id="sym-395356"></a>

## FNiagaraEditorModule::GetDataInterfaceFeedbackSafe

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 316 · prototype

```
void FNiagaraEditorModule::GetDataInterfaceFeedbackSafe(UNiagaraDataInterface * InDataInterface,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0384.md#sym-383326)

<a id="sym-395357"></a>

## FNiagaraEditorModule::EnsureReservedDefinitionUnique

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 318 · prototype

```
void FNiagaraEditorModule::EnsureReservedDefinitionUnique(FGuid & UniqueId)
```

[Разбор связанной реализации](symbols-0384.md#sym-383327)

<a id="sym-395358"></a>

## FNiagaraEditorModule::GetGraphDataCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 320 · function

```
FNiagaraGraphDataCache & FNiagaraEditorModule::GetGraphDataCache() const
```

Границы Ctags · строки 320–320

```
320 Возвращает *GraphDataCache.Get()
```

<a id="sym-395359"></a>

## FNiagaraEditorModule::FindCollectionForVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 322 · prototype

```
UNiagaraParameterCollection * FNiagaraEditorModule::FindCollectionForVariable(const FString & VariableName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383378)

<a id="sym-395360"></a>

## FNiagaraEditorModule::PreloadSelectablePluginAssetsByClass

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 324 · prototype

```
void FNiagaraEditorModule::PreloadSelectablePluginAssetsByClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0384.md#sym-383383)

<a id="sym-395361"></a>

## FNiagaraEditorModule::ScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 326 · prototype

```
void FNiagaraEditorModule::ScriptApplied(UNiagaraScript * Script,FGuid VersionGuid=FGuid ()) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383384)

<a id="sym-395362"></a>

## FNiagaraEditorModule::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 329 · prototype

```
FOnScriptApplied & FNiagaraEditorModule::OnScriptApplied()
```

[Разбор связанной реализации](symbols-0384.md#sym-383376)

Комментарий исходника

```
Callback whenever a script is applied/updated in the editor.
```

<a id="sym-395363"></a>

## FNiagaraEditorModule::GetTempPackage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 331 · function

```
UPackage * FNiagaraEditorModule::GetTempPackage()
```

AST · строки 331–331

```
331 Возвращает TempPackage
```

<a id="sym-395364"></a>

## FNiagaraEditorModule::GetParameterTraversalCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 333 · function

```
UE::Niagara::TraversalCache::FTraversalCache & FNiagaraEditorModule::GetParameterTraversalCache()
```

Границы Ctags · строки 333–333

```
333 Возвращает *TraversalCache.Get()
```

<a id="sym-395365"></a>

## FNiagaraEditorModule::FindOrAddMoviePreviewObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 342 · prototype

```
const FMoviePreviewObjects & FNiagaraEditorModule::FindOrAddMoviePreviewObjects(const FAssetData & AssetData)
```

Реализация для этой записи пока не установлена.

<a id="sym-395366"></a>

## FNiagaraEditorModule::FDeferredDestructionContainerBase::~FDeferredDestructionContainerBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 349 · prototype

```
FNiagaraEditorModule::FDeferredDestructionContainerBase::~FDeferredDestructionContainerBase()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395367"></a>

## FNiagaraEditorModule::TDeferredDestructionContainer::TDeferredDestructionContainer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 356 · function

```
FNiagaraEditorModule::TDeferredDestructionContainer::TDeferredDestructionContainer(TSharedRef<const T> InObjectToDestruct)
```

AST · строки 356–359

```
357 Инициализирует — : ObjectToDestuct(InObjectToDestruct)
358 Пустое тело функции.
```

<a id="sym-395368"></a>

## FNiagaraEditorModule::TDeferredDestructionContainer::~TDeferredDestructionContainer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 361 · function

```
FNiagaraEditorModule::TDeferredDestructionContainer::~TDeferredDestructionContainer()
```

Передаёт управление ObjectToDestuct.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает ObjectToDestuct.Reset()
```

<a id="sym-395369"></a>

## FNiagaraEditorModule::TAssetPreloadCache::RefreshCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 373 · function

```
void FNiagaraEditorModule::TAssetPreloadCache::RefreshCache(bool bAllowLoading)
```

AST · строки 373–412

```
375 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
376 Объявляет — TArray<FAssetData> AssetData;
378 Объявляет — FARFilter Filter;
379 Вызывает Filter.ClassPaths.Add(AssetType::StaticClass()->GetClassPathName())
380 Записывает в Filter.bRecursiveClasses значение false
381 Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
382 Вызывает AssetRegistryModule.GetRegistry().GetAssets(Filter, AssetData)
384 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
385 Вызывает CachedAssets.Reset(AssetData.Num())
386 Перебор — for (const FAssetData& AssetDatum : AssetData)
388   Если (AssetToolsModule.Get().IsAssetVisible(AssetDatum, true) == false)
390     Переходит к следующей итерации — continue;
393   Если (AssetDatum.IsAssetLoaded() || (bAllowLoading && FPackageName::GetPackageMountPoint(AssetDatum.PackageName.ToString()) != NAME_None))
395     Объявляет — AssetType* Asset = nullptr;
396     Если (AssetDatum.IsAssetLoaded() == false && bForceLoadSilent)
398       Записывает в Asset значение Cast<AssetType>(LoadSilent(AssetDatum))
400     Иначе
402       Записывает в Asset значение Cast<AssetType>(AssetDatum.GetAsset())
405     Если (Asset != nullptr)
407       Вызывает Asset->ConditionalPostLoad()
408       Вызывает CachedAssets.Add(MakeWeakObjectPtr(Asset))
```

<a id="sym-395370"></a>

## FNiagaraEditorModule::TAssetPreloadCache::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 414 · function

```
const TArray<TWeakObjectPtr<AssetType>> & FNiagaraEditorModule::TAssetPreloadCache::Get() const
```

Границы Ctags · строки 414–414

```
414 Возвращает CachedAssets
```

<a id="sym-395371"></a>

## FNiagaraEditorModule::TAssetPreloadCache::SetForceLoadSilent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 416 · function

```
void FNiagaraEditorModule::TAssetPreloadCache::SetForceLoadSilent(bool bInForceLoadSilent)
```

Выполняет присваивание bForceLoadSilent из bInForceLoadSilent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–416

```
416 Записывает в bForceLoadSilent значение bInForceLoadSilent
```

<a id="sym-395372"></a>

## FNiagaraEditorModule::TAssetPreloadCache::LoadSilent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 419 · function

```
UObject * FNiagaraEditorModule::TAssetPreloadCache::LoadSilent(const FAssetData & AssetData)
```

AST · строки 419–423

```
421 Объявляет — uint32 LoadFlags = LOAD_Quiet | LOAD_NoWarn;
422 Возвращает StaticLoadObject(AssetType::StaticClass(), nullptr, *AssetData.GetObjectPathString(), nullptr, LoadFlags, nullptr, true)
```

<a id="sym-395373"></a>

## FNiagaraEditorModule::RegisterDefaultRendererFactories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 430 · prototype

```
void FNiagaraEditorModule::RegisterDefaultRendererFactories()
```

[Разбор связанной реализации](symbols-0384.md#sym-383331)

<a id="sym-395374"></a>

## FNiagaraEditorModule::OnNiagaraSettingsChangedEvent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 431 · prototype

```
void FNiagaraEditorModule::OnNiagaraSettingsChangedEvent(const FName & PropertyName,const UNiagaraSettings * Settings)
```

[Разбор связанной реализации](symbols-0384.md#sym-383295)

<a id="sym-395375"></a>

## FNiagaraEditorModule::OnPreGarbageCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 432 · prototype

```
void FNiagaraEditorModule::OnPreGarbageCollection()
```

[Разбор связанной реализации](symbols-0384.md#sym-383355)

<a id="sym-395376"></a>

## FNiagaraEditorModule::OnExecParticleInvoked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 433 · prototype

```
void FNiagaraEditorModule::OnExecParticleInvoked(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0384.md#sym-383356)

<a id="sym-395377"></a>

## FNiagaraEditorModule::OnPostEngineInit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 434 · prototype

```
void FNiagaraEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0384.md#sym-383289)

<a id="sym-395378"></a>

## FNiagaraEditorModule::OnDeviceProfileManagerUpdated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 435 · prototype

```
void FNiagaraEditorModule::OnDeviceProfileManagerUpdated()
```

[Разбор связанной реализации](symbols-0384.md#sym-383291)

<a id="sym-395379"></a>

## FNiagaraEditorModule::OnPreviewPlatformChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 436 · prototype

```
void FNiagaraEditorModule::OnPreviewPlatformChanged(EShaderPlatform NewShaderPlatform)
```

[Разбор связанной реализации](symbols-0384.md#sym-383292)

<a id="sym-395380"></a>

## FNiagaraEditorModule::OnPreExit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 437 · prototype

```
void FNiagaraEditorModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0384.md#sym-383253)

<a id="sym-395381"></a>

## FNiagaraEditorModule::PostGarbageCollect

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 438 · prototype

```
void FNiagaraEditorModule::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-0384.md#sym-383254)

<a id="sym-395382"></a>

## FNiagaraEditorModule::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 441 · prototype

```
void FNiagaraEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0384.md#sym-383354)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-395383"></a>

## FNiagaraEditorModule::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 442 · function

```
FString FNiagaraEditorModule::GetReferencerName() const
```

AST · строки 442–445

```
444 Возвращает "FNiagaraEditorModule"
```

<a id="sym-395384"></a>

## FNiagaraEditorModule::TestCompileScriptFromConsole

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 447 · prototype

```
void FNiagaraEditorModule::TestCompileScriptFromConsole(const TArray<FString> & Arguments)
```

[Разбор связанной реализации](symbols-0383.md#sym-382984)

<a id="sym-395385"></a>

## FNiagaraEditorModule::ValidateScriptVariableIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 449 · prototype

```
void FNiagaraEditorModule::ValidateScriptVariableIds(const TArray<FString> & ScriptPathArgs,bool bFix=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383380)

<a id="sym-395386"></a>

## FNiagaraEditorModule::ReinitializeStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 451 · prototype

```
void FNiagaraEditorModule::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383358)

<a id="sym-395387"></a>

## FNiagaraEditorModule::EnqueueObjectForDeferredDestructionInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 453 · prototype

```
void FNiagaraEditorModule::EnqueueObjectForDeferredDestructionInternal(FDeferredDestructionContainerBase * InObjectToDestruct)
```

[Разбор связанной реализации](symbols-0384.md#sym-383359)

<a id="sym-395388"></a>

## FNiagaraEditorModule::DeferredDestructObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 455 · prototype

```
bool FNiagaraEditorModule::DeferredDestructObjects(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0384.md#sym-383360)

<a id="sym-395389"></a>

## FNiagaraEditorModule::RegisterStackIssueGenerator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 457 · function

```
void FNiagaraEditorModule::RegisterStackIssueGenerator(FName StructName,INiagaraStackObjectIssueGenerator * Generator)
```

AST · строки 457–460

```
459 Записывает в StackIssueGenerators.Add(StructName) значение Generator
```

<a id="sym-395390"></a>

## FNiagaraEditorModule::RegisterDefaultStackObjectCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 462 · prototype

```
void FNiagaraEditorModule::RegisterDefaultStackObjectCustomizations()
```

[Разбор связанной реализации](symbols-0384.md#sym-383361)

<a id="sym-395391"></a>

## FNiagaraEditorModule::OnAssetRegistryLoadComplete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 464 · prototype

```
void FNiagaraEditorModule::OnAssetRegistryLoadComplete()
```

[Разбор связанной реализации](symbols-0384.md#sym-383362)

<a id="sym-395392"></a>

## FNiagaraEditorModule::OnAssetsPreDelete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 466 · prototype

```
void FNiagaraEditorModule::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0384.md#sym-383363)

<a id="sym-395393"></a>

## FNiagaraEditorModule::OnModulesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 468 · prototype

```
void FNiagaraEditorModule::OnModulesChanged(FName Module,EModuleChangeReason Reason)
```

[Разбор связанной реализации](symbols-0384.md#sym-383366)

<a id="sym-395394"></a>

## FNiagaraEditorModule::RegisterDynamicCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 470 · prototype

```
void FNiagaraEditorModule::RegisterDynamicCustomizations()
```

[Разбор связанной реализации](symbols-0384.md#sym-383368)

<a id="sym-395395"></a>

## FNiagaraEditorModule::UnregisterDynamicCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 471 · prototype

```
void FNiagaraEditorModule::UnregisterDynamicCustomizations()
```

[Разбор связанной реализации](symbols-0384.md#sym-383369)

<a id="sym-395396"></a>

## FNiagaraEditorModule::RegisterMenuExtensions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 473 · prototype

```
void FNiagaraEditorModule::RegisterMenuExtensions()
```

[Разбор связанной реализации](symbols-0384.md#sym-383370)

<a id="sym-395397"></a>

## FNiagaraEditorModule::RegisterMenuExtension_MigrateToUserAssetTags

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 475 · prototype

```
void FNiagaraEditorModule::RegisterMenuExtension_MigrateToUserAssetTags()
```

[Разбор связанной реализации](symbols-0384.md#sym-383371)

<a id="sym-395398"></a>

## FNiagaraEditorModule::ConditionalRegisterDynamicStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 477 · prototype

```
void FNiagaraEditorModule::ConditionalRegisterDynamicStruct(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-0384.md#sym-383365)

<a id="sym-395399"></a>

## FNiagaraEditorModule::GeneratePerfBaselines

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 590 · prototype

```
void FNiagaraEditorModule::GeneratePerfBaselines(TArray<UNiagaraEffectType * > & BaselinesToGenerate)
```

[Разбор связанной реализации](symbols-0384.md#sym-383381)

<a id="sym-395400"></a>

## FNiagaraEditorModule::OnPerfBaselineWindowClosed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorModule.h, строка 591 · prototype

```
void FNiagaraEditorModule::OnPerfBaselineWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

[Разбор связанной реализации](symbols-0384.md#sym-383382)

<a id="sym-395401"></a>

## FNiagaraNamespaceMetadata::FNiagaraNamespaceMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 86 · prototype

```
FNiagaraNamespaceMetadata::FNiagaraNamespaceMetadata()
```

[Разбор связанной реализации](symbols-0384.md#sym-383385)

<a id="sym-395402"></a>

## FNiagaraNamespaceMetadata::FNiagaraNamespaceMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 88 · prototype

```
FNiagaraNamespaceMetadata::FNiagaraNamespaceMetadata(TArray<FName> InNamespaces,FName InRequiredNamespaceModifier=NAME_None)
```

[Разбор связанной реализации](symbols-0384.md#sym-383386)

<a id="sym-395403"></a>

## FNiagaraNamespaceMetadata::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 92 · function

```
bool FNiagaraNamespaceMetadata::operator ==(const FNiagaraNamespaceMetadata & Other) const
```

AST · строки 92–105

```
94 Возвращает Namespaces == Other.Namespaces && RequiredNamespaceModifier == Other.RequiredNamespaceModifier && DisplayName.IdenticalTo(Other.DisplayName) && DisplayNameLong.IdenticalTo(Other.DisplayNameLong) && Description.IdenticalTo(Other.Description) && BackgroundColor == Other.BackgroundColor && ForegroundStyle == Other.ForegroundStyle && SortId == Other.SortId && OptionalNamespaceModifiers == Other.OptionalNamespaceModifiers && Options == Other.Options
```

<a id="sym-395404"></a>

## FNiagaraNamespaceMetadata::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 137 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetDisplayName(FText InDisplayName)
```

Границы Ctags · строки 137–141

```
139 Записывает в DisplayName значение InDisplayName
140 Возвращает *this
```

<a id="sym-395405"></a>

## FNiagaraNamespaceMetadata::SetDisplayNameLong

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 143 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetDisplayNameLong(FText InDisplayNameLong)
```

Границы Ctags · строки 143–147

```
145 Записывает в DisplayNameLong значение InDisplayNameLong
146 Возвращает *this
```

<a id="sym-395406"></a>

## FNiagaraNamespaceMetadata::SetDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 149 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetDescription(FText InDescription)
```

Границы Ctags · строки 149–153

```
151 Записывает в Description значение InDescription
152 Возвращает *this
```

<a id="sym-395407"></a>

## FNiagaraNamespaceMetadata::SetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 155 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetBackgroundColor(FLinearColor InBackgroundColor)
```

Границы Ctags · строки 155–159

```
157 Записывает в BackgroundColor значение InBackgroundColor
158 Возвращает *this
```

<a id="sym-395408"></a>

## FNiagaraNamespaceMetadata::SetForegroundStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 161 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetForegroundStyle(FName InForegroundStyle)
```

Границы Ctags · строки 161–165

```
163 Записывает в ForegroundStyle значение InForegroundStyle
164 Возвращает *this
```

<a id="sym-395409"></a>

## FNiagaraNamespaceMetadata::SetSortId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 167 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetSortId(int32 InSortId)
```

Границы Ctags · строки 167–171

```
169 Записывает в SortId значение InSortId
170 Возвращает *this
```

<a id="sym-395410"></a>

## FNiagaraNamespaceMetadata::AddOptionalNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 173 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::AddOptionalNamespaceModifier(FName InOptionalNamespaceModifier)
```

Границы Ctags · строки 173–177

```
175 Вызывает OptionalNamespaceModifiers.Add(InOptionalNamespaceModifier)
176 Возвращает *this
```

<a id="sym-395411"></a>

## FNiagaraNamespaceMetadata::AddOption

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 179 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::AddOption(ENiagaraNamespaceMetadataOptions Option)
```

Границы Ctags · строки 179–183

```
181 Вызывает Options.Add(Option)
182 Возвращает *this
```

<a id="sym-395412"></a>

## FNiagaraNamespaceMetadata::SetGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 185 · function

```
FNiagaraNamespaceMetadata & FNiagaraNamespaceMetadata::SetGuid(const FGuid & NewGuid)
```

Границы Ctags · строки 185–189

```
187 Записывает в Guid значение NewGuid
188 Возвращает *this
```

<a id="sym-395413"></a>

## FNiagaraNamespaceMetadata::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 191 · function

```
bool FNiagaraNamespaceMetadata::IsValid() const
```

AST · строки 191–191

```
191 Возвращает Namespaces.Num() > 0
```

<a id="sym-395414"></a>

## FNiagaraNamespaceMetadata::GetGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 193 · function

```
const FGuid & FNiagaraNamespaceMetadata::GetGuid() const
```

Границы Ctags · строки 193–193

```
193 Возвращает Guid
```

<a id="sym-395415"></a>

## FNiagaraActionColors::FNiagaraActionColors

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 217 · prototype

```
FNiagaraActionColors::FNiagaraActionColors()
```

[Разбор связанной реализации](symbols-0384.md#sym-383387)

<a id="sym-395416"></a>

## FNiagaraParameterPanelSectionStorage::FNiagaraParameterPanelSectionStorage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 238 · function

```
FNiagaraParameterPanelSectionStorage::FNiagaraParameterPanelSectionStorage()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-395417"></a>

## FNiagaraParameterPanelSectionStorage::FNiagaraParameterPanelSectionStorage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 240 · function

```
FNiagaraParameterPanelSectionStorage::FNiagaraParameterPanelSectionStorage(const FGuid & InGuid)
```

AST · строки 240–243

```
240 Инициализирует — : ParamStorageId(InGuid)
242 Вызывает check(InGuid.IsValid())
```

<a id="sym-395418"></a>

## FNiagaraViewportSharedSettings::FNiagaraViewportSharedSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 258 · function

```
GENERATED_USTRUCT_BODY () FNiagaraViewportSharedSettings::FNiagaraViewportSharedSettings()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-395419"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 336 · function

```
uint32 GetTypeHash(const FNiagaraNamespaceMetadata & NamespaceMetaData)
```

AST · строки 336–339

```
338 Возвращает GetTypeHash(NamespaceMetaData.GetGuid())
```

<a id="sym-395420"></a>

## UNiagaraEditorSettings::GetPlaybackSpeeds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 436 · prototype

```
TArray<float> UNiagaraEditorSettings::GetPlaybackSpeeds() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383407)

<a id="sym-395421"></a>

## UNiagaraEditorSettings::GetAutoCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 439 · prototype

```
bool UNiagaraEditorSettings::GetAutoCompile() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383408)

Комментарий исходника

```
Gets whether or not auto-compile is enabled in the editors.
```

<a id="sym-395422"></a>

## UNiagaraEditorSettings::SetAutoCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 442 · prototype

```
void UNiagaraEditorSettings::SetAutoCompile(bool bInAutoCompile)
```

[Разбор связанной реализации](symbols-0384.md#sym-383409)

Комментарий исходника

```
Sets whether or not auto-compile is enabled in the editors.
```

<a id="sym-395423"></a>

## UNiagaraEditorSettings::GetAutoPlay

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 445 · prototype

```
bool UNiagaraEditorSettings::GetAutoPlay() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383410)

Комментарий исходника

```
Gets whether or not simulations should start playing automatically when the emitter or system editor is opened, or when the data is changed in the editor.
```

<a id="sym-395424"></a>

## UNiagaraEditorSettings::SetAutoPlay

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 448 · prototype

```
void UNiagaraEditorSettings::SetAutoPlay(bool bInAutoPlay)
```

[Разбор связанной реализации](symbols-0384.md#sym-383411)

Комментарий исходника

```
Sets whether or not simulations should start playing automatically when the emitter or system editor is opened, or when the data is changed in the editor.
```

<a id="sym-395425"></a>

## UNiagaraEditorSettings::GetResetSimulationOnChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 451 · prototype

```
bool UNiagaraEditorSettings::GetResetSimulationOnChange() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383412)

Комментарий исходника

```
Gets whether or not the simulation should reset when a value on the emitter or system is changed.
```

<a id="sym-395426"></a>

## UNiagaraEditorSettings::SetResetSimulationOnChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 454 · prototype

```
void UNiagaraEditorSettings::SetResetSimulationOnChange(bool bInResetSimulationOnChange)
```

[Разбор связанной реализации](symbols-0384.md#sym-383413)

Комментарий исходника

```
Sets whether or not the simulation should reset when a value on the emitter or system is changed.
```

<a id="sym-395427"></a>

## UNiagaraEditorSettings::GetResimulateOnChangeWhilePaused

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 457 · prototype

```
bool UNiagaraEditorSettings::GetResimulateOnChangeWhilePaused() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383414)

Комментарий исходника

```
Gets whether or not to rerun the simulation to the current time when making modifications while paused.
```

<a id="sym-395428"></a>

## UNiagaraEditorSettings::SetResimulateOnChangeWhilePaused

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 460 · prototype

```
void UNiagaraEditorSettings::SetResimulateOnChangeWhilePaused(bool bInResimulateOnChangeWhilePaused)
```

[Разбор связанной реализации](symbols-0384.md#sym-383415)

Комментарий исходника

```
Sets whether or not to rerun the simulation to the current time when making modifications while paused.
```

<a id="sym-395429"></a>

## UNiagaraEditorSettings::GetResetDependentSystemsWhenEditingEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 463 · prototype

```
bool UNiagaraEditorSettings::GetResetDependentSystemsWhenEditingEmitters() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383416)

Комментарий исходника

```
Gets whether or not to reset all components that include the system that is currently being reset
```

<a id="sym-395430"></a>

## UNiagaraEditorSettings::SetResetDependentSystemsWhenEditingEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 466 · prototype

```
void UNiagaraEditorSettings::SetResetDependentSystemsWhenEditingEmitters(bool bInResetDependentSystemsWhenEditingEmitters)
```

[Разбор связанной реализации](symbols-0384.md#sym-383417)

Комментарий исходника

```
Sets whether or not to reset all components that include the system that is currently being reset
```

<a id="sym-395431"></a>

## UNiagaraEditorSettings::GetDisplayAdvancedParameterPanelCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 469 · prototype

```
bool UNiagaraEditorSettings::GetDisplayAdvancedParameterPanelCategories() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383418)

Комментарий исходника

```
Gets whether or not to display advanced categories for the parameter panel.
```

<a id="sym-395432"></a>

## UNiagaraEditorSettings::SetDisplayAdvancedParameterPanelCategories

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 472 · prototype

```
void UNiagaraEditorSettings::SetDisplayAdvancedParameterPanelCategories(bool bInDisplayAdvancedParameterPanelCategories)
```

[Разбор связанной реализации](symbols-0384.md#sym-383419)

Комментарий исходника

```
Sets whether or not to display advanced categories for the parameter panel.
```

<a id="sym-395433"></a>

## UNiagaraEditorSettings::GetDisplayAffectedAssetStats

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 474 · prototype

```
bool UNiagaraEditorSettings::GetDisplayAffectedAssetStats() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383421)

<a id="sym-395434"></a>

## UNiagaraEditorSettings::GetAssetStatsSearchLimit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 475 · prototype

```
int32 UNiagaraEditorSettings::GetAssetStatsSearchLimit() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383422)

<a id="sym-395435"></a>

## UNiagaraEditorSettings::IsShowGridInViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 477 · prototype

```
bool UNiagaraEditorSettings::IsShowGridInViewport() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383393)

<a id="sym-395436"></a>

## UNiagaraEditorSettings::SetShowGridInViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 478 · prototype

```
void UNiagaraEditorSettings::SetShowGridInViewport(bool bShowGridInViewport)
```

[Разбор связанной реализации](symbols-0384.md#sym-383394)

<a id="sym-395437"></a>

## UNiagaraEditorSettings::IsShowParticleCountsInViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 480 · prototype

```
bool UNiagaraEditorSettings::IsShowParticleCountsInViewport() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383397)

<a id="sym-395438"></a>

## UNiagaraEditorSettings::SetShowParticleCountsInViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 481 · prototype

```
void UNiagaraEditorSettings::SetShowParticleCountsInViewport(bool bShowParticleCountsInViewport)
```

[Разбор связанной реализации](symbols-0384.md#sym-383398)

<a id="sym-395439"></a>

## UNiagaraEditorSettings::GetDefaultNamespaceMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 483 · prototype

```
FNiagaraNamespaceMetadata UNiagaraEditorSettings::GetDefaultNamespaceMetadata() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383423)

<a id="sym-395440"></a>

## UNiagaraEditorSettings::GetMetaDataForNamespaces

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 484 · prototype

```
FNiagaraNamespaceMetadata UNiagaraEditorSettings::GetMetaDataForNamespaces(TArray<FName> Namespaces) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383424)

<a id="sym-395441"></a>

## UNiagaraEditorSettings::GetMetaDataForId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 485 · prototype

```
FNiagaraNamespaceMetadata UNiagaraEditorSettings::GetMetaDataForId(const FGuid & NamespaceId) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383425)

<a id="sym-395442"></a>

## UNiagaraEditorSettings::GetIdForUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 486 · prototype

```
const FGuid & UNiagaraEditorSettings::GetIdForUsage(ENiagaraScriptUsage Usage) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383426)

<a id="sym-395443"></a>

## UNiagaraEditorSettings::GetAllNamespaceMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 487 · prototype

```
const TArray<FNiagaraNamespaceMetadata> & UNiagaraEditorSettings::GetAllNamespaceMetadata() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383427)

<a id="sym-395444"></a>

## UNiagaraEditorSettings::GetDefaultNamespaceModifierMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 489 · prototype

```
FNiagaraNamespaceMetadata UNiagaraEditorSettings::GetDefaultNamespaceModifierMetadata() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383428)

<a id="sym-395445"></a>

## UNiagaraEditorSettings::GetMetaDataForNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 490 · prototype

```
FNiagaraNamespaceMetadata UNiagaraEditorSettings::GetMetaDataForNamespaceModifier(FName NamespaceModifier) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383429)

<a id="sym-395446"></a>

## UNiagaraEditorSettings::GetAllNamespaceModifierMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 491 · prototype

```
const TArray<FNiagaraNamespaceMetadata> & UNiagaraEditorSettings::GetAllNamespaceModifierMetadata() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383430)

<a id="sym-395447"></a>

## UNiagaraEditorSettings::GetCurveTemplates

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 493 · prototype

```
const TArray<FNiagaraCurveTemplate> & UNiagaraEditorSettings::GetCurveTemplates() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383431)

<a id="sym-395448"></a>

## UNiagaraEditorSettings::GetCategoryName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 496 · prototype

```
FName UNiagaraEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383432)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-395449"></a>

## UNiagaraEditorSettings::GetSectionText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 497 · prototype

```
FText UNiagaraEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383433)

<a id="sym-395450"></a>

## UNiagaraEditorSettings::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 500 · prototype

```
void UNiagaraEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0384.md#sym-383434)

<a id="sym-395451"></a>

## UNiagaraEditorSettings::GetViewportSharedSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 502 · function

```
const FNiagaraViewportSharedSettings & UNiagaraEditorSettings::GetViewportSharedSettings() const
```

Границы Ctags · строки 502–502

```
502 Возвращает ViewportSettings
```

<a id="sym-395452"></a>

## UNiagaraEditorSettings::SetViewportSharedSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 503 · prototype

```
void UNiagaraEditorSettings::SetViewportSharedSettings(const FNiagaraViewportSharedSettings & InViewportSharedSettings)
```

[Разбор связанной реализации](symbols-0384.md#sym-383435)

<a id="sym-395453"></a>

## UNiagaraEditorSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 505 · prototype

```
UNiagaraEditorSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNiagaraEditorSettingsChanged,const FString &,const UNiagaraEditorSettings *)
```

Явное объявление · строки 505–505

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNiagaraEditorSettingsChanged,const FString &,const UNiagaraEditorSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-395454"></a>

## UNiagaraEditorSettings::OnSettingsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 509 · prototype

```
FOnNiagaraEditorSettingsChanged & UNiagaraEditorSettings::OnSettingsChanged()
```

[Разбор связанной реализации](symbols-0384.md#sym-383436)

Комментарий исходника

```
Gets a multicast delegate which is called whenever one of the parameters in this settings object changes.
```

<a id="sym-395455"></a>

## UNiagaraEditorSettings::GetHLSLKeywordReplacementsMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 511 · function

```
const TMap<FString,FString> & UNiagaraEditorSettings::GetHLSLKeywordReplacementsMap() const
```

Границы Ctags · строки 511–511

```
511 Возвращает HLSLKeywordReplacements
```

<a id="sym-395456"></a>

## UNiagaraEditorSettings::GetSourceColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 513 · prototype

```
FLinearColor UNiagaraEditorSettings::GetSourceColor(EScriptSource Source) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383389)

<a id="sym-395457"></a>

## UNiagaraEditorSettings::GetDefaultNoteColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 515 · prototype

```
FLinearColor UNiagaraEditorSettings::GetDefaultNoteColor() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383390)

<a id="sym-395458"></a>

## UNiagaraEditorSettings::FindOrAddParameterPanelSectionStorage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 517 · prototype

```
FNiagaraParameterPanelSectionStorage & UNiagaraEditorSettings::FindOrAddParameterPanelSectionStorage(FGuid PanelSectionId,bool & bOutAdded)
```

[Разбор связанной реализации](symbols-0384.md#sym-383420)

<a id="sym-395459"></a>

## UNiagaraEditorSettings::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 519 · prototype

```
UNiagaraEditorSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsClassAllowed,const UClass *)
```

Явное объявление · строки 519–519

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsClassAllowed,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395460"></a>

## UNiagaraEditorSettings::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 520 · prototype

```
UNiagaraEditorSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsClassPathAllowed,const FTopLevelAssetPath &)
```

Явное объявление · строки 520–520

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsClassPathAllowed,const FTopLevelAssetPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395461"></a>

## UNiagaraEditorSettings::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 521 · prototype

```
UNiagaraEditorSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterAsset,const FTopLevelAssetPath &)
```

Явное объявление · строки 521–521

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterAsset,const FTopLevelAssetPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395462"></a>

## UNiagaraEditorSettings::DECLARE_DELEGATE_ThreeParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 522 · prototype

```
UNiagaraEditorSettings::DECLARE_DELEGATE_ThreeParams(FOnGetExternalTabsForAsset,TSharedRef<FAssetEditorToolkit>,UObject &,TArray<TSharedRef<FWorkflowTabFactory>> &)
```

Явное объявление · строки 522–522

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetExternalTabsForAsset,TSharedRef<FAssetEditorToolkit>,UObject &,TArray<TSharedRef<FWorkflowTabFactory>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-395463"></a>

## UNiagaraEditorSettings::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 523 · prototype

```
UNiagaraEditorSettings::DECLARE_DELEGATE_TwoParams(FOnExternalExtendLayoutForAsset,TSharedRef<FLayoutExtender>,UObject &)
```

Явное объявление · строки 523–523

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExternalExtendLayoutForAsset,TSharedRef<FLayoutExtender>,UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-395464"></a>

## UNiagaraEditorSettings::SetOnIsClassVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 527 · prototype

```
void UNiagaraEditorSettings::SetOnIsClassVisible(const FOnIsClassAllowed & InOnIsClassAllowed)
```

[Разбор связанной реализации](symbols-0384.md#sym-383437)

Комментарий исходника

```
Sets a delegate that allows external code to restrict which features can be used within the niagara editor by filtering which classes are visible in various menus.
A non-visible class might still be referenceable, and can be selected through actions as copy pasting content.
```

<a id="sym-395465"></a>

## UNiagaraEditorSettings::SetOnIsClassReferenceable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 531 · prototype

```
void UNiagaraEditorSettings::SetOnIsClassReferenceable(const FOnIsClassAllowed & InOnIsClassAllowed)
```

[Разбор связанной реализации](symbols-0384.md#sym-383438)

Комментарий исходника

```
Sets a delegate that allows external code to restrict which features can be used within the niagara editor by filtering which classes are actually referenceable.
A referenceable class is considered 'valid' content, but might or might not be visible in menus.
```

<a id="sym-395466"></a>

## UNiagaraEditorSettings::SetOnShouldFilterAssetByClassUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 534 · prototype

```
void UNiagaraEditorSettings::SetOnShouldFilterAssetByClassUsage(const FOnShouldFilterAsset & InOnShouldFilterAssetByClassUsage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383439)

Комментарий исходника

```
Sets a delegate that allows external code to restrict which features can be used within the niagara editor by filtering which assets are allowed.
```

<a id="sym-395467"></a>

## UNiagaraEditorSettings::SetOnShouldFilterAssetInNiagaraAssetBrowser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 537 · prototype

```
void UNiagaraEditorSettings::SetOnShouldFilterAssetInNiagaraAssetBrowser(const FOnShouldFilterAsset & InOnShouldFilterAssetByClassUsage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383440)

Комментарий исходника

```
Sets a delegate that allows external code to restrict what assets will show up in the Niagara Asset Browser.
```

<a id="sym-395468"></a>

## UNiagaraEditorSettings::SetOnGetExternalAssetTabSpawners

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 539 · prototype

```
void UNiagaraEditorSettings::SetOnGetExternalAssetTabSpawners(FOnGetExternalTabsForAsset InOnGetExternalTabsForAsset,FOnExternalExtendLayoutForAsset InOnExternalExtendLayoutForAsset)
```

[Разбор связанной реализации](symbols-0384.md#sym-383441)

<a id="sym-395469"></a>

## UNiagaraEditorSettings::IsVisibleClass

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 542 · prototype

```
bool UNiagaraEditorSettings::IsVisibleClass(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383442)

Комментарий исходника

```
Returns whether or not the supplied class is visible for UI purposes in the current editor context.
```

<a id="sym-395470"></a>

## UNiagaraEditorSettings::IsReferenceableClass

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 545 · prototype

```
bool UNiagaraEditorSettings::IsReferenceableClass(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383443)

Комментарий исходника

```
Returns whether or not the supplied class is valid to be used in the current editor context.
```

<a id="sym-395471"></a>

## UNiagaraEditorSettings::IsVisibleTypeDefinition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 548 · prototype

```
bool UNiagaraEditorSettings::IsVisibleTypeDefinition(const FNiagaraTypeDefinition & InTypeDefinition) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383444)

Комментарий исходника

```
Returns whether or not the supplied niagara type definition can be used in the current editor context.
```

<a id="sym-395472"></a>

## UNiagaraEditorSettings::GetExternalTabSpawnersForAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 550 · prototype

```
void UNiagaraEditorSettings::GetExternalTabSpawnersForAsset(TSharedRef<FAssetEditorToolkit> InHostToolkit,UObject & InAsset,TArray<TSharedRef<FWorkflowTabFactory>> & OutExternalTabSpawners) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383446)

<a id="sym-395473"></a>

## UNiagaraEditorSettings::ExternalExtendLayoutForAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 552 · prototype

```
void UNiagaraEditorSettings::ExternalExtendLayoutForAsset(TSharedRef<FLayoutExtender> InLayoutExtender,UObject & InAsset) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383447)

<a id="sym-395474"></a>

## UNiagaraEditorSettings::CreateClassUsageAssetRegistryTag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 554 · prototype

```
FAssetRegistryTag UNiagaraEditorSettings::CreateClassUsageAssetRegistryTag(const UObject * SourceObject) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383448)

<a id="sym-395475"></a>

## UNiagaraEditorSettings::IsAllowedAssetByClassUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 556 · prototype

```
bool UNiagaraEditorSettings::IsAllowedAssetByClassUsage(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383457)

<a id="sym-395476"></a>

## UNiagaraEditorSettings::IsAllowedAssetObjectByClassUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 557 · prototype

```
bool UNiagaraEditorSettings::IsAllowedAssetObjectByClassUsage(const UObject & InAssetObject) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383458)

<a id="sym-395477"></a>

## UNiagaraEditorSettings::IsAllowedAssetInNiagaraAssetBrowser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 558 · prototype

```
bool UNiagaraEditorSettings::IsAllowedAssetInNiagaraAssetBrowser(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383459)

<a id="sym-395478"></a>

## UNiagaraEditorSettings::GetUpdateStackValuesOnCommitOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 560 · prototype

```
bool UNiagaraEditorSettings::GetUpdateStackValuesOnCommitOnly() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383460)

<a id="sym-395479"></a>

## UNiagaraEditorSettings::GetUseAutoExposure

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 562 · prototype

```
bool UNiagaraEditorSettings::GetUseAutoExposure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-395480"></a>

## UNiagaraEditorSettings::SetUseAutoExposure

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 563 · prototype

```
void UNiagaraEditorSettings::SetUseAutoExposure(bool bInUseAutoExposure)
```

Реализация для этой записи пока не установлена.

<a id="sym-395481"></a>

## UNiagaraEditorSettings::GetExposureValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 565 · prototype

```
float UNiagaraEditorSettings::GetExposureValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-395482"></a>

## UNiagaraEditorSettings::SetAutoExposureValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 566 · prototype

```
void UNiagaraEditorSettings::SetAutoExposureValue(bool bInUseAutoExposure)
```

Реализация для этой записи пока не установлена.

<a id="sym-395483"></a>

## UNiagaraEditorSettings::GetForceSilentLoadingOfCachedAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 568 · function

```
bool UNiagaraEditorSettings::GetForceSilentLoadingOfCachedAssets() const
```

AST · строки 568–568

```
568 Возвращает bForceSilentLoadingOfCachedAssets
```

<a id="sym-395484"></a>

## UNiagaraEditorSettings::GetScriptEditorZoomLimitHandling

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 570 · prototype

```
EGraphZoomLimitHandling UNiagaraEditorSettings::GetScriptEditorZoomLimitHandling() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383451)

<a id="sym-395485"></a>

## UNiagaraEditorSettings::IsCurveInputSnapEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 572 · prototype

```
bool UNiagaraEditorSettings::IsCurveInputSnapEnabled() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383452)

<a id="sym-395486"></a>

## UNiagaraEditorSettings::IsCurveOutputSnapEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 573 · prototype

```
bool UNiagaraEditorSettings::IsCurveOutputSnapEnabled() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383453)

<a id="sym-395487"></a>

## UNiagaraEditorSettings::SetCurveInputSnapEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 574 · prototype

```
void UNiagaraEditorSettings::SetCurveInputSnapEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0384.md#sym-383454)

<a id="sym-395488"></a>

## UNiagaraEditorSettings::SetCurveOutputSnapEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 575 · prototype

```
void UNiagaraEditorSettings::SetCurveOutputSnapEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0384.md#sym-383455)

<a id="sym-395489"></a>

## UNiagaraEditorSettings::IsAllowedObjectByClassUsageInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 578 · prototype

```
bool UNiagaraEditorSettings::IsAllowedObjectByClassUsageInternal(const UObject & InObject,TSet<const UObject * > & CheckedObjects) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383456)

<a id="sym-395490"></a>

## UNiagaraEditorSettings::IsAllowedAssetObjectByClassUsageInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 579 · prototype

```
bool UNiagaraEditorSettings::IsAllowedAssetObjectByClassUsageInternal(const UObject & InAssetObject,TSet<const UObject * > & CheckedAssetObjects) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383450)

<a id="sym-395491"></a>

## UNiagaraEditorSettings::SetupNamespaceMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 581 · prototype

```
void UNiagaraEditorSettings::SetupNamespaceMetadata()
```

[Разбор связанной реализации](symbols-0384.md#sym-383391)

<a id="sym-395492"></a>

## UNiagaraEditorSettings::BuildCachedPlaybackSpeeds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 582 · prototype

```
void UNiagaraEditorSettings::BuildCachedPlaybackSpeeds() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383392)

<a id="sym-395493"></a>

## UNiagaraEditorSettings::ShouldTrackClassUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 583 · prototype

```
bool UNiagaraEditorSettings::ShouldTrackClassUsage(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383445)

<a id="sym-395494"></a>

## UNiagaraEditorSettings::IsShowInstructionsCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 677 · prototype

```
bool UNiagaraEditorSettings::IsShowInstructionsCount() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383395)

<a id="sym-395495"></a>

## UNiagaraEditorSettings::SetShowInstructionsCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 678 · prototype

```
void UNiagaraEditorSettings::SetShowInstructionsCount(bool bShowInstructionsCount)
```

[Разбор связанной реализации](symbols-0384.md#sym-383396)

<a id="sym-395496"></a>

## UNiagaraEditorSettings::IsShowEmitterExecutionOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 679 · prototype

```
bool UNiagaraEditorSettings::IsShowEmitterExecutionOrder() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383399)

<a id="sym-395497"></a>

## UNiagaraEditorSettings::SetShowEmitterExecutionOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 680 · prototype

```
void UNiagaraEditorSettings::SetShowEmitterExecutionOrder(bool bShowEmitterExecutionOrder)
```

[Разбор связанной реализации](symbols-0384.md#sym-383400)

<a id="sym-395498"></a>

## UNiagaraEditorSettings::IsShowGpuTickInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 681 · prototype

```
bool UNiagaraEditorSettings::IsShowGpuTickInformation() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383401)

<a id="sym-395499"></a>

## UNiagaraEditorSettings::SetShowGpuTickInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 682 · prototype

```
void UNiagaraEditorSettings::SetShowGpuTickInformation(bool bShowGpuTickInformation)
```

[Разбор связанной реализации](symbols-0384.md#sym-383402)

<a id="sym-395500"></a>

## UNiagaraEditorSettings::IsShowMemoryInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 683 · prototype

```
bool UNiagaraEditorSettings::IsShowMemoryInfo() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383403)

<a id="sym-395501"></a>

## UNiagaraEditorSettings::SetShowMemoryInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 684 · prototype

```
void UNiagaraEditorSettings::SetShowMemoryInfo(bool bInShowInfo)
```

[Разбор связанной реализации](symbols-0384.md#sym-383404)

<a id="sym-395502"></a>

## UNiagaraEditorSettings::IsShowStatelessInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 685 · prototype

```
bool UNiagaraEditorSettings::IsShowStatelessInfo() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383405)

<a id="sym-395503"></a>

## UNiagaraEditorSettings::SetShowStatelessInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorSettings.h, строка 686 · prototype

```
void UNiagaraEditorSettings::SetShowStatelessInfo(bool bInShowInfo)
```

[Разбор связанной реализации](symbols-0384.md#sym-383406)

<a id="sym-395504"></a>

## FNiagaraEditorStyle::Register

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 11 · prototype

```
void FNiagaraEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0384.md#sym-383467)

<a id="sym-395505"></a>

## FNiagaraEditorStyle::Unregister

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 12 · prototype

```
void FNiagaraEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0384.md#sym-383468)

<a id="sym-395506"></a>

## FNiagaraEditorStyle::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 13 · prototype

```
void FNiagaraEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0384.md#sym-383469)

<a id="sym-395507"></a>

## FNiagaraEditorStyle::ReloadTextures

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 16 · prototype

```
void FNiagaraEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0384.md#sym-383503)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-395508"></a>

## FNiagaraEditorStyle::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 19 · prototype

```
const FNiagaraEditorStyle & FNiagaraEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0384.md#sym-383504)

Комментарий исходника

```
@return The Slate style set for niagara editor widgets
```

<a id="sym-395509"></a>

## FNiagaraEditorStyle::ReinitializeStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 21 · prototype

```
void FNiagaraEditorStyle::ReinitializeStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383505)

<a id="sym-395510"></a>

## FNiagaraEditorStyle::FNiagaraEditorStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 24 · prototype

```
FNiagaraEditorStyle::FNiagaraEditorStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383501)

<a id="sym-395511"></a>

## FNiagaraEditorStyle::InitStats

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 25 · prototype

```
void FNiagaraEditorStyle::InitStats()
```

[Разбор связанной реализации](symbols-0384.md#sym-383470)

<a id="sym-395512"></a>

## FNiagaraEditorStyle::InitAssetPicker

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 26 · prototype

```
void FNiagaraEditorStyle::InitAssetPicker()
```

[Разбор связанной реализации](symbols-0384.md#sym-383471)

<a id="sym-395513"></a>

## FNiagaraEditorStyle::InitActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 27 · prototype

```
void FNiagaraEditorStyle::InitActionMenu()
```

[Разбор связанной реализации](symbols-0384.md#sym-383472)

<a id="sym-395514"></a>

## FNiagaraEditorStyle::InitEmitterHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 28 · prototype

```
void FNiagaraEditorStyle::InitEmitterHeader()
```

[Разбор связанной реализации](symbols-0384.md#sym-383473)

<a id="sym-395515"></a>

## FNiagaraEditorStyle::InitParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 29 · prototype

```
void FNiagaraEditorStyle::InitParameters()
```

[Разбор связанной реализации](symbols-0384.md#sym-383474)

<a id="sym-395516"></a>

## FNiagaraEditorStyle::InitParameterMapView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 30 · prototype

```
void FNiagaraEditorStyle::InitParameterMapView()
```

[Разбор связанной реализации](symbols-0384.md#sym-383475)

<a id="sym-395517"></a>

## FNiagaraEditorStyle::InitCodeView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 31 · prototype

```
void FNiagaraEditorStyle::InitCodeView()
```

[Разбор связанной реализации](symbols-0384.md#sym-383476)

<a id="sym-395518"></a>

## FNiagaraEditorStyle::InitSelectedEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 32 · prototype

```
void FNiagaraEditorStyle::InitSelectedEmitter()
```

[Разбор связанной реализации](symbols-0384.md#sym-383477)

<a id="sym-395519"></a>

## FNiagaraEditorStyle::InitToolbarIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 33 · prototype

```
void FNiagaraEditorStyle::InitToolbarIcons()
```

[Разбор связанной реализации](symbols-0384.md#sym-383478)

<a id="sym-395520"></a>

## FNiagaraEditorStyle::InitTabIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 34 · prototype

```
void FNiagaraEditorStyle::InitTabIcons()
```

[Разбор связанной реализации](symbols-0384.md#sym-383496)

<a id="sym-395521"></a>

## FNiagaraEditorStyle::InitIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 35 · prototype

```
void FNiagaraEditorStyle::InitIcons()
```

[Разбор связанной реализации](symbols-0384.md#sym-383479)

<a id="sym-395522"></a>

## FNiagaraEditorStyle::InitTextStyles

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 36 · prototype

```
void FNiagaraEditorStyle::InitTextStyles()
```

[Разбор связанной реализации](symbols-0384.md#sym-383480)

<a id="sym-395523"></a>

## FNiagaraEditorStyle::InitOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 37 · prototype

```
void FNiagaraEditorStyle::InitOverview()
```

[Разбор связанной реализации](symbols-0384.md#sym-383481)

<a id="sym-395524"></a>

## FNiagaraEditorStyle::InitViewportStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 38 · prototype

```
void FNiagaraEditorStyle::InitViewportStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383482)

<a id="sym-395525"></a>

## FNiagaraEditorStyle::InitEmitterDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 39 · prototype

```
void FNiagaraEditorStyle::InitEmitterDetails()
```

[Разбор связанной реализации](symbols-0384.md#sym-383483)

<a id="sym-395526"></a>

## FNiagaraEditorStyle::InitAssetColors

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 40 · prototype

```
void FNiagaraEditorStyle::InitAssetColors()
```

[Разбор связанной реализации](symbols-0384.md#sym-383484)

<a id="sym-395527"></a>

## FNiagaraEditorStyle::InitThumbnails

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 41 · prototype

```
void FNiagaraEditorStyle::InitThumbnails()
```

[Разбор связанной реализации](symbols-0384.md#sym-383485)

<a id="sym-395528"></a>

## FNiagaraEditorStyle::InitClassIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 42 · prototype

```
void FNiagaraEditorStyle::InitClassIcon()
```

[Разбор связанной реализации](symbols-0384.md#sym-383486)

<a id="sym-395529"></a>

## FNiagaraEditorStyle::InitStackIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 43 · prototype

```
void FNiagaraEditorStyle::InitStackIcons()
```

[Разбор связанной реализации](symbols-0384.md#sym-383487)

<a id="sym-395530"></a>

## FNiagaraEditorStyle::InitStackWidgets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 44 · prototype

```
void FNiagaraEditorStyle::InitStackWidgets()
```

[Разбор связанной реализации](symbols-0384.md#sym-383488)

<a id="sym-395531"></a>

## FNiagaraEditorStyle::InitNiagaraSequence

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 45 · prototype

```
void FNiagaraEditorStyle::InitNiagaraSequence()
```

[Разбор связанной реализации](symbols-0384.md#sym-383489)

<a id="sym-395532"></a>

## FNiagaraEditorStyle::InitPlatformSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 46 · prototype

```
void FNiagaraEditorStyle::InitPlatformSet()
```

[Разбор связанной реализации](symbols-0384.md#sym-383490)

<a id="sym-395533"></a>

## FNiagaraEditorStyle::InitDropTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 47 · prototype

```
void FNiagaraEditorStyle::InitDropTarget()
```

[Разбор связанной реализации](symbols-0384.md#sym-383491)

<a id="sym-395534"></a>

## FNiagaraEditorStyle::InitScriptGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 48 · prototype

```
void FNiagaraEditorStyle::InitScriptGraph()
```

[Разбор связанной реализации](symbols-0384.md#sym-383492)

<a id="sym-395535"></a>

## FNiagaraEditorStyle::InitDebuggerStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 49 · prototype

```
void FNiagaraEditorStyle::InitDebuggerStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383493)

<a id="sym-395536"></a>

## FNiagaraEditorStyle::InitBakerStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 50 · prototype

```
void FNiagaraEditorStyle::InitBakerStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383494)

<a id="sym-395537"></a>

## FNiagaraEditorStyle::InitCommonColors

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 51 · prototype

```
void FNiagaraEditorStyle::InitCommonColors()
```

[Разбор связанной реализации](symbols-0384.md#sym-383495)

<a id="sym-395538"></a>

## FNiagaraEditorStyle::InitOutlinerStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 52 · prototype

```
void FNiagaraEditorStyle::InitOutlinerStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383497)

<a id="sym-395539"></a>

## FNiagaraEditorStyle::InitScalabilityColors

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 53 · prototype

```
void FNiagaraEditorStyle::InitScalabilityColors()
```

[Разбор связанной реализации](symbols-0384.md#sym-383498)

<a id="sym-395540"></a>

## FNiagaraEditorStyle::InitScalabilityIcons

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 54 · prototype

```
void FNiagaraEditorStyle::InitScalabilityIcons()
```

[Разбор связанной реализации](symbols-0384.md#sym-383499)

<a id="sym-395541"></a>

## FNiagaraEditorStyle::InitScratchStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 55 · prototype

```
void FNiagaraEditorStyle::InitScratchStyle()
```

[Разбор связанной реализации](symbols-0384.md#sym-383502)

<a id="sym-395542"></a>

## FNiagaraEditorStyle::InitSimCacheEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorStyle.h, строка 56 · prototype

```
void FNiagaraEditorStyle::InitSimCacheEditor()
```

[Разбор связанной реализации](symbols-0384.md#sym-383500)

<a id="sym-395543"></a>

## FNiagaraShaderQueueTickable::ProcessQueue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorTickables.h, строка 12 · prototype

```
void FNiagaraShaderQueueTickable::ProcessQueue()
```

[Разбор связанной реализации](symbols-0385.md#sym-384490)

<a id="sym-395544"></a>

## FNiagaraShaderQueueTickable::GetTickableTickType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorTickables.h, строка 14 · function

```
ETickableTickType FNiagaraShaderQueueTickable::GetTickableTickType() const
```

AST · строки 14–17

```
16 Возвращает ETickableTickType::Always
```

<a id="sym-395545"></a>

## FNiagaraShaderQueueTickable::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorTickables.h, строка 19 · prototype

```
void FNiagaraShaderQueueTickable::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0385.md#sym-384491)

<a id="sym-395546"></a>

## FNiagaraShaderQueueTickable::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorTickables.h, строка 21 · function

```
TStatId FNiagaraShaderQueueTickable::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraShaderQueueTickable, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraShaderQueueTickable, STATGROUP_Tickables)
```

<a id="sym-395547"></a>

## FNiagaraEditorUtilities::SetsMatch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 77 · function

```
bool FNiagaraEditorUtilities::SetsMatch(const TSet<ElementType> & SetA,const TSet<ElementType> & SetB)
```

AST · строки 77–93

```
79 Если (SetA.Num() != SetB.Num())
81   Возвращает false
84 Перебор — for (ElementType SetItemA : SetA)
86   Если (SetB.Contains(SetItemA) == false)
88     Возвращает false
92 Возвращает true
```

<a id="sym-395548"></a>

## FNiagaraEditorUtilities::ArrayMatchesSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 98 · function

```
bool FNiagaraEditorUtilities::ArrayMatchesSet(const TArray<ElementType> & Array,const TSet<ElementType> & Set)
```

AST · строки 98–114

```
100 Если (Array.Num() != Set.Num())
102   Возвращает false
105 Перебор — for (ElementType ArrayItem : Array)
107   Если (Set.Contains(ArrayItem) == false)
109     Возвращает false
113 Возвращает true
```

<a id="sym-395549"></a>

## FNiagaraEditorUtilities::GetSystemConstantNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 117 · prototype

```
TSet<FName> FNiagaraEditorUtilities::GetSystemConstantNames()
```

[Разбор связанной реализации](symbols-0384.md#sym-383506)

Комментарий исходника

```
Gets a set of the system constant names.
```

<a id="sym-395550"></a>

## FNiagaraEditorUtilities::ResetVariableToDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 120 · prototype

```
void FNiagaraEditorUtilities::ResetVariableToDefaultValue(FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0384.md#sym-383508)

Комментарий исходника

```
Resets the variables value to default, either based on the struct, or if available through registered type utilities.
```

<a id="sym-395551"></a>

## FNiagaraEditorUtilities::GetTypeDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 123 · prototype

```
void FNiagaraEditorUtilities::GetTypeDefaultValue(const FNiagaraTypeDefinition & Type,TArray<uint8> & DefaultData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383507)

Комментарий исходника

```
Fills DefaultData with the types default, either based on the struct, or if available through registered type utilities.
```

<a id="sym-395552"></a>

## FNiagaraEditorUtilities::InitializeParameterInputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 126 · prototype

```
void FNiagaraEditorUtilities::InitializeParameterInputNode(UNiagaraNodeInput & InputNode,const FNiagaraTypeDefinition & Type,const UNiagaraGraph * Graph,FName InputName=FName (TEXT ("NewInput")))
```

[Разбор связанной реализации](symbols-0384.md#sym-383509)

Комментарий исходника

```
Sets up a niagara input node for parameter usage.
```

<a id="sym-395553"></a>

## FNiagaraEditorUtilities::WriteTextFileToDisk

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 129 · prototype

```
void FNiagaraEditorUtilities::WriteTextFileToDisk(FString SaveDirectory,FString FileName,FString TextToSave,bool bAllowOverwriting=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383512)

Комментарий исходника

```
Writes text to a specified location on disk.
```

<a id="sym-395554"></a>

## FNiagaraEditorUtilities::GatherChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 132 · prototype

```
void FNiagaraEditorUtilities::GatherChangeIds(UNiagaraEmitter & Emitter,TMap<FGuid,FGuid> & ChangeIds,const FString & InDebugName,bool bWriteToLogDir=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383515)

Комментарий исходника

```
Gathers up the change Id's and optionally writes them to disk.
```

<a id="sym-395555"></a>

## FNiagaraEditorUtilities::GatherChangeIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 133 · prototype

```
void FNiagaraEditorUtilities::GatherChangeIds(UNiagaraGraph & Graph,TMap<FGuid,FGuid> & ChangeIds,const FString & InDebugName,bool bWriteToLogDir=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383516)

<a id="sym-395556"></a>

## FNiagaraEditorUtilities::FGetParameterVariablesFromSystemOptions::FGetParameterVariablesFromSystemOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 138 · function

```
FNiagaraEditorUtilities::FGetParameterVariablesFromSystemOptions::FGetParameterVariablesFromSystemOptions()
```

AST · строки 138–142

```
139 Инициализирует — : bIncludeStructParameters(true) , bIncludeDataInterfaceParameters(true)
141 Пустое тело функции.
```

<a id="sym-395557"></a>

## FNiagaraEditorUtilities::GetParameterVariablesFromSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 149 · prototype

```
void FNiagaraEditorUtilities::GetParameterVariablesFromSystem(UNiagaraSystem & System,TArray<FNiagaraVariable> & ParameterVariables,FGetParameterVariablesFromSystemOptions Options=FGetParameterVariablesFromSystemOptions ())
```

Комментарий исходника

```
Gets the niagara variables for the input parameters on a niagara System.
```

<a id="sym-395558"></a>

## FNiagaraEditorUtilities::FixUpPastedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 152 · prototype

```
void FNiagaraEditorUtilities::FixUpPastedNodes(UEdGraph * Graph,TSet<UEdGraphNode * > PastedNodes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383511)

Комментарий исходника

```
Helper to clean up copy & pasted graphs.
```

<a id="sym-395559"></a>

## FNiagaraEditorUtilities::StatusToText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 155 · prototype

```
FText FNiagaraEditorUtilities::StatusToText(ENiagaraScriptCompileStatus Status)
```

[Разбор связанной реализации](symbols-0384.md#sym-383517)

Комментарий исходника

```
Helper to convert compile status to text.
```

<a id="sym-395560"></a>

## FNiagaraEditorUtilities::UnionCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 158 · prototype

```
ENiagaraScriptCompileStatus FNiagaraEditorUtilities::UnionCompileStatus(const ENiagaraScriptCompileStatus & StatusA,const ENiagaraScriptCompileStatus & StatusB)
```

[Разбор связанной реализации](symbols-0384.md#sym-383518)

Комментарий исходника

```
Helper method to union two distinct compiler statuses.
```

<a id="sym-395561"></a>

## FNiagaraEditorUtilities::DataMatches

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 161 · prototype

```
bool FNiagaraEditorUtilities::DataMatches(const FNiagaraVariable & Variable,const FStructOnScope & StructOnScope)
```

[Разбор связанной реализации](symbols-0384.md#sym-383519)

Комментарий исходника

```
Returns whether the data in a niagara variable and a struct on scope match
```

<a id="sym-395562"></a>

## FNiagaraEditorUtilities::DataMatches

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 164 · prototype

```
bool FNiagaraEditorUtilities::DataMatches(const FNiagaraVariable & VariableA,const FNiagaraVariable & VariableB)
```

[Разбор связанной реализации](symbols-0384.md#sym-383520)

Комментарий исходника

```
Returns whether the data in two niagara variables match.
```

<a id="sym-395563"></a>

## FNiagaraEditorUtilities::DataMatches

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 167 · prototype

```
bool FNiagaraEditorUtilities::DataMatches(const FStructOnScope & StructOnScopeA,const FStructOnScope & StructOnScopeB)
```

[Разбор связанной реализации](symbols-0384.md#sym-383521)

Комментарий исходника

```
Returns whether the data in two structs on scope matches.
```

<a id="sym-395564"></a>

## FNiagaraEditorUtilities::CopyDataTo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 169 · prototype

```
void FNiagaraEditorUtilities::CopyDataTo(FStructOnScope & DestinationStructOnScope,const FStructOnScope & SourceStructOnScope,bool bCheckTypes=true)
```

[Разбор связанной реализации](symbols-0384.md#sym-383522)

<a id="sym-395565"></a>

## FNiagaraEditorUtilities::CreateInlineErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 171 · prototype

```
TSharedPtr<SWidget> FNiagaraEditorUtilities::CreateInlineErrorText(TAttribute<FText> ErrorMessage,TAttribute<FText> ErrorTooltip)
```

[Разбор связанной реализации](symbols-0384.md#sym-383523)

<a id="sym-395566"></a>

## FNiagaraEditorUtilities::CompileExistingEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 173 · prototype

```
void FNiagaraEditorUtilities::CompileExistingEmitters(const TArray<FVersionedNiagaraEmitter> & AffectedEmitters)
```

[Разбор связанной реализации](symbols-0384.md#sym-383524)

<a id="sym-395567"></a>

## FNiagaraEditorUtilities::TryGetEventDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 175 · prototype

```
bool FNiagaraEditorUtilities::TryGetEventDisplayName(UNiagaraEmitter * Emitter,FGuid EventUsageId,FText & OutEventDisplayName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383525)

<a id="sym-395568"></a>

## FNiagaraEditorUtilities::IsCompilableAssetClass

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 177 · prototype

```
bool FNiagaraEditorUtilities::IsCompilableAssetClass(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0384.md#sym-383526)

<a id="sym-395569"></a>

## FNiagaraEditorUtilities::GetVariableTypeCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 179 · prototype

```
FText FNiagaraEditorUtilities::GetVariableTypeCategory(const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0384.md#sym-383527)

<a id="sym-395570"></a>

## FNiagaraEditorUtilities::GetTypeDefinitionCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 181 · prototype

```
FText FNiagaraEditorUtilities::GetTypeDefinitionCategory(const FNiagaraTypeDefinition & TypeDefinition)
```

[Разбор связанной реализации](symbols-0384.md#sym-383528)

<a id="sym-395571"></a>

## FNiagaraEditorUtilities::AreTypesAssignable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 183 · prototype

```
bool FNiagaraEditorUtilities::AreTypesAssignable(const FNiagaraTypeDefinition & FromType,const FNiagaraTypeDefinition & ToType)
```

[Разбор связанной реализации](symbols-0384.md#sym-383529)

<a id="sym-395572"></a>

## FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 185 · prototype

```
void FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty(TArray<UObject * > InObjects)
```

[Разбор связанной реализации](symbols-0384.md#sym-383530)

<a id="sym-395573"></a>

## FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 186 · prototype

```
void FNiagaraEditorUtilities::MarkDependentCompilableAssetsDirty(const TArray<FAssetData> & InAssets)
```

[Разбор связанной реализации](symbols-0384.md#sym-383531)

<a id="sym-395574"></a>

## FNiagaraEditorUtilities::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 188 · prototype

```
void FNiagaraEditorUtilities::ResolveNumerics(UNiagaraGraph * SourceGraph,bool bForceParametersToResolveNumerics,TArray<FNiagaraVariable> & ChangedNumericParams)
```

[Разбор связанной реализации](symbols-0384.md#sym-383542)

<a id="sym-395575"></a>

## FNiagaraEditorUtilities::FixUpNumericPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 190 · prototype

```
void FNiagaraEditorUtilities::FixUpNumericPins(const UEdGraphSchema_Niagara * Schema,UNiagaraNode * Node)
```

[Разбор связанной реализации](symbols-0384.md#sym-383534)

<a id="sym-395576"></a>

## FNiagaraEditorUtilities::SetStaticSwitchConstants

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 192 · prototype

```
void FNiagaraEditorUtilities::SetStaticSwitchConstants(UNiagaraGraph * Graph,TArrayView<UEdGraphPin * const> CallInputs,const FCompileConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0384.md#sym-383536)

<a id="sym-395577"></a>

## FNiagaraEditorUtilities::ResolveConstantValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 194 · prototype

```
bool FNiagaraEditorUtilities::ResolveConstantValue(UEdGraphPin * Pin,int32 & Value)
```

[Разбор связанной реализации](symbols-0384.md#sym-383537)

<a id="sym-395578"></a>

## FNiagaraEditorUtilities::StaticSwitchDefaultIntToStructOnScope

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 196 · prototype

```
TSharedPtr<FStructOnScope> FNiagaraEditorUtilities::StaticSwitchDefaultIntToStructOnScope(int32 InStaticSwitchDefaultValue,FNiagaraTypeDefinition InSwitchType)
```

[Разбор связанной реализации](symbols-0384.md#sym-383538)

<a id="sym-395579"></a>

## FNiagaraEditorUtilities::PreprocessFunctionGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 198 · prototype

```
void FNiagaraEditorUtilities::PreprocessFunctionGraph(const UEdGraphSchema_Niagara * Schema,UNiagaraGraph * Graph,TArrayView<UEdGraphPin * const> CallInputs,TArrayView<UEdGraphPin * const> CallOutputs,ENiagaraScriptUsage ScriptUsage,const FCompileConstantResolver & ConstantResolver)
```

[Разбор связанной реализации](symbols-0384.md#sym-383543)

<a id="sym-395580"></a>

## FNiagaraEditorUtilities::PODPropertyAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 200 · prototype

```
bool FNiagaraEditorUtilities::PODPropertyAppendCompileHash(const void * Container,FProperty * Property,FStringView PropertyName,struct FNiagaraCompileHashVisitor * InVisitor)
```

[Разбор связанной реализации](symbols-0384.md#sym-383513)

<a id="sym-395581"></a>

## FNiagaraEditorUtilities::NestedPropertiesAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 201 · prototype

```
bool FNiagaraEditorUtilities::NestedPropertiesAppendCompileHash(const void * Container,const UStruct * Struct,EFieldIteratorFlags::SuperClassFlags IteratorFlags,FStringView BaseName,struct FNiagaraCompileHashVisitor * InVisitor)
```

[Разбор связанной реализации](symbols-0384.md#sym-383514)

<a id="sym-395582"></a>

## FNiagaraEditorUtilities::FGetFilteredScriptAssetsOptions::FGetFilteredScriptAssetsOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 217 · function

```
FNiagaraEditorUtilities::FGetFilteredScriptAssetsOptions::FGetFilteredScriptAssetsOptions()
```

AST · строки 217–224

```
218 Инициализирует — : ScriptUsageToInclude(ENiagaraScriptUsage::Module) , TargetUsageToMatch() , bIncludeDeprecatedScripts(false) , bIncludeNonLibraryScripts(false) , SuggestedFiltering(NoFiltering)
223 Пустое тело функции.
```

<a id="sym-395583"></a>

## FNiagaraEditorUtilities::GetFilteredScriptAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 233 · prototype

```
void FNiagaraEditorUtilities::GetFilteredScriptAssets(FGetFilteredScriptAssetsOptions InFilter,TArray<FAssetData> & OutFilteredScriptAssets)
```

[Разбор связанной реализации](symbols-0384.md#sym-383546)

<a id="sym-395584"></a>

## FNiagaraEditorUtilities::GetScriptOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 235 · prototype

```
UNiagaraNodeOutput * FNiagaraEditorUtilities::GetScriptOutputNode(UNiagaraScript & Script)
```

[Разбор связанной реализации](symbols-0384.md#sym-383547)

<a id="sym-395585"></a>

## FNiagaraEditorUtilities::GetScriptFromSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 237 · prototype

```
UNiagaraScript * FNiagaraEditorUtilities::GetScriptFromSystem(UNiagaraSystem & System,FGuid EmitterHandleId,ENiagaraScriptUsage Usage,FGuid UsageId)
```

[Разбор связанной реализации](symbols-0384.md#sym-383548)

<a id="sym-395586"></a>

## FNiagaraEditorUtilities::GetEmitterHandleForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 246 · prototype

```
const FNiagaraEmitterHandle * FNiagaraEditorUtilities::GetEmitterHandleForEmitter(UNiagaraSystem & System,const FVersionedNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383550)

Комментарий исходника

```
Gets an emitter handle from a system and an owned emitter.  This handle will become invalid if emitters are added or
removed from the system, so in general this value should not be cached across frames.
@param System The source system which owns the emitter handles.
@param The emitter to search for in the system.
@returns The emitter handle for the supplied emitter, or nullptr if the emitter isn't owned by this system.
```

<a id="sym-395587"></a>

## FNiagaraEditorUtilities::GetScriptAssetVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 248 · prototype

```
ENiagaraScriptLibraryVisibility FNiagaraEditorUtilities::GetScriptAssetVisibility(const FAssetData & ScriptAssetData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383552)

<a id="sym-395588"></a>

## FNiagaraEditorUtilities::GetIsInheritableFromAssetRegistryTags

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 250 · prototype

```
bool FNiagaraEditorUtilities::GetIsInheritableFromAssetRegistryTags(const FAssetData & AssetData,bool & bUseInheritance)
```

[Разбор связанной реализации](symbols-0384.md#sym-383553)

<a id="sym-395589"></a>

## FNiagaraEditorUtilities::GetTemplateSpecificationFromTag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 253 · prototype

```
bool FNiagaraEditorUtilities::GetTemplateSpecificationFromTag(const FAssetData & Data,ENiagaraScriptTemplateSpecification & OutTemplateSpecification)
```

[Разбор связанной реализации](symbols-0384.md#sym-383555)

Комментарий исходника

```
Used instead of reading the template tag directly for backwards compatibility reasons when changing from a bool template specifier to an enum
```

<a id="sym-395590"></a>

## FNiagaraEditorUtilities::IsScriptAssetInLibrary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 255 · prototype

```
bool FNiagaraEditorUtilities::IsScriptAssetInLibrary(const FAssetData & ScriptAssetData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383556)

<a id="sym-395591"></a>

## FNiagaraEditorUtilities::IsEnginePluginAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 257 · prototype

```
bool FNiagaraEditorUtilities::IsEnginePluginAsset(const FTopLevelAssetPath & InTopLevelAssetPath)
```

[Разбор связанной реализации](symbols-0384.md#sym-383557)

<a id="sym-395592"></a>

## FNiagaraEditorUtilities::GetWeightForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 259 · prototype

```
int32 FNiagaraEditorUtilities::GetWeightForItem(const TSharedPtr<FNiagaraMenuAction_Generic> & Item,FName FavoriteActionsProfile,const TArray<FString> & FilterTerms)
```

[Разбор связанной реализации](symbols-0384.md#sym-383558)

<a id="sym-395593"></a>

## FNiagaraEditorUtilities::DoesItemMatchFilterText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 261 · prototype

```
bool FNiagaraEditorUtilities::DoesItemMatchFilterText(const FText & FilterText,const TSharedPtr<FNiagaraMenuAction_Generic> & Item)
```

[Разбор связанной реализации](symbols-0384.md#sym-383562)

<a id="sym-395594"></a>

## FNiagaraEditorUtilities::GetScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 263 · prototype

```
TTuple<EScriptSource,FText> FNiagaraEditorUtilities::GetScriptSource(const FAssetData & ScriptAssetData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383563)

<a id="sym-395595"></a>

## FNiagaraEditorUtilities::GetScriptSourceColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 265 · prototype

```
FLinearColor FNiagaraEditorUtilities::GetScriptSourceColor(EScriptSource ScriptSourceData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383565)

<a id="sym-395596"></a>

## FNiagaraEditorUtilities::FormatScriptName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 267 · prototype

```
FText FNiagaraEditorUtilities::FormatScriptName(FName Name,bool bIsInLibrary)
```

[Разбор связанной реализации](symbols-0384.md#sym-383566)

<a id="sym-395597"></a>

## FNiagaraEditorUtilities::FormatScriptDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 269 · prototype

```
FText FNiagaraEditorUtilities::FormatScriptDescription(FText Description,const FSoftObjectPath & Path,bool bIsInLibrary)
```

[Разбор связанной реализации](symbols-0384.md#sym-383567)

<a id="sym-395598"></a>

## FNiagaraEditorUtilities::FormatVariableDescription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 271 · prototype

```
FText FNiagaraEditorUtilities::FormatVariableDescription(FText Description,FText Name,FText Type)
```

[Разбор связанной реализации](symbols-0384.md#sym-383568)

<a id="sym-395599"></a>

## FNiagaraEditorUtilities::ResetSystemsThatReferenceSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 273 · prototype

```
void FNiagaraEditorUtilities::ResetSystemsThatReferenceSystemViewModel(const FNiagaraSystemViewModel & ReferencedSystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383569)

<a id="sym-395600"></a>

## FNiagaraEditorUtilities::GetComponentsThatReferenceSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 275 · prototype

```
TArray<UNiagaraComponent * > FNiagaraEditorUtilities::GetComponentsThatReferenceSystem(const UNiagaraSystem & ReferencedSystem)
```

[Разбор связанной реализации](symbols-0384.md#sym-383570)

<a id="sym-395601"></a>

## FNiagaraEditorUtilities::GetComponentsThatReferenceSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 277 · prototype

```
TArray<UNiagaraComponent * > FNiagaraEditorUtilities::GetComponentsThatReferenceSystemViewModel(const FNiagaraSystemViewModel & ReferencedSystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383571)

<a id="sym-395602"></a>

## FNiagaraEditorUtilities::AddEmitterToSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 279 · prototype

```
const FGuid FNiagaraEditorUtilities::AddEmitterToSystem(UNiagaraSystem & InSystem,UNiagaraEmitter & InEmitterToAdd,FGuid EmitterVersion,bool bCreateCopy=true)
```

[Разбор связанной реализации](symbols-0384.md#sym-383572)

<a id="sym-395603"></a>

## FNiagaraEditorUtilities::RemoveEmittersFromSystemByEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 281 · prototype

```
void FNiagaraEditorUtilities::RemoveEmittersFromSystemByEmitterHandleId(UNiagaraSystem & InSystem,TSet<FGuid> EmitterHandleIdsToDelete)
```

[Разбор связанной реализации](symbols-0384.md#sym-383573)

<a id="sym-395604"></a>

## FNiagaraEditorUtilities::KillSystemInstances

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 284 · prototype

```
void FNiagaraEditorUtilities::KillSystemInstances(const UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0384.md#sym-383574)

Комментарий исходника

```
Kills all system instances using the referenced system.
```

<a id="sym-395605"></a>

## FNiagaraEditorUtilities::VerifyNameChangeForInputOrOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 287 · prototype

```
bool FNiagaraEditorUtilities::VerifyNameChangeForInputOrOutputNode(const UNiagaraNode & NodeBeingChanged,FName OldName,FString NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383575)

<a id="sym-395606"></a>

## FNiagaraEditorUtilities::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 297 · prototype

```
bool FNiagaraEditorUtilities::AddParameter(FNiagaraVariable & NewParameterVariable,FNiagaraParameterStore & TargetParameterStore,UObject & ParameterStoreOwner,UNiagaraStackEditorData * StackEditorData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383576)

Комментарий исходника

```
Adds a new Parameter to a target ParameterStore with an undo/redo transaction and name collision handling.
@param NewParameterVariable The FNiagaraVariable to be added to TargetParameterStore. MUST be a unique object, do not pass an existing reference.
@param TargetParameterStore The ParameterStore to receive NewVariable.
@param ParameterStoreOwner The UObject to call Modify() on for the undo/redo transaction of adding NewVariable.
@param StackEditorData The editor data used to mark the newly added FNiagaraVariable in the Stack for renaming.
@returns Bool for whether adding the parameter succeeded.
```

<a id="sym-395607"></a>

## FNiagaraEditorUtilities::FNiagaraActionScopeConfig::FNiagaraActionScopeConfig

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 316 · prototype

```
FNiagaraEditorUtilities::FNiagaraActionScopeConfig::FNiagaraActionScopeConfig()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395608"></a>

## FNiagaraEditorUtilities::FNiagaraActionScopeConfig::FNiagaraActionScopeConfig

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 317 · prototype

```
FNiagaraEditorUtilities::FNiagaraActionScopeConfig::FNiagaraActionScopeConfig(FGuid InSpecificEmitterGuid)
```

[Разбор связанной реализации](symbols-0384.md#sym-383581)

<a id="sym-395609"></a>

## FNiagaraEditorUtilities::GetVariableAttributeBindingsForParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 324 · prototype

```
TArray<FVariableAttributeBindingInfo> FNiagaraEditorUtilities::GetVariableAttributeBindingsForParameter(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FNiagaraVariable Parameter,const FNiagaraActionScopeConfig & Config)
```

Реализация для этой записи пока не установлена.

<a id="sym-395610"></a>

## FNiagaraEditorUtilities::AddEmitterContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 326 · prototype

```
bool FNiagaraEditorUtilities::AddEmitterContextMenuActions(FMenuBuilder & MenuBuilder,const TSharedPtr<FNiagaraEmitterHandleViewModel> & EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383598)

<a id="sym-395611"></a>

## FNiagaraEditorUtilities::ShowParentEmitterInContentBrowser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 328 · prototype

```
void FNiagaraEditorUtilities::ShowParentEmitterInContentBrowser(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383589)

<a id="sym-395612"></a>

## FNiagaraEditorUtilities::OpenParentEmitterForEdit

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 330 · prototype

```
void FNiagaraEditorUtilities::OpenParentEmitterForEdit(TSharedRef<FNiagaraEmitterViewModel> Emitter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383590)

<a id="sym-395613"></a>

## FNiagaraEditorUtilities::GetSelectedEmittersEnabledCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 331 · prototype

```
ECheckBoxState FNiagaraEditorUtilities::GetSelectedEmittersEnabledCheckState(TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383591)

<a id="sym-395614"></a>

## FNiagaraEditorUtilities::ToggleSelectedEmittersEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 332 · prototype

```
void FNiagaraEditorUtilities::ToggleSelectedEmittersEnabled(TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383592)

<a id="sym-395615"></a>

## FNiagaraEditorUtilities::GetSelectedEmittersIsolatedCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 334 · prototype

```
ECheckBoxState FNiagaraEditorUtilities::GetSelectedEmittersIsolatedCheckState(TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383593)

<a id="sym-395616"></a>

## FNiagaraEditorUtilities::ToggleSelectedEmittersIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 335 · prototype

```
void FNiagaraEditorUtilities::ToggleSelectedEmittersIsolated(TSharedRef<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383594)

<a id="sym-395617"></a>

## FNiagaraEditorUtilities::CreateAssetFromEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 337 · prototype

```
void FNiagaraEditorUtilities::CreateAssetFromEmitter(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383595)

<a id="sym-395618"></a>

## FNiagaraEditorUtilities::WarnWithToastAndLog

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 339 · prototype

```
void FNiagaraEditorUtilities::WarnWithToastAndLog(FText WarningMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383604)

<a id="sym-395619"></a>

## FNiagaraEditorUtilities::InfoWithToastAndLog

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 340 · prototype

```
void FNiagaraEditorUtilities::InfoWithToastAndLog(FText WarningMessage,float ToastDuration=5.0f)
```

[Разбор связанной реализации](symbols-0384.md#sym-383605)

<a id="sym-395620"></a>

## FNiagaraEditorUtilities::GetUniqueObjectName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 342 · prototype

```
FName FNiagaraEditorUtilities::GetUniqueObjectName(UObject * Outer,UClass * ObjectClass,const FString & CandidateName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383606)

<a id="sym-395621"></a>

## FNiagaraEditorUtilities::GetUniqueObjectName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 345 · function

```
FName FNiagaraEditorUtilities::GetUniqueObjectName(UObject * Outer,const FString & CandidateName)
```

AST · строки 345–348

```
347 Возвращает GetUniqueObjectName(Outer, T::StaticClass(), CandidateName)
```

<a id="sym-395622"></a>

## FNiagaraEditorUtilities::DecomposeVariableNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 350 · prototype

```
TArray<FName> FNiagaraEditorUtilities::DecomposeVariableNamespace(const FName & InVarNameToken,FName & OutName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383607)

<a id="sym-395623"></a>

## FNiagaraEditorUtilities::RecomposeVariableNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 352 · prototype

```
void FNiagaraEditorUtilities::RecomposeVariableNamespace(const FName & InVarNameToken,const TArray<FName> & InParentNamespaces,FName & OutName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383608)

<a id="sym-395624"></a>

## FNiagaraEditorUtilities::GetNamespacelessVariableNameString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 354 · prototype

```
FString FNiagaraEditorUtilities::GetNamespacelessVariableNameString(const FName & InVarName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383609)

<a id="sym-395625"></a>

## FNiagaraEditorUtilities::GetReferencingFunctionCallNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 356 · prototype

```
void FNiagaraEditorUtilities::GetReferencingFunctionCallNodes(UNiagaraScript * Script,TArray<UNiagaraNodeFunctionCall * > & OutReferencingFunctionCallNodes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383610)

<a id="sym-395626"></a>

## FNiagaraEditorUtilities::GetVariableSortPriority

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 359 · prototype

```
bool FNiagaraEditorUtilities::GetVariableSortPriority(const FName & VarNameA,const FName & VarNameB)
```

[Разбор связанной реализации](symbols-0384.md#sym-383611)

Комментарий исходника

```
Compare two FNiagaraVariable names for the sort priority relative to the first argument VarNameA. Sorting is ordered by namespace and then alphabetized.
```

<a id="sym-395627"></a>

## FNiagaraEditorUtilities::GetNamespaceMetaDataSortPriority

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 362 · prototype

```
int32 FNiagaraEditorUtilities::GetNamespaceMetaDataSortPriority(const FNiagaraNamespaceMetadata & A,const FNiagaraNamespaceMetadata & B)
```

[Разбор связанной реализации](symbols-0384.md#sym-383612)

Комментарий исходника

```
Compare two FNiagaraNamespaceMetadata for the sort priority relative to the first argument A, where a lower number represents a higher priority.
```

<a id="sym-395628"></a>

## FNiagaraEditorUtilities::GetNamespaceSortPriority

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 365 · prototype

```
int32 FNiagaraEditorUtilities::GetNamespaceSortPriority(const FName & Namespace)
```

[Разбор связанной реализации](symbols-0384.md#sym-383613)

Комментарий исходника

```
Get the sort priority of a registered namespace FName, where a lower number represents a higher priority.
```

<a id="sym-395629"></a>

## FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 367 · prototype

```
const FNiagaraNamespaceMetadata FNiagaraEditorUtilities::GetNamespaceMetaDataForVariableName(const FName & VarName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383614)

<a id="sym-395630"></a>

## FNiagaraEditorUtilities::GetNamespaceMetaDataForId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 369 · prototype

```
const FNiagaraNamespaceMetadata FNiagaraEditorUtilities::GetNamespaceMetaDataForId(const FGuid & NamespaceId)
```

[Разбор связанной реализации](symbols-0384.md#sym-383615)

<a id="sym-395631"></a>

## FNiagaraEditorUtilities::GetNamespaceIdForUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 371 · prototype

```
const FGuid & FNiagaraEditorUtilities::GetNamespaceIdForUsage(ENiagaraScriptUsage Usage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383616)

<a id="sym-395632"></a>

## FNiagaraEditorUtilities::GetAllParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 375 · prototype

```
TArray<UNiagaraParameterDefinitions * > FNiagaraEditorUtilities::GetAllParameterDefinitions()
```

[Разбор связанной реализации](symbols-0384.md#sym-383617)

Комментарий исходника

```
Convenience wrapper to get all discovered parameter definitions assets from asset registry.
NOTE: You are not guaranteed to get all parameter definitions in mounted directories if the asset registry has not finished discovering assets.
```

<a id="sym-395633"></a>

## FNiagaraEditorUtilities::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 377 · prototype

```
bool FNiagaraEditorUtilities::GetAvailableParameterDefinitions(const TArray<FString> & ExternalPackagePaths,TArray<FAssetData> & OutParameterDefinitionsAssetData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383618)

<a id="sym-395634"></a>

## FNiagaraEditorUtilities::GetAvailableParameterCollections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 379 · prototype

```
void FNiagaraEditorUtilities::GetAvailableParameterCollections(TArray<UNiagaraParameterCollection * > & OutParameterCollections)
```

[Разбор связанной реализации](symbols-0384.md#sym-383619)

<a id="sym-395635"></a>

## FNiagaraEditorUtilities::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 381 · prototype

```
void FNiagaraEditorUtilities::GetAvailableParameterDefinitions(TArray<UNiagaraParameterDefinitions * > & OutParameterDefinitions)
```

[Разбор связанной реализации](symbols-0384.md#sym-383620)

<a id="sym-395636"></a>

## FNiagaraEditorUtilities::GetOwningLibrarySubscriberViewModelForGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 383 · prototype

```
TSharedPtr<INiagaraParameterDefinitionsSubscriberViewModel> FNiagaraEditorUtilities::GetOwningLibrarySubscriberViewModelForGraph(const UNiagaraGraph * Graph)
```

[Разбор связанной реализации](symbols-0384.md#sym-383621)

<a id="sym-395637"></a>

## FNiagaraEditorUtilities::DowncastParameterDefinitionsBaseArray

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 385 · prototype

```
TArray<UNiagaraParameterDefinitions * > FNiagaraEditorUtilities::DowncastParameterDefinitionsBaseArray(const TArray<UNiagaraParameterDefinitionsBase * > BaseArray)
```

[Разбор связанной реализации](symbols-0384.md#sym-383622)

<a id="sym-395638"></a>

## FNiagaraEditorUtilities::RunPythonConversionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 388 · prototype

```
UNiagaraClipboardContent * FNiagaraEditorUtilities::RunPythonConversionScript(FVersionedNiagaraScriptData & NewScriptVersionData,UNiagaraClipboardContent * NewScriptInputs,FVersionedNiagaraScriptData & OldScriptVersionData,UNiagaraClipboardContent * OldScriptInputs,FText & OutWarnings)
```

[Разбор связанной реализации](symbols-0384.md#sym-383628)

Комментарий исходника

```
Executes python conversion script on the given source node
```

<a id="sym-395639"></a>

## FNiagaraEditorUtilities::RunPythonUpgradeScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 391 · prototype

```
void FNiagaraEditorUtilities::RunPythonUpgradeScripts(UNiagaraNodeFunctionCall * SourceNode,const TArray<FVersionedNiagaraScriptData * > & UpgradeVersionData,const FNiagaraScriptVersionUpgradeContext & UpgradeContext,FString & OutWarnings)
```

[Разбор связанной реализации](symbols-0384.md#sym-383629)

Комментарий исходника

```
Executes python upgrade scripts on the given source node for all the given in-between versions
```

<a id="sym-395640"></a>

## FNiagaraEditorUtilities::RunPythonUpgradeScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 394 · prototype

```
void FNiagaraEditorUtilities::RunPythonUpgradeScripts(UUpgradeNiagaraEmitterContext * UpgradeContext)
```

[Разбор связанной реализации](symbols-0384.md#sym-383630)

Комментарий исходника

```
Executes python upgrade scripts on the given source node for all the given in-between versions
```

<a id="sym-395641"></a>

## FNiagaraEditorUtilities::SwitchParentEmitterVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 397 · prototype

```
void FNiagaraEditorUtilities::SwitchParentEmitterVersion(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel,TSharedRef<FNiagaraSystemViewModel> SystemViewModel,const FGuid & NewVersionGuid)
```

[Разбор связанной реализации](symbols-0384.md#sym-383632)

Комментарий исходника

```
Changes the referenced parent version and optionally runs the python upgrade scripts
```

<a id="sym-395642"></a>

## FNiagaraEditorUtilities::RefreshAllScriptsFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 399 · prototype

```
void FNiagaraEditorUtilities::RefreshAllScriptsFromExternalChanges(FRefreshAllScriptsFromExternalChangesArgs Args)
```

[Разбор связанной реализации](symbols-0384.md#sym-383623)

<a id="sym-395643"></a>

## FNiagaraEditorUtilities::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 401 · prototype

```
FNiagaraEditorUtilities::DECLARE_DELEGATE_OneParam(FNodeVisitor,UEdGraphNode *)
```

Явное объявление · строки 401–401

```
Объявляет одноадресный делегат. Аргументы объявления — (FNodeVisitor,UEdGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-395644"></a>

## FNiagaraEditorUtilities::VisitAllNodesConnectedToInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 402 · prototype

```
void FNiagaraEditorUtilities::VisitAllNodesConnectedToInputs(UEdGraphNode * StartNode,FNodeVisitor Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-395645"></a>

## FNiagaraEditorUtilities::GetScalabilityTintAlpha

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 404 · prototype

```
float FNiagaraEditorUtilities::GetScalabilityTintAlpha(FNiagaraEmitterHandle * EmitterHandle)
```

[Разбор связанной реализации](symbols-0384.md#sym-383656)

<a id="sym-395646"></a>

## FNiagaraEditorUtilities::GetReferencedAssetCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 418 · prototype

```
int FNiagaraEditorUtilities::GetReferencedAssetCount(const FAssetData & SourceAsset,TFunction<ETrackAssetResult (const FAssetData &)> Predicate)
```

[Разбор связанной реализации](symbols-0384.md#sym-383657)

<a id="sym-395647"></a>

## FNiagaraEditorUtilities::GetAllowedUserVariableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 422 · prototype

```
void FNiagaraEditorUtilities::GetAllowedUserVariableTypes(TArray<FNiagaraTypeDefinition> & OutAllowedTypes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383658)

Комментарий исходника

```
Gets a list of the registered user variable types which are allowed in the current editor context.  This API should be
called when providing a list types to the user instead of getting the type list directly from the type registry.
```

<a id="sym-395648"></a>

## FNiagaraEditorUtilities::GetAllowedSystemVariableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 426 · prototype

```
void FNiagaraEditorUtilities::GetAllowedSystemVariableTypes(TArray<FNiagaraTypeDefinition> & OutAllowedTypes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383659)

Комментарий исходника

```
Gets a list of the registered system variable types which are allowed in the current editor context.  This API should be
called when providing a list types to the user instead of getting the type list directly from the type registry.
```

<a id="sym-395649"></a>

## FNiagaraEditorUtilities::GetAllowedEmitterVariableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 430 · prototype

```
void FNiagaraEditorUtilities::GetAllowedEmitterVariableTypes(TArray<FNiagaraTypeDefinition> & OutAllowedTypes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383660)

Комментарий исходника

```
Gets a list of the registered emitter variable types which are allowed in the current editor context.  This API should be
called when providing a list types to the user instead of getting the type list directly from the type registry.
```

<a id="sym-395650"></a>

## FNiagaraEditorUtilities::GetAllowedParticleVariableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 434 · prototype

```
void FNiagaraEditorUtilities::GetAllowedParticleVariableTypes(TArray<FNiagaraTypeDefinition> & OutAllowedTypes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383661)

Комментарий исходника

```
Gets a list of the registered particle variable types which are allowed in the current editor context.  This API should be
called when providing a list types to the user instead of getting the type list directly from the type registry.
```

<a id="sym-395651"></a>

## FNiagaraEditorUtilities::GetAllowedParameterTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 438 · prototype

```
void FNiagaraEditorUtilities::GetAllowedParameterTypes(TArray<FNiagaraTypeDefinition> & OutAllowedTypes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383662)

Комментарий исходника

```
Gets a list of the registered parameter types which are allowed in the current editor context.  This API should be
called when providing a list types to the user instead of getting the type list directly from the type registry.
```

<a id="sym-395652"></a>

## FNiagaraEditorUtilities::GetAllowedPayloadTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 442 · prototype

```
void FNiagaraEditorUtilities::GetAllowedPayloadTypes(TArray<FNiagaraTypeDefinition> & OutAllowedTypes)
```

[Разбор связанной реализации](symbols-0384.md#sym-383663)

Комментарий исходника

```
Gets a list of the registered payload types which are allowed in the current editor context.  This API should be
called when providing a list types to the user instead of getting the type list directly from the type registry.
```

<a id="sym-395653"></a>

## FNiagaraEditorUtilities::IsEnumIndexVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 444 · prototype

```
bool FNiagaraEditorUtilities::IsEnumIndexVisible(const UEnum * Enum,int32 Index)
```

[Разбор связанной реализации](symbols-0384.md#sym-383664)

<a id="sym-395654"></a>

## FNiagaraEditorUtilities::IsClassVisibileInGlobalFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 447 · prototype

```
bool FNiagaraEditorUtilities::IsClassVisibileInGlobalFilter(UClass * Class)
```

[Разбор связанной реализации](symbols-0384.md#sym-383665)

Комментарий исходника

```
Test to see id the global filter allows this class or not.   Classes that are not allowed can fail validation.
```

<a id="sym-395655"></a>

## FNiagaraEditorUtilities::GetScriptMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 449 · prototype

```
void FNiagaraEditorUtilities::GetScriptMessageStores(UNiagaraScript * InScript,TArray<FNiagaraMessageSourceAndStore> & OutNiagaraMessageStores)
```

[Разбор связанной реализации](symbols-0384.md#sym-383666)

<a id="sym-395656"></a>

## FNiagaraEditorUtilities::IsEditorDataInterfaceInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 451 · prototype

```
bool FNiagaraEditorUtilities::IsEditorDataInterfaceInstance(const UNiagaraDataInterface * DataInterface)
```

[Разбор связанной реализации](symbols-0384.md#sym-383667)

<a id="sym-395657"></a>

## FNiagaraEditorUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 453 · prototype

```
UNiagaraDataInterface * FNiagaraEditorUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(const UNiagaraSystem & OwningSystem,UNiagaraDataInterface & EditorDataInterfaceInstance)
```

[Разбор связанной реализации](symbols-0384.md#sym-383668)

<a id="sym-395658"></a>

## FNiagaraEditorUtilities::VectorComponentToAxis

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 455 · prototype

```
EAxisList::Type FNiagaraEditorUtilities::VectorComponentToAxis(int32 NumComponents,int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0384.md#sym-383669)

<a id="sym-395659"></a>

## FNiagaraEditorUtilities::UserParameters::AddUserParameterToSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 459 · prototype

```
void FNiagaraEditorUtilities::UserParameters::AddUserParameterToSystem(UNiagaraSystem & System,const FNiagaraVariableBase & UserParameter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383678)

<a id="sym-395660"></a>

## FNiagaraEditorUtilities::UserParameters::RemoveUserParameterFromSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 461 · prototype

```
void FNiagaraEditorUtilities::UserParameters::RemoveUserParameterFromSystem(UNiagaraSystem & System,const FNiagaraVariableBase & UserParameter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383679)

<a id="sym-395661"></a>

## FNiagaraEditorUtilities::UserParameters::RenameUserParameterForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 463 · prototype

```
void FNiagaraEditorUtilities::UserParameters::RenameUserParameterForSystem(UNiagaraSystem & System,const FNiagaraVariableBase & OldParameter,const FNiagaraVariableBase & NewParameter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383680)

<a id="sym-395662"></a>

## FNiagaraEditorUtilities::UserParameters::GetUserParameterDefaultForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 465 · prototype

```
void FNiagaraEditorUtilities::UserParameters::GetUserParameterDefaultForSystem(const UNiagaraSystem & System,const FNiagaraVariableWithOffset & UserParameterWithOffset,FNiagaraVariant & OutDefault)
```

[Разбор связанной реализации](symbols-0384.md#sym-383681)

<a id="sym-395663"></a>

## FNiagaraEditorUtilities::UserParameters::FindUserParameterDefaultForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 467 · prototype

```
TOptional<FNiagaraVariant> FNiagaraEditorUtilities::UserParameters::FindUserParameterDefaultForSystem(const UNiagaraSystem & System,const FNiagaraVariableBase & UserParameter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383682)

<a id="sym-395664"></a>

## FNiagaraEditorUtilities::UserParameters::SetUserParameterDefaultForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 469 · prototype

```
void FNiagaraEditorUtilities::UserParameters::SetUserParameterDefaultForSystem(UNiagaraSystem & System,const FNiagaraVariableBase & UserParameter,const FNiagaraVariant & Default)
```

[Разбор связанной реализации](symbols-0384.md#sym-383683)

<a id="sym-395665"></a>

## FNiagaraEditorUtilities::UserParameters::DuplicateUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 471 · prototype

```
FNiagaraVariable FNiagaraEditorUtilities::UserParameters::DuplicateUserParameter(FNiagaraVariable ParameterToDuplicate,UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0384.md#sym-383684)

<a id="sym-395666"></a>

## FNiagaraEditorUtilities::UserParameters::GetReferencedUserParametersFromEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 473 · prototype

```
TArray<FNiagaraVariable> FNiagaraEditorUtilities::UserParameters::GetReferencedUserParametersFromEmitter(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383577)

<a id="sym-395667"></a>

## FNiagaraEditorUtilities::UserParameters::GetParameterMapGetNodesWithUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 475 · prototype

```
TArray<UNiagaraNodeParameterMapGet * > FNiagaraEditorUtilities::UserParameters::GetParameterMapGetNodesWithUserParameter(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FNiagaraVariable UserParameter,const FNiagaraActionScopeConfig & Config)
```

[Разбор связанной реализации](symbols-0384.md#sym-383578)

<a id="sym-395668"></a>

## FNiagaraEditorUtilities::UserParameters::GetUserParameterBindingsForUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 483 · prototype

```
TArray<FUserParameterBindingInfo> FNiagaraEditorUtilities::UserParameters::GetUserParameterBindingsForUserParameter(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FNiagaraVariable UserParameter,const FNiagaraActionScopeConfig & Config)
```

Реализация для этой записи пока не установлена.

<a id="sym-395669"></a>

## FNiagaraEditorUtilities::UserParameters::GetStackFunctionInputsWithLinkedParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 484 · prototype

```
TArray<UNiagaraStackFunctionInput * > FNiagaraEditorUtilities::UserParameters::GetStackFunctionInputsWithLinkedParameter(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FNiagaraVariable Parameter,const FNiagaraActionScopeConfig & Config)
```

[Разбор связанной реализации](symbols-0384.md#sym-383580)

<a id="sym-395670"></a>

## FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 486 · prototype

```
TObjectPtr<UNiagaraScriptVariable> FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(const FNiagaraVariable & UserParameter,TSharedPtr<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383583)

<a id="sym-395671"></a>

## FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 487 · prototype

```
TObjectPtr<UNiagaraScriptVariable> FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(const FNiagaraVariable & UserParameter,UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0384.md#sym-383584)

<a id="sym-395672"></a>

## FNiagaraEditorUtilities::UserParameters::FindScriptVariableForUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 488 · prototype

```
const UNiagaraScriptVariable * FNiagaraEditorUtilities::UserParameters::FindScriptVariableForUserParameter(const FGuid & UserParameterGuid,const UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0384.md#sym-383585)

<a id="sym-395673"></a>

## FNiagaraEditorUtilities::UserParameters::FindScriptVariableForUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 489 · prototype

```
const UNiagaraScriptVariable * FNiagaraEditorUtilities::UserParameters::FindScriptVariableForUserParameter(const FNiagaraVariable & UserParameter,const UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0384.md#sym-383586)

<a id="sym-395674"></a>

## FNiagaraEditorUtilities::UserParameters::ReplaceUserParameterReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 491 · prototype

```
void FNiagaraEditorUtilities::UserParameters::ReplaceUserParameterReferences(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FNiagaraVariable OldUserParameter,FNiagaraVariable NewUserParameter,const FNiagaraActionScopeConfig & Config)
```

[Разбор связанной реализации](symbols-0384.md#sym-383587)

<a id="sym-395675"></a>

## FNiagaraEditorUtilities::UserParameters::DeleteUserParameterReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 492 · prototype

```
void FNiagaraEditorUtilities::UserParameters::DeleteUserParameterReferences(TSharedRef<FNiagaraSystemViewModel> SystemViewModel,FNiagaraVariable UserParameterToDelete,const FNiagaraActionScopeConfig & Config)
```

[Разбор связанной реализации](symbols-0384.md#sym-383588)

<a id="sym-395676"></a>

## FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 497 · prototype

```
TOptional<FSoftObjectPath> FNiagaraEditorUtilities::Preview::GetPreviewMovieObjectPath(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383670)

<a id="sym-395677"></a>

## FNiagaraEditorUtilities::Tooltips::CreateTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 510 · prototype

```
TSharedRef<SToolTip> FNiagaraEditorUtilities::Tooltips::CreateTooltip(FText Description,TOptional<FSoftObjectPath> PreviewMoviePath=TOptional<FSoftObjectPath> (),const FCreateTooltipArguments & CreateTooltipArguments=FCreateTooltipArguments ())
```

[Разбор связанной реализации](symbols-0384.md#sym-383671)

Комментарий исходника

```
An all purpose function to create a tooltip with a text and an optional movie.
```

<a id="sym-395678"></a>

## FNiagaraEditorUtilities::Tooltips::CreateTooltipForNiagaraAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 512 · prototype

```
TSharedRef<SToolTip> FNiagaraEditorUtilities::Tooltips::CreateTooltipForNiagaraAction(TSharedRef<FNiagaraMenuAction_Generic> Action,const FCreateTooltipArguments & CreateTooltipArguments=FCreateTooltipArguments ())
```

[Разбор связанной реализации](symbols-0384.md#sym-383675)

Комментарий исходника

```
Creates a tooltip for a niagara action. Supports preview movies.
```

<a id="sym-395679"></a>

## FNiagaraEditorUtilities::Tooltips::CreateTooltipForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 514 · prototype

```
TSharedRef<SToolTip> FNiagaraEditorUtilities::Tooltips::CreateTooltipForScript(UNiagaraScript & Script,FGuid VersionGuid=FGuid (),const FCreateTooltipArguments & CreateTooltipArguments=FCreateTooltipArguments ())
```

[Разбор связанной реализации](symbols-0384.md#sym-383676)

Комментарий исходника

```
Creates a tooltip for a script. Supports preview movies.
```

<a id="sym-395680"></a>

## FNiagaraEditorUtilities::Tooltips::CreateStackNoteTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 516 · prototype

```
TSharedRef<SToolTip> FNiagaraEditorUtilities::Tooltips::CreateStackNoteTooltip(UNiagaraStackNote & StackNote)
```

[Разбор связанной реализации](symbols-0384.md#sym-383687)

<a id="sym-395681"></a>

## FNiagaraEditorUtilities::Tooltips::GetMinimalEmitterCreationTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 517 · prototype

```
FText FNiagaraEditorUtilities::Tooltips::GetMinimalEmitterCreationTooltip()
```

[Разбор связанной реализации](symbols-0384.md#sym-383688)

<a id="sym-395682"></a>

## FNiagaraEditorUtilities::Scripts::Validation::ValidateScriptVariableIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 524 · prototype

```
TMap<FGuid,TArray<FNiagaraVariableBase>> FNiagaraEditorUtilities::Scripts::Validation::ValidateScriptVariableIds(UNiagaraScript * Script,FGuid VersionGuid)
```

[Разбор связанной реализации](symbols-0384.md#sym-383689)

<a id="sym-395683"></a>

## FNiagaraEditorUtilities::Scripts::Validation::FixupDuplicateScriptVariableGuids

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 525 · prototype

```
TMap<FNiagaraVariableBase,FGuid> FNiagaraEditorUtilities::Scripts::Validation::FixupDuplicateScriptVariableGuids(UNiagaraScript * Script)
```

[Разбор связанной реализации](symbols-0384.md#sym-383690)

<a id="sym-395684"></a>

## FNiagaraEditorUtilities::HierarchyEditor::Scripts::GenerateRowContentForScriptParameterHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 533 · prototype

```
TSharedRef<SWidget> FNiagaraEditorUtilities::HierarchyEditor::Scripts::GenerateRowContentForScriptParameterHierarchyEditor(TSharedRef<FHierarchyElementViewModel> HierarchyItem)
```

[Разбор связанной реализации](symbols-0384.md#sym-383685)

<a id="sym-395685"></a>

## FNiagaraParameterUtilities::DoesParameterNameMatchSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 540 · prototype

```
bool FNiagaraParameterUtilities::DoesParameterNameMatchSearchText(FName ParameterName,const FString & SearchTextString)
```

[Разбор связанной реализации](symbols-0384.md#sym-383633)

<a id="sym-395686"></a>

## FNiagaraParameterUtilities::FormatParameterNameForTextDisplay

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 542 · prototype

```
FText FNiagaraParameterUtilities::FormatParameterNameForTextDisplay(FName ParameterName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383635)

<a id="sym-395687"></a>

## FNiagaraParameterUtilities::GetNamespaceEditData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 544 · prototype

```
bool FNiagaraParameterUtilities::GetNamespaceEditData(FName InParameterName,FNiagaraParameterHandle & OutParameterHandle,FNiagaraNamespaceMetadata & OutNamespaceMetadata,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383637)

<a id="sym-395688"></a>

## FNiagaraParameterUtilities::GetNamespaceModifierEditData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 550 · prototype

```
bool FNiagaraParameterUtilities::GetNamespaceModifierEditData(FName InParameterName,FNiagaraParameterHandle & OutParameterHandle,FNiagaraNamespaceMetadata & OutNamespaceMetadata,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383638)

<a id="sym-395689"></a>

## FNiagaraParameterUtilities::GetChangeNamespaceMenuData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 571 · prototype

```
void FNiagaraParameterUtilities::GetChangeNamespaceMenuData(FName InParameterName,EParameterContext InParameterContext,TArray<FChangeNamespaceMenuData> & OutChangeNamespaceMenuData)
```

[Разбор связанной реализации](symbols-0384.md#sym-383639)

<a id="sym-395690"></a>

## FNiagaraParameterUtilities::CreateNamespaceMenuItemWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 573 · prototype

```
TSharedRef<SWidget> FNiagaraParameterUtilities::CreateNamespaceMenuItemWidget(FName Namespace,FText ToolTip)
```

[Разбор связанной реализации](symbols-0384.md#sym-383641)

<a id="sym-395691"></a>

## FNiagaraParameterUtilities::TestCanChangeNamespaceWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 575 · prototype

```
bool FNiagaraParameterUtilities::TestCanChangeNamespaceWithMessage(FName ParameterName,const FNiagaraNamespaceMetadata & NewNamespaceMetadata,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383642)

<a id="sym-395692"></a>

## FNiagaraParameterUtilities::ChangeNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 577 · prototype

```
FName FNiagaraParameterUtilities::ChangeNamespace(FName ParameterName,const FNiagaraNamespaceMetadata & NewNamespaceMetadata)
```

[Разбор связанной реализации](symbols-0384.md#sym-383643)

<a id="sym-395693"></a>

## FNiagaraParameterUtilities::GetNumberOfNamePartsBeforeEditableModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 579 · prototype

```
int32 FNiagaraParameterUtilities::GetNumberOfNamePartsBeforeEditableModifier(const FNiagaraNamespaceMetadata & NamespaceMetadata)
```

[Разбор связанной реализации](symbols-0384.md#sym-383644)

<a id="sym-395694"></a>

## FNiagaraParameterUtilities::GetOptionalNamespaceModifiers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 581 · prototype

```
void FNiagaraParameterUtilities::GetOptionalNamespaceModifiers(FName ParameterName,EParameterContext InParameterContext,TArray<FName> & OutOptionalNamespaceModifiers)
```

[Разбор связанной реализации](symbols-0384.md#sym-383645)

<a id="sym-395695"></a>

## FNiagaraParameterUtilities::GetEditableNamespaceModifierForParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 583 · prototype

```
FName FNiagaraParameterUtilities::GetEditableNamespaceModifierForParameter(FName ParameterName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383646)

<a id="sym-395696"></a>

## FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 585 · prototype

```
bool FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(FName InParameterName,FName InNamespaceModifier,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383647)

<a id="sym-395697"></a>

## FNiagaraParameterUtilities::SetSpecificNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 587 · prototype

```
FName FNiagaraParameterUtilities::SetSpecificNamespaceModifier(FName InParameterName,FName InNamespaceModifier)
```

[Разбор связанной реализации](symbols-0384.md#sym-383648)

<a id="sym-395698"></a>

## FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 589 · prototype

```
bool FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(FName InParameterName,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383649)

<a id="sym-395699"></a>

## FNiagaraParameterUtilities::SetCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 591 · prototype

```
FName FNiagaraParameterUtilities::SetCustomNamespaceModifier(FName InParameterName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383650)

<a id="sym-395700"></a>

## FNiagaraParameterUtilities::SetCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 593 · prototype

```
FName FNiagaraParameterUtilities::SetCustomNamespaceModifier(FName InParameterName,TSet<FName> & CurrentParameterNames)
```

[Разбор связанной реализации](symbols-0384.md#sym-383651)

<a id="sym-395701"></a>

## FNiagaraParameterUtilities::TestCanRenameWithMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 595 · prototype

```
bool FNiagaraParameterUtilities::TestCanRenameWithMessage(FName ParameterName,FText & OutMessage)
```

[Разбор связанной реализации](symbols-0384.md#sym-383652)

<a id="sym-395702"></a>

## FNiagaraParameterUtilities::GetParameterWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 598 · prototype

```
TSharedRef<SWidget> FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable Variable,bool bAddTypeIcon,bool bShowValue)
```

[Разбор связанной реализации](symbols-0384.md#sym-383653)

Комментарий исходника

```
A simple utility function to generate a parameter widget.
```

<a id="sym-395703"></a>

## FNiagaraParameterUtilities::GetParameterWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 613 · prototype

```
TSharedRef<SWidget> FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable Variable,FNiagaraVariableMetaData MetaData,FNiagaraParameterWidgetOptions Options)
```

[Разбор связанной реализации](symbols-0384.md#sym-383654)

Комментарий исходника

```
A more advanced utility function that also makes use of parameter metadata to generate a parameter widget
```

<a id="sym-395704"></a>

## FNiagaraParameterUtilities::GetTooltipWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 616 · prototype

```
TSharedRef<SToolTip> FNiagaraParameterUtilities::GetTooltipWidget(FNiagaraVariable Variable,bool bShowValue=true,TSharedPtr<SWidget> AdditionalVerticalWidget=nullptr)
```

[Разбор связанной реализации](symbols-0384.md#sym-383655)

Комментарий исходника

```
Creates a tooltip based on a parameter. Also shows the value, if allocated and enabled.
```

<a id="sym-395705"></a>

## FNiagaraParameterUtilities::FilterToRelevantStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 618 · prototype

```
void FNiagaraParameterUtilities::FilterToRelevantStaticVariables(TConstArrayView<FNiagaraVariable> InVars,TArray<FNiagaraVariable> & OutVars,FName InOldEmitterAlias,FName InNewEmitterAlias,bool bFilterByEmitterAliasAndConvertToUnaliased)
```

[Разбор связанной реализации](symbols-0384.md#sym-383691)

<a id="sym-395706"></a>

## FNiagaraParameterDefinitionsUtilities::FindReservedParametersByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 623 · prototype

```
TArray<const UNiagaraScriptVariable * > FNiagaraParameterDefinitionsUtilities::FindReservedParametersByName(const FName ParameterName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383692)

<a id="sym-395707"></a>

## FNiagaraParameterDefinitionsUtilities::GetNumParametersReservedForName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 624 · prototype

```
int32 FNiagaraParameterDefinitionsUtilities::GetNumParametersReservedForName(const FName ParameterName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383693)

<a id="sym-395708"></a>

## FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 625 · prototype

```
EParameterDefinitionMatchState FNiagaraParameterDefinitionsUtilities::GetDefinitionMatchStateForParameter(const FNiagaraVariableBase & Parameter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383694)

<a id="sym-395709"></a>

## FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 626 · prototype

```
void FNiagaraParameterDefinitionsUtilities::TrySubscribeScriptVarToDefinitionByName(UNiagaraScriptVariable * ScriptVar,INiagaraParameterDefinitionsSubscriberViewModel * OwningDefinitionSubscriberViewModel)
```

[Разбор связанной реализации](symbols-0384.md#sym-383695)

<a id="sym-395710"></a>

## FNiagaraEnumIndexVisibilityCache::GetVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 632 · prototype

```
bool FNiagaraEnumIndexVisibilityCache::GetVisibility(const UEnum * InEnum,int32 InIndex)
```

[Разбор связанной реализации](symbols-0384.md#sym-383696)

<a id="sym-395711"></a>

## FNiagaraEnumIndexVisibilityCache::FEnumIndexPair::FEnumIndexPair

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 637 · function

```
FNiagaraEnumIndexVisibilityCache::FEnumIndexPair::FEnumIndexPair(const UEnum * InEnum,int32 InIndex)
```

AST · строки 637–637

```
637 Инициализирует — : Enum(InEnum), Index(InIndex)
637 Пустое тело функции.
```

<a id="sym-395712"></a>

## FNiagaraEnumIndexVisibilityCache::FEnumIndexPair::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 638 · function

```
bool FNiagaraEnumIndexVisibilityCache::FEnumIndexPair::operator ==(const FEnumIndexPair & Other) const
```

AST · строки 638–641

```
640 Возвращает Enum == Other.Enum && Index == Other.Index
```

<a id="sym-395713"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEditorUtilities.h, строка 646 · function

```
uint32 GetTypeHash(const FEnumIndexPair & EnumIndexPair)
```

AST · строки 646–649

```
648 Возвращает HashCombineFast(GetTypeHash(EnumIndexPair.Enum), GetTypeHash(EnumIndexPair.Index))
```

<a id="sym-395714"></a>

## UNiagaraEffectTypeFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEffectTypeFactoryNew.h, строка 16 · prototype

```
UObject * UNiagaraEffectTypeFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0384.md#sym-383698)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-395715"></a>

## UNiagaraEmitterEditorData::UNiagaraEmitterEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 27 · prototype

```
UNiagaraEmitterEditorData::UNiagaraEmitterEditorData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0384.md#sym-383711)

<a id="sym-395716"></a>

## UNiagaraEmitterEditorData::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 29 · prototype

```
void UNiagaraEmitterEditorData::PostLoad()
```

[Разбор связанной реализации](symbols-0384.md#sym-383721)

<a id="sym-395717"></a>

## UNiagaraEmitterEditorData::PostLoadFromOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 30 · prototype

```
void UNiagaraEmitterEditorData::PostLoadFromOwner(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0384.md#sym-383722)

<a id="sym-395718"></a>

## UNiagaraEmitterEditorData::DeclareConstructClasses

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 32 · prototype

```
void UNiagaraEmitterEditorData::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0384.md#sym-383723)

<a id="sym-395719"></a>

## UNiagaraEmitterEditorData::GetStackEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 35 · prototype

```
UNiagaraStackEditorData & UNiagaraEmitterEditorData::GetStackEditorData() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383724)

<a id="sym-395720"></a>

## UNiagaraEmitterEditorData::GetPlaybackRange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 37 · prototype

```
TRange<float> UNiagaraEmitterEditorData::GetPlaybackRange() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383725)

<a id="sym-395721"></a>

## UNiagaraEmitterEditorData::SetPlaybackRange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 39 · prototype

```
void UNiagaraEmitterEditorData::SetPlaybackRange(TRange<float> InPlaybackRange)
```

[Разбор связанной реализации](symbols-0384.md#sym-383726)

<a id="sym-395722"></a>

## UNiagaraEmitterEditorData::OnSummaryViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 41 · prototype

```
FSimpleMulticastDelegate & UNiagaraEmitterEditorData::OnSummaryViewStateChanged()
```

[Разбор связанной реализации](symbols-0384.md#sym-383730)

<a id="sym-395723"></a>

## UNiagaraEmitterEditorData::ShouldShowSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 43 · function

```
bool UNiagaraEmitterEditorData::ShouldShowSummaryView() const
```

AST · строки 43–43

```
43 Возвращает bShowSummaryView
```

<a id="sym-395724"></a>

## UNiagaraEmitterEditorData::SetShowSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 44 · prototype

```
void UNiagaraEmitterEditorData::SetShowSummaryView(bool bInShouldShowSummaryView)
```

[Разбор связанной реализации](symbols-0384.md#sym-383728)

<a id="sym-395725"></a>

## UNiagaraEmitterEditorData::ToggleShowSummaryView

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 45 · prototype

```
void UNiagaraEmitterEditorData::ToggleShowSummaryView()
```

[Разбор связанной реализации](symbols-0384.md#sym-383729)

<a id="sym-395726"></a>

## UNiagaraEmitterEditorData::GetSummaryRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 47 · function

```
UHierarchyRoot * UNiagaraEmitterEditorData::GetSummaryRoot() const
```

AST · строки 47–47

```
47 Возвращает SummaryViewRoot
```

<a id="sym-395727"></a>

## UNiagaraEmitterEditorData::GetSummarySections

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 48 · prototype

```
TConstArrayView<const TObjectPtr<UHierarchySection>> UNiagaraEmitterEditorData::GetSummarySections() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383731)

<a id="sym-395728"></a>

## UNiagaraEmitterEditorData::GetThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 50 · function

```
UTexture2D * UNiagaraEmitterEditorData::GetThumbnail() const
```

AST · строки 50–50

```
50 Возвращает EmitterThumbnail
```

<a id="sym-395729"></a>

## UNiagaraEmitterEditorData::SetThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 51 · function

```
void UNiagaraEmitterEditorData::SetThumbnail(UTexture2D * InThumbnail)
```

AST · строки 51–51

```
51 Записывает в EmitterThumbnail значение InThumbnail
51 Вызывает OnPersistentDataChanged().Broadcast()
```

<a id="sym-395730"></a>

## UNiagaraEmitterEditorData::StackEditorDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 80 · prototype

```
void UNiagaraEmitterEditorData::StackEditorDataChanged()
```

[Разбор связанной реализации](symbols-0384.md#sym-383727)

<a id="sym-395731"></a>

## UNiagaraEmitterEditorData::PostLoad_TransferSummaryDataToNewFormat

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 82 · prototype

```
void UNiagaraEmitterEditorData::PostLoad_TransferSummaryDataToNewFormat()
```

[Разбор связанной реализации](symbols-0384.md#sym-383712)

<a id="sym-395732"></a>

## UNiagaraEmitterEditorData::PostLoad_TransferEmitterThumbnailImage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 83 · prototype

```
void UNiagaraEmitterEditorData::PostLoad_TransferEmitterThumbnailImage(UObject * Owner)
```

[Разбор связанной реализации](symbols-0384.md#sym-383719)

<a id="sym-395733"></a>

## UNiagaraEmitterEditorData::PostLoad_TransferModuleStackNotesToNewFormat

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterEditorData.h, строка 84 · prototype

```
void UNiagaraEmitterEditorData::PostLoad_TransferModuleStackNotesToNewFormat(UObject * Owner)
```

[Разбор связанной реализации](symbols-0384.md#sym-383720)

<a id="sym-395734"></a>

## UNiagaraEmitterFactoryNew::UNiagaraEmitterFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 18 · prototype

```
UNiagaraEmitterFactoryNew::UNiagaraEmitterFactoryNew()
```

[Разбор связанной реализации](symbols-0384.md#sym-383732)

<a id="sym-395735"></a>

## UNiagaraEmitterFactoryNew::ConfigureProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 26 · prototype

```
bool UNiagaraEmitterFactoryNew::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0384.md#sym-383733)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-395736"></a>

## UNiagaraEmitterFactoryNew::ConfigurePropertiesAsync

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 27 · prototype

```
bool UNiagaraEmitterFactoryNew::ConfigurePropertiesAsync(FOnFactoryConfigurePropertiesAsyncComplete OnComplete,FOnFactoryConfigurePropertiesAsyncCancelled OnCancelled)
```

[Разбор связанной реализации](symbols-0384.md#sym-383734)

<a id="sym-395737"></a>

## UNiagaraEmitterFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 28 · prototype

```
UObject * UNiagaraEmitterFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0384.md#sym-383737)

<a id="sym-395738"></a>

## UNiagaraEmitterFactoryNew::InitializeEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 32 · prototype

```
void UNiagaraEmitterFactoryNew::InitializeEmitter(UNiagaraEmitter * NewEmitter,bool bAddDefaultModulesAndRenderers)
```

[Разбор связанной реализации](symbols-0384.md#sym-383739)

<a id="sym-395739"></a>

## UNiagaraEmitterFactoryNew::OnAssetsActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 35 · prototype

```
void UNiagaraEmitterFactoryNew::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type Method)
```

[Разбор связанной реализации](symbols-0384.md#sym-383740)

<a id="sym-395740"></a>

## UNiagaraEmitterFactoryNew::OnAdditionalShouldFilterAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 36 · prototype

```
bool UNiagaraEmitterFactoryNew::OnAdditionalShouldFilterAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383741)

<a id="sym-395741"></a>

## UNiagaraEmitterFactoryNew::OnExtendAddFilterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 37 · prototype

```
void UNiagaraEmitterFactoryNew::OnExtendAddFilterMenu(UToolMenu * ToolMenu) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383742)

<a id="sym-395742"></a>

## UNiagaraEmitterFactoryNew::OnGetExtraFrontendFilters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraEmitterFactoryNew.h, строка 38 · prototype

```
TArray<TSharedRef<FFrontendFilter>> UNiagaraEmitterFactoryNew::OnGetExtraFrontendFilters() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383745)

<a id="sym-395743"></a>

## FNiagaraExt_VariableValue::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 69 · prototype

```
UE_API void FNiagaraExt_VariableValue::Get(FNiagaraVariant & OutVariant,FNiagaraExternalEditContext & Context) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383876)

<a id="sym-395744"></a>

## FNiagaraExt_VariableValue::Set

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 70 · prototype

```
UE_API void FNiagaraExt_VariableValue::Set(const FNiagaraTypeDefinition & TypeDef,const FNiagaraVariant & Variant)
```

[Разбор связанной реализации](symbols-0384.md#sym-383875)

<a id="sym-395745"></a>

## FNiagaraExt_StackInputValue::InitStackInputFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 543 · prototype

```
void FNiagaraExt_StackInputValue::InitStackInputFromValue(const FNiagaraExt_StackItemReference & StackInputRef,FNiagaraExternalEditContext & Context) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383878)

<a id="sym-395746"></a>

## FNiagaraExt_StackInputValue::InitFromStackInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 544 · prototype

```
void FNiagaraExt_StackInputValue::InitFromStackInput(const FNiagaraExt_StackItemReference & StackInputRef,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383877)

<a id="sym-395747"></a>

## FNiagaraExt_DynamicInputChainRef::FNiagaraExt_DynamicInputChainRef

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 718 · prototype

```
UE_API FNiagaraExt_DynamicInputChainRef::FNiagaraExt_DynamicInputChainRef()
```

[Разбор связанной реализации](symbols-0384.md#sym-383880)

<a id="sym-395748"></a>

## FNiagaraExt_DynamicInputChainRef::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 719 · prototype

```
UE_API const FNiagaraExt_DynamicInputChain & FNiagaraExt_DynamicInputChainRef::Get() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383881)

<a id="sym-395749"></a>

## FNiagaraExt_DynamicInputChainRef::GetMutable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 720 · prototype

```
UE_API FNiagaraExt_DynamicInputChain & FNiagaraExt_DynamicInputChainRef::GetMutable()
```

[Разбор связанной реализации](symbols-0384.md#sym-383882)

<a id="sym-395750"></a>

## FNiagaraExt_StackItemReference::FNiagaraExt_StackItemReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 968 · prototype

```
FNiagaraExt_StackItemReference::FNiagaraExt_StackItemReference()
```

Явное объявление · строки 968–968

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395751"></a>

## FNiagaraExt_StackItemReference::FNiagaraExt_StackItemReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 969 · function

```
FNiagaraExt_StackItemReference::FNiagaraExt_StackItemReference(UNiagaraSystem * InSystem,FName InEmitterName=NAME_None,FName InScriptName=NAME_None,FName InModuleName=NAME_None)
```

AST · строки 969–972

```
970 Инициализирует — :System(InSystem), EmitterName(InEmitterName), ScriptName(InScriptName), ModuleName(InModuleName)
971 Пустое тело функции.
```

<a id="sym-395752"></a>

## FNiagaraExt_StackItemReference::FNiagaraExt_StackItemReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 976 · function

```
FNiagaraExt_StackItemReference::FNiagaraExt_StackItemReference(const FNiagaraExt_StackItemReference & Other)
```

AST · строки 976–981

```
977 Инициализирует — : System(Other.System), EmitterName(Other.EmitterName), ScriptName(Other.ScriptName) , ModuleName(Other.ModuleName), RendererIndex(Other.RendererIndex), InputNameStack(Other.InputNameStack)
979 Пустое тело функции.
```

<a id="sym-395753"></a>

## FNiagaraExt_StackItemReference::operator =

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 982 · function

```
FNiagaraExt_StackItemReference & FNiagaraExt_StackItemReference::operator =(const FNiagaraExt_StackItemReference & Other)
```

Границы Ctags · строки 982–998

```
984 Если (this != &Other)
986   Записывает в System значение Other.System
987   Записывает в EmitterName значение Other.EmitterName
988   Записывает в ScriptName значение Other.ScriptName
989   Записывает в ModuleName значение Other.ModuleName
990   Записывает в RendererIndex значение Other.RendererIndex
991   Записывает в InputNameStack значение Other.InputNameStack
993   Записывает в CachedScript значение nullptr
994   Записывает в CachedModule значение nullptr
995   Записывает в CachedInput значение nullptr
997 Возвращает *this
```

<a id="sym-395754"></a>

## FNiagaraExt_StackItemReference::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1021 · prototype

```
UE_API UNiagaraSystem * FNiagaraExt_StackItemReference::GetSystem(FNiagaraExternalEditContext & Context) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383797)

<a id="sym-395755"></a>

## FNiagaraExt_StackItemReference::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1022 · prototype

```
FNiagaraEmitterHandle * FNiagaraExt_StackItemReference::GetEmitter(FNiagaraExternalEditContext & Context,bool bRequired=true) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383798)

<a id="sym-395756"></a>

## FNiagaraExt_StackItemReference::GetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1023 · prototype

```
UNiagaraStackScriptItemGroup * FNiagaraExt_StackItemReference::GetScript(FNiagaraExternalEditContext & Context,bool bRequired=true) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383799)

<a id="sym-395757"></a>

## FNiagaraExt_StackItemReference::GetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1024 · prototype

```
UNiagaraStackModuleItem * FNiagaraExt_StackItemReference::GetModule(FNiagaraExternalEditContext & Context,bool bRequired=true) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383800)

<a id="sym-395758"></a>

## FNiagaraExt_StackItemReference::GetInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1025 · prototype

```
UNiagaraStackFunctionInput * FNiagaraExt_StackItemReference::GetInput(FNiagaraExternalEditContext & Context,bool bRequired=true) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383802)

<a id="sym-395759"></a>

## FNiagaraExt_StackItemReference::GetRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1026 · prototype

```
UNiagaraRendererProperties * FNiagaraExt_StackItemReference::GetRenderer(FNiagaraExternalEditContext & Context,bool bRequired=true) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383803)

<a id="sym-395760"></a>

## FNiagaraExt_StackItemReference::SetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1028 · prototype

```
void FNiagaraExt_StackItemReference::SetEmitter(FNiagaraEmitterHandle * Emitter)
```

[Разбор связанной реализации](symbols-0384.md#sym-383786)

<a id="sym-395761"></a>

## FNiagaraExt_StackItemReference::SetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1029 · prototype

```
void FNiagaraExt_StackItemReference::SetEmitter(FName InEmitterName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383787)

<a id="sym-395762"></a>

## FNiagaraExt_StackItemReference::SetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1031 · prototype

```
void FNiagaraExt_StackItemReference::SetScript(UNiagaraStackScriptItemGroup * Script)
```

[Разбор связанной реализации](symbols-0384.md#sym-383788)

<a id="sym-395763"></a>

## FNiagaraExt_StackItemReference::SetScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1032 · prototype

```
void FNiagaraExt_StackItemReference::SetScript(FName InScriptName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383789)

<a id="sym-395764"></a>

## FNiagaraExt_StackItemReference::SetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1034 · prototype

```
void FNiagaraExt_StackItemReference::SetModule(UNiagaraStackModuleItem * Module)
```

[Разбор связанной реализации](symbols-0384.md#sym-383790)

<a id="sym-395765"></a>

## FNiagaraExt_StackItemReference::SetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1035 · prototype

```
void FNiagaraExt_StackItemReference::SetModule(FName InModuleName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383791)

<a id="sym-395766"></a>

## FNiagaraExt_StackItemReference::SetInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1037 · prototype

```
void FNiagaraExt_StackItemReference::SetInput(UNiagaraStackFunctionInput * Input)
```

[Разбор связанной реализации](symbols-0384.md#sym-383792)

<a id="sym-395767"></a>

## FNiagaraExt_StackItemReference::SetInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1038 · prototype

```
void FNiagaraExt_StackItemReference::SetInput(FName Name)
```

[Разбор связанной реализации](symbols-0384.md#sym-383793)

<a id="sym-395768"></a>

## FNiagaraExt_StackItemReference::PushInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1040 · prototype

```
void FNiagaraExt_StackItemReference::PushInput(UNiagaraStackFunctionInput * Input)
```

[Разбор связанной реализации](symbols-0384.md#sym-383794)

<a id="sym-395769"></a>

## FNiagaraExt_StackItemReference::PushInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1041 · prototype

```
void FNiagaraExt_StackItemReference::PushInput(FName Name)
```

[Разбор связанной реализации](symbols-0384.md#sym-383795)

<a id="sym-395770"></a>

## FNiagaraExt_StackItemReference::SetRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1043 · prototype

```
void FNiagaraExt_StackItemReference::SetRenderer(int32 InRendererIndex)
```

[Разбор связанной реализации](symbols-0384.md#sym-383796)

<a id="sym-395771"></a>

## FNiagaraExternalEditContext::FNiagaraExternalEditContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1196 · prototype

```
FNiagaraExternalEditContext::FNiagaraExternalEditContext()
```

Явное объявление · строки 1196–1196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395772"></a>

## FNiagaraExternalEditContext::FNiagaraExternalEditContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1197 · prototype

```
UE_API FNiagaraExternalEditContext::FNiagaraExternalEditContext(UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0384.md#sym-383779)

<a id="sym-395773"></a>

## FNiagaraExternalEditContext::FNiagaraExternalEditContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1198 · prototype

```
UE_API FNiagaraExternalEditContext::FNiagaraExternalEditContext(const FNiagaraExt_StackItemReference & ItemRef)
```

[Разбор связанной реализации](symbols-0384.md#sym-383780)

<a id="sym-395774"></a>

## FNiagaraExternalEditContext::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1199 · prototype

```
UNiagaraSystem * FNiagaraExternalEditContext::GetSystem()
```

[Разбор связанной реализации](symbols-0384.md#sym-383785)

<a id="sym-395775"></a>

## FNiagaraExternalEditContext::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1200 · prototype

```
TSharedPtr<FNiagaraSystemViewModel> FNiagaraExternalEditContext::GetSystemViewModel()
```

[Разбор связанной реализации](symbols-0384.md#sym-383783)

<a id="sym-395776"></a>

## FNiagaraExternalEditContext::GetDiagnosticsSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1208 · prototype

```
UE_API TSharedPtr<FNiagaraSystemViewModel> FNiagaraExternalEditContext::GetDiagnosticsSystemViewModel()
```

[Разбор связанной реализации](symbols-0384.md#sym-383784)

Комментарий исходника

```
Returns a lazily-created non-data-only VM for diagnostic reads (stack issues). Distinct from
the primary SystemViewModel because data-only VMs intentionally clear their stack-issue arrays.
The two VMs coexist for the context's lifetime so items resolved through the primary VM
(e.g. cached UNiagaraStackModuleItem pointers on FNiagaraExt_StackItemReference) remain valid.
```

<a id="sym-395777"></a>

## FNiagaraExternalEditContext::HasErrors

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1217 · function

```
bool FNiagaraExternalEditContext::HasErrors() const
```

AST · строки 1217–1217

```
1217 Возвращает Errors.Num() > 0
```

<a id="sym-395778"></a>

## FNiagaraExternalEditContext::Error

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1219 · function

```
void FNiagaraExternalEditContext::Error(FText InError)
```

Передаёт управление Errors.Emplace с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 1219–1222

```
1221 Вызывает Errors.Emplace(InError)
```

<a id="sym-395779"></a>

## FNiagaraExternalEditContext::CheckSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1224 · prototype

```
bool FNiagaraExternalEditContext::CheckSystem(const UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0384.md#sym-383781)

<a id="sym-395780"></a>

## FNiagaraExternalEditContext::CheckScriptAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1225 · prototype

```
bool FNiagaraExternalEditContext::CheckScriptAsset(const UNiagaraScript * ScriptAsset)
```

[Разбор связанной реализации](symbols-0384.md#sym-383782)

<a id="sym-395781"></a>

## UNiagaraExternalEditUtilities::CreateNiagaraSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1252 · prototype

```
UE_API UNiagaraSystem * UNiagaraExternalEditUtilities::CreateNiagaraSystem(const FString & AssetName,const FString & AssetPath,UNiagaraSystem * TemplateSystem,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383804)

Комментарий исходника

```
Creates a new Niagara System asset.

@param AssetName - Name for the new system asset (required)
@param AssetPath - Package path where the asset will be created (required)
@param TemplateSystem - Optional template system to copy. If null, an empty system will be created.
@param Context - Edit context for error reporting
@return The newly created system, or nullptr if creation failed
```

<a id="sym-395782"></a>

## UNiagaraExternalEditUtilities::GetAvailableDynamicInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1253 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetAvailableDynamicInputs(const FNiagaraTypeDefinition & Type,TArray<UNiagaraScript * > & OutDynamicInputScripts,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383805)

<a id="sym-395783"></a>

## UNiagaraExternalEditUtilities::SetPropertyProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1257 · prototype

```
UE_API void UNiagaraExternalEditUtilities::SetPropertyProvider(const FNiagaraExternalEditPropertyProvider & Provider)
```

[Разбор связанной реализации](symbols-0384.md#sym-383761)

Комментарий исходника

```
Override the installable provider (see FNiagaraExternalEditPropertyProvider). Process-wide state with no
locking; install and reset only at module startup/shutdown.
```

<a id="sym-395784"></a>

## UNiagaraExternalEditUtilities::ResetPropertyProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1258 · prototype

```
UE_API void UNiagaraExternalEditUtilities::ResetPropertyProvider()
```

[Разбор связанной реализации](symbols-0384.md#sym-383762)

<a id="sym-395785"></a>

## UNiagaraExternalEditUtilities::GetPropertyProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1259 · prototype

```
UE_API const FNiagaraExternalEditPropertyProvider & UNiagaraExternalEditUtilities::GetPropertyProvider()
```

[Разбор связанной реализации](symbols-0384.md#sym-383763)

<a id="sym-395786"></a>

## UNiagaraExternalEditUtilities::GetSystemSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1263 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetSystemSchema(FNiagaraExt_SystemSchema & OutSchema)
```

[Разбор связанной реализации](symbols-0384.md#sym-383807)

Комментарий исходника

```
Schemas Layer - Defines constant data about editable properties and inputs based on specific classes or assets rather than a specific System being edited.
```

<a id="sym-395787"></a>

## UNiagaraExternalEditUtilities::GetEmitterSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1264 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetEmitterSchema(FNiagaraExt_EmitterSchema & OutSchema)
```

[Разбор связанной реализации](symbols-0384.md#sym-383808)

<a id="sym-395788"></a>

## UNiagaraExternalEditUtilities::GetRendererSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1265 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetRendererSchema(TSubclassOf<UNiagaraRendererProperties> RendererClass,FNiagaraExt_RendererSchema & OutSchema)
```

[Разбор связанной реализации](symbols-0384.md#sym-383810)

<a id="sym-395789"></a>

## UNiagaraExternalEditUtilities::GetDataInterfaceSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1266 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetDataInterfaceSchema(TSubclassOf<UNiagaraDataInterface> DataInterfaceClass,FNiagaraExt_DataInterfaceSchema & OutSchema)
```

[Разбор связанной реализации](symbols-0384.md#sym-383811)

<a id="sym-395790"></a>

## UNiagaraExternalEditUtilities::GetStackInputSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1267 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetStackInputSchema(const FNiagaraExt_StackItemReference & InputReference,FNiagaraExt_StackInputSchema & OutSchema,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383812)

<a id="sym-395791"></a>

## UNiagaraExternalEditUtilities::GetModuleSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1268 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetModuleSchema(const FNiagaraExt_StackItemReference & ModuleReference,FNiagaraExt_ModuleSchema & OutSchema,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383813)

<a id="sym-395792"></a>

## UNiagaraExternalEditUtilities::GetDynamicInputSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1269 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetDynamicInputSchema(const FNiagaraExt_StackItemReference & DynamicInputReference,FNiagaraExt_DynamicInputSchema & OutSchema,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383816)

<a id="sym-395793"></a>

## UNiagaraExternalEditUtilities::GetModuleSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1273 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetModuleSchema(const UNiagaraScript * ModuleAsset,FNiagaraExt_ModuleSchema & OutSchema,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383819)

Комментарий исходника

```
Ideally we'll be able to inspect these without the need for an owning system but that isn't currently possible.
static void GetStackInputSchema(const TObjectPtr<UNiagaraScript> ModuleAsset, FNiagaraExt_Variable& Input, FNiagaraExt_StackInputSchema& OutSchema);
```

<a id="sym-395794"></a>

## UNiagaraExternalEditUtilities::GetDynamicInputSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1274 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetDynamicInputSchema(const UNiagaraScript * ModuleAsset,FNiagaraExt_DynamicInputSchema & OutSchema,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383820)

<a id="sym-395795"></a>

## UNiagaraExternalEditUtilities::GetSystemSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1282 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetSystemSummary(UNiagaraSystem * System,FNiagaraExt_SystemSummary & OutSummary,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383823)

Комментарий исходника

```
Returns system name, user variables, and one FNiagaraExt_EmitterSummary per emitter.
```

<a id="sym-395796"></a>

## UNiagaraExternalEditUtilities::GetEmitterSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1285 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetEmitterSummary(const FNiagaraExt_StackItemReference & EmitterRef,FNiagaraExt_EmitterSummary & OutSummary,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383824)

Комментарий исходника

```
Returns emitter metadata: name, enabled, sim target, de-duplicated renderer classes.
```

<a id="sym-395797"></a>

## UNiagaraExternalEditUtilities::GetEmitterTopology

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1291 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetEmitterTopology(const FNiagaraExt_StackItemReference & EmitterRef,FNiagaraExt_EmitterTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383825)

Комментарий исходника

```
Returns full emitter topology: four script stacks with all modules and inputs, renderer references.
```

<a id="sym-395798"></a>

## UNiagaraExternalEditUtilities::GetScriptStackTopology

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1294 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetScriptStackTopology(const FNiagaraExt_StackItemReference & ScriptRef,FNiagaraExt_ScriptStackTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383826)

Комментарий исходника

```
Returns script stack topology: all modules and their inputs in execution order.
```

<a id="sym-395799"></a>

## UNiagaraExternalEditUtilities::GetModuleTopology

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1297 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetModuleTopology(const FNiagaraExt_StackItemReference & ModuleRef,FNiagaraExt_ModuleTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383827)

Комментарий исходника

```
Returns module topology: metadata and all inputs (name/type/visibility only, no values).
```

<a id="sym-395800"></a>

## UNiagaraExternalEditUtilities::GetStackInputTopology

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1300 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetStackInputTopology(const FNiagaraExt_StackItemReference & StackInputRef,FNiagaraExt_StackInputTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383830)

Комментарий исходника

```
Returns stack input topology: name, type, visibility, editability. No value payload.
```

<a id="sym-395801"></a>

## UNiagaraExternalEditUtilities::GetEmitterInputValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1306 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetEmitterInputValues(const FNiagaraExt_StackItemReference & EmitterRef,TArray<FNiagaraExt_ModuleInputValues> & OutValues,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383832)

Комментарий исходника

```
Returns all resolved input values for every module across all four emitter script stacks.
```

<a id="sym-395802"></a>

## UNiagaraExternalEditUtilities::GetScriptStackInputValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1309 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetScriptStackInputValues(const FNiagaraExt_StackItemReference & ScriptRef,TArray<FNiagaraExt_ModuleInputValues> & OutValues,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383833)

Комментарий исходника

```
Returns all resolved input values for every module in the given script stack.
```

<a id="sym-395803"></a>

## UNiagaraExternalEditUtilities::GetModuleInputValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1312 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetModuleInputValues(const FNiagaraExt_StackItemReference & ModuleRef,FNiagaraExt_ModuleInputValues & OutValues,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383834)

Комментарий исходника

```
Returns resolved input values for a single module.
```

<a id="sym-395804"></a>

## UNiagaraExternalEditUtilities::GetDynamicInputChain

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1322 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetDynamicInputChain(const FNiagaraExt_StackItemReference & StackInputRef,FNiagaraExt_DynamicInputChainRef & OutChain,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383840)

Комментарий исходника

```
Returns the full recursive chain for a dynamic input: topology metadata and resolved values at every level.
The starting input must have value mode Dynamic; surfaces an error otherwise.
The returned FNiagaraExt_DynamicInputChainRef wraps the root chain entry; nested entries are
accessible via Inputs (FInstancedStruct wrapper pattern required for UHT-safe self-reference).
```

<a id="sym-395805"></a>

## UNiagaraExternalEditUtilities::GetSystemDependencies

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1327 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetSystemDependencies(UNiagaraSystem * System,FNiagaraExt_SystemDependencies & OutDependencies,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383841)

Комментарий исходника

```
Returns the four Used* sets (renderers, data interfaces, modules, dynamic inputs) gathered across all emitters.
```

<a id="sym-395806"></a>

## UNiagaraExternalEditUtilities::GetUserVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1333 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetUserVariables(UNiagaraSystem * System,FNiagaraExt_UserVariables & OutVariables,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383848)

Комментарий исходника

```
Data - Access actual data values of Systems, Emitters and module inputs.
```

<a id="sym-395807"></a>

## UNiagaraExternalEditUtilities::GetSystemData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1334 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetSystemData(UNiagaraSystem * System,FNiagaraExt_SystemData & OutData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383849)

<a id="sym-395808"></a>

## UNiagaraExternalEditUtilities::GetEmitterData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1335 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetEmitterData(const FNiagaraExt_StackItemReference & EmitterRef,FNiagaraExt_EmitterData & OutData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383850)

<a id="sym-395809"></a>

## UNiagaraExternalEditUtilities::GetRendererData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1336 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetRendererData(const FNiagaraExt_StackItemReference & RendererRef,FNiagaraExt_RendererData & OutData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383853)

<a id="sym-395810"></a>

## UNiagaraExternalEditUtilities::GetStackInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1337 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetStackInputData(const FNiagaraExt_StackItemReference & StackInputRef,FNiagaraExt_StackInputValue & OutData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383855)

<a id="sym-395811"></a>

## UNiagaraExternalEditUtilities::GetSystemCompileState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1346 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetSystemCompileState(UNiagaraSystem * System,FNiagaraExt_SystemCompileState & OutState,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383890)

Комментарий исходника

```
Reads the aggregate and per-script compile state of a Niagara System without triggering a
recompile. When bIsCompiling is true in OutState, the data reflects the last completed compile.
Never blocks or flushes compile requests.
```

<a id="sym-395812"></a>

## UNiagaraExternalEditUtilities::GetStackIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1358 · prototype

```
UE_API void UNiagaraExternalEditUtilities::GetStackIssues(UNiagaraSystem * System,FNiagaraExt_StackIssues & OutIssues,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383894)

Комментарий исходника

```
Collects all stack issues (errors, warnings, info) from the system and emitter stacks.
Includes dismissed issues.

Preconditions: System is non-null and no compile is in flight. Errors on Context if either
precondition is violated.
```

<a id="sym-395813"></a>

## UNiagaraExternalEditUtilities::ApplyStackIssueFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1373 · prototype

```
UE_API void UNiagaraExternalEditUtilities::ApplyStackIssueFix(UNiagaraSystem * System,const FString & IssueId,const FString & FixId,FNiagaraExt_ApplyStackIssueFixResult & OutResult,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383896)

Комментарий исходника

```
Re-locates a live stack issue/fix pair by IssueId+FixId and executes the Fix-style delegate
inside a scoped transaction.

Preconditions: System is non-null and no compile is in flight. Errors on Context (without
applying) if either precondition is violated, if IssueId is not found, if FixId is not
found, if the pair is ambiguous, or if the fix style is Link.

Fills OutResult.bApplied and OutResult.AppliedFixDescription on success.
```

<a id="sym-395814"></a>

## UNiagaraExternalEditUtilities::AddUserVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1383 · prototype

```
UE_API void UNiagaraExternalEditUtilities::AddUserVariable(UNiagaraSystem * System,const FNiagaraExt_UserVariable & Variable,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383856)

Комментарий исходника

```
Edit Operations
```

<a id="sym-395815"></a>

## UNiagaraExternalEditUtilities::RemoveUserVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1384 · prototype

```
UE_API void UNiagaraExternalEditUtilities::RemoveUserVariable(UNiagaraSystem * System,const FNiagaraExt_Variable & Variable,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383857)

<a id="sym-395816"></a>

## UNiagaraExternalEditUtilities::AddEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1386 · prototype

```
UE_API void UNiagaraExternalEditUtilities::AddEmitter(UNiagaraEmitter * TemplateEmitter,FName EmitterName,FNiagaraExt_EmitterTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383858)

<a id="sym-395817"></a>

## UNiagaraExternalEditUtilities::RemoveEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1387 · prototype

```
UE_API void UNiagaraExternalEditUtilities::RemoveEmitter(const FNiagaraExt_StackItemReference & EmitterToRemoveRef,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383860)

<a id="sym-395818"></a>

## UNiagaraExternalEditUtilities::AddRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1389 · prototype

```
UE_API void UNiagaraExternalEditUtilities::AddRenderer(const FNiagaraExt_StackItemReference & NewRendererLocation,const TSubclassOf<UNiagaraRendererProperties> RendererClass,FNiagaraExt_RendererRef & OutRef,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383861)

<a id="sym-395819"></a>

## UNiagaraExternalEditUtilities::RemoveRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1390 · prototype

```
UE_API void UNiagaraExternalEditUtilities::RemoveRenderer(const FNiagaraExt_StackItemReference & RendererToRemove,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383862)

<a id="sym-395820"></a>

## UNiagaraExternalEditUtilities::AddModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1392 · prototype

```
UE_API void UNiagaraExternalEditUtilities::AddModule(const FNiagaraExt_StackItemReference & NewModuleLocationRef,const UNiagaraScript * ModuleAsset,FNiagaraExt_ModuleTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383863)

<a id="sym-395821"></a>

## UNiagaraExternalEditUtilities::AddSetParametersModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1393 · prototype

```
UE_API void UNiagaraExternalEditUtilities::AddSetParametersModule(const FNiagaraExt_StackItemReference & NewModuleLocationRef,const TArray<FNiagaraExt_SetParameterEntry> & Parameters,FNiagaraExt_ModuleTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383865)

<a id="sym-395822"></a>

## UNiagaraExternalEditUtilities::AddSetParameterEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1394 · prototype

```
UE_API void UNiagaraExternalEditUtilities::AddSetParameterEntry(const FNiagaraExt_StackItemReference & ModuleRef,const FNiagaraExt_SetParameterEntry & Entry,FNiagaraExt_ModuleTopology & OutTopology,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383866)

<a id="sym-395823"></a>

## UNiagaraExternalEditUtilities::RemoveSetParameterEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1395 · prototype

```
UE_API void UNiagaraExternalEditUtilities::RemoveSetParameterEntry(const FNiagaraExt_StackItemReference & ModuleRef,FName ParameterName,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383867)

<a id="sym-395824"></a>

## UNiagaraExternalEditUtilities::RemoveModule

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1396 · prototype

```
UE_API void UNiagaraExternalEditUtilities::RemoveModule(const FNiagaraExt_StackItemReference & ModuleToRemove,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383868)

<a id="sym-395825"></a>

## UNiagaraExternalEditUtilities::SetModuleEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1397 · prototype

```
UE_API void UNiagaraExternalEditUtilities::SetModuleEnabled(const FNiagaraExt_StackItemReference & ModuleRef,bool bEnabled,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383869)

<a id="sym-395826"></a>

## UNiagaraExternalEditUtilities::SetSystemData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1399 · prototype

```
UE_API void UNiagaraExternalEditUtilities::SetSystemData(UNiagaraSystem * System,const FNiagaraExt_SystemData & InData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383870)

<a id="sym-395827"></a>

## UNiagaraExternalEditUtilities::SetEmitterData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1400 · prototype

```
UE_API void UNiagaraExternalEditUtilities::SetEmitterData(const FNiagaraExt_StackItemReference & EmitterItemRef,const FNiagaraExt_EmitterData & InData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383871)

<a id="sym-395828"></a>

## UNiagaraExternalEditUtilities::SetRendererData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1401 · prototype

```
UE_API void UNiagaraExternalEditUtilities::SetRendererData(const FNiagaraExt_StackItemReference & RendererItemRef,const FNiagaraExt_RendererData & InData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383873)

<a id="sym-395829"></a>

## UNiagaraExternalEditUtilities::SetStackInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1402 · prototype

```
UE_API void UNiagaraExternalEditUtilities::SetStackInputData(const FNiagaraExt_StackItemReference & StackItemRef,const FNiagaraExt_StackInputValue & InData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383874)

<a id="sym-395830"></a>

## UNiagaraExternalEditUtilities::GetEmitterDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1405 · prototype

```
void UNiagaraExternalEditUtilities::GetEmitterDataInternal(UNiagaraSystem * System,FNiagaraEmitterHandle & Emitter,FNiagaraExt_EmitterData & OutData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383851)

<a id="sym-395831"></a>

## UNiagaraExternalEditUtilities::GetRendererDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1406 · prototype

```
void UNiagaraExternalEditUtilities::GetRendererDataInternal(FNiagaraEmitterHandle & Emitter,UNiagaraRendererProperties * Renderer,FNiagaraExt_RendererData & OutData,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383854)

<a id="sym-395832"></a>

## UNiagaraExternalEditUtilities::EnumerateSystemScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1409 · prototype

```
void UNiagaraExternalEditUtilities::EnumerateSystemScripts(UNiagaraSystem * System,TArray<FNiagaraExt_ScriptCompileInfo> & OutScripts)
```

[Разбор связанной реализации](symbols-0384.md#sym-383888)

Комментарий исходника

```
Enumerates all compilable scripts in the system in canonical order and populates OutScripts.
```

<a id="sym-395833"></a>

## UNiagaraExternalEditUtilities::CollectStackIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1414 · prototype

```
void UNiagaraExternalEditUtilities::CollectStackIssues(FNiagaraSystemViewModel & SystemVM,UNiagaraSystem * System,FNiagaraExt_StackIssues & OutIssues)
```

[Разбор связанной реализации](symbols-0384.md#sym-383893)

Комментарий исходника

```
Walks all stack view models and collects issues into OutIssues, including dismissed ones.
```

<a id="sym-395834"></a>

## UNiagaraExternalEditUtilities::WalkScriptStackForInputValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1420 · prototype

```
void UNiagaraExternalEditUtilities::WalkScriptStackForInputValues(const FNiagaraExt_StackItemReference & ScriptRef,TArray<FNiagaraExt_ModuleInputValues> & OutValues,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383831)

Комментарий исходника

```
Internal helpers for walk recursion
```

<a id="sym-395835"></a>

## UNiagaraExternalEditUtilities::WalkDynamicInputChain

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1423 · prototype

```
void UNiagaraExternalEditUtilities::WalkDynamicInputChain(UNiagaraStackFunctionInput * Input,const FNiagaraExt_StackItemReference & InputRef,FNiagaraExt_DynamicInputChainRef & OutChain,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383837)

Комментарий исходника

```
Internal helper for dynamic-input chain walk
```

<a id="sym-395836"></a>

## UNiagaraExternalEditUtilities::BuildParameterMapHistoriesFromScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraExternalSystemEditorUtilities.h, строка 1426 · prototype

```
bool UNiagaraExternalEditUtilities::BuildParameterMapHistoriesFromScript(const UNiagaraScript * Script,TArray<FNiagaraParameterMapHistory> & OutHistories,FNiagaraExternalEditContext & Context)
```

[Разбор связанной реализации](symbols-0384.md#sym-383821)

Комментарий исходника

```
Builds parameter map histories for a script allowing some inspection of script schemas without needing an owning system.
```

<a id="sym-395837"></a>

## FNiagaraGraphParameterReference::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 41 · function

```
FNiagaraGraphParameterReference::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 41–43

```
43 Пустое тело функции.
```

<a id="sym-395838"></a>

## FNiagaraGraphParameterReference::FNiagaraGraphParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 44 · function

```
FNiagaraGraphParameterReference::FNiagaraGraphParameterReference(const FGuid & InKey,UObject * InValue)
```

AST · строки 44–44

```
44 Инициализирует — : Key(InKey), Value(InValue)
44 Пустое тело функции.
```

<a id="sym-395839"></a>

## FNiagaraGraphParameterReference::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 56 · function

```
bool FNiagaraGraphParameterReference::operator ==(const FNiagaraGraphParameterReference & Other) const
```

AST · строки 56–59

```
58 Возвращает Other.Key == Key && Other.Value == Value
```

<a id="sym-395840"></a>

## FNiagaraGraphParameterReferenceCollection::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 66 · prototype

```
FNiagaraGraphParameterReferenceCollection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-395841"></a>

## FNiagaraGraphParameterReferenceCollection::FNiagaraGraphParameterReferenceCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 69 · prototype

```
FNiagaraGraphParameterReferenceCollection::FNiagaraGraphParameterReferenceCollection(bool bInCreated)
```

[Разбор связанной реализации](symbols-0384.md#sym-383899)

<a id="sym-395842"></a>

## FNiagaraGraphParameterReferenceCollection::WasCreatedByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 76 · prototype

```
bool FNiagaraGraphParameterReferenceCollection::WasCreatedByUser() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383900)

Комментарий исходника

```
Returns true if this parameter was initially created by the user.
```

<a id="sym-395843"></a>

## FNiagaraGraphScriptUsageInfo::FNiagaraGraphScriptUsageInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 92 · prototype

```
FNiagaraGraphScriptUsageInfo::FNiagaraGraphScriptUsageInfo()
```

[Разбор связанной реализации](symbols-0384.md#sym-383901)

<a id="sym-395844"></a>

## FNiagaraGraphScriptUsageInfo::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 126 · prototype

```
void FNiagaraGraphScriptUsageInfo::PostLoad(UObject * Owner)
```

[Разбор связанной реализации](symbols-0384.md#sym-383902)

<a id="sym-395845"></a>

## FNiagaraGraphScriptUsageInfo::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 128 · prototype

```
bool FNiagaraGraphScriptUsageInfo::IsValid() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383903)

<a id="sym-395846"></a>

## FNiagaraGraphFunctionAliasContext::AppendPermutationString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 146 · prototype

```
void FNiagaraGraphFunctionAliasContext::AppendPermutationString(FStringBuilderBase & StringBuilder) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383904)

<a id="sym-395847"></a>

## FNiagaraGraphFunctionAliasContext::AddPermutationIdentifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 147 · prototype

```
void FNiagaraGraphFunctionAliasContext::AddPermutationIdentifier(const FName & Name,FStringView Value)
```

[Разбор связанной реализации](symbols-0384.md#sym-383905)

<a id="sym-395848"></a>

## FNiagaraGraphFunctionAliasContext::AddPendingStaticSwitchVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 148 · prototype

```
void FNiagaraGraphFunctionAliasContext::AddPendingStaticSwitchVariable(const FNiagaraVariable & Variable,uint8 SwitchType)
```

[Разбор связанной реализации](symbols-0384.md#sym-383906)

<a id="sym-395849"></a>

## FNiagaraGraphFunctionAliasContext::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 155 · function

```
bool FNiagaraGraphFunctionAliasContext::operator ==(const FStaticSwitchVariable & Lhs,const FStaticSwitchVariable & Rhs)
```

AST · строки 155–158

```
157 Возвращает Lhs.Variable == Rhs.Variable && Lhs.SwitchType == Rhs.SwitchType
```

<a id="sym-395850"></a>

## FNiagaraGraphFunctionAliasContext::ReadPendingStaticSwitchVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 161 · function

```
TConstArrayView<FStaticSwitchVariable> FNiagaraGraphFunctionAliasContext::ReadPendingStaticSwitchVariables() const
```

AST · строки 161–164

```
163 Возвращает CompilerStaticSwitchVariables
```

<a id="sym-395851"></a>

## FNiagaraFindInputNodeOptions::FNiagaraFindInputNodeOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 176 · function

```
FNiagaraFindInputNodeOptions::FNiagaraFindInputNodeOptions()
```

AST · строки 176–186

```
177 Инициализирует — : bSort(false) , bIncludeParameters(true) , bIncludeAttributes(true) , bIncludeSystemConstants(true) , bIncludeTranslatorConstants(false) , bFilterDuplicates(false) , bFilterByScriptUsage(false) , TargetScriptUsage(ENiagaraScriptUsage::Function)
185 Пустое тело функции.
```

<a id="sym-395852"></a>

## FNiagaraParameterCreatedData::FNiagaraParameterCreatedData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 219 · prototype

```
FNiagaraParameterCreatedData::FNiagaraParameterCreatedData()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395853"></a>

## FNiagaraParameterCreatedData::FNiagaraParameterCreatedData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 220 · function

```
FNiagaraParameterCreatedData::FNiagaraParameterCreatedData(UNiagaraScriptVariable * ScriptVariable)
```

AST · строки 220–220

```
220 Инициализирует — : NewScriptVariable(ScriptVariable)
220 Пустое тело функции.
```

<a id="sym-395854"></a>

## UNiagaraGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 240 · prototype

```
UNiagaraGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParametersChanged,TOptional<TInstancedStruct<FNiagaraParametersChangedData>> ParametersChangedData)
```

Явное объявление · строки 240–240

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParametersChanged,TOptional<TInstancedStruct<FNiagaraParametersChangedData>> ParametersChangedData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-395855"></a>

## UNiagaraGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 242 · prototype

```
UNiagaraGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSubObjectSelectionChanged,const UObject *)
```

Явное объявление · строки 242–242

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubObjectSelectionChanged,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-395856"></a>

## UNiagaraGraph::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 243 · prototype

```
UNiagaraGraph::DECLARE_DELEGATE_RetVal_OneParam(TArray<UNiagaraParameterDefinitions * >,FOnGetParameterDefinitionsForDetailsCustomization,bool)
```

Явное объявление · строки 243–243

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<UNiagaraParameterDefinitions * >,FOnGetParameterDefinitionsForDetailsCustomization,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-395857"></a>

## UNiagaraGraph::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 248 · prototype

```
void UNiagaraGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0384.md#sym-383915)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-395858"></a>

## UNiagaraGraph::DeclareConstructClasses

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 250 · prototype

```
void UNiagaraGraph::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0384.md#sym-383917)

<a id="sym-395859"></a>

## UNiagaraGraph::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 252 · prototype

```
void UNiagaraGraph::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0384.md#sym-383931)

<a id="sym-395860"></a>

## UNiagaraGraph::BeginDestroy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 253 · prototype

```
void UNiagaraGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0384.md#sym-383932)

<a id="sym-395861"></a>

## UNiagaraGraph::GetSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 257 · prototype

```
class:UNiagaraScriptSource * UNiagaraGraph::GetSource() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383933)

Комментарий исходника

```
Get the source that owns this graph
```

<a id="sym-395862"></a>

## UNiagaraGraph::IsEmpty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 260 · function

```
bool UNiagaraGraph::IsEmpty() const
```

AST · строки 260–260

```
260 Возвращает Nodes.Num() == 0
```

<a id="sym-395863"></a>

## UNiagaraGraph::CreateCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 263 · prototype

```
UNiagaraGraph * UNiagaraGraph::CreateCompilationCopy(const TArray<ENiagaraScriptUsage> & CompileUsages)
```

[Разбор связанной реализации](symbols-0384.md#sym-383946)

Комментарий исходника

```
Creates a transient copy of this graph for compilation purposes.
```

<a id="sym-395864"></a>

## UNiagaraGraph::ReleaseCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 264 · prototype

```
void UNiagaraGraph::ReleaseCompilationCopy()
```

[Разбор связанной реализации](symbols-0384.md#sym-383950)

<a id="sym-395865"></a>

## UNiagaraGraph::IsCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 267 · function

```
bool UNiagaraGraph::IsCompilationCopy() const
```

AST · строки 267–267

```
267 Возвращает bIsForCompilationOnly
```

<a id="sym-395866"></a>

## UNiagaraGraph::FindOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 270 · prototype

```
class:UNiagaraNodeOutput * UNiagaraGraph::FindOutputNode(ENiagaraScriptUsage TargetUsageType,FGuid TargetUsageId=FGuid ()) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383951)

Комментарий исходника

```
Find the first output node bound to the target usage type.
```

<a id="sym-395867"></a>

## UNiagaraGraph::FindEquivalentOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 271 · prototype

```
class:UNiagaraNodeOutput * UNiagaraGraph::FindEquivalentOutputNode(ENiagaraScriptUsage TargetUsageType,FGuid TargetUsageId=FGuid ()) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383952)

<a id="sym-395868"></a>

## UNiagaraGraph::FindOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 274 · prototype

```
void UNiagaraGraph::FindOutputNodes(TArray<UNiagaraNodeOutput * > & OutputNodes) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383942)

Комментарий исходника

```
Find all output nodes.
```

<a id="sym-395869"></a>

## UNiagaraGraph::FindOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 275 · prototype

```
void UNiagaraGraph::FindOutputNodes(ENiagaraScriptUsage TargetUsageType,TArray<UNiagaraNodeOutput * > & OutputNodes) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383943)

<a id="sym-395870"></a>

## UNiagaraGraph::FindEquivalentOutputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 276 · prototype

```
void UNiagaraGraph::FindEquivalentOutputNodes(ENiagaraScriptUsage TargetUsageType,TArray<UNiagaraNodeOutput * > & OutputNodes) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383944)

<a id="sym-395871"></a>

## UNiagaraGraph::FindInputNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 281 · prototype

```
void UNiagaraGraph::FindInputNodes(TArray<class UNiagaraNodeInput * > & OutInputNodes,FFindInputNodeOptions Options=FFindInputNodeOptions ()) const
```

Комментарий исходника

```
Finds input nodes in the graph with.
```

<a id="sym-395872"></a>

## UNiagaraGraph::FindStaticSwitchInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 284 · prototype

```
TArray<FNiagaraVariable> UNiagaraGraph::FindStaticSwitchInputs(bool bReachableOnly=false,const TArray<FNiagaraVariable> & InStaticVars=TArray<FNiagaraVariable> ()) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383959)

Комментарий исходника

```
Returns a list of variable inputs for all static switch nodes in the graph.
```

<a id="sym-395873"></a>

## UNiagaraGraph::BuildTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 287 · prototype

```
void UNiagaraGraph::BuildTraversal(TArray<class UNiagaraNode * > & OutNodesTraversed,ENiagaraScriptUsage TargetUsage,FGuid TargetUsageId,bool bEvaluateStaticSwitches=false) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383955)

Комментарий исходника

```
Get an in-order traversal of a graph by the specified target output script usage.
```

<a id="sym-395874"></a>

## UNiagaraGraph::BuildTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 288 · prototype

```
void UNiagaraGraph::BuildTraversal(TArray<class UNiagaraNode * > & OutNodesTraversed,UNiagaraNode * FinalNode,bool bEvaluateStaticSwitches=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383956)

<a id="sym-395875"></a>

## UNiagaraGraph::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 291 · prototype

```
void UNiagaraGraph::GetParameters(TArray<FNiagaraVariable> & Inputs,TArray<FNiagaraVariable> & Outputs) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383961)

Комментарий исходника

```
Generates a list of unique input and output parameters for when this script is used as a function.
```

<a id="sym-395876"></a>

## UNiagaraGraph::GetAllInputScriptVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 294 · prototype

```
void UNiagaraGraph::GetAllInputScriptVariables(TArray<UNiagaraScriptVariable * > & OutScriptVariables) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383962)

Комментарий исходника

```
Generates a list of all input parameters - including parameters in the Input namespace & Static Switch inputs.
```

<a id="sym-395877"></a>

## UNiagaraGraph::GetOutputNodeVariableIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 297 · prototype

```
int32 UNiagaraGraph::GetOutputNodeVariableIndex(const FNiagaraVariable & Attr) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383999)

Комментарий исходника

```
Returns the index of this variable in the output node of the graph. INDEX_NONE if this is not a valid attribute.
```

<a id="sym-395878"></a>

## UNiagaraGraph::GetOutputNodeVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 298 · prototype

```
void UNiagaraGraph::GetOutputNodeVariables(TArray<FNiagaraVariable> & OutAttributes) const
```

[Разбор связанной реализации](symbols-0384.md#sym-384000)

<a id="sym-395879"></a>

## UNiagaraGraph::GetOutputNodeVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 299 · prototype

```
void UNiagaraGraph::GetOutputNodeVariables(ENiagaraScriptUsage InTargetScriptUsage,TArray<FNiagaraVariable> & OutAttributes) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384001)

<a id="sym-395880"></a>

## UNiagaraGraph::HasNumericParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 301 · prototype

```
bool UNiagaraGraph::HasNumericParameters() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384004)

<a id="sym-395881"></a>

## UNiagaraGraph::HasParameterMapParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 303 · prototype

```
bool UNiagaraGraph::HasParameterMapParameters() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384002)

<a id="sym-395882"></a>

## UNiagaraGraph::GetPropertyMetadata

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 305 · prototype

```
bool UNiagaraGraph::GetPropertyMetadata(FName PropertyName,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384003)

<a id="sym-395883"></a>

## UNiagaraGraph::NotifyGraphNeedsRecompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 308 · prototype

```
void UNiagaraGraph::NotifyGraphNeedsRecompile()
```

[Разбор связанной реализации](symbols-0385.md#sym-384005)

Комментарий исходника

```
Signal to listeners that the graph has changed
```

<a id="sym-395884"></a>

## UNiagaraGraph::NotifyGraphDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 311 · prototype

```
void UNiagaraGraph::NotifyGraphDataInterfaceChanged()
```

[Разбор связанной реализации](symbols-0385.md#sym-384006)

Комментарий исходника

```
Notifies the graph that a contained data interface has changed.
```

<a id="sym-395885"></a>

## UNiagaraGraph::GetAllReferencedGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 314 · prototype

```
void UNiagaraGraph::GetAllReferencedGraphs(TArray<const UNiagaraGraph * > & Graphs) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384022)

Комментарий исходника

```
Get all referenced graphs in this specified graph, including this graph.
```

<a id="sym-395886"></a>

## UNiagaraGraph::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 317 · prototype

```
void UNiagaraGraph::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector)
```

[Разбор связанной реализации](symbols-0385.md#sym-384021)

Комментарий исходника

```
Gather all the change ids of external references for this specific graph traversal.
```

<a id="sym-395887"></a>

## UNiagaraGraph::IsOtherSynchronized

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 320 · prototype

```
bool UNiagaraGraph::IsOtherSynchronized(const FGuid & InChangeId) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384023)

Комментарий исходника

```
Determine if another item has been synchronized with this graph.
```

<a id="sym-395888"></a>

## UNiagaraGraph::MarkGraphRequiresSynchronization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 323 · prototype

```
void UNiagaraGraph::MarkGraphRequiresSynchronization(FString Reason)
```

[Разбор связанной реализации](symbols-0385.md#sym-384024)

Комментарий исходника

```
Identify that this graph has undergone changes that will require synchronization with a compiled script.
```

<a id="sym-395889"></a>

## UNiagaraGraph::NotifyGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 326 · prototype

```
void UNiagaraGraph::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-0384.md#sym-383910)

Комментарий исходника

```
A change was made to the graph that external parties should take note of. The ChangeID will be updated.
```

<a id="sym-395890"></a>

## UNiagaraGraph::GetChangeID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 331 · function

```
FGuid UNiagaraGraph::GetChangeID() const
```

AST · строки 331–331

```
331 Возвращает ChangeId
```

<a id="sym-395891"></a>

## UNiagaraGraph::GetCompileDataHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 334 · prototype

```
FNiagaraCompileHash UNiagaraGraph::GetCompileDataHash(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383935)

Комментарий исходника

```
Gets the current compile data hash associated with the output node traversal specified by InUsage and InUsageId. If the usage is not found, an invalid hash is returned.
```

<a id="sym-395892"></a>

## UNiagaraGraph::GetCompileReferencedDataHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 337 · prototype

```
FNiagaraCompileHash UNiagaraGraph::GetCompileReferencedDataHash(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383934)

Комментарий исходника

```
Gets the current reference data hash associated with the output node traversal specified by InUsage and InUsageId (Static variables & switches). If the usage is not found, an invalid hash is returned.
```

<a id="sym-395893"></a>

## UNiagaraGraph::GetBaseId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 340 · prototype

```
FGuid UNiagaraGraph::GetBaseId(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383936)

Комментарий исходника

```
Gets the current base id associated with the output node traversal specified by InUsage and InUsageId. If the usage is not found, an invalid guid is returned.
```

<a id="sym-395894"></a>

## UNiagaraGraph::ForceBaseId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 343 · prototype

```
void UNiagaraGraph::ForceBaseId(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,const FGuid InForcedBaseId)
```

[Разбор связанной реализации](symbols-0384.md#sym-383937)

Комментарий исходника

```
Forces the base compile id for the supplied script.  This should only be used to keep things consistent after an emitter merge.
```

<a id="sym-395895"></a>

## UNiagaraGraph::FindParameterMapDefaultValuePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 346 · prototype

```
UEdGraphPin * UNiagaraGraph::FindParameterMapDefaultValuePin(const FName VariableName,ENiagaraScriptUsage InUsage,ENiagaraScriptUsage InParentUsage) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383939)

Комментарий исходника

```
Walk through the graph for an ParameterMapGet nodes and see if any of them specify a default for VariableName.
```

<a id="sym-395896"></a>

## UNiagaraGraph::MultiFindParameterMapDefaultValuePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 347 · prototype

```
void UNiagaraGraph::MultiFindParameterMapDefaultValuePins(TConstArrayView<FName> VariableNames,ENiagaraScriptUsage InUsage,ENiagaraScriptUsage InParentUsage,TArrayView<UEdGraphPin * > DefaultPins) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383940)

<a id="sym-395897"></a>

## UNiagaraGraph::FindParameterMapDefaultValuePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 350 · prototype

```
TArray<UEdGraphPin * > UNiagaraGraph::FindParameterMapDefaultValuePins(const FName VariableName) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383923)

Комментарий исходника

```
Find all matching default pins for VariableName, irrespective of usage.
```

<a id="sym-395898"></a>

## UNiagaraGraph::ConditionalRefreshParameterReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 354 · prototype

```
void UNiagaraGraph::ConditionalRefreshParameterReferences()
```

[Разбор связанной реализации](symbols-0384.md#sym-383965)

Комментарий исходника

```
Rebuilds the internally stored ParameterRefrenceMap if it has been marked dirty.  Used to explicitly trigger the rebuild rather than
impliticly rebuilding it through a call to GetParameterReferenceMap().
```

<a id="sym-395899"></a>

## UNiagaraGraph::GetParameterReferenceMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 356 · prototype

```
const TMap<FNiagaraVariable,FNiagaraGraphParameterReferenceCollection> & UNiagaraGraph::GetParameterReferenceMap() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383966)

<a id="sym-395900"></a>

## UNiagaraGraph::GetMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 359 · prototype

```
TOptional<FNiagaraVariableMetaData> UNiagaraGraph::GetMetaData(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384025)

Комментарий исходника

```
Gets the meta-data associated with this variable, if it exists.
```

<a id="sym-395901"></a>

## UNiagaraGraph::SetMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 362 · prototype

```
void UNiagaraGraph::SetMetaData(const FNiagaraVariable & InVar,const FNiagaraVariableMetaData & MetaData)
```

[Разбор связанной реализации](symbols-0385.md#sym-384026)

Комментарий исходника

```
Sets the meta-data associated with this variable. Creates a new UNiagaraScriptVariable if the target variable cannot be found. Illegal to call on FNiagaraVariables that are Niagara Constants.
```

<a id="sym-395902"></a>

## UNiagaraGraph::GetAllMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 367 · prototype

```
const FScriptVariableMap & UNiagaraGraph::GetAllMetaData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-395903"></a>

## UNiagaraGraph::GetAllMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 368 · prototype

```
FScriptVariableMap & UNiagaraGraph::GetAllMetaData()
```

[Разбор связанной реализации](symbols-0384.md#sym-383964)

<a id="sym-395904"></a>

## UNiagaraGraph::GetScriptParameterHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 370 · function

```
UHierarchyRoot * UNiagaraGraph::GetScriptParameterHierarchyRoot() const
```

AST · строки 370–370

```
370 Возвращает ParameterHierarchyRoot
```

<a id="sym-395905"></a>

## UNiagaraGraph::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 372 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::GetScriptVariable(FNiagaraVariable Parameter) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383967)

<a id="sym-395906"></a>

## UNiagaraGraph::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 373 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::GetScriptVariable(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383968)

<a id="sym-395907"></a>

## UNiagaraGraph::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 374 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::GetScriptVariable(FGuid VariableGuid) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383969)

<a id="sym-395908"></a>

## UNiagaraGraph::GetChildScriptVariableGuidsForInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 375 · prototype

```
TArray<FGuid> UNiagaraGraph::GetChildScriptVariableGuidsForInput(FGuid VariableGuid) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383972)

<a id="sym-395909"></a>

## UNiagaraGraph::GetChildScriptVariablesForInput_Deprecated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 376 · prototype

```
TArray<UNiagaraScriptVariable * > UNiagaraGraph::GetChildScriptVariablesForInput_Deprecated(FGuid VariableGuid) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383970)

<a id="sym-395910"></a>

## UNiagaraGraph::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 379 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::AddParameter(const FNiagaraVariable & Parameter,bool bIsStaticSwitch=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383973)

Комментарий исходника

```
Adds parameter to the VariableToScriptVariable map.
```

<a id="sym-395911"></a>

## UNiagaraGraph::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 380 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::AddParameter(const FNiagaraVariable & Parameter,const FNiagaraVariableMetaData & ParameterMetaData,bool bIsStaticSwitch,bool bNotifyChanged)
```

[Разбор связанной реализации](symbols-0384.md#sym-383974)

<a id="sym-395912"></a>

## UNiagaraGraph::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 381 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::AddParameter(const UNiagaraScriptVariable * InScriptVar)
```

[Разбор связанной реализации](symbols-0384.md#sym-383975)

<a id="sym-395913"></a>

## UNiagaraGraph::AddParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 384 · prototype

```
void UNiagaraGraph::AddParameterReference(const FNiagaraVariable & Parameter,FNiagaraGraphParameterReference & NewParameterReference)
```

[Разбор связанной реализации](symbols-0384.md#sym-383979)

Комментарий исходника

```
Adds an FNiagaraGraphParameterReference to the ParameterToReferenceMap.
```

<a id="sym-395914"></a>

## UNiagaraGraph::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 387 · prototype

```
void UNiagaraGraph::RemoveParameter(const FNiagaraVariable & Parameter,bool bAllowDeleteStaticSwitch=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383980)

Комментарий исходника

```
Remove parameter from map and all the pins associated.
```

<a id="sym-395915"></a>

## UNiagaraGraph::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 399 · prototype

```
bool UNiagaraGraph::RenameParameter(const FNiagaraVariable & Parameter,FName NewName,bool bRenameRequestedFromStaticSwitch=false,bool * bMerged=nullptr,bool bSuppressEvents=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383985)

Комментарий исходника

```
Rename parameter from map and all the pins associated.

@param Parameter				The target FNiagaraVariable key to lookup the canonical UNiagaraScriptVariable to rename.
@param NewName				The new name to apply.
@param bFromStaticSwitch		Whether the target parameter is from a static switch. Used to determine whether to fixup binding strings.
@param bMerged				Whether or not the rename ended up merging with a different parameter because the names are the same.
@param bSuppressEvents		Whether or not to invoke UEdGraphNode::OnPinRenamed() when setting NewName on a node pin. If true, do not call UEdGraphNode::OnPinRenamed().
@return						true if the new name was applied.
```

<a id="sym-395916"></a>

## UNiagaraGraph::RenameParameterFromPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 402 · prototype

```
bool UNiagaraGraph::RenameParameterFromPin(const FNiagaraVariable & Parameter,FName NewName,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0384.md#sym-383982)

Комментарий исходника

```
Rename a pin inline in a graph. If this is the only instance used in the graph, then rename them all, otherwise make a duplicate.
```

<a id="sym-395917"></a>

## UNiagaraGraph::RenameStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 404 · prototype

```
bool UNiagaraGraph::RenameStaticSwitch(UNiagaraNodeStaticSwitch * SwitchNode,FName NewName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383986)

<a id="sym-395918"></a>

## UNiagaraGraph::ChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 411 · prototype

```
void UNiagaraGraph::ChangeParameterType(const TArray<FNiagaraVariable> & ParametersToChange,const FNiagaraTypeDefinition & NewType,bool bAllowOrphanedPins=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383918)

Комментарий исходника

```
Changes the type of existing graph parameters.
 Optionally creates orphaned pins for any connection that won't be kept, but tries to keep connections as long as types are matching.
 Changing multiple parameters at once helps with maintaining connections.
 CAUTION: Do not allow orphaned pins in the stack graphs, as they aren't user facing.
```

<a id="sym-395919"></a>

## UNiagaraGraph::ReplaceScriptReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 413 · prototype

```
void UNiagaraGraph::ReplaceScriptReferences(UNiagaraScript * OldScript,UNiagaraScript * NewScript)
```

[Разбор связанной реализации](symbols-0384.md#sym-383921)

<a id="sym-395920"></a>

## UNiagaraGraph::OnParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 416 · prototype

```
FOnParametersChanged & UNiagaraGraph::OnParametersChanged()
```

[Разбор связанной реализации](symbols-0384.md#sym-383922)

Комментарий исходника

```
Gets a delegate which is called whenever a parameter is added or removed
```

<a id="sym-395921"></a>

## UNiagaraGraph::OnDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 419 · prototype

```
FOnDataInterfaceChanged & UNiagaraGraph::OnDataInterfaceChanged()
```

[Разбор связанной реализации](symbols-0385.md#sym-384027)

Комментарий исходника

```
Gets a delegate which is called whenever a contained data interfaces changes.
```

<a id="sym-395922"></a>

## UNiagaraGraph::OnSubObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 422 · prototype

```
FOnSubObjectSelectionChanged & UNiagaraGraph::OnSubObjectSelectionChanged()
```

[Разбор связанной реализации](symbols-0385.md#sym-384028)

Комментарий исходника

```
Gets a delegate which is called whenever a custom subobject in the graph is selected
```

<a id="sym-395923"></a>

## UNiagaraGraph::ForceGraphToRecompileOnNextCheck

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 424 · prototype

```
void UNiagaraGraph::ForceGraphToRecompileOnNextCheck()
```

[Разбор связанной реализации](symbols-0385.md#sym-384020)

<a id="sym-395924"></a>

## UNiagaraGraph::AddOnGraphNeedsRecompileHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 427 · prototype

```
FDelegateHandle UNiagaraGraph::AddOnGraphNeedsRecompileHandler(const FOnGraphChanged::FDelegate & InHandler)
```

[Разбор связанной реализации](symbols-0384.md#sym-383907)

Комментарий исходника

```
Add a listener for OnGraphNeedsRecompile events
```

<a id="sym-395925"></a>

## UNiagaraGraph::RemoveOnGraphNeedsRecompileHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 430 · prototype

```
void UNiagaraGraph::RemoveOnGraphNeedsRecompileHandler(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0384.md#sym-383908)

Комментарий исходника

```
Remove a listener for OnGraphNeedsRecompile events
```

<a id="sym-395926"></a>

## UNiagaraGraph::GetCachedNumericConversion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 432 · prototype

```
FNiagaraTypeDefinition UNiagaraGraph::GetCachedNumericConversion(const class UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0385.md#sym-384007)

<a id="sym-395927"></a>

## UNiagaraGraph::GetNiagaraSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 434 · prototype

```
const class UEdGraphSchema_Niagara * UNiagaraGraph::GetNiagaraSchema() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384015)

<a id="sym-395928"></a>

## UNiagaraGraph::InvalidateNumericCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 436 · prototype

```
void UNiagaraGraph::InvalidateNumericCache()
```

[Разбор связанной реализации](symbols-0385.md#sym-384017)

<a id="sym-395929"></a>

## UNiagaraGraph::UpdateFunctionAliasByContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 442 · prototype

```
void UNiagaraGraph::UpdateFunctionAliasByContext(FNiagaraGraphFunctionAliasContext & FunctionAliasContext) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384018)

Комментарий исходника

```
If this graph is the source of a function call, it can add a string to the function name to discern it from different
function calls to the same graph. For example, if the graph contains static switches and two functions call it with
different switch parameters, the final function names in the hlsl must be different.
```

<a id="sym-395930"></a>

## UNiagaraGraph::ConditionalRebuildCompileIdCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 447 · prototype

```
void UNiagaraGraph::ConditionalRebuildCompileIdCache()
```

[Разбор связанной реализации](symbols-0385.md#sym-384011)

Комментарий исходника

```
In order to support reducing the number of times we need to fully generate the CompileId this function is introduced
to work with LastBuiltScriptVersionId & bHasValidLastBuiltScriptVersionId.
```

<a id="sym-395931"></a>

## UNiagaraGraph::RebuildCachedCompileIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 449 · prototype

```
void UNiagaraGraph::RebuildCachedCompileIds()
```

[Разбор связанной реализации](symbols-0385.md#sym-384012)

<a id="sym-395932"></a>

## UNiagaraGraph::CopyCachedReferencesMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 451 · prototype

```
void UNiagaraGraph::CopyCachedReferencesMap(UNiagaraGraph * TargetGraph)
```

[Разбор связанной реализации](symbols-0385.md#sym-384014)

<a id="sym-395933"></a>

## UNiagaraGraph::IsPinVisualWidgetProviderRegistered

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 453 · prototype

```
bool UNiagaraGraph::IsPinVisualWidgetProviderRegistered() const
```

Реализация для этой записи пока не установлена.

<a id="sym-395934"></a>

## UNiagaraGraph::ScriptVariableChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 455 · prototype

```
void UNiagaraGraph::ScriptVariableChanged(FNiagaraVariable Variable)
```

[Разбор связанной реализации](symbols-0384.md#sym-383987)

<a id="sym-395935"></a>

## UNiagaraGraph::GetOwningEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 457 · prototype

```
FVersionedNiagaraEmitter UNiagaraGraph::GetOwningEmitter() const
```

[Разбор связанной реализации](symbols-0384.md#sym-383988)

<a id="sym-395936"></a>

## UNiagaraGraph::SynchronizeScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 463 · prototype

```
bool UNiagaraGraph::SynchronizeScriptVariable(const UNiagaraScriptVariable * SourceScriptVar,UNiagaraScriptVariable * DestScriptVar=nullptr,bool bIgnoreChangeId=false)
```

[Разбор связанной реализации](symbols-0384.md#sym-383989)

Комментарий исходника

```
Synchronize all the properties of DestScriptVar to those of SourceScriptVar, as well as propagating those changes through the graph (pin variable names and default values on pins.) 
 If DestScriptVar is not set, find a script variable with the same key as the SourceScriptVar.
 Returns bool to signify if DestScriptVar was modified.
```

<a id="sym-395937"></a>

## UNiagaraGraph::SynchronizeParameterDefinitionsScriptVariableRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 466 · prototype

```
bool UNiagaraGraph::SynchronizeParameterDefinitionsScriptVariableRemoved(const FGuid RemovedScriptVarId)
```

[Разбор связанной реализации](symbols-0384.md#sym-383991)

Комментарий исходника

```
Find a script variable with the same key as RemovedScriptVarId and unmark it as being sourced from a parameter definitions.
```

<a id="sym-395938"></a>

## UNiagaraGraph::SynchronizeParametersWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 476 · prototype

```
void UNiagaraGraph::SynchronizeParametersWithParameterDefinitions(const TArray<UNiagaraParameterDefinitions * > TargetDefinitions,const TArray<UNiagaraParameterDefinitions * > AllDefinitions,const TSet<FGuid> & AllDefinitionsParameterIds,INiagaraParameterDefinitionsSubscriber * Subscriber,FSynchronizeWithParameterDefinitionsArgs Args)
```

[Разбор связанной реализации](symbols-0384.md#sym-383992)

Комментарий исходника

```
Synchronize all source script variables that have been changed or removed from the parameter definitions to all eligible destination script variables owned by the graph. 

 @param TargetDefinitions			The set of parameter definitions that will be synchronized with the graph parameters.
@param AllDefinitions				All parameter definitions in the project. Used to add new subscriptions to definitions if specified in Args.
 @param AllDefinitionsParameterIds	All unique Ids of all parameter definitions. 
@param Subscriber					The INiagaraParameterDefinitionsSubscriber that owns the graph. Used to add new subscriptions to definitions if specified in Args.
@param Args							Additional arguments that specify how to perform the synchronization.
```

<a id="sym-395939"></a>

## UNiagaraGraph::RenameAssignmentAndSetNodePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 487 · prototype

```
void UNiagaraGraph::RenameAssignmentAndSetNodePins(const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383998)

Комментарий исходника

```
Rename all assignment and map set node pins. 
 Used when synchronizing definitions with source scripts of systems and emitters.
```

<a id="sym-395940"></a>

## UNiagaraGraph::MakeUniqueParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 490 · prototype

```
FName UNiagaraGraph::MakeUniqueParameterName(const FName & InName)
```

[Разбор связанной реализации](symbols-0384.md#sym-383977)

Комментарий исходника

```
Go through all known parameter names in this graph and generate a new unique one.
```

<a id="sym-395941"></a>

## UNiagaraGraph::MakeUniqueParameterNameAcrossGraphs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 492 · prototype

```
FName UNiagaraGraph::MakeUniqueParameterNameAcrossGraphs(const FName & InName,TArray<TWeakObjectPtr<UNiagaraGraph>> & InGraphs)
```

[Разбор связанной реализации](symbols-0384.md#sym-383978)

<a id="sym-395942"></a>

## UNiagaraGraph::StandardizeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 494 · prototype

```
FName UNiagaraGraph::StandardizeName(FName Name,ENiagaraScriptUsage Usage,bool bIsGet,bool bIsSet)
```

[Разбор связанной реализации](symbols-0384.md#sym-383925)

<a id="sym-395943"></a>

## UNiagaraGraph::CollectVarsToInOutPinsMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 497 · prototype

```
const TMap<FNiagaraVariable,FInputPinsAndOutputPins> UNiagaraGraph::CollectVarsToInOutPinsMap() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384034)

Комментарий исходника

```
Helper to get a map of variables to all input/output pins with the same name.
```

<a id="sym-395944"></a>

## UNiagaraGraph::GetAllScriptVariableGuids

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 499 · prototype

```
void UNiagaraGraph::GetAllScriptVariableGuids(TArray<FGuid> & VariableGuids) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384035)

<a id="sym-395945"></a>

## UNiagaraGraph::GetAllVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 500 · prototype

```
void UNiagaraGraph::GetAllVariables(TArray<FNiagaraVariable> & Variables) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384037)

<a id="sym-395946"></a>

## UNiagaraGraph::IsStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 501 · prototype

```
TOptional<bool> UNiagaraGraph::IsStaticSwitch(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384040)

<a id="sym-395947"></a>

## UNiagaraGraph::GetStaticSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 502 · prototype

```
TOptional<int32> UNiagaraGraph::GetStaticSwitchDefaultValue(const FNiagaraVariable & Variable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-395948"></a>

## UNiagaraGraph::GetDefaultMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 503 · prototype

```
TOptional<ENiagaraDefaultMode> UNiagaraGraph::GetDefaultMode(const FNiagaraVariable & Variable,FNiagaraScriptVariableBinding * Binding=nullptr) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384042)

<a id="sym-395949"></a>

## UNiagaraGraph::GetScriptVariableGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 504 · prototype

```
TOptional<FGuid> UNiagaraGraph::GetScriptVariableGuid(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384043)

<a id="sym-395950"></a>

## UNiagaraGraph::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 505 · prototype

```
TOptional<FNiagaraVariable> UNiagaraGraph::GetVariable(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384044)

<a id="sym-395951"></a>

## UNiagaraGraph::HasVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 506 · prototype

```
bool UNiagaraGraph::HasVariable(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384039)

<a id="sym-395952"></a>

## UNiagaraGraph::SetIsStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 508 · prototype

```
void UNiagaraGraph::SetIsStaticSwitch(const FNiagaraVariable & Variable,bool InValue)
```

[Разбор связанной реализации](symbols-0385.md#sym-384045)

<a id="sym-395953"></a>

## UNiagaraGraph::ReferencesStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 510 · prototype

```
bool UNiagaraGraph::ReferencesStaticVariable(FNiagaraStaticVariableSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384046)

<a id="sym-395954"></a>

## UNiagaraGraph::MigrateParameterScriptDataToHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 513 · prototype

```
void UNiagaraGraph::MigrateParameterScriptDataToHierarchyRoot(FVersionedNiagaraScriptData & OwnerData)
```

[Разбор связанной реализации](symbols-0385.md#sym-384047)

Комментарий исходника

```
Migrates the deprecated data from the provided OwnerData and populates the ParameterHierarchyRoot
```

<a id="sym-395955"></a>

## UNiagaraGraph::RebuildNumericCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 516 · prototype

```
void UNiagaraGraph::RebuildNumericCache()
```

[Разбор связанной реализации](symbols-0385.md#sym-384016)

<a id="sym-395956"></a>

## UNiagaraGraph::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 519 · prototype

```
void UNiagaraGraph::ResolveNumerics(TMap<UNiagaraNode *,bool> & VisitedNodes,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0385.md#sym-384019)

<a id="sym-395957"></a>

## UNiagaraGraph::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 520 · prototype

```
bool UNiagaraGraph::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor,const TArray<UNiagaraNode * > & InTraversal) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384008)

<a id="sym-395958"></a>

## UNiagaraGraph::CreateScriptVariableInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 521 · prototype

```
UNiagaraScriptVariable * UNiagaraGraph::CreateScriptVariableInternal(const FNiagaraVariable & Parameter,const FNiagaraVariableMetaData & ParameterMetaData,bool bIsStaticSwitch)
```

[Разбор связанной реализации](symbols-0384.md#sym-383976)

<a id="sym-395959"></a>

## UNiagaraGraph::NotifyGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 524 · prototype

```
void UNiagaraGraph::NotifyGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0384.md#sym-383909)

<a id="sym-395960"></a>

## UNiagaraGraph::RefreshParameterReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 527 · prototype

```
void UNiagaraGraph::RefreshParameterReferences() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384029)

Комментарий исходника

```
Find parameters in the graph.
```

<a id="sym-395961"></a>

## UNiagaraGraph::InvalidateCachedParameterData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 530 · prototype

```
void UNiagaraGraph::InvalidateCachedParameterData()
```

[Разбор связанной реализации](symbols-0385.md#sym-384033)

Комментарий исходника

```
Marks the found parameter collections as invalid so they're rebuilt the next time they're requested.
```

<a id="sym-395962"></a>

## UNiagaraGraph::FindReachableNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 536 · prototype

```
TArray<UEdGraphNode * > UNiagaraGraph::FindReachableNodes(const TArray<FNiagaraVariable> & InStaticVars) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383960)

Комментарий исходника

```
Find all nodes in the graph that can be reached during compilation.
```

<a id="sym-395963"></a>

## UNiagaraGraph::ValidateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 539 · prototype

```
void UNiagaraGraph::ValidateDefaultPins()
```

[Разбор связанной реализации](symbols-0384.md#sym-383924)

Комментарий исходника

```
Compares the values on the default pins with the metadata and syncs the two if necessary
```

<a id="sym-395964"></a>

## UNiagaraGraph::StandardizeParameterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 541 · prototype

```
void UNiagaraGraph::StandardizeParameterNames()
```

[Разбор связанной реализации](symbols-0384.md#sym-383927)

<a id="sym-395965"></a>

## UNiagaraGraph::VariableLess

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 543 · prototype

```
bool UNiagaraGraph::VariableLess(const FNiagaraVariable & Lhs,const FNiagaraVariable & Rhs)
```

[Разбор связанной реализации](symbols-0384.md#sym-383929)

<a id="sym-395966"></a>

## UNiagaraGraph::GetScriptVariableData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 544 · prototype

```
TOptional<FNiagaraScriptVariableData> UNiagaraGraph::GetScriptVariableData(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0384.md#sym-383930)

<a id="sym-395967"></a>

## UNiagaraGraph::FixupReferenceCollectionsPostRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 546 · prototype

```
void UNiagaraGraph::FixupReferenceCollectionsPostRename(const FNiagaraVariable & OrigVariable,const FNiagaraVariable & DestVariable,bool bParameterMerged,bool bSuppressEvents)
```

[Разбор связанной реализации](symbols-0384.md#sym-383984)

<a id="sym-395968"></a>

## UNiagaraGraph::PostLoad_LWCFixup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 548 · prototype

```
void UNiagaraGraph::PostLoad_LWCFixup(int32 NiagaraVersion)
```

[Разбор связанной реализации](symbols-0384.md#sym-383911)

<a id="sym-395969"></a>

## UNiagaraGraph::PostLoad_ManageScriptVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraph.h, строка 549 · prototype

```
void UNiagaraGraph::PostLoad_ManageScriptVariables(int32 NiagaraVersion)
```

[Разбор связанной реализации](symbols-0384.md#sym-383912)

<a id="sym-395970"></a>

## FNiagaraGraphDataCache::FNiagaraGraphDataCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 19 · prototype

```
FNiagaraGraphDataCache::FNiagaraGraphDataCache()
```

[Разбор связанной реализации](symbols-0385.md#sym-384050)

<a id="sym-395971"></a>

## FNiagaraGraphDataCache::GetStackFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 21 · prototype

```
void FNiagaraGraphDataCache::GetStackFunctionInputs(const UNiagaraNodeFunctionCall & FunctionCallNode,TConstArrayView<FNiagaraVariable> StaticVars,TArray<FNiagaraVariable> & OutInputVariables,FCompileConstantResolver ConstantResolver,FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled)
```

[Разбор связанной реализации](symbols-0385.md#sym-384052)

<a id="sym-395972"></a>

## FNiagaraGraphDataCache::GetStackFunctionInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 22 · prototype

```
void FNiagaraGraphDataCache::GetStackFunctionInputs(const UNiagaraNodeFunctionCall & FunctionCallNode,TConstArrayView<FNiagaraVariable> StaticVars,TArray<FNiagaraVariable> & OutInputVariables,TSet<FNiagaraVariable> & OutHiddenVariables,FCompileConstantResolver ConstantResolver,FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled)
```

[Разбор связанной реализации](symbols-0385.md#sym-384053)

<a id="sym-395973"></a>

## FNiagaraGraphDataCache::InvalidateCache

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 24 · prototype

```
void FNiagaraGraphDataCache::InvalidateCache()
```

[Разбор связанной реализации](symbols-0385.md#sym-384054)

<a id="sym-395974"></a>

## FNiagaraGraphDataCache::GetStackFunctionInputsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 27 · prototype

```
void FNiagaraGraphDataCache::GetStackFunctionInputsInternal(const UNiagaraNodeFunctionCall & FunctionCallNode,const UNiagaraGraph * CalledGraph,TConstArrayView<FNiagaraVariable> StaticVars,TArray<FNiagaraVariable> & OutInputVariables,FCompileConstantResolver ConstantResolver,FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions Options,bool bIgnoreDisabled,bool bFilterForCompilation)
```

[Разбор связанной реализации](symbols-0385.md#sym-384051)

<a id="sym-395975"></a>

## FNiagaraGraphDataCache::FStackFunctionInputPinKey::FStackFunctionInputPinKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 39 · prototype

```
FNiagaraGraphDataCache::FStackFunctionInputPinKey::FStackFunctionInputPinKey(const UNiagaraNodeFunctionCall & FunctionCallNode,const UNiagaraGraph * CalledGraph,TConstArrayView<FNiagaraVariable> StaticVazriables,const FCompileConstantResolver & InConstantResolver,FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions InOptions,bool bInIgnoreDisabled,bool bInFilterForCompilation)
```

[Разбор связанной реализации](symbols-0385.md#sym-384055)

<a id="sym-395976"></a>

## FNiagaraGraphDataCache::FStackFunctionInputPinKey::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 40 · prototype

```
bool FNiagaraGraphDataCache::FStackFunctionInputPinKey::operator ==(const FStackFunctionInputPinKey & Other) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384056)

<a id="sym-395977"></a>

## FNiagaraGraphDataCache::GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 42 · function

```
uint32 FNiagaraGraphDataCache::GetTypeHash(const FStackFunctionInputPinKey & Key)
```

AST · строки 42–45

```
44 Возвращает Key.Hash
```

<a id="sym-395978"></a>

## FNiagaraGraphDataCache::FStackFunctionInputPinKey::GetGraphChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraGraphDataCache.h, строка 47 · function

```
const FGuid & FNiagaraGraphDataCache::FStackFunctionInputPinKey::GetGraphChangeId() const
```

Границы Ctags · строки 47–50

```
49 Возвращает FunctionCallGraphChangeId
```

<a id="sym-395979"></a>

## FNiagaraCompileEventToken::Create

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 21 · prototype

```
TSharedRef<FNiagaraCompileEventToken> FNiagaraCompileEventToken::Create(const FString & InScriptAssetPath,const FText & InMessage,const TOptional<const FGuid> & InNodeGUID=TOptional<const FGuid> (),const TOptional<const FGuid> & InPinGUID=TOptional<const FGuid> ())
```

[Разбор связанной реализации](symbols-0385.md#sym-384965)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-395980"></a>

## FNiagaraCompileEventToken::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 29 · function

```
EMessageToken::Type FNiagaraCompileEventToken::GetType() const
```

AST · строки 29–32

```
31 Возвращает EMessageToken::AssetName
```

<a id="sym-395981"></a>

## FNiagaraCompileEventToken::FNiagaraCompileEventToken

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 37 · prototype

```
FNiagaraCompileEventToken::FNiagaraCompileEventToken(const FString & InScriptAssetPath,const FText & InMessage,const TOptional<const FGuid> & InNodeGUID,const TOptional<const FGuid> & InPinGUID)
```

[Разбор связанной реализации](symbols-0385.md#sym-384963)

Комментарий исходника

```
Private constructor
```

<a id="sym-395982"></a>

## FNiagaraCompileEventToken::OpenScriptAssetByPathAndFocusNodeOrPinIfSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 49 · prototype

```
void FNiagaraCompileEventToken::OpenScriptAssetByPathAndFocusNodeOrPinIfSet(const TSharedRef<IMessageToken> & Token,FString InScriptAssetPath,const TOptional<const FGuid> InNodeGUID,const TOptional<const FGuid> InPinGUID)
```

[Разбор связанной реализации](symbols-0385.md#sym-384964)

Комментарий исходника

```
Find and open an asset in editor
@param	Token			The token that was clicked
@param	InAssetPath		The asset to find
```

<a id="sym-395983"></a>

## INiagaraMessageRegistrationHandle::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 67 · function

```
INiagaraMessageRegistrationHandle::DECLARE_DELEGATE_OneParam(FOnRequestRefresh,const TArray<TSharedRef<const INiagaraMessage>> &)
```

Границы Ctags · строки 67–71

```
71 Пустое тело функции.
```

<a id="sym-395984"></a>

## INiagaraMessageRegistrationHandle::~INiagaraMessageRegistrationHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 73 · prototype

```
INiagaraMessageRegistrationHandle::~INiagaraMessageRegistrationHandle()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-395985"></a>

## INiagaraMessageRegistrationHandle::FilterMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 75 · prototype

```
TArray<TSharedRef<const INiagaraMessage>> INiagaraMessageRegistrationHandle::FilterMessages(const TArray<TSharedRef<const INiagaraMessage>> & Messages,const uint32 & DesiredTopicBitfield) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-395986"></a>

## INiagaraMessageRegistrationHandle::GetOnRequestRefresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 77 · function

```
FOnRequestRefresh & INiagaraMessageRegistrationHandle::GetOnRequestRefresh()
```

Границы Ctags · строки 77–77

```
77 Возвращает RefreshDelegate
```

<a id="sym-395987"></a>

## INiagaraMessageRegistrationHandle::GetTopicBitfield

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 78 · function

```
uint32 INiagaraMessageRegistrationHandle::GetTopicBitfield() const
```

AST · строки 78–78

```
78 Возвращает TopicBitfield
```

<a id="sym-395988"></a>

## FNiagaraMessageTopicRegistrationHandle::FNiagaraMessageTopicRegistrationHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 88 · function

```
FNiagaraMessageTopicRegistrationHandle::FNiagaraMessageTopicRegistrationHandle(const uint32 InTopicBitfield)
```

AST · строки 88–90

```
89 Инициализирует — : INiagaraMessageRegistrationHandle(InTopicBitfield)
90 Пустое тело функции.
```

<a id="sym-395989"></a>

## FNiagaraMessageTopicRegistrationHandle::FilterMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 92 · prototype

```
TArray<TSharedRef<const INiagaraMessage>> FNiagaraMessageTopicRegistrationHandle::FilterMessages(const TArray<TSharedRef<const INiagaraMessage>> & Messages,const uint32 & DesiredTopicBitfield) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384966)

<a id="sym-395990"></a>

## FNiagaraMessageObjectRegistrationHandle::FNiagaraMessageObjectRegistrationHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 98 · function

```
FNiagaraMessageObjectRegistrationHandle::FNiagaraMessageObjectRegistrationHandle(const FObjectKey & InObjectKey)
```

AST · строки 98–101

```
99 Инициализирует — : INiagaraMessageRegistrationHandle(INT32_MAX) //Pure object registrations listen for every topic , ObjectKey(InObjectKey)
101 Пустое тело функции.
```

<a id="sym-395991"></a>

## FNiagaraMessageObjectRegistrationHandle::FilterMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 103 · prototype

```
TArray<TSharedRef<const INiagaraMessage>> FNiagaraMessageObjectRegistrationHandle::FilterMessages(const TArray<TSharedRef<const INiagaraMessage>> & Messages,const uint32 & DesiredTopicBitfield) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384968)

<a id="sym-395992"></a>

## FNiagaraMessageManager::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 113 · prototype

```
FNiagaraMessageManager * FNiagaraMessageManager::Get()
```

[Разбор связанной реализации](symbols-0385.md#sym-384944)

<a id="sym-395993"></a>

## FNiagaraMessageManager::AddMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 115 · prototype

```
void FNiagaraMessageManager::AddMessage(const TSharedRef<const INiagaraMessage> & InMessage,const FGuid & InMessageAssetKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384945)

<a id="sym-395994"></a>

## FNiagaraMessageManager::AddMessageJob

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 117 · prototype

```
void FNiagaraMessageManager::AddMessageJob(TUniquePtr<const INiagaraMessageJob> && InMessageJob,const FGuid & InMessageJobAssetKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384946)

<a id="sym-395995"></a>

## FNiagaraMessageManager::ClearAssetMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 119 · prototype

```
void FNiagaraMessageManager::ClearAssetMessages(const FGuid & AssetKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384947)

<a id="sym-395996"></a>

## FNiagaraMessageManager::ClearAssetMessagesForTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 121 · prototype

```
void FNiagaraMessageManager::ClearAssetMessagesForTopic(const FGuid & AssetKey,const FName & Topic)
```

[Разбор связанной реализации](symbols-0385.md#sym-384948)

<a id="sym-395997"></a>

## FNiagaraMessageManager::ClearAssetMessagesForObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 123 · prototype

```
void FNiagaraMessageManager::ClearAssetMessagesForObject(const FGuid & AssetKey,const FObjectKey & ObjectKeys)
```

[Разбор связанной реализации](symbols-0385.md#sym-384949)

<a id="sym-395998"></a>

## FNiagaraMessageManager::GetStringForScriptUsageInStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 125 · prototype

```
const TOptional<const FString> FNiagaraMessageManager::GetStringForScriptUsageInStack(const ENiagaraScriptUsage InScriptUsage)
```

[Разбор связанной реализации](symbols-0385.md#sym-384950)

<a id="sym-395999"></a>

## FNiagaraMessageManager::RegisterMessageTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 127 · prototype

```
void FNiagaraMessageManager::RegisterMessageTopic(FName TopicName)
```

[Разбор связанной реализации](symbols-0385.md#sym-384951)

<a id="sym-396000"></a>

## FNiagaraMessageManager::RegisterAdditionalMessageLogTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 128 · prototype

```
void FNiagaraMessageManager::RegisterAdditionalMessageLogTopic(FName MessageLogTopicName)
```

[Разбор связанной реализации](symbols-0385.md#sym-384952)

