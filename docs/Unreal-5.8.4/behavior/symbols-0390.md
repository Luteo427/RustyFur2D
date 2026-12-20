# Записи 389001–390000

[По модулям](README.md) · [Предыдущий том](symbols-0389.md) · [Следующий том](symbols-0391.md)

<a id="sym-389001"></a>

## FNiagaraEditorNiagaraIDTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 506 · function

```
bool FNiagaraEditorNiagaraIDTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 506–509

```
508 Возвращает true
```

<a id="sym-389002"></a>

## FNiagaraEditorNiagaraIDTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 511 · function

```
FString FNiagaraEditorNiagaraIDTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

AST · строки 511–516

```
513 Вызывает checkf(AllocatedVariable.IsDataAllocated(), TEXT("Can not generate a default value string for an unallocated variable."))
514 Объявляет — FNiagaraID Value = AllocatedVariable.GetValue<FNiagaraID>();
515 Возвращает FString::Printf(TEXT("%i,%i"), Value.Index, Value.AcquireTag)
```

<a id="sym-389003"></a>

## FNiagaraEditorNiagaraIDTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.cpp, строка 518 · function

```
bool FNiagaraEditorNiagaraIDTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

AST · строки 518–543

```
520 Если (StringValue == TEXT("0"))
523   Вызывает Variable.SetValue(FNiagaraID())
524   Возвращает true
526 Иначе
528   Объявляет — TArray<FString> ValueParts;
529   Вызывает StringValue.ParseIntoArray(ValueParts, TEXT(","))
530   Если (ValueParts.Num() == 2)
532     Объявляет — int32 Index;
533     Объявляет — int32 AcquireTag;
534     Если (LexTryParseString(Index, *ValueParts[0]) && LexTryParseString(AcquireTag, *ValueParts[1]))
536       Объявляет — FNiagaraID Value(Index, AcquireTag);
537       Вызывает Variable.SetValue(Value)
538       Возвращает true
542 Возвращает false
```

<a id="sym-389004"></a>

## FNiagaraEditorVector2TypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 15 · function

```
bool FNiagaraEditorVector2TypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-389005"></a>

## FNiagaraEditorVector2TypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 16 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorVector2TypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388955)

<a id="sym-389006"></a>

## FNiagaraEditorVector2TypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 17 · prototype

```
bool FNiagaraEditorVector2TypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388956)

<a id="sym-389007"></a>

## FNiagaraEditorVector2TypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 18 · prototype

```
FString FNiagaraEditorVector2TypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388957)

<a id="sym-389008"></a>

## FNiagaraEditorVector2TypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 19 · prototype

```
bool FNiagaraEditorVector2TypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388958)

<a id="sym-389009"></a>

## FNiagaraEditorVector2TypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 20 · prototype

```
FText FNiagaraEditorVector2TypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388959)

<a id="sym-389010"></a>

## FNiagaraEditorVector2TypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 21 · prototype

```
FText FNiagaraEditorVector2TypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388960)

<a id="sym-389011"></a>

## FNiagaraEditorVector3TypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 29 · function

```
bool FNiagaraEditorVector3TypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-389012"></a>

## FNiagaraEditorVector3TypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 30 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorVector3TypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388968)

<a id="sym-389013"></a>

## FNiagaraEditorVector3TypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 31 · prototype

```
bool FNiagaraEditorVector3TypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388969)

<a id="sym-389014"></a>

## FNiagaraEditorVector3TypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 32 · prototype

```
FString FNiagaraEditorVector3TypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388970)

<a id="sym-389015"></a>

## FNiagaraEditorVector3TypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 33 · prototype

```
bool FNiagaraEditorVector3TypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388971)

<a id="sym-389016"></a>

## FNiagaraEditorVector3TypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 34 · prototype

```
FText FNiagaraEditorVector3TypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388972)

<a id="sym-389017"></a>

## FNiagaraEditorVector3TypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 35 · prototype

```
FText FNiagaraEditorVector3TypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388973)

<a id="sym-389018"></a>

## FNiagaraEditorVector4TypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 43 · function

```
bool FNiagaraEditorVector4TypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-389019"></a>

## FNiagaraEditorVector4TypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 44 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorVector4TypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388981)

<a id="sym-389020"></a>

## FNiagaraEditorVector4TypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 45 · prototype

```
bool FNiagaraEditorVector4TypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388982)

<a id="sym-389021"></a>

## FNiagaraEditorVector4TypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 46 · prototype

```
FString FNiagaraEditorVector4TypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388983)

<a id="sym-389022"></a>

## FNiagaraEditorVector4TypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 47 · prototype

```
bool FNiagaraEditorVector4TypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388984)

<a id="sym-389023"></a>

## FNiagaraEditorVector4TypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 48 · prototype

```
FText FNiagaraEditorVector4TypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388985)

<a id="sym-389024"></a>

## FNiagaraEditorVector4TypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 49 · prototype

```
FText FNiagaraEditorVector4TypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388986)

<a id="sym-389025"></a>

## FNiagaraEditorQuatTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 57 · function

```
bool FNiagaraEditorQuatTypeUtilities::CanProvideDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-389026"></a>

## FNiagaraEditorQuatTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 58 · prototype

```
void FNiagaraEditorQuatTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-389000)

<a id="sym-389027"></a>

## FNiagaraEditorQuatTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 59 · function

```
bool FNiagaraEditorQuatTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-389028"></a>

## FNiagaraEditorQuatTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 60 · prototype

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorQuatTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388994)

<a id="sym-389029"></a>

## FNiagaraEditorQuatTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 61 · prototype

```
bool FNiagaraEditorQuatTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0389.md#sym-388995)

<a id="sym-389030"></a>

## FNiagaraEditorQuatTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 62 · prototype

```
FString FNiagaraEditorQuatTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388996)

<a id="sym-389031"></a>

## FNiagaraEditorQuatTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 63 · prototype

```
bool FNiagaraEditorQuatTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388997)

<a id="sym-389032"></a>

## FNiagaraEditorQuatTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 64 · prototype

```
FText FNiagaraEditorQuatTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388998)

<a id="sym-389033"></a>

## FNiagaraEditorQuatTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 65 · prototype

```
FText FNiagaraEditorQuatTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0389.md#sym-388999)

<a id="sym-389034"></a>

## FNiagaraEditorNiagaraIDTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 73 · prototype

```
bool FNiagaraEditorNiagaraIDTypeUtilities::CanHandlePinDefaults() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389001)

Комментарий исходника

```
~ INiagaraEditorTypeUtilities interface.
```

<a id="sym-389035"></a>

## FNiagaraEditorNiagaraIDTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 74 · prototype

```
FString FNiagaraEditorNiagaraIDTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389002)

<a id="sym-389036"></a>

## FNiagaraEditorNiagaraIDTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/TypeEditorUtilities/NiagaraVectorTypeEditorUtilities.h, строка 75 · prototype

```
bool FNiagaraEditorNiagaraIDTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389003)

<a id="sym-389037"></a>

## NiagaraScriptResults::GetStackEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 19 · function

```
TArray<T * > NiagaraScriptResults::GetStackEntries(UNiagaraStackViewModel * StackViewModel,bool bRefresh=false)
```

AST · строки 19–41

```
21 Объявляет — TArray<T*> Results;
22 Объявляет — TArray<UNiagaraStackEntry*> EntriesToCheck;
23 Если (UNiagaraStackEntry* RootEntry = StackViewModel->GetRootEntry())
25   Если (bRefresh)
27     Вызывает RootEntry->RefreshChildren()
29   Вызывает RootEntry->GetUnfilteredChildren(EntriesToCheck)
31 Цикл с условием — while (EntriesToCheck.Num() > 0)
33   Объявляет — UNiagaraStackEntry* Entry = EntriesToCheck.Pop();
34   Если (T* ItemToCheck = Cast<T>(Entry))
36     Вызывает Results.Add(ItemToCheck)
38   Вызывает Entry->GetUnfilteredChildren(EntriesToCheck)
40 Возвращает Results
```

<a id="sym-389038"></a>

## NiagaraScriptResults::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 44 · function

```
T NiagaraScriptResults::GetValue(const UNiagaraClipboardFunctionInput * Input)
```

AST · строки 44–56

```
46 Объявляет — T Value;
47 Если (Input == nullptr || Input->InputType.GetSize() != sizeof(T) || Input->Local.Num() != sizeof(T))
49   Вызывает FMemory::Memzero(Value)
51 Иначе
53   Вызывает FMemory::Memcpy(&Value, Input->Local.GetData(), sizeof(T))
55 Возвращает Value
```

<a id="sym-389039"></a>

## NiagaraScriptResults::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 59 · function

```
void NiagaraScriptResults::SetValue(UNiagaraPythonScriptModuleInput * ModuleInput,T Data)
```

AST · строки 59–66

```
61 Объявляет — TArray<uint8> LocalData;
62 Вызывает LocalData.SetNumZeroed(sizeof(T))
63 Вызывает FMemory::Memcpy(LocalData.GetData(), &Data, sizeof(T))
64 Объявляет — const UNiagaraClipboardFunctionInput* Input = ModuleInput->Input;
65 Записывает в ModuleInput->Input значение UNiagaraClipboardFunctionInput::CreateLocalValue(ModuleInput, Input->InputName, Input->InputType, Input->bEditConditionValue, LocalData)
```

<a id="sym-389040"></a>

## UNiagaraPythonScriptModuleInput::IsSet

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 69 · function

```
bool UNiagaraPythonScriptModuleInput::IsSet() const
```

AST · строки 69–72

```
71 Возвращает Input && Input->InputType.IsValid()
```

<a id="sym-389041"></a>

## UNiagaraPythonScriptModuleInput::IsLocalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 74 · function

```
bool UNiagaraPythonScriptModuleInput::IsLocalValue() const
```

AST · строки 74–77

```
76 Возвращает IsSet() && Input->ValueMode == ENiagaraClipboardFunctionInputValueMode::Local
```

<a id="sym-389042"></a>

## UNiagaraPythonScriptModuleInput::IsLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 79 · function

```
bool UNiagaraPythonScriptModuleInput::IsLinkedValue() const
```

AST · строки 79–82

```
81 Возвращает IsSet() && Input->ValueMode == ENiagaraClipboardFunctionInputValueMode::Linked
```

<a id="sym-389043"></a>

## UNiagaraPythonScriptModuleInput::AsFloat

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 84 · function

```
float UNiagaraPythonScriptModuleInput::AsFloat() const
```

AST · строки 84–92

```
86 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetFloatDef())
88   Объявляет — FNiagaraVariable LocalInput;
89   Возвращает NiagaraScriptResults::GetValue<float>(Input)
91 Возвращает 0
```

<a id="sym-389044"></a>

## UNiagaraPythonScriptModuleInput::AsInt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 94 · function

```
int32 UNiagaraPythonScriptModuleInput::AsInt() const
```

AST · строки 94–105

```
96 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetIntDef())
98   Возвращает NiagaraScriptResults::GetValue<int32>(Input)
100 Если (IsSet() && Input->InputType.IsEnum())
102   Возвращает NiagaraScriptResults::GetValue<int32>(Input)
104 Возвращает 0
```

<a id="sym-389045"></a>

## UNiagaraPythonScriptModuleInput::AsBool

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 107 · function

```
bool UNiagaraPythonScriptModuleInput::AsBool() const
```

AST · строки 107–119

```
109 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetBoolDef())
111   Если (Input->Local.Num() != sizeof(FNiagaraBool))
113     Возвращает false
115   Объявляет — const FNiagaraBool* BoolStruct = reinterpret_cast<const FNiagaraBool*>(Input->Local.GetData());
116   Возвращает BoolStruct->GetValue()
118 Возвращает false
```

<a id="sym-389046"></a>

## UNiagaraPythonScriptModuleInput::AsVec2

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 121 · function

```
FVector2D UNiagaraPythonScriptModuleInput::AsVec2() const
```

AST · строки 121–128

```
123 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetVec2Def())
125   Возвращает NiagaraScriptResults::GetValue<FVector2D>(Input)
127 Возвращает FVector2D()
```

<a id="sym-389047"></a>

## UNiagaraPythonScriptModuleInput::AsVec3

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 130 · function

```
FVector UNiagaraPythonScriptModuleInput::AsVec3() const
```

AST · строки 130–137

```
132 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetVec3Def())
134   Возвращает FVector(NiagaraScriptResults::GetValue<FVector3f>(Input))
136 Возвращает FVector()
```

<a id="sym-389048"></a>

## UNiagaraPythonScriptModuleInput::AsVec4

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 139 · function

```
FVector4 UNiagaraPythonScriptModuleInput::AsVec4() const
```

AST · строки 139–146

```
141 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetVec4Def())
143   Возвращает FVector4(NiagaraScriptResults::GetValue<FVector4f>(Input))
145 Возвращает FVector4()
```

<a id="sym-389049"></a>

## UNiagaraPythonScriptModuleInput::AsColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 148 · function

```
FLinearColor UNiagaraPythonScriptModuleInput::AsColor() const
```

AST · строки 148–155

```
150 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetColorDef())
152   Возвращает NiagaraScriptResults::GetValue<FLinearColor>(Input)
154 Возвращает FLinearColor()
```

<a id="sym-389050"></a>

## UNiagaraPythonScriptModuleInput::AsQuat

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 157 · function

```
FQuat UNiagaraPythonScriptModuleInput::AsQuat() const
```

AST · строки 157–164

```
159 Если (IsSet() && Input->InputType == FNiagaraTypeDefinition::GetQuatDef())
161   Возвращает NiagaraScriptResults::GetValue<FQuat>(Input)
163 Возвращает FQuat()
```

<a id="sym-389051"></a>

## UNiagaraPythonScriptModuleInput::AsEnum

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 166 · function

```
FString UNiagaraPythonScriptModuleInput::AsEnum() const
```

AST · строки 166–174

```
168 Если (IsSet() && Input->InputType.IsEnum())
170   Объявляет — int32 Value = NiagaraScriptResults::GetValue<int32>(Input);
171   Возвращает Input->InputType.GetEnum()->GetNameStringByValue(Value)
173 Возвращает FString()
```

<a id="sym-389052"></a>

## UNiagaraPythonScriptModuleInput::AsLinkedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 176 · function

```
FString UNiagaraPythonScriptModuleInput::AsLinkedValue() const
```

AST · строки 176–183

```
178 Если (IsLinkedValue())
180   Возвращает Input->Linked.GetName().ToString()
182 Возвращает FString()
```

<a id="sym-389053"></a>

## UUpgradeNiagaraScriptResults::UUpgradeNiagaraScriptResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 185 · function

```
UUpgradeNiagaraScriptResults::UUpgradeNiagaraScriptResults()
```

AST · строки 185–188

```
187 Записывает в DummyInput значение NewObject<UNiagaraPythonScriptModuleInput>()
```

<a id="sym-389054"></a>

## UUpgradeNiagaraScriptResults::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 190 · function

```
void UUpgradeNiagaraScriptResults::Init()
```

AST · строки 190–203

```
193 Перебор — for (UNiagaraPythonScriptModuleInput* OldInput : OldInputs)
195   Объявляет — UNiagaraPythonScriptModuleInput* NewInput = GetNewInput(OldInput->Input->InputName);
196   Если (NewInput == nullptr)
198     Объявляет — UNiagaraPythonScriptModuleInput* ScriptInput = NewObject<UNiagaraPythonScriptModuleInput>();
199     Записывает в ScriptInput->Input значение OldInput->Input
200     Вызывает NewInputs.Add(ScriptInput)
```

<a id="sym-389055"></a>

## UUpgradeNiagaraScriptResults::GetOldInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 205 · function

```
UNiagaraPythonScriptModuleInput * UUpgradeNiagaraScriptResults::GetOldInput(const FString & InputName)
```

AST · строки 205–215

```
207 Перебор — for (UNiagaraPythonScriptModuleInput* ModuleInput : OldInputs)
209   Если (ModuleInput->Input->InputName == FName(InputName))
211     Возвращает ModuleInput
214 Возвращает DummyInput
```

<a id="sym-389056"></a>

## UUpgradeNiagaraScriptResults::SetFloatInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 217 · function

```
void UUpgradeNiagaraScriptResults::SetFloatInput(const FString & InputName,float Value)
```

AST · строки 217–224

```
219 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
220 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetFloatDef())
222   Вызывает NiagaraScriptResults::SetValue(ModuleInput, Value)
```

<a id="sym-389057"></a>

## UUpgradeNiagaraScriptResults::SetIntInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 226 · function

```
void UUpgradeNiagaraScriptResults::SetIntInput(const FString & InputName,int32 Value)
```

AST · строки 226–233

```
228 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
229 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetIntDef())
231   Вызывает NiagaraScriptResults::SetValue(ModuleInput, Value)
```

<a id="sym-389058"></a>

## UUpgradeNiagaraScriptResults::SetBoolInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 235 · function

```
void UUpgradeNiagaraScriptResults::SetBoolInput(const FString & InputName,bool Value)
```

AST · строки 235–242

```
237 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
238 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetBoolDef())
240   Записывает в ModuleInput->Input значение UNiagaraClipboardEditorScriptingUtilities::CreateBoolLocalValueInput(ModuleInput, FName(InputName), false, false, Value)
```

<a id="sym-389059"></a>

## UUpgradeNiagaraScriptResults::SetVec2Input

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 244 · function

```
void UUpgradeNiagaraScriptResults::SetVec2Input(const FString & InputName,FVector2D Value)
```

AST · строки 244–251

```
246 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
247 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetVec2Def())
249   Вызывает NiagaraScriptResults::SetValue(ModuleInput, FVector2f(Value))
```

<a id="sym-389060"></a>

## UUpgradeNiagaraScriptResults::SetVec3Input

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 253 · function

```
void UUpgradeNiagaraScriptResults::SetVec3Input(const FString & InputName,FVector Value)
```

AST · строки 253–260

```
255 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
256 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetVec3Def())
258   Вызывает NiagaraScriptResults::SetValue(ModuleInput, FVector3f(Value))
```

<a id="sym-389061"></a>

## UUpgradeNiagaraScriptResults::SetVec4Input

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 262 · function

```
void UUpgradeNiagaraScriptResults::SetVec4Input(const FString & InputName,FVector4 Value)
```

AST · строки 262–269

```
264 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
265 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetVec4Def())
267   Вызывает NiagaraScriptResults::SetValue(ModuleInput, FVector4f(Value))
```

<a id="sym-389062"></a>

## UUpgradeNiagaraScriptResults::SetColorInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 271 · function

```
void UUpgradeNiagaraScriptResults::SetColorInput(const FString & InputName,FLinearColor Value)
```

AST · строки 271–278

```
273 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
274 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetColorDef())
276   Вызывает NiagaraScriptResults::SetValue(ModuleInput, Value)
```

<a id="sym-389063"></a>

## UUpgradeNiagaraScriptResults::SetQuatInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 280 · function

```
void UUpgradeNiagaraScriptResults::SetQuatInput(const FString & InputName,FQuat Value)
```

AST · строки 280–287

```
282 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
283 Если (ModuleInput && ModuleInput->Input->InputType == FNiagaraTypeDefinition::GetQuatDef())
285   Вызывает NiagaraScriptResults::SetValue(ModuleInput, FQuat4f(Value))
```

<a id="sym-389064"></a>

## UUpgradeNiagaraScriptResults::SetEnumInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 289 · function

```
void UUpgradeNiagaraScriptResults::SetEnumInput(const FString & InputName,FString Value)
```

AST · строки 289–297

```
291 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
292 Если (ModuleInput && ModuleInput->Input->InputType.IsEnum())
294   Объявляет — int32 EnumValue = ModuleInput->Input->InputType.GetEnum()->GetValueByNameString(Value, EGetByNameFlags::ErrorIfNotFound | EGetByNameFlags::CheckAuthoredName);
295   Вызывает NiagaraScriptResults::SetValue(ModuleInput, EnumValue)
```

<a id="sym-389065"></a>

## UUpgradeNiagaraScriptResults::SetEnumInputFromInt

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 299 · function

```
void UUpgradeNiagaraScriptResults::SetEnumInputFromInt(const FString & InputName,int32 Value)
```

AST · строки 299–310

```
301 Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName));
302 Если (ModuleInput && ModuleInput->Input->InputType.IsEnum())
304   Если (!ModuleInput->Input->InputType.GetEnum()->IsValidEnumValue(Value))
306     Вызывает UE_LOGFMT(LogNiagaraEditor, Error, "Value {Value} is not a valid enum value for input {InputName}", Value, InputName)
308   Вызывает NiagaraScriptResults::SetValue(ModuleInput, Value)
```

<a id="sym-389066"></a>

## UUpgradeNiagaraScriptResults::SetLinkedInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 311 · function

```
void UUpgradeNiagaraScriptResults::SetLinkedInput(const FString & InputName,FString Value)
```

AST · строки 311–319

```
313 Если (UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName)))
315   Объявляет — const UNiagaraClipboardFunctionInput* CurrentInput = ModuleInput->Input;
316   Объявляет — FNiagaraVariableBase LinkedParameter = FNiagaraVariableBase(CurrentInput->InputType, *Value);
317   Записывает в ModuleInput->Input значение UNiagaraClipboardFunctionInput::CreateLinkedValue(ModuleInput, CurrentInput->InputName, CurrentInput->InputType, CurrentInput->bEditConditionValue, LinkedParameter)
```

<a id="sym-389067"></a>

## UUpgradeNiagaraScriptResults::SetNewInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 321 · function

```
void UUpgradeNiagaraScriptResults::SetNewInput(const FString & InputName,UNiagaraPythonScriptModuleInput * Value)
```

AST · строки 321–345

```
323 Цикл — for (int i = 0; i < NewInputs.Num(); i++)
325   Объявляет — UNiagaraPythonScriptModuleInput* ModuleInput = NewInputs[i];
326   Объявляет — UNiagaraClipboardFunctionInput* FunctionInput = const_cast<UNiagaraClipboardFunctionInput*>(ModuleInput->Input.Get());
327   Если (Value && FunctionInput && FunctionInput->InputName == InputName )
329     Если (Value->IsSet() && FunctionInput->InputType == Value->Input->InputType)
331       Записывает в FunctionInput->Data значение Value->Input->Data
332       Записывает в FunctionInput->Dynamic значение Value->Input->Dynamic
333       Записывает в FunctionInput->Expression значение Value->Input->Expression
334       Записывает в FunctionInput->Linked значение Value->Input->Linked
335       Записывает в FunctionInput->Local значение Value->Input->Local
336       Записывает в FunctionInput->ValueMode значение Value->Input->ValueMode
338     Иначе
340       Вызывает ResetToDefault(InputName)
342     Завершает вызов без значения
```

<a id="sym-389068"></a>

## UUpgradeNiagaraScriptResults::ResetToDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 347 · function

```
void UUpgradeNiagaraScriptResults::ResetToDefault(const FString & InputName)
```

AST · строки 347–354

```
349 Если (UNiagaraPythonScriptModuleInput* ModuleInput = GetNewInput(FName(InputName)))
351   Объявляет — const UNiagaraClipboardFunctionInput* CurrentInput = ModuleInput->Input;
352   Записывает в ModuleInput->Input значение UNiagaraClipboardFunctionInput::CreateDefaultInputValue(ModuleInput, CurrentInput->InputName, CurrentInput->InputType)
```

<a id="sym-389069"></a>

## UUpgradeNiagaraScriptResults::CopyOldInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 356 · function

```
TArray<UNiagaraClipboardFunctionInput * > UUpgradeNiagaraScriptResults::CopyOldInputs() const
```

Возвращает результат CopyInputs с аргументами OldInputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает CopyInputs(OldInputs)
```

<a id="sym-389070"></a>

## UUpgradeNiagaraScriptResults::CopyNewInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 361 · function

```
TArray<UNiagaraClipboardFunctionInput * > UUpgradeNiagaraScriptResults::CopyNewInputs() const
```

Возвращает результат CopyInputs с аргументами NewInputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает CopyInputs(NewInputs)
```

<a id="sym-389071"></a>

## UUpgradeNiagaraScriptResults::CopyInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 366 · function

```
TArray<UNiagaraClipboardFunctionInput * > UUpgradeNiagaraScriptResults::CopyInputs(const TArray<TObjectPtr<UNiagaraPythonScriptModuleInput>> & Source) const
```

AST · строки 366–381

```
368 Объявляет — TArray<UNiagaraClipboardFunctionInput*> Result;
369 Перебор — for (const UNiagaraPythonScriptModuleInput* Input : Source)
371   Если (Input->Input)
373     Если (UNiagaraClipboardFunctionInput* NewInput = Cast<UNiagaraClipboardFunctionInput>(StaticDuplicateObject(Input->Input, GetTransientPackage())))
375       Вызывает NewInput->CopyValuesFrom(Input->Input)
376       Вызывает Result.Add(NewInput)
380 Возвращает Result
```

<a id="sym-389072"></a>

## UUpgradeNiagaraScriptResults::GetNewInput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 383 · function

```
UNiagaraPythonScriptModuleInput * UUpgradeNiagaraScriptResults::GetNewInput(const FName & InputName) const
```

AST · строки 383–393

```
385 Перебор — for (UNiagaraPythonScriptModuleInput* ModuleInput : NewInputs)
387   Если (ModuleInput->Input && ModuleInput->Input->InputName == InputName)
389     Возвращает ModuleInput
392 Возвращает nullptr
```

<a id="sym-389073"></a>

## UNiagaraPythonModule::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 395 · function

```
void UNiagaraPythonModule::Init(UNiagaraStackModuleItem * InModuleItem)
```

Выполняет присваивание ModuleItem из InModuleItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в ModuleItem значение InModuleItem
```

<a id="sym-389074"></a>

## UNiagaraPythonModule::GetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 400 · function

```
UNiagaraStackModuleItem * UNiagaraPythonModule::GetObject() const
```

AST · строки 400–403

```
402 Возвращает ModuleItem
```

<a id="sym-389075"></a>

## UNiagaraPythonEmitter::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 405 · function

```
void UNiagaraPythonEmitter::Init(TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterViewModel)
```

Выполняет присваивание EmitterViewModel из InEmitterViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в EmitterViewModel значение InEmitterViewModel
```

<a id="sym-389076"></a>

## UNiagaraPythonEmitter::GetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 410 · function

```
UNiagaraEmitter * UNiagaraPythonEmitter::GetObject()
```

AST · строки 410–413

```
412 Возвращает EmitterViewModel->GetEmitterViewModel()->GetEmitter().Emitter
```

<a id="sym-389077"></a>

## UNiagaraPythonEmitter::GetProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 415 · function

```
FVersionedNiagaraEmitterData UNiagaraPythonEmitter::GetProperties() const
```

AST · строки 415–422

```
417 Если (EmitterViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData())
419   Возвращает *EmitterViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()
421 Возвращает FVersionedNiagaraEmitterData()
```

<a id="sym-389078"></a>

## UNiagaraPythonEmitter::SetProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 424 · function

```
void UNiagaraPythonEmitter::SetProperties(FVersionedNiagaraEmitterData Data)
```

AST · строки 424–439

```
426 Если (EmitterViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData())
428   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData();
429   Цикл — for (TFieldIterator<FProperty> PropertyIterator(FVersionedNiagaraEmitterData::StaticStruct()); PropertyIterator; ++PropertyIterator)
431     Если (PropertyIterator->HasAllPropertyFlags(CPF_Edit))
433       Объявляет — void* Dest = PropertyIterator->ContainerPtrToValuePtr<void>(EmitterData);
434       Объявляет — void* Src = PropertyIterator->ContainerPtrToValuePtr<void>(&Data);
435       Вызывает PropertyIterator->CopyCompleteValue(Dest, Src)
```

<a id="sym-389079"></a>

## UNiagaraPythonEmitter::GetModules

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 441 · function

```
TArray<UNiagaraPythonModule * > UNiagaraPythonEmitter::GetModules() const
```

AST · строки 441–457

```
443 Объявляет — TArray<UNiagaraPythonModule*> Result;
445 Если (UNiagaraStackViewModel* StackViewModel = EmitterViewModel->GetEmitterStackViewModel())
447   Объявляет — TArray<UNiagaraStackModuleItem*> StackModuleItems = NiagaraScriptResults::GetStackEntries<UNiagaraStackModuleItem>(StackViewModel);
448   Перебор — for (UNiagaraStackModuleItem* ModuleItem : StackModuleItems)
450     Объявляет — UNiagaraPythonModule* Module = NewObject<UNiagaraPythonModule>();
451     Вызывает Module->Init(ModuleItem)
452     Вызывает Result.Add(Module)
456 Возвращает Result
```

<a id="sym-389080"></a>

## UNiagaraPythonEmitter::HasModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 459 · function

```
bool UNiagaraPythonEmitter::HasModule(const FString & ModuleName) const
```

AST · строки 459–462

```
461 Возвращает GetModule(ModuleName)->GetObject() != nullptr
```

<a id="sym-389081"></a>

## UNiagaraPythonEmitter::GetModule

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 464 · function

```
UNiagaraPythonModule * UNiagaraPythonEmitter::GetModule(const FString & ModuleName) const
```

AST · строки 464–480

```
466 Объявляет — UNiagaraPythonModule* Module = NewObject<UNiagaraPythonModule>();
467 Если (UNiagaraStackViewModel* StackViewModel = EmitterViewModel->GetEmitterStackViewModel())
469   Объявляет — TArray<UNiagaraStackModuleItem*> StackModuleItems = NiagaraScriptResults::GetStackEntries<UNiagaraStackModuleItem>(StackViewModel);
470   Перебор — for (UNiagaraStackModuleItem* ModuleItem : StackModuleItems)
472     Если (ModuleItem->GetModuleNode().GetFunctionName() == ModuleName)
474       Вызывает Module->Init(ModuleItem)
475       Выходит из ближайшего цикла или switch — break;
479 Возвращает Module
```

<a id="sym-389082"></a>

## UUpgradeNiagaraEmitterContext::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 482 · function

```
void UUpgradeNiagaraEmitterContext::Init(UNiagaraPythonEmitter * InOldEmitter,UNiagaraPythonEmitter * InNewEmitter)
```

AST · строки 482–510

```
484 Записывает в OldEmitter значение InOldEmitter
485 Записывает в NewEmitter значение InNewEmitter
487 Вызывает UpgradeVersionData.Empty()
489 Если (!IsValid())
491   Завершает вызов без значения
494 Объявляет — FVersionedNiagaraEmitterData* SourceData = OldEmitter->EmitterViewModel->GetEmitterHandle()->GetInstance().GetEmitterData();
495 Объявляет — FVersionedNiagaraEmitterData* TargetData = NewEmitter->EmitterViewModel->GetEmitterHandle()->GetInstance().GetEmitterData();
496 Объявляет — FVersionedNiagaraEmitter SourceParent = SourceData->GetParent();
497 Объявляет — FVersionedNiagaraEmitter TargetParent = TargetData->GetParent();
498 Объявляет — FNiagaraAssetVersion SourceVersion = SourceParent.GetEmitterData()->Version;
499 Объявляет — FNiagaraAssetVersion TargetVersion = TargetParent.GetEmitterData()->Version;
502 Перебор — for (const FNiagaraAssetVersion& Version : SourceParent.Emitter->GetAllAvailableVersions())
504   Если (SourceVersion <= Version && Version <= TargetVersion)
506     Объявляет — FVersionedNiagaraEmitterData* ParentData = SourceParent.Emitter->GetEmitterData(Version.VersionGuid);
507     Вызывает UpgradeVersionData.Add(ParentData)
```

<a id="sym-389083"></a>

## UUpgradeNiagaraEmitterContext::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 512 · function

```
bool UUpgradeNiagaraEmitterContext::IsValid() const
```

AST · строки 512–515

```
514 Возвращает OldEmitter && OldEmitter->IsValid() && NewEmitter && NewEmitter->IsValid()
```

<a id="sym-389084"></a>

## UUpgradeNiagaraEmitterContext::GetUpgradeData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/UpgradeNiagaraScriptResults.cpp, строка 517 · function

```
const TArray<FVersionedNiagaraEmitterData * > & UUpgradeNiagaraEmitterContext::GetUpgradeData() const
```

Границы Ctags · строки 517–520

```
519 Возвращает UpgradeVersionData
```

<a id="sym-389085"></a>

## NiagaraDynamicMaterialParameterUtils::GetMaterialsFromRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Utilities/NiagaraDynamicMaterialParameterUtils.cpp, строка 9 · function

```
TArray<UMaterial * > NiagaraDynamicMaterialParameterUtils::GetMaterialsFromRenderers(TArrayView<UNiagaraRendererProperties * const> Renderers,const FNiagaraEmitterInstance * EmitterInstance)
```

AST · строки 9–30

```
11 Объявляет — TArray<UMaterial*> ResultMaterials;
12 Перебор — for (UNiagaraRendererProperties* RenderProperties : Renderers)
14   Объявляет — TArray<UMaterialInterface*> UsedMaterialInterfaces;
15   Вызывает RenderProperties->GetUsedMaterials(EmitterInstance, UsedMaterialInterfaces)
16   Перебор — for (UMaterialInterface* UsedMaterialInterface : UsedMaterialInterfaces)
18     Если (UsedMaterialInterface != nullptr)
20       Объявляет — UMaterial* UsedMaterial = UsedMaterialInterface->GetBaseMaterial();
21       Если (UsedMaterial != nullptr)
23         Вызывает ResultMaterials.AddUnique(UsedMaterial)
24         Выходит из ближайшего цикла или switch — break;
29 Возвращает ResultMaterials
```

<a id="sym-389086"></a>

## NiagaraDynamicMaterialParameterUtils::GetDynamicParameterDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Utilities/NiagaraDynamicMaterialParameterUtils.cpp, строка 32 · function

```
TOptional<float> NiagaraDynamicMaterialParameterUtils::GetDynamicParameterDefaultValue(TArrayView<UMaterial * const> Materials,int32 InParameterIndex,int32 InParameterChannel)
```

AST · строки 32–58

```
34 Вызывает check(InParameterChannel >= 0 && InParameterChannel < 4)
36 Перебор — for (UMaterial* Material : Materials)
38   Если (Material == nullptr)
40     Переходит к следующей итерации — continue;
43   Объявляет — TArray<UMaterialExpression*> Expressions;
44   Вызывает Material->GetAllExpressionsInMaterialAndFunctionsOfType<UMaterialExpression>(Expressions)
45   Перебор — for (UMaterialExpression* Expression : Expressions)
47     Объявляет — const UMaterialExpressionDynamicParameter* DynamicParameterExpression = Cast<UMaterialExpressionDynamicParameter>(Expression);
48     Если (DynamicParameterExpression == nullptr || DynamicParameterExpression->ParameterIndex != static_cast<uint32>(InParameterIndex))
50       Переходит к следующей итерации — continue;
53     Возвращает DynamicParameterExpression->DefaultValue.Component(InParameterChannel)
57 Возвращает TOptional<float>()
```

<a id="sym-389087"></a>

## NiagaraDynamicMaterialParameterUtils::GetMaterialsFromRenderers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Utilities/NiagaraDynamicMaterialParameterUtils.h, строка 17 · prototype

```
TArray<UMaterial * > NiagaraDynamicMaterialParameterUtils::GetMaterialsFromRenderers(TArrayView<UNiagaraRendererProperties * const> Renderers,const FNiagaraEmitterInstance * EmitterInstance)
```

[Разбор связанной реализации](symbols-0390.md#sym-389085)

Комментарий исходника

```
Collects unique base UMaterial* objects from an array of renderer properties.
Materials are resolved via UMaterialInterface::GetBaseMaterial and deduplicated.
```

<a id="sym-389088"></a>

## NiagaraDynamicMaterialParameterUtils::GetDynamicParameterDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Utilities/NiagaraDynamicMaterialParameterUtils.h, строка 24 · prototype

```
TOptional<float> NiagaraDynamicMaterialParameterUtils::GetDynamicParameterDefaultValue(TArrayView<UMaterial * const> Materials,int32 InParameterIndex,int32 InParameterChannel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389086)

Комментарий исходника

```
Searches the given materials for a UMaterialExpressionDynamicParameter node
whose ParameterIndex matches InParameterIndex, and returns the default value
for InParameterChannel (0=R, 1=G, 2=B, 3=A) from the node's DefaultValue.
```

<a id="sym-389089"></a>

## UNiagaraHierarchyScriptParameter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 17 · function

```
void UNiagaraHierarchyScriptParameter::Initialize(const UNiagaraScriptVariable & InParameterScriptVariable)
```

AST · строки 17–25

```
19 Если (InParameterScriptVariable.Metadata.GetVariableGuid().IsValid() == false)
21   Вызывает UE_LOGFMT(LogNiagaraEditor, Warning, "Invalid hierarchy script parameter initialization. No valid guid found. This hierarchy element will be deleted on next refresh.")
24 Вызывает SetIdentity(FHierarchyElementIdentity({InParameterScriptVariable.Metadata.GetVariableGuid()}, {}))
```

<a id="sym-389090"></a>

## UNiagaraHierarchyScriptParameter::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 27 · function

```
bool UNiagaraHierarchyScriptParameter::IsValid() const
```

AST · строки 27–30

```
29 Возвращает GetScriptVariable() != nullptr
```

<a id="sym-389091"></a>

## UNiagaraHierarchyScriptParameter::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 32 · function

```
FString UNiagaraHierarchyScriptParameter::ToString() const
```

AST · строки 32–42

```
34 Объявляет — TOptional<FNiagaraVariable> Variable = GetVariable();
36 Если (Variable.IsSet())
38   Возвращает Variable.GetValue().GetName().ToString()
41 Возвращает TEXT("Invalid")
```

<a id="sym-389092"></a>

## UNiagaraHierarchyScriptParameter::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 44 · function

```
FText UNiagaraHierarchyScriptParameter::GetTooltip() const
```

AST · строки 44–52

```
46 Если (UNiagaraScriptVariable* ScriptVariable = GetScriptVariable())
48   Возвращает ScriptVariable->Metadata.Description
51 Возвращает FText::GetEmpty()
```

<a id="sym-389093"></a>

## UNiagaraHierarchyScriptParameter::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 54 · function

```
UNiagaraScriptVariable * UNiagaraHierarchyScriptParameter::GetScriptVariable() const
```

AST · строки 54–64

```
56 Объявляет — UNiagaraGraph* OwningGraph = GetTypedOuter<UNiagaraGraph>();
57 Если (ensureMsgf(OwningGraph != nullptr, TEXT("When retrieving the script variable matching this hierarchy parameter, there should always be an owning graph")))
60   Возвращает OwningGraph->GetScriptVariable(GetPersistentIdentity().Guids[0])
63 Возвращает nullptr
```

<a id="sym-389094"></a>

## UNiagaraHierarchyScriptParameter::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 66 · function

```
TOptional<FNiagaraVariable> UNiagaraHierarchyScriptParameter::GetVariable() const
```

AST · строки 66–74

```
68 Если (UNiagaraScriptVariable* ScriptVariable = GetScriptVariable())
70   Возвращает ScriptVariable->Variable
73 Возвращает TOptional<FNiagaraVariable>()
```

<a id="sym-389095"></a>

## UNiagaraScriptParametersHierarchyViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 76 · function

```
void UNiagaraScriptParametersHierarchyViewModel::Initialize(TSharedRef<FNiagaraScriptViewModel> InScriptViewModel)
```

AST · строки 76–86

```
78 Записывает в ScriptViewModelWeak значение InScriptViewModel
80 Вызывает Cast<UNiagaraScriptSource>(ScriptViewModelWeak.Pin()->GetStandaloneScript().GetScriptData()->GetSource())->NodeGraph->OnParametersChanged().AddUObject(this, &UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged)
81 Вызывает UDataHierarchyViewModelBase::Initialize()
83 Объявляет — UNiagaraHierarchyScriptParameterRefreshContext* ScriptParameterRefreshContext = NewObject<UNiagaraHierarchyScriptParameterRefreshContext>(this);
84 Вызывает ScriptParameterRefreshContext->SetNiagaraGraph(Cast<UNiagaraScriptSource>(InScriptViewModel->GetStandaloneScript().GetScriptData()->GetSource())->NodeGraph)
85 Вызывает SetRefreshContext(ScriptParameterRefreshContext)
```

<a id="sym-389096"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 88 · function

```
TSharedRef<FNiagaraScriptViewModel> UNiagaraScriptParametersHierarchyViewModel::GetScriptViewModel() const
```

AST · строки 88–93

```
90 Объявляет — TSharedPtr<FNiagaraScriptViewModel> ScriptViewModelPinned = ScriptViewModelWeak.Pin();
91 Вызывает checkf(ScriptViewModelPinned.IsValid(), TEXT("Script view model destroyed before parameters hierarchy view model."))
92 Возвращает ScriptViewModelPinned.ToSharedRef()
```

<a id="sym-389097"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 96 · function

```
UHierarchyRoot * UNiagaraScriptParametersHierarchyViewModel::GetHierarchyRoot() const
```

AST · строки 96–111

```
98 Объявляет — const TArray<FVersionedNiagaraScriptWeakPtr>& Scripts = GetScriptViewModel()->GetScripts();
99 Если (ensure(Scripts.Num() >= 1 && Scripts[0].Pin().Script != nullptr) == false)
101   Возвращает nullptr
104 Объявляет — FVersionedNiagaraScriptData* ScriptData = Scripts[0].Pin().GetScriptData();
105 Если (ensure(ScriptData != nullptr) == false)
107   Возвращает nullptr
110 Возвращает Cast<UNiagaraScriptSource>(ScriptData->GetSource())->NodeGraph->GetScriptParameterHierarchyRoot()
```

<a id="sym-389098"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetOuterForSourceRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 113 · function

```
UObject * UNiagaraScriptParametersHierarchyViewModel::GetOuterForSourceRoot() const
```

AST · строки 113–123

```
116 Если (UNiagaraGraph* Graph = Cast<UNiagaraScriptSource>(ScriptViewModelWeak.Pin()->GetStandaloneScript().GetScriptData()->GetSource())->NodeGraph)
118   Возвращает Graph
121 Вызывает checkNoEntry()
122 Возвращает nullptr
```

<a id="sym-389099"></a>

## UNiagaraScriptParametersHierarchyViewModel::GetCategoryDataClass

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 125 · function

```
TSubclassOf<UHierarchyCategory> UNiagaraScriptParametersHierarchyViewModel::GetCategoryDataClass() const
```

Возвращает результат UNiagaraHierarchyScriptCategory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает UNiagaraHierarchyScriptCategory::StaticClass()
```

<a id="sym-389100"></a>

## UNiagaraScriptParametersHierarchyViewModel::CreateCustomViewModelForElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 130 · function

```
TSharedPtr<FHierarchyElementViewModel> UNiagaraScriptParametersHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

AST · строки 130–148

```
132 Если (UNiagaraHierarchyScriptParameter* Item = Cast<UNiagaraHierarchyScriptParameter>(Element))
134   Возвращает MakeShared<FNiagaraHierarchyScriptParameterViewModel>(Item, Parent.ToSharedRef(), this)
136 Если (UHierarchyCategory* Category = Cast<UHierarchyCategory>(Element))
138   Возвращает MakeShared<FNiagaraHierarchyScriptCategoryViewModel>(Category, Parent.ToSharedRef(), this)
140 Иначе
140   Если (UHierarchyRoot* Root = Cast<UHierarchyRoot>(Element))
143     Объявляет — bool bIsForHierarchy = GetHierarchyRoot() == Element;
144     Возвращает MakeShared<FNiagaraHierarchyScriptRootViewModel>(Root, this, bIsForHierarchy)
147 Возвращает nullptr
```

<a id="sym-389101"></a>

## UNiagaraScriptParametersHierarchyViewModel::PrepareSourceItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 150 · function

```
void UNiagaraScriptParametersHierarchyViewModel::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel> SourceRootViewModel)
```

AST · строки 150–170

```
152 Объявляет — UNiagaraScriptSourceBase* SourceBase = GetScriptViewModel()->GetStandaloneScript().GetScriptData()->GetSource();
153 Объявляет — UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(SourceBase);
154 Объявляет — const TMap<FNiagaraVariable, TObjectPtr<UNiagaraScriptVariable>>& ScriptVariableMap = ScriptSource->NodeGraph->GetAllMetaData();
156 Перебор — for(const auto& ScriptVariablePair : ScriptVariableMap)
159   Если (ScriptVariablePair.Key.IsInNameSpace(FNiagaraConstants::ModuleNamespace) == false && ScriptVariablePair.Value->GetIsStaticSwitch() == false)
161     Переходит к следующей итерации — continue;
164   Объявляет — UNiagaraScriptVariable* ScriptVariable = ScriptVariablePair.Value;
166   Объявляет — UNiagaraHierarchyScriptParameter* ScriptParameterHierarchyObject = NewObject<UNiagaraHierarchyScriptParameter>(SourceRoot, NAME_None, RF_Transient);
167   Вызывает ScriptParameterHierarchyObject->Initialize(*ScriptVariable)
168   Вызывает SourceRoot->GetChildrenMutable().Add(ScriptParameterHierarchyObject)
```

<a id="sym-389102"></a>

## UNiagaraScriptParametersHierarchyViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 172 · function

```
void UNiagaraScriptParametersHierarchyViewModel::SetupCommands()
```

Передаёт управление Super::SetupCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает Super::SetupCommands()
```

<a id="sym-389103"></a>

## UNiagaraScriptParametersHierarchyViewModel::CreateDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 177 · function

```
TSharedRef<FHierarchyDragDropOp> UNiagaraScriptParametersHierarchyViewModel::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

AST · строки 177–182

```
179 Объявляет — TSharedRef<FNiagaraHierarchyScriptParameterDragDropOp> DragDropOp = MakeShared<FNiagaraHierarchyScriptParameterDragDropOp>(DragContext);
180 Вызывает DragDropOp->Construct()
181 Возвращает DragDropOp
```

<a id="sym-389104"></a>

## UNiagaraScriptParametersHierarchyViewModel::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 184 · function

```
void UNiagaraScriptParametersHierarchyViewModel::FinalizeInternal()
```

AST · строки 184–194

```
186 Если (ScriptViewModelWeak.IsValid())
189   Если (UNiagaraGraph* Graph = Cast<UNiagaraScriptSource>(ScriptViewModelWeak.Pin()->GetStandaloneScript().GetScriptData()->GetSource())->NodeGraph)
191     Вызывает Graph->OnParametersChanged().RemoveAll(this)
```

<a id="sym-389105"></a>

## UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 196 · function

```
void UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged(TOptional<TInstancedStruct<FNiagaraParametersChangedData>> ParametersChangedData)
```

AST · строки 196–228

```
198 Если (ParametersChangedData.IsSet())
200   Объявляет — TInstancedStruct<FNiagaraParametersChangedData> ChangedData = ParametersChangedData.GetValue();
201   Если (ChangedData.GetScriptStruct() == FNiagaraParameterRenamedData::StaticStruct())
203     Объявляет — const FNiagaraParameterRenamedData& RenamedData = ChangedData.Get<FNiagaraParameterRenamedData>();
204     Объявляет — const UNiagaraScriptVariable* OldScriptVariable = RenamedData.OldScriptVariable.Get();
205     Объявляет — const UNiagaraScriptVariable* NewScriptVariable = RenamedData.NewScriptVariable.Get();
206     Если (ensureMsgf(OldScriptVariable && NewScriptVariable, TEXT("UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged - OldVariable(%p) NewVariable(%p)"), OldScriptVariable, NewScriptVariable))
208       Если (OldScriptVariable->GetIsStaticSwitch() && NewScriptVariable->GetIsStaticSwitch())
210         Объявляет — TArray<UNiagaraHierarchyScriptParameter*> AllHierarchyScriptParameters;
211         Вызывает HierarchyRoot->GetChildrenOfType<UNiagaraHierarchyScriptParameter>(AllHierarchyScriptParameters, true)
213         Объявляет — UNiagaraHierarchyScriptParameter** FoundHierarchyScriptParameter = AllHierarchyScriptParameters.FindByPredicate([Guid = OldScriptVariable->Metadata.GetVariableGuid()](UNiagaraHierarchyScriptParameter* Candidate) { return Candidate->GetPersistentIdentity().Guids[0] == Guid; });
218         Если (FoundHierarchyScriptParameter)
220           Вызывает HierarchyRoot->Modify()
221           Вызывает (*FoundHierarchyScriptParameter)->Initialize(*NewScriptVariable)
227 Вызывает ForceFullRefresh()
```

<a id="sym-389106"></a>

## UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged::__anon175830930102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 214 · function

```
UNiagaraScriptParametersHierarchyViewModel::OnParametersChanged::__anon175830930102(UNiagaraHierarchyScriptParameter* Candidate)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [Guid = OldScriptVariable->Metadata.GetVariableGuid()]
215 Возвращает Candidate->GetPersistentIdentity().Guids[0] == Guid
```

<a id="sym-389107"></a>

## UNiagaraScriptParametersHierarchyViewModel::MatchesContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 230 · function

```
bool UNiagaraScriptParametersHierarchyViewModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 230–236

```
232 Возвращает Super::MatchesContext(InContext, TransactionObjectContexts) || TransactionObjectContexts.ContainsByPredicate([](TPair<UObject*, FTransactionObjectEvent> ContextPair) { return ContextPair.Key->IsA<UNiagaraGraph>() || ContextPair.Key->IsA<UNiagaraScriptVariable>(); })
```

<a id="sym-389108"></a>

## UNiagaraScriptParametersHierarchyViewModel::MatchesContext::__anon175830930202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 233 · function

```
UNiagaraScriptParametersHierarchyViewModel::MatchesContext::__anon175830930202(TPair<UObject*, FTransactionObjectEvent> ContextPair)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — []
234 Возвращает ContextPair.Key->IsA<UNiagaraGraph>() || ContextPair.Key->IsA<UNiagaraScriptVariable>()
```

<a id="sym-389109"></a>

## FNiagaraHierarchyScriptParameterDragDropOp::CreateCustomDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 238 · function

```
TSharedRef<SWidget> FNiagaraHierarchyScriptParameterDragDropOp::CreateCustomDecorator() const
```

AST · строки 238–276

```
240 Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = GetDragContext().GetTopLevelEntries();
242 Если (TopLevelEntries.Num() == 1 && TopLevelEntries[0].Element.IsValid())
244   Если (const UNiagaraHierarchyScriptParameter* ScriptParameter = Cast<UNiagaraHierarchyScriptParameter>(TopLevelEntries[0].Element.Pin()->GetData()))
246     Объявляет — TOptional<FNiagaraVariable> Variable = ScriptParameter->GetVariable();
247     Если (Variable.IsSet())
249       Возвращает FNiagaraParameterUtilities::GetParameterWidget(Variable.GetValue(), false, false)
254 Объявляет — TSharedRef<SVerticalBox> MultiDecorator = SNew(SVerticalBox);
255 Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
257   Если (Entry.Element.IsValid())
259     Если (const UNiagaraHierarchyScriptParameter* ScriptParameter = Cast<UNiagaraHierarchyScriptParameter>(Entry.Element.Pin()->GetData()))
261       Объявляет — TOptional<FNiagaraVariable> Variable = ScriptParameter->GetVariable();
262       Если (Variable.IsSet())
264         Операция — MultiDecorator->AddSlot() .AutoHeight() .Padding(1.f) [ FNiagaraParameterUtilities::GetParameterWidget(Variable.GetValue(), false, false) ]
275 Возвращает MultiDecorator
```

<a id="sym-389110"></a>

## FNiagaraHierarchyScriptCategoryViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 278 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyScriptCategoryViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedElement,EItemDropZone ItemDropZone)
```

AST · строки 278–295

```
280 Если (IsEditableByUser().bResult == false)
282   Возвращает false
285 Объявляет — FResultWithUserFeedback CanPerformActionResults = FHierarchyCategoryViewModel::CanDropOnInternal(DraggedElement, ItemDropZone);
288 Если (ItemDropZone != EItemDropZone::OntoItem && DraggedElement->GetData()->IsA<UNiagaraHierarchyScriptParameter>())
290   Записывает в CanPerformActionResults.UserFeedback значение FText::GetEmpty()
291   Записывает в CanPerformActionResults.bResult значение true
294 Возвращает CanPerformActionResults
```

<a id="sym-389111"></a>

## FNiagaraHierarchyScriptParameterViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 297 · function

```
bool FNiagaraHierarchyScriptParameterViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 297–314

```
300 Объявляет — const UNiagaraScriptVariable* ScriptVariable = Cast<UNiagaraHierarchyScriptParameter>(GetData())->GetScriptVariable();
302 Если (ScriptVariable == nullptr)
304   Возвращает false
308 Если (ScriptVariable->GetIsStaticSwitch() == false && ScriptVariable->Variable.IsInNameSpace(FNiagaraConstants::ModuleNamespace) == false)
310   Возвращает false
313 Возвращает true
```

<a id="sym-389112"></a>

## FNiagaraHierarchyScriptParameterViewModel::CanContainInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 316 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyScriptParameterViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 316–333

```
319 Если (InHierarchyElementType->IsChildOf<UNiagaraHierarchyScriptParameter>())
321   Если (Parent.IsValid() && Parent.Pin()->GetData()->IsA<UNiagaraHierarchyScriptParameter>())
323     Объявляет — FResultWithUserFeedback CanContainResult(false);
324     Объявляет — FText BaseMessage = LOCTEXT("InputOnInputNestedChildTooDeep", "Can't nest new input {0} under input {1}.\nChildren inputs can only have one layer of depth! Add it to the parent input!");
325     Записывает в CanContainResult.UserFeedback значение FText::FormatOrdered(BaseMessage, InHierarchyElementType->GetDisplayNameText(), ToStringAsText())
326     Возвращает CanContainResult
329   Возвращает true
332 Возвращает false
```

<a id="sym-389113"></a>

## FNiagaraHierarchyScriptParameterViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraScriptParametersHierarchyViewModel.cpp, строка 335 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyScriptParameterViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedItem,EItemDropZone ItemDropZone)
```

AST · строки 335–402

```
339 Если (IsEditableByUser().bResult == false)
341   Возвращает false
344 Объявляет — FResultWithUserFeedback AllowDrop(false);
346 Объявляет — TSharedPtr<FHierarchyElementViewModel> TargetDropItem = AsShared();
349 Если (DraggedItem->GetData() != TargetDropItem->GetData() && (!DraggedItem->HasParent(TargetDropItem, false) || ItemDropZone != EItemDropZone::OntoItem) && !TargetDropItem->HasParent(DraggedItem, true))
353   Если (ItemDropZone == EItemDropZone::OntoItem)
356     Если (DraggedItem->GetData()->IsA<UNiagaraHierarchyScriptParameter>() && TargetDropItem->GetData()->IsA<UNiagaraHierarchyScriptParameter>())
359       Если (DraggedItem->GetData()->DoesOneChildExist<UNiagaraHierarchyScriptParameter>())
361         Объявляет — FText BaseMessage = LOCTEXT("DraggedItemHasChild_NotAllowed", "Can't nest input {0} under input {1}.\nRemove children of {2} first. ");
362         Записывает в AllowDrop.UserFeedback значение FText::FormatOrdered(BaseMessage, DraggedItem->ToStringAsText(), TargetDropItem->ToStringAsText(), DraggedItem->ToStringAsText())
363         Записывает в AllowDrop.bResult значение false
364         Возвращает AllowDrop
368       Если (TargetDropItem->GetParent().Pin()->GetData<UNiagaraHierarchyScriptParameter>())
370         Объявляет — FText BaseMessage = LOCTEXT("DroppingInputOnInputNestedChildTooDeep", "Can't nest input {0} under input {1}.\nChildren inputs can only have one layer of depth!");
371         Записывает в AllowDrop.UserFeedback значение FText::FormatOrdered(BaseMessage, DraggedItem->ToStringAsText(), TargetDropItem->ToStringAsText())
372         Записывает в AllowDrop.bResult значение false
373         Возвращает AllowDrop
376       Объявляет — FText BaseMessage = LOCTEXT("DroppingInputOnInputNestedChild", "This will nest input {0} under input {1}");
377       Записывает в AllowDrop.UserFeedback значение FText::FormatOrdered(BaseMessage, DraggedItem->ToStringAsText(), TargetDropItem->ToStringAsText())
378       Записывает в AllowDrop.bResult значение true
379       Возвращает AllowDrop
382   Иначе
385     Если (DraggedItem->GetData()->IsA<UNiagaraHierarchyScriptParameter>())
387       Записывает в AllowDrop.bResult значение true
390     Иначе
390       Если (DraggedItem->GetData()->IsA<UHierarchyCategory>())
392         Записывает в AllowDrop.bResult значение true
393         Если (TargetDropItem->GetData()->IsA(UNiagaraHierarchyScriptParameter::StaticClass()) && TargetDropItem->GetParent().Pin()->GetData()->IsA(UNiagaraHierarchyScriptParameter::StaticClass()))
395           Записывает в AllowDrop.bResult значение false
401 Возвращает AllowDrop
```

<a id="sym-389114"></a>

## GetIsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 27 · function

```
bool GetIsFromBaseEmitter(const FVersionedNiagaraEmitter & Emitter,FHierarchyElementIdentity SummaryItemIdentity)
```

AST · строки 27–31

```
29 Объявляет — TSharedRef<FNiagaraScriptMergeManager> MergeManager = FNiagaraScriptMergeManager::Get();
30 Возвращает MergeManager->DoesSummaryItemExistInBase(Emitter, SummaryItemIdentity)
```

<a id="sym-389115"></a>

## UNiagaraHierarchyModule::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 33 · function

```
void UNiagaraHierarchyModule::Initialize(const UNiagaraNodeFunctionCall & InModuleNode)
```

AST · строки 33–38

```
35 Объявляет — FHierarchyElementIdentity ModuleIdentity;
36 Вызывает ModuleIdentity.Guids.Add(InModuleNode.NodeGuid)
37 Вызывает SetIdentity(ModuleIdentity)
```

<a id="sym-389116"></a>

## UNiagaraHierarchyModuleInput::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 40 · function

```
void UNiagaraHierarchyModuleInput::Initialize(const UNiagaraNodeFunctionCall & InModuleNode,FGuid InputGuid)
```

AST · строки 40–46

```
42 Объявляет — FHierarchyElementIdentity InputIdentity;
43 Вызывает InputIdentity.Guids.Add(InModuleNode.NodeGuid)
44 Вызывает InputIdentity.Guids.Add(InputGuid)
45 Вызывает SetIdentity(InputIdentity)
```

<a id="sym-389117"></a>

## UNiagaraHierarchyAssignmentInput::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 48 · function

```
void UNiagaraHierarchyAssignmentInput::Initialize(const UNiagaraNodeAssignment & AssignmentNode,FName AssignmentTarget)
```

AST · строки 48–54

```
50 Объявляет — FHierarchyElementIdentity InputIdentity;
51 Вызывает InputIdentity.Guids.Add(AssignmentNode.NodeGuid)
52 Вызывает InputIdentity.Names.Add(AssignmentTarget)
53 Вызывает SetIdentity(InputIdentity)
```

<a id="sym-389118"></a>

## UNiagaraHierarchyEmitterProperties::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 56 · function

```
void UNiagaraHierarchyEmitterProperties::Initialize(const FVersionedNiagaraEmitter & Emitter)
```

AST · строки 56–63

```
58 Объявляет — FHierarchyElementIdentity InputIdentity;
59 Вызывает InputIdentity.Names.Add(FName(Emitter.Emitter->GetUniqueEmitterName()))
60 Вызывает InputIdentity.Names.Add("Category")
61 Вызывает InputIdentity.Names.Add("Properties")
62 Вызывает SetIdentity(InputIdentity)
```

<a id="sym-389119"></a>

## UNiagaraHierarchyRenderer::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 65 · function

```
void UNiagaraHierarchyRenderer::Initialize(const UNiagaraRendererProperties & Renderer)
```

AST · строки 65–70

```
67 Объявляет — FHierarchyElementIdentity RendererIdentity;
68 Вызывает RendererIdentity.Guids.Add(Renderer.GetMergeId())
69 Вызывает SetIdentity(RendererIdentity)
```

<a id="sym-389120"></a>

## UNiagaraHierarchyEventHandler::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 72 · function

```
void UNiagaraHierarchyEventHandler::Initialize(const FNiagaraEventScriptProperties & EventHandler)
```

AST · строки 72–78

```
74 Объявляет — FHierarchyElementIdentity EventHandlerIdentity;
75 Вызывает EventHandlerIdentity.Guids.Add(EventHandler.Script->GetUsageId())
76 Вызывает EventHandlerIdentity.Guids.Add(EventHandler.SourceEmitterID)
77 Вызывает SetIdentity(EventHandlerIdentity)
```

<a id="sym-389121"></a>

## UNiagaraHierarchyEventHandlerProperties::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 80 · function

```
void UNiagaraHierarchyEventHandlerProperties::Initialize(const FNiagaraEventScriptProperties & EventHandler)
```

AST · строки 80–83

```
82 Вызывает SetIdentity(MakeIdentity(EventHandler))
```

<a id="sym-389122"></a>

## UNiagaraHierarchyEventHandlerProperties::MakeIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 85 · function

```
FHierarchyElementIdentity UNiagaraHierarchyEventHandlerProperties::MakeIdentity(const FNiagaraEventScriptProperties & EventHandler)
```

AST · строки 85–92

```
87 Объявляет — FHierarchyElementIdentity Identity;
88 Вызывает Identity.Guids.Add(EventHandler.Script->GetUsageId())
89 Вызывает Identity.Names.Add(TEXT("Category"))
90 Вызывает Identity.Names.Add(TEXT("Properties"))
91 Возвращает Identity
```

<a id="sym-389123"></a>

## UNiagaraHierarchySimStage::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 94 · function

```
void UNiagaraHierarchySimStage::Initialize(const UNiagaraSimulationStageBase & SimStage)
```

AST · строки 94–99

```
96 Объявляет — FHierarchyElementIdentity SimStageIdentity;
97 Вызывает SimStageIdentity.Guids.Add(SimStage.GetMergeId())
98 Вызывает SetIdentity(SimStageIdentity)
```

<a id="sym-389124"></a>

## UNiagaraHierarchySimStageProperties::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 101 · function

```
void UNiagaraHierarchySimStageProperties::Initialize(const UNiagaraSimulationStageBase & SimStage)
```

AST · строки 101–104

```
103 Вызывает SetIdentity(MakeIdentity(SimStage))
```

<a id="sym-389125"></a>

## UNiagaraHierarchySimStageProperties::MakeIdentity

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 106 · function

```
FHierarchyElementIdentity UNiagaraHierarchySimStageProperties::MakeIdentity(const UNiagaraSimulationStageBase & SimStage)
```

AST · строки 106–113

```
108 Объявляет — FHierarchyElementIdentity SimStagePropertiesIdentity;
109 Вызывает SimStagePropertiesIdentity.Guids.Add(SimStage.GetMergeId())
110 Вызывает SimStagePropertiesIdentity.Names.Add(FName("Category"))
111 Вызывает SimStagePropertiesIdentity.Names.Add("Properties")
112 Возвращает SimStagePropertiesIdentity
```

<a id="sym-389126"></a>

## UNiagaraHierarchyObjectProperty::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 115 · function

```
void UNiagaraHierarchyObjectProperty::Initialize(FGuid ObjectGuid,FString PropertyName)
```

AST · строки 115–121

```
117 Объявляет — FHierarchyElementIdentity PropertyIdentity;
118 Вызывает PropertyIdentity.Guids.Add(ObjectGuid)
119 Вызывает PropertyIdentity.Names.Add(FName(PropertyName))
120 Вызывает SetIdentity(PropertyIdentity)
```

<a id="sym-389127"></a>

## UNiagaraSummaryViewViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 123 · function

```
void UNiagaraSummaryViewViewModel::Initialize(TSharedRef<FNiagaraEmitterViewModel> EmitterViewModel)
```

AST · строки 123–136

```
125 Записывает в EmitterViewModelWeak значение EmitterViewModel
126 Вызывает EmitterViewModel->OnScriptGraphChanged().AddUObject(this, &UNiagaraSummaryViewViewModel::OnScriptGraphChanged)
128 Если (EmitterViewModel->GetEmitter().Emitter)
130   Вызывает EmitterViewModel->GetEmitter().Emitter->OnRenderersChanged().AddUObject(this, &UNiagaraSummaryViewViewModel::OnRenderersChanged)
131   Вызывает EmitterViewModel->GetEmitter().Emitter->OnSimStagesChanged().AddUObject(this, &UNiagaraSummaryViewViewModel::OnSimStagesChanged)
132   Вызывает EmitterViewModel->GetEmitter().Emitter->OnEventHandlersChanged().AddUObject(this, &UNiagaraSummaryViewViewModel::OnEventHandlersChanged)
134   Вызывает UDataHierarchyViewModelBase::Initialize()
```

<a id="sym-389128"></a>

## UNiagaraSummaryViewViewModel::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 138 · function

```
void UNiagaraSummaryViewViewModel::FinalizeInternal()
```

AST · строки 138–148

```
140 Вызывает GetEmitterViewModel()->OnScriptGraphChanged().RemoveAll(this)
142 Если (GetEmitterViewModel()->GetEmitter().Emitter != nullptr)
144   Вызывает GetEmitterViewModel()->GetEmitter().Emitter->OnRenderersChanged().RemoveAll(this)
145   Вызывает GetEmitterViewModel()->GetEmitter().Emitter->OnSimStagesChanged().RemoveAll(this)
146   Вызывает GetEmitterViewModel()->GetEmitter().Emitter->OnEventHandlersChanged().RemoveAll(this)
```

<a id="sym-389129"></a>

## UNiagaraSummaryViewViewModel::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 150 · function

```
TSharedRef<FNiagaraEmitterViewModel> UNiagaraSummaryViewViewModel::GetEmitterViewModel() const
```

AST · строки 150–155

```
152 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = EmitterViewModelWeak.Pin();
153 Вызывает checkf(EmitterViewModel.IsValid(), TEXT("Emitter view model destroyed before summary hierarchy view model."))
154 Возвращает EmitterViewModel.ToSharedRef()
```

<a id="sym-389130"></a>

## FNiagaraFunctionViewModel::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 157 · function

```
TWeakObjectPtr<UNiagaraNodeFunctionCall> FNiagaraFunctionViewModel::GetFunctionCallNode() const
```

AST · строки 157–162

```
159 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
160 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
161 Возвращает SummaryViewModel->GetFunctionCallNode(GetData()->GetPersistentIdentity().Guids[0])
```

<a id="sym-389131"></a>

## FNiagaraFunctionViewModel::OnScriptApplied

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 164 · function

```
void FNiagaraFunctionViewModel::OnScriptApplied(UNiagaraScript * NiagaraScript,FGuid Guid)
```

AST · строки 164–171

```
166 Если (GetFunctionCallNode()->FunctionScript == NiagaraScript)
168   Вызывает RefreshChildrenInputs(true)
169   Вызывает SyncViewModelsToData()
```

<a id="sym-389132"></a>

## FNiagaraFunctionViewModel::ClearCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 173 · function

```
void FNiagaraFunctionViewModel::ClearCache() const
```

AST · строки 173–178

```
175 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
176 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
177 Вызывает SummaryViewModel->ClearFunctionCallNodeCache(GetData()->GetPersistentIdentity().Guids[0])
```

<a id="sym-389133"></a>

## FNiagaraFunctionViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 180 · function

```
FString FNiagaraFunctionViewModel::ToString() const
```

AST · строки 180–188

```
182 Если (GetFunctionCallNode().IsValid())
184   Возвращает GetFunctionCallNode()->GetNodeTitle(ENodeTitleType::ListView).ToString()
187 Возвращает TEXT("Unknown")
```

<a id="sym-389134"></a>

## FNiagaraFunctionViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 190 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraFunctionViewModel::IsEditableByUser()
```

AST · строки 190–202

```
192 Если (bIsDynamicInput)
194   Объявляет — FResultWithUserFeedback CanEditResults(false);
195   Записывает в CanEditResults.UserFeedback значение LOCTEXT("DynamicInputCantBeDragged", "You can not drag entire Dynamic Inputs. Either drag the entire module input, or individual inputs of the Dynamic Input")
196   Возвращает CanEditResults
199 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
200 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("ModuleIsFromBaseEmitter", "This module was added in the parent emitter and can not be edited.") : FText::GetEmpty()
201 Возвращает CanEditResults
```

<a id="sym-389135"></a>

## FNiagaraFunctionViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 204 · function

```
bool FNiagaraFunctionViewModel::IsFromBaseEmitter() const
```

AST · строки 204–213

```
206 Если (!IsFromBaseEmitterCache.IsSet())
208   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
209   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
212 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389136"></a>

## FNiagaraFunctionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 215 · function

```
void FNiagaraFunctionViewModel::Initialize()
```

AST · строки 215–231

```
217 Если (GetFunctionCallNode().IsValid())
219   Записывает в OnScriptAppliedHandle значение FNiagaraEditorModule::Get().OnScriptApplied().AddLambda([this](UNiagaraScript* Script, FGuid ScriptVersion) { if(GetFunctionCallNode()->FunctionScript == Script) { SyncViewModelsToData(); } })
228   Объявляет — UEdGraphPin* OutputPin = GetFunctionCallNode()->GetOutputPin(0);
229   Записывает в bIsDynamicInput значение UEdGraphSchema_Niagara::PinToTypeDefinition(OutputPin) != FNiagaraTypeDefinition::GetParameterMapDef()
```

<a id="sym-389137"></a>

## FNiagaraFunctionViewModel::Initialize::__anondde9e5b40102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 220 · function

```
FNiagaraFunctionViewModel::Initialize::__anondde9e5b40102(UNiagaraScript* Script, FGuid ScriptVersion)
```

Лямбда AST · строки 220–225

```
219 Захват лямбды — [this]
221 Если (GetFunctionCallNode()->FunctionScript == Script)
223   Вызывает SyncViewModelsToData()
```

<a id="sym-389138"></a>

## FNiagaraFunctionViewModel::~FNiagaraFunctionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 233 · function

```
FNiagaraFunctionViewModel::~FNiagaraFunctionViewModel()
```

AST · строки 233–240

```
235 Если (OnScriptAppliedHandle.IsValid())
237   Вызывает FNiagaraEditorModule::Get().OnScriptApplied().Remove(OnScriptAppliedHandle)
238   Вызывает OnScriptAppliedHandle.Reset()
```

<a id="sym-389139"></a>

## FNiagaraFunctionViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 242 · function

```
void FNiagaraFunctionViewModel::RefreshChildrenDataInternal()
```

Передаёт управление RefreshChildrenInputs с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает RefreshChildrenInputs(false)
```

<a id="sym-389140"></a>

## FNiagaraFunctionViewModel::RefreshChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 247 · function

```
void FNiagaraFunctionViewModel::RefreshChildrenInputs(bool bClearCache)
```

AST · строки 247–345

```
249 Объявляет — TWeakObjectPtr<UNiagaraNodeFunctionCall> FunctionNodeWeak = GetFunctionCallNode();
250 Если (FunctionNodeWeak.IsValid())
252   Объявляет — UNiagaraNodeFunctionCall* FunctionNode = FunctionNodeWeak.Get();
253   Объявляет — UNiagaraNodeAssignment* AsAssignmentNode = Cast<UNiagaraNodeAssignment>(FunctionNode);
255   Если (UNiagaraGraph* AssetGraph = FunctionNode->GetCalledGraph())
258     Если (AsAssignmentNode == nullptr)
260       Объявляет — TArray<FNiagaraVariable> Variables;
261       Вызывает AssetGraph->GetAllVariables(Variables)
263       Объявляет — TMap<FGuid, FNiagaraVariable> VariableGuidMap;
264       Объявляет — TMap<FGuid, FNiagaraVariableMetaData> VariableGuidMetadataMap;
265       Перебор — for(const FNiagaraVariable& Variable : Variables)
268         Объявляет — bool bIsModuleInput = Variable.IsInNameSpace(FNiagaraConstants::ModuleNamespaceString);
269         Объявляет — TOptional<bool> bIsStaticSwitchInputOptional = AssetGraph->IsStaticSwitch(Variable);
270         Если (!bIsModuleInput && !bIsStaticSwitchInputOptional.Get(false))
272           Переходит к следующей итерации — continue;
275         Объявляет — TOptional<FNiagaraVariableMetaData> VariableMetaData = AssetGraph->GetMetaData(Variable);
277         Если (VariableMetaData->bInlineEditConditionToggle == false)
279           Вызывает VariableGuidMap.Add(VariableMetaData->GetVariableGuid(), Variable)
280           Вызывает VariableGuidMetadataMap.Add(VariableMetaData->GetVariableGuid(), VariableMetaData.GetValue())
284       Объявляет — TArray<FGuid> VariableGuids;
285       Вызывает VariableGuidMap.GenerateKeyArray(VariableGuids)
286       Вызывает VariableGuids.Sort([&](const FGuid& GuidA, const FGuid& GuidB) { if(VariableGuidMetadataMap[GuidA].bAdvancedDisplay != VariableGuidMetadataMap[GuidB].bAdvancedDisplay) { if(VariableGuidMetadataMap[GuidA].bAdvancedDisplay) { return false; } else { return true; } } return VariableGuidMetadataMap[GuidA].GetEditorSortPriority_DEPRECATED() < VariableGuidMetadataMap[GuidB].GetEditorSortPriority_DEPRECATED(); })
303       Перебор — for(const FGuid& VariableGuid : VariableGuids)
305         Объявляет — FHierarchyElementIdentity SearchedChildIdentity;
306         Вызывает SearchedChildIdentity.Guids.Add(FunctionNode->NodeGuid)
307         Вызывает SearchedChildIdentity.Guids.Add(VariableGuid)
308         Объявляет — const bool bChildExists = GetData()->GetChildren().ContainsByPredicate([SearchedChildIdentity](UHierarchyElement* CandidateChild) { return CandidateChild->GetPersistentIdentity() == SearchedChildIdentity; });
313         Если (bChildExists == false)
315           Объявляет — UNiagaraHierarchyModuleInput* ModuleInput = GetDataMutable()->AddChild<UNiagaraHierarchyModuleInput>();
316           Вызывает ModuleInput->Initialize(*FunctionNode, VariableGuid)
320     Иначе
322       Объявляет — UNiagaraNodeAssignment* AssignmentNode = Cast<UNiagaraNodeAssignment>(FunctionNode);
324       Перебор — for(const FNiagaraVariable& Variable : AssignmentNode->GetAssignmentTargets())
326         Объявляет — const bool bChildExists = GetData()->GetChildren().ContainsByPredicate([Variable, bClearCache, this](UHierarchyElement* Candidate) { if(UNiagaraHierarchyAssignmentInput* AssignmentInput = Cast<UNiagaraHierarchyAssignmentInput>(Candidate)) { return Variable.GetName() == AssignmentInput->GetPersistentIdentity().Names[0]; } return false; });
336         Если (bChildExists == false)
338           Объявляет — UNiagaraHierarchyAssignmentInput* AssignmentInput = GetDataMutable()->AddChild<UNiagaraHierarchyAssignmentInput>();
339           Вызывает AssignmentInput->Initialize(*AsAssignmentNode, Variable.GetName())
```

<a id="sym-389141"></a>

## FNiagaraFunctionViewModel::RefreshChildrenInputs::__anondde9e5b40202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 287 · function

```
FNiagaraFunctionViewModel::RefreshChildrenInputs::__anondde9e5b40202(const FGuid& GuidA, const FGuid& GuidB)
```

Лямбда AST · строки 287–301

```
286 Захват лямбды — [&]
288 Если (VariableGuidMetadataMap[GuidA].bAdvancedDisplay != VariableGuidMetadataMap[GuidB].bAdvancedDisplay)
290   Если (VariableGuidMetadataMap[GuidA].bAdvancedDisplay)
292     Возвращает false
294   Иначе
296     Возвращает true
300 Возвращает VariableGuidMetadataMap[GuidA].GetEditorSortPriority_DEPRECATED() < VariableGuidMetadataMap[GuidB].GetEditorSortPriority_DEPRECATED()
```

<a id="sym-389142"></a>

## FNiagaraFunctionViewModel::RefreshChildrenInputs::__anondde9e5b40302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 309 · function

```
FNiagaraFunctionViewModel::RefreshChildrenInputs::__anondde9e5b40302(UHierarchyElement* CandidateChild)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [SearchedChildIdentity]
310 Возвращает CandidateChild->GetPersistentIdentity() == SearchedChildIdentity
```

<a id="sym-389143"></a>

## FNiagaraFunctionViewModel::RefreshChildrenInputs::__anondde9e5b40402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 327 · function

```
FNiagaraFunctionViewModel::RefreshChildrenInputs::__anondde9e5b40402(UHierarchyElement* Candidate)
```

Лямбда AST · строки 327–334

```
326 Захват лямбды — [Variable, bClearCache, this]
328 Если (UNiagaraHierarchyAssignmentInput* AssignmentInput = Cast<UNiagaraHierarchyAssignmentInput>(Candidate))
330   Возвращает Variable.GetName() == AssignmentInput->GetPersistentIdentity().Names[0]
333 Возвращает false
```

<a id="sym-389144"></a>

## FNiagaraFunctionViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 347 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraFunctionViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> NiagaraHierarchyItemViewModelBase,EItemDropZone ItemDropZone)
```

AST · строки 347–363

```
349 Если (IsEditableByUser().bResult == false)
351   Возвращает false
355 Если (ItemDropZone == EItemDropZone::OntoItem)
357   Объявляет — FResultWithUserFeedback Results(false);
358   Записывает в Results.UserFeedback значение LOCTEXT("CanDropOnModuleDragMessage", "You can not add any items to a module directly. Please create a category, which can contain arbitrary items.")
359   Возвращает Results
362 Возвращает FHierarchyItemViewModel::CanDropOnInternal(NiagaraHierarchyItemViewModelBase, ItemDropZone)
```

<a id="sym-389145"></a>

## FNiagaraModuleInputViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 365 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraModuleInputViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedItem,EItemDropZone ItemDropZone)
```

AST · строки 365–421

```
369 Если (IsEditableByUser().bResult == false)
371   Возвращает false
374 Объявляет — FResultWithUserFeedback AllowDrop(false);
376 Объявляет — TSharedPtr<FHierarchyElementViewModel> TargetDropItem = AsShared();
379 Если (DraggedItem->GetData() != TargetDropItem->GetData() && (!DraggedItem->HasParent(TargetDropItem, false) || ItemDropZone != EItemDropZone::OntoItem) && !TargetDropItem->HasParent(DraggedItem, true))
383   Если (ItemDropZone == EItemDropZone::OntoItem)
386     Если (DraggedItem->GetData()->IsA<UNiagaraHierarchyModuleInput>() && TargetDropItem->GetData()->IsA<UNiagaraHierarchyModuleInput>() && TargetDropItem->GetParent().Pin()->GetData<UNiagaraHierarchyModuleInput>() == nullptr)
388       Если (DraggedItem->GetData()->GetChildren().Num() > 0)
390         Объявляет — FText BaseMessage = LOCTEXT("DroppingInputOnInputWillEmptyChildren", "Input {0} has child inputs. Dropping the input here will remove these children as we only allow nested inputs one level deep.");
391         Записывает в AllowDrop.UserFeedback значение FText::FormatOrdered(BaseMessage, DraggedItem->ToStringAsText())
392         Записывает в AllowDrop.bResult значение true
394       Иначе
396         Объявляет — FText BaseMessage = LOCTEXT("DroppingInputOnInputNestedChild", "This will nest input {0} under input {1}");
397         Записывает в AllowDrop.UserFeedback значение FText::FormatOrdered(BaseMessage, DraggedItem->ToStringAsText(), TargetDropItem->ToStringAsText())
398         Записывает в AllowDrop.bResult значение true
402   Иначе
405     Если (DraggedItem->GetData()->IsA<UNiagaraHierarchyModuleInput>())
407       Записывает в AllowDrop.bResult значение true
409     Иначе
412       Если (TargetDropItem->GetParent().Pin()->GetData<UNiagaraHierarchyModuleInput>() == nullptr)
414         Записывает в AllowDrop значение FHierarchyItemViewModel::CanDropOnInternal(DraggedItem, ItemDropZone)
420 Возвращает AllowDrop
```

<a id="sym-389146"></a>

## FNiagaraModuleInputViewModel::PostAddFixup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 423 · function

```
void FNiagaraModuleInputViewModel::PostAddFixup()
```

AST · строки 423–430

```
426 Если (Parent.Pin()->GetData()->IsA<UNiagaraHierarchyModuleInput>())
428   Вызывает GetDataMutable()->GetChildrenMutable().Empty()
```

<a id="sym-389147"></a>

## FNiagaraModuleInputViewModel::AppendDynamicContextMenuForSingleElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 432 · function

```
void FNiagaraModuleInputViewModel::AppendDynamicContextMenuForSingleElement(UToolMenu * ToolMenu)
```

AST · строки 432–442

```
434 Объявляет — FUIAction Action;
435 Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &FNiagaraModuleInputViewModel::AddNativeChildrenInputs)
436 Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &FNiagaraModuleInputViewModel::CanAddNativeChildrenInputs)
437 Записывает в Action.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateSP(this, &FNiagaraModuleInputViewModel::CanAddNativeChildrenInputs)
439 Вызывает ToolMenu->AddMenuEntry("Dynamic", FToolMenuEntry::InitMenuEntry(FName("Add Children Inputs"),LOCTEXT("AddChildrenInputsMenuLabel", "Add Children Inputs"), LOCTEXT("AddChildrenInputsMenuTooltip", "Add children inputs of this input as child inputs."), FSlateIcon(),Action))
```

<a id="sym-389148"></a>

## FNiagaraModuleInputViewModel::GetModuleNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 444 · function

```
TWeakObjectPtr<UNiagaraNodeFunctionCall> FNiagaraModuleInputViewModel::GetModuleNode() const
```

AST · строки 444–449

```
446 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
447 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
448 Возвращает SummaryViewModel->GetFunctionCallNode(GetData()->GetPersistentIdentity().Guids[0])
```

<a id="sym-389149"></a>

## FNiagaraModuleInputViewModel::GetInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 451 · function

```
TOptional<FInputData> FNiagaraModuleInputViewModel::GetInputData() const
```

AST · строки 451–459

```
453 Если (!InputDataCache.IsSet())
455   Записывает в InputDataCache значение FindInputDataInternal()
458 Возвращает InputDataCache
```

<a id="sym-389150"></a>

## FNiagaraModuleInputViewModel::CanHaveChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 461 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraModuleInputViewModel::CanHaveChildren() const
```

AST · строки 461–470

```
464 Если (IsForHierarchy() == false)
466   Возвращает true
469 Возвращает true
```

<a id="sym-389151"></a>

## FNiagaraModuleInputViewModel::CanContainInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 472 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraModuleInputViewModel::CanContainInternal(TSubclassOf<UHierarchyElement> InHierarchyElementType)
```

AST · строки 472–489

```
475 Если (InHierarchyElementType->IsChildOf<UNiagaraHierarchyModuleInput>())
477   Если (Parent.IsValid() && Parent.Pin()->GetData()->IsA<UNiagaraHierarchyModuleInput>())
479     Объявляет — FResultWithUserFeedback CanContainResult(false);
480     Объявляет — FText BaseMessage = LOCTEXT("InputOnInputNestedChildTooDeep", "Can't nest new input {0} under input {1}.\nChildren inputs can only have one layer of depth! Add it to the parent input!");
481     Записывает в CanContainResult.UserFeedback значение FText::FormatOrdered(BaseMessage, InHierarchyElementType->GetDisplayNameText(), ToStringAsText())
482     Возвращает CanContainResult
485   Возвращает true
488 Возвращает false
```

<a id="sym-389152"></a>

## FNiagaraModuleInputViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 491 · function

```
FString FNiagaraModuleInputViewModel::ToString() const
```

AST · строки 491–500

```
493 Объявляет — TOptional<FInputData> InputData = GetInputData();
494 Если (InputData.IsSet())
496   Возвращает InputData->InputName.ToString()
499 Возвращает FHierarchyItemViewModel::ToString()
```

<a id="sym-389153"></a>

## FNiagaraModuleInputViewModel::GetSearchTerms

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 502 · function

```
TArray<FString> FNiagaraModuleInputViewModel::GetSearchTerms() const
```

AST · строки 502–514

```
504 Объявляет — TArray<FString> SearchTerms;
505 Вызывает SearchTerms.Add(ToString())
507 Объявляет — FText DisplayNameOverride = GetData<UNiagaraHierarchyModuleInput>()->GetDisplayNameOverride();
508 Если (DisplayNameOverride.IsEmpty() == false)
510   Вызывает SearchTerms.Add(DisplayNameOverride.ToString())
513 Возвращает SearchTerms
```

<a id="sym-389154"></a>

## FNiagaraModuleInputViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 516 · function

```
bool FNiagaraModuleInputViewModel::IsFromBaseEmitter() const
```

AST · строки 516–525

```
518 Если (!IsFromBaseEmitterCache.IsSet())
520   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
521   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
524 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389155"></a>

## FNiagaraModuleInputViewModel::ClearCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 527 · function

```
void FNiagaraModuleInputViewModel::ClearCache() const
```

Передаёт управление InputDataCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает InputDataCache.Reset()
```

<a id="sym-389156"></a>

## FNiagaraModuleInputViewModel::RefreshChildDynamicInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 532 · function

```
void FNiagaraModuleInputViewModel::RefreshChildDynamicInputs(bool bClearCache)
```

AST · строки 532–555

```
534 Объявляет — TOptional<FInputData> InputData = GetInputData();
535 Если (InputData.IsSet())
537   Объявляет — UNiagaraNodeFunctionCall* DynamicInputNode = FNiagaraStackGraphUtilities::FindDynamicInputNodeForInput(*GetModuleNode().Get(), InputData->InputName);
539   Если (DynamicInputNode)
541     Объявляет — FHierarchyElementIdentity DynamicInputIdentity;
542     Вызывает DynamicInputIdentity.Guids.Add(DynamicInputNode->NodeGuid)
543     Объявляет — const bool bChildExists = GetDataMutable()->GetChildrenMutable().ContainsByPredicate([DynamicInputIdentity, bClearCache](UHierarchyElement* CandidateChild) { return CandidateChild->GetPersistentIdentity() == DynamicInputIdentity; });
548     Если (bChildExists == false)
550       Объявляет — UNiagaraHierarchyModule* DynamicInputHierarchyModule = GetDataMutable()->AddChild<UNiagaraHierarchyModule>();
551       Вызывает DynamicInputHierarchyModule->Initialize(*DynamicInputNode)
```

<a id="sym-389157"></a>

## FNiagaraModuleInputViewModel::RefreshChildDynamicInputs::__anondde9e5b40502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 544 · function

```
FNiagaraModuleInputViewModel::RefreshChildDynamicInputs::__anondde9e5b40502(UHierarchyElement* CandidateChild)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [DynamicInputIdentity, bClearCache]
545 Возвращает CandidateChild->GetPersistentIdentity() == DynamicInputIdentity
```

<a id="sym-389158"></a>

## FNiagaraModuleInputViewModel::GetSummaryInputNameOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 557 · function

```
FText FNiagaraModuleInputViewModel::GetSummaryInputNameOverride() const
```

AST · строки 557–560

```
559 Возвращает GetData<UNiagaraHierarchyModuleInput>()->GetDisplayNameOverride()
```

<a id="sym-389159"></a>

## FNiagaraModuleInputViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 562 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraModuleInputViewModel::IsEditableByUser()
```

AST · строки 562–577

```
564 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
565 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("ModuleInputIsFromBaseEmitter", "This input was added in the parent emitter and can not be edited.") : FText::GetEmpty()
567 Если (bIsForHierarchy && CanEditResults.bResult == true)
569   Если (Parent.Pin()->GetData()->IsA<UNiagaraHierarchyModule>())
571     Записывает в CanEditResults.bResult значение false
572     Записывает в CanEditResults.UserFeedback значение LOCTEXT("ModuleCanOnlyBeEditedDirectly", "This input can not be modified as it is inherent part of its parent module. Add this input separately if you want to modify it.")
576 Возвращает CanEditResults
```

<a id="sym-389160"></a>

## FNiagaraModuleInputViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 579 · function

```
void FNiagaraModuleInputViewModel::RefreshChildrenDataInternal()
```

Передаёт управление RefreshChildDynamicInputs с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 579–582

```
581 Вызывает RefreshChildDynamicInputs(false)
```

<a id="sym-389161"></a>

## FNiagaraModuleInputViewModel::FindInputDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 584 · function

```
TOptional<FInputData> FNiagaraModuleInputViewModel::FindInputDataInternal() const
```

AST · строки 584–589

```
586 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
587 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
588 Возвращает SummaryViewModel->GetInputData(*GetData<UNiagaraHierarchyModuleInput>())
```

<a id="sym-389162"></a>

## FNiagaraModuleInputViewModel::AddNativeChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 591 · function

```
void FNiagaraModuleInputViewModel::AddNativeChildrenInputs()
```

AST · строки 591–658

```
593 Если (IsForHierarchy() == false)
595   Завершает вызов без значения
598 Если (GetModuleNode().IsValid() && GetInputData().IsSet())
600   Объявляет — TArray<FHierarchyElementIdentity> ChildIdentities = GetNativeChildInputIdentities();
601   Объявляет — TMap<FHierarchyElementIdentity, int32> ChildSortOrderMap;
603   Если (UNiagaraGraph* Graph = GetModuleNode()->GetCalledGraph())
605     Объявляет — TArray<FNiagaraVariable> Variables;
606     Вызывает Graph->GetAllVariables(Variables)
608     Перебор — for(const FNiagaraVariable& Variable : Variables)
610       Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(Variable))
612         Если (!ScriptVariable->Metadata.GetParentAttribute_DEPRECATED().IsNone() && ScriptVariable->Metadata.GetParentAttribute_DEPRECATED().IsEqual(GetInputData()->InputName))
614           Объявляет — FHierarchyElementIdentity ChildIdentity;
615           Вызывает ChildIdentity.Guids.Add(GetData()->GetPersistentIdentity().Guids[0])
616           Вызывает ChildIdentity.Guids.Add(ScriptVariable->Metadata.GetVariableGuid())
617           Вызывает ChildSortOrderMap.Add(ChildIdentity, ScriptVariable->Metadata.GetEditorSortPriority_DEPRECATED())
623   Перебор — for(const FHierarchyElementIdentity& ChildIdentity : ChildIdentities)
625     Если (FindViewModelForChild(ChildIdentity, false) == nullptr)
627       Объявляет — TSharedPtr<FHierarchyElementViewModel> ViewModel = HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(ChildIdentity, true);
628       Если (ViewModel.IsValid())
630         Вызывает ReparentToThis(ViewModel)
632       Иначе
634         Объявляет — UNiagaraHierarchyModuleInput* ModuleInput = GetDataMutable()->AddChild<UNiagaraHierarchyModuleInput>();
635         Вызывает ModuleInput->Initialize(*GetModuleNode().Get(), ChildIdentity.Guids[1])
640   Вызывает SyncViewModelsToData()
642   Объявляет — TArray<TSharedPtr<FNiagaraModuleInputViewModel>> ChildInputs;
643   Вызывает GetChildrenViewModelsForType<UNiagaraHierarchyModuleInput, FNiagaraModuleInputViewModel>(ChildInputs)
645   Объявляет — auto SortChildrenInputs = [&](UHierarchyElement& ItemA, UHierarchyElement& ItemB) { int32 SortOrderA = ChildSortOrderMap[ItemA.GetPersistentIdentity()]; int32 SortOrderB = ChildSortOrderMap[ItemB.GetPersistentIdentity()]; return SortOrderA < SortOrderB; };
653   Вызывает GetDataMutable()->SortChildren(SortChildrenInputs, false)
654   Вызывает SyncViewModelsToData()
656   Вызывает HierarchyViewModel->OnHierarchyChanged(TInstancedStruct<FHierarchyChangedPayload>::Make("Native children inputs added"))
```

<a id="sym-389163"></a>

## FNiagaraModuleInputViewModel::AddNativeChildrenInputs::__anondde9e5b40602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 646 · function

```
FNiagaraModuleInputViewModel::AddNativeChildrenInputs::__anondde9e5b40602(UHierarchyElement& ItemA, UHierarchyElement& ItemB)
```

Лямбда AST · строки 646–651

```
645 Захват лямбды — [&]
647 Объявляет — int32 SortOrderA = ChildSortOrderMap[ItemA.GetPersistentIdentity()];
648 Объявляет — int32 SortOrderB = ChildSortOrderMap[ItemB.GetPersistentIdentity()];
650 Возвращает SortOrderA < SortOrderB
```

<a id="sym-389164"></a>

## FNiagaraModuleInputViewModel::CanAddNativeChildrenInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 660 · function

```
bool FNiagaraModuleInputViewModel::CanAddNativeChildrenInputs() const
```

AST · строки 660–668

```
662 Если (IsForHierarchy() == false)
664   Возвращает false
667 Возвращает GetNativeChildInputIdentities().Num() > 0
```

<a id="sym-389165"></a>

## FNiagaraModuleInputViewModel::GetNativeChildInputIdentities

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 670 · function

```
TArray<FHierarchyElementIdentity> FNiagaraModuleInputViewModel::GetNativeChildInputIdentities() const
```

AST · строки 670–697

```
672 Объявляет — TArray<FHierarchyElementIdentity> ChildIdentities;
673 Если (GetModuleNode().IsValid())
675   Если (UNiagaraGraph* Graph = GetModuleNode()->GetCalledGraph())
677     Объявляет — TArray<FNiagaraVariable> Variables;
678     Вызывает Graph->GetAllVariables(Variables)
680     Перебор — for(const FNiagaraVariable& Variable : Variables)
682       Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(Variable))
684         Если (!ScriptVariable->Metadata.GetParentAttribute_DEPRECATED().IsNone() && ScriptVariable->Metadata.GetParentAttribute_DEPRECATED().IsEqual(GetInputData()->InputName))
686           Объявляет — FHierarchyElementIdentity ChildIdentity;
687           Вызывает ChildIdentity.Guids.Add(GetData()->GetPersistentIdentity().Guids[0])
688           Вызывает ChildIdentity.Guids.Add(ScriptVariable->Metadata.GetVariableGuid())
689           Вызывает ChildIdentities.Add(ChildIdentity)
696 Возвращает ChildIdentities
```

<a id="sym-389166"></a>

## FNiagaraAssignmentInputViewModel::CanDropOnInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 699 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraAssignmentInputViewModel::CanDropOnInternal(TSharedPtr<FHierarchyElementViewModel> DraggedItem,EItemDropZone ItemDropZone)
```

AST · строки 699–709

```
703 Если (IsEditableByUser().bResult == false)
705   Возвращает false
708 Возвращает FHierarchyItemViewModel::CanDropOnInternal(DraggedItem, ItemDropZone)
```

<a id="sym-389167"></a>

## FNiagaraAssignmentInputViewModel::GetAssignmentNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 711 · function

```
TWeakObjectPtr<UNiagaraNodeAssignment> FNiagaraAssignmentInputViewModel::GetAssignmentNode() const
```

AST · строки 711–716

```
713 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
714 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
715 Возвращает Cast<UNiagaraNodeAssignment>(SummaryViewModel->GetFunctionCallNode(GetData()->GetPersistentIdentity().Guids[0]))
```

<a id="sym-389168"></a>

## FNiagaraAssignmentInputViewModel::GetInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 718 · function

```
TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData> FNiagaraAssignmentInputViewModel::GetInputData() const
```

AST · строки 718–726

```
720 Если (!InputDataCache.IsSet())
722   Записывает в InputDataCache значение FindInputDataInternal()
725 Возвращает InputDataCache
```

<a id="sym-389169"></a>

## FNiagaraAssignmentInputViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 728 · function

```
FString FNiagaraAssignmentInputViewModel::ToString() const
```

AST · строки 728–737

```
730 Объявляет — TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData> InputData = GetInputData();
731 Если (GetInputData().IsSet())
733   Возвращает InputData->InputName.ToString()
736 Возвращает FHierarchyItemViewModel::ToString()
```

<a id="sym-389170"></a>

## FNiagaraAssignmentInputViewModel::GetSearchTerms

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 739 · function

```
TArray<FString> FNiagaraAssignmentInputViewModel::GetSearchTerms() const
```

AST · строки 739–744

```
741 Объявляет — TArray<FString> SearchTerms;
742 Вызывает SearchTerms.Add(ToString())
743 Возвращает SearchTerms
```

<a id="sym-389171"></a>

## FNiagaraAssignmentInputViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 746 · function

```
bool FNiagaraAssignmentInputViewModel::IsFromBaseEmitter() const
```

AST · строки 746–755

```
748 Если (!IsFromBaseEmitterCache.IsSet())
750   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
751   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
754 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389172"></a>

## FNiagaraAssignmentInputViewModel::ClearCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 757 · function

```
void FNiagaraAssignmentInputViewModel::ClearCache() const
```

AST · строки 757–763

```
759 Вызывает InputDataCache.Reset()
760 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
761 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
762 Вызывает SummaryViewModel->ClearFunctionCallNodeCache(GetData()->GetPersistentIdentity().Guids[0])
```

<a id="sym-389173"></a>

## FNiagaraAssignmentInputViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 765 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraAssignmentInputViewModel::IsEditableByUser()
```

AST · строки 765–780

```
767 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
768 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("ModuleInputIsFromBaseEmitter", "This input was added in the parent emitter and can not be edited.") : FText::GetEmpty()
770 Если (bIsForHierarchy && CanEditResults.bResult == true)
772   Если (Parent.Pin()->GetData()->IsA<UNiagaraHierarchyModule>())
774     Записывает в CanEditResults.bResult значение false
775     Записывает в CanEditResults.UserFeedback значение LOCTEXT("ModuleCanOnlyBeEditedDirectly", "This input can not be modified as it is inherent part of its parent module. Add this input separately if you want to modify it.")
779 Возвращает CanEditResults
```

<a id="sym-389174"></a>

## FNiagaraAssignmentInputViewModel::FindInputDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 782 · function

```
TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData> FNiagaraAssignmentInputViewModel::FindInputDataInternal() const
```

AST · строки 782–793

```
784 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
785 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
787 Если (GetAssignmentNode().IsValid())
789   Возвращает FNiagaraStackGraphUtilities::FindAssignmentInputData(*GetAssignmentNode().Get(), GetData()->GetPersistentIdentity().Names[0], SummaryViewModel->GetEmitterViewModel())
792 Возвращает TOptional<FNiagaraStackGraphUtilities::FMatchingFunctionInputData>()
```

<a id="sym-389175"></a>

## FNiagaraHierarchySummaryCategoryViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 795 · function

```
bool FNiagaraHierarchySummaryCategoryViewModel::IsFromBaseEmitter() const
```

AST · строки 795–804

```
797 Если (!IsFromBaseEmitterCache.IsSet())
799   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
800   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
803 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389176"></a>

## FNiagaraHierarchySummaryCategoryViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 806 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchySummaryCategoryViewModel::IsEditableByUser()
```

AST · строки 806–811

```
808 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
809 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("CategoryIsFromBaseEmitter", "This category was added in the parent emitter and can not be edited. You can add new items.") : FText::GetEmpty()
810 Возвращает CanEditResults
```

<a id="sym-389177"></a>

## FNiagaraHierarchyPropertyViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 813 · function

```
bool FNiagaraHierarchyPropertyViewModel::IsFromBaseEmitter() const
```

AST · строки 813–822

```
815 Если (!IsFromBaseEmitterCache.IsSet())
817   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
818   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
821 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389178"></a>

## FNiagaraHierarchyPropertyViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 824 · function

```
bool FNiagaraHierarchyPropertyViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 824–829

```
826 Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
827 Объявляет — TMap<FGuid, UObject*> PropertyObjectMap = ViewModel->GetObjectsForProperties();
828 Возвращает PropertyObjectMap.Contains(GetData()->GetPersistentIdentity().Guids[0])
```

<a id="sym-389179"></a>

## FNiagaraHierarchyPropertyViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 831 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyPropertyViewModel::IsEditableByUser()
```

AST · строки 831–836

```
833 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
834 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("ObjectPropertyIsFromBaseEmitter", "This property was added in the parent emitter and can not be edited.") : FText::GetEmpty()
835 Возвращает CanEditResults
```

<a id="sym-389180"></a>

## FNiagaraHierarchyRendererViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 838 · function

```
FString FNiagaraHierarchyRendererViewModel::ToString() const
```

AST · строки 838–842

```
840 Объявляет — UNiagaraRendererProperties* RendererProperties = GetRendererProperties();
841 Возвращает RendererProperties != nullptr ? RendererProperties->GetWidgetDisplayName().ToString() : FString()
```

<a id="sym-389181"></a>

## FNiagaraHierarchyRendererViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 844 · function

```
bool FNiagaraHierarchyRendererViewModel::IsFromBaseEmitter() const
```

AST · строки 844–853

```
846 Если (!IsFromBaseEmitterCache.IsSet())
848   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
849   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
852 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389182"></a>

## FNiagaraHierarchyRendererViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 855 · function

```
void FNiagaraHierarchyRendererViewModel::RefreshChildrenDataInternal()
```

AST · строки 855–890

```
857 Объявляет — TArray<UHierarchyElement*> NewChildren;
858 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetRendererProperties()->GetClass(), EFieldIteratorFlags::ExcludeSuper); PropertyIterator; ++PropertyIterator)
860   Если (PropertyIterator->HasAnyPropertyFlags(CPF_Edit))
862     Объявляет — FString PropertyName = (*PropertyIterator)->GetName();
864     Объявляет — FHierarchyElementIdentity PropertyIdentity;
865     Вызывает PropertyIdentity.Guids.Add(GetRendererProperties()->GetMergeId())
866     Вызывает PropertyIdentity.Names.Add(FName(PropertyName))
868     Объявляет — auto* FoundItem = GetDataMutable()->GetChildrenMutable().FindByPredicate([PropertyIdentity](UHierarchyElement* Candidate) { return Candidate->GetPersistentIdentity() == PropertyIdentity; });
873     Объявляет — UNiagaraHierarchyObjectProperty* RendererProperty = nullptr;
874     Если (FoundItem == nullptr)
876       Записывает в RendererProperty значение GetDataMutable()->AddChild<UNiagaraHierarchyObjectProperty>()
877       Вызывает RendererProperty->Initialize(GetRendererProperties()->GetMergeId(), PropertyName)
879     Иначе
881       Записывает в RendererProperty значение CastChecked<UNiagaraHierarchyObjectProperty>(*FoundItem)
884     Вызывает NewChildren.Add(RendererProperty)
888 Вызывает GetDataMutable()->GetChildrenMutable().Empty()
889 Вызывает GetDataMutable()->GetChildrenMutable().Append(NewChildren)
```

<a id="sym-389183"></a>

## FNiagaraHierarchyRendererViewModel::RefreshChildrenDataInternal::__anondde9e5b40702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 869 · function

```
FNiagaraHierarchyRendererViewModel::RefreshChildrenDataInternal::__anondde9e5b40702(UHierarchyElement* Candidate)
```

Лямбда AST · строки 869–871

```
868 Захват лямбды — [PropertyIdentity]
870 Возвращает Candidate->GetPersistentIdentity() == PropertyIdentity
```

<a id="sym-389184"></a>

## FNiagaraHierarchyRendererViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 892 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyRendererViewModel::IsEditableByUser()
```

AST · строки 892–897

```
894 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
895 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("RendererIsFromBaseEmitter", "This renderer was added in the parent emitter and can not be edited.") : FText::GetEmpty()
896 Возвращает CanEditResults
```

<a id="sym-389185"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 899 · function

```
FString FNiagaraHierarchyEmitterPropertiesViewModel::ToString() const
```

Возвращает результат TEXT с аргументами "Emitter Properties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает TEXT("Emitter Properties")
```

<a id="sym-389186"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 904 · function

```
bool FNiagaraHierarchyEmitterPropertiesViewModel::IsFromBaseEmitter() const
```

AST · строки 904–913

```
906 Если (!IsFromBaseEmitterCache.IsSet())
908   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
909   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
912 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389187"></a>

## FNiagaraHierarchyEmitterPropertiesViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 915 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyEmitterPropertiesViewModel::IsEditableByUser()
```

AST · строки 915–920

```
917 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
918 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("EmitterPropertiesIsFromBaseEmitter", "These emitter properties were added in the parent emitter and can not be edited.") : FText::GetEmpty()
919 Возвращает CanEditResults
```

<a id="sym-389188"></a>

## FNiagaraHierarchyEventHandlerViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 922 · function

```
FString FNiagaraHierarchyEventHandlerViewModel::ToString() const
```

AST · строки 922–931

```
924 Объявляет — FNiagaraEventScriptProperties* ScriptProperties = GetEventScriptProperties();
925 Если (ScriptProperties != nullptr)
927   Возвращает ScriptProperties->SourceEventName.ToString()
930 Возвращает FString()
```

<a id="sym-389189"></a>

## FNiagaraHierarchyEventHandlerViewModel::GetEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 933 · function

```
FNiagaraEventScriptProperties * FNiagaraHierarchyEventHandlerViewModel::GetEventScriptProperties() const
```

AST · строки 933–948

```
935 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
936 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
937 Объявляет — FGuid UsageID = GetData()->GetPersistentIdentity().Guids[0];
939 Перебор — for(FNiagaraEventScriptProperties& ScriptProperties : SummaryViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->EventHandlerScriptProps)
941   Если (ScriptProperties.Script->GetUsageId() == UsageID)
943     Возвращает &ScriptProperties
947 Возвращает nullptr
```

<a id="sym-389190"></a>

## FNiagaraHierarchyEventHandlerViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 950 · function

```
bool FNiagaraHierarchyEventHandlerViewModel::IsFromBaseEmitter() const
```

AST · строки 950–959

```
952 Если (!IsFromBaseEmitterCache.IsSet())
954   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
955   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
958 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389191"></a>

## FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 961 · function

```
void FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal()
```

AST · строки 961–1015

```
963 Объявляет — TArray<UHierarchyElement*> NewChildren;
966 Объявляет — FHierarchyElementIdentity PropertiesIdentity = UNiagaraHierarchyEventHandlerProperties::MakeIdentity(*GetEventScriptProperties());
968 Объявляет — auto* FoundProperties = GetDataMutable()->GetChildrenMutable().FindByPredicate([PropertiesIdentity](UHierarchyElement* Candidate) { return Candidate->GetPersistentIdentity() == PropertiesIdentity; });
973 Объявляет — UNiagaraHierarchyEventHandlerProperties* PropertiesCategory = nullptr;
974 Если (FoundProperties == nullptr)
976   Записывает в PropertiesCategory значение GetDataMutable()->AddChild<UNiagaraHierarchyEventHandlerProperties>()
977   Вызывает PropertiesCategory->Initialize(*GetEventScriptProperties())
979 Иначе
981   Записывает в PropertiesCategory значение CastChecked<UNiagaraHierarchyEventHandlerProperties>(*FoundProperties)
984 Вызывает NewChildren.Add(PropertiesCategory)
987 Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
988 Объявляет — TArray<UNiagaraNodeFunctionCall*> EventHandlerModules = FNiagaraStackGraphUtilities::FindModuleNodesForEventHandler(*GetEventScriptProperties(), ViewModel->GetEmitterViewModel());
990 Перебор — for(UNiagaraNodeFunctionCall* EventHandlerModule : EventHandlerModules)
992   Объявляет — UNiagaraHierarchyModule* HierarchyEventHandlerModule = nullptr;
993   Объявляет — FHierarchyElementIdentity ModuleIdentity;
994   Вызывает ModuleIdentity.Guids.Add(EventHandlerModule->NodeGuid)
995   Объявляет — auto* FoundHierarchySimStageModule = GetDataMutable()->GetChildrenMutable().FindByPredicate([ModuleIdentity](UHierarchyElement* Candidate) { return Candidate->GetPersistentIdentity() == ModuleIdentity; });
1000   Если (FoundHierarchySimStageModule == nullptr)
1002     Записывает в HierarchyEventHandlerModule значение GetDataMutable()->AddChild<UNiagaraHierarchyModule>()
1003     Вызывает HierarchyEventHandlerModule->Initialize(*EventHandlerModule)
1005   Иначе
1007     Записывает в HierarchyEventHandlerModule значение CastChecked<UNiagaraHierarchyModule>(*FoundHierarchySimStageModule)
1010   Вызывает NewChildren.Add(HierarchyEventHandlerModule)
1013 Вызывает GetDataMutable()->GetChildrenMutable().Empty()
1014 Вызывает GetDataMutable()->GetChildrenMutable().Append(NewChildren)
```

<a id="sym-389192"></a>

## FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal::__anondde9e5b40802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 969 · function

```
FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal::__anondde9e5b40802(UHierarchyElement* Candidate)
```

Лямбда AST · строки 969–971

```
968 Захват лямбды — [PropertiesIdentity]
970 Возвращает Candidate->GetPersistentIdentity() == PropertiesIdentity
```

<a id="sym-389193"></a>

## FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal::__anondde9e5b40902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 996 · function

```
FNiagaraHierarchyEventHandlerViewModel::RefreshChildrenDataInternal::__anondde9e5b40902(UHierarchyElement* Candidate)
```

Лямбда AST · строки 996–998

```
995 Захват лямбды — [ModuleIdentity]
997 Возвращает Candidate->GetPersistentIdentity() == ModuleIdentity
```

<a id="sym-389194"></a>

## FNiagaraHierarchyEventHandlerViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1017 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyEventHandlerViewModel::IsEditableByUser()
```

AST · строки 1017–1022

```
1019 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
1020 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("EventHandlerIsFromBaseEmitter", "This event handler was added in the parent emitter and can not be edited.") : FText::GetEmpty()
1021 Возвращает CanEditResults
```

<a id="sym-389195"></a>

## FNiagaraHierarchyRendererViewModel::GetRendererProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1024 · function

```
UNiagaraRendererProperties * FNiagaraHierarchyRendererViewModel::GetRendererProperties() const
```

AST · строки 1024–1042

```
1026 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
1027 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
1028 Объявляет — FGuid RendererGuid = GetData()->GetPersistentIdentity().Guids[0];
1030 Объявляет — UNiagaraRendererProperties* MatchingRenderer = nullptr;
1031 Объявляет — const TArray<UNiagaraRendererProperties*> RendererProperties = SummaryViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetRenderers();
1032 Перебор — for(UNiagaraRendererProperties* Renderer : RendererProperties)
1034   Если (Renderer->GetMergeId() == RendererGuid)
1036     Записывает в MatchingRenderer значение Renderer
1037     Выходит из ближайшего цикла или switch — break;
1041 Возвращает MatchingRenderer
```

<a id="sym-389196"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1044 · function

```
FString FNiagaraHierarchyEventHandlerPropertiesViewModel::ToString() const
```

AST · строки 1044–1047

```
1046 Возвращает GetEventScriptProperties()->SourceEventName.ToString().Append(" Properties")
```

<a id="sym-389197"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::GetEventScriptProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1049 · function

```
FNiagaraEventScriptProperties * FNiagaraHierarchyEventHandlerPropertiesViewModel::GetEventScriptProperties() const
```

AST · строки 1049–1064

```
1051 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
1052 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
1053 Объявляет — FGuid UsageID = GetData()->GetPersistentIdentity().Guids[0];
1055 Перебор — for(FNiagaraEventScriptProperties& ScriptProperties : SummaryViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->EventHandlerScriptProps)
1057   Если (ScriptProperties.Script->GetUsageId() == UsageID)
1059     Возвращает &ScriptProperties
1063 Возвращает nullptr
```

<a id="sym-389198"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1066 · function

```
bool FNiagaraHierarchyEventHandlerPropertiesViewModel::IsFromBaseEmitter() const
```

AST · строки 1066–1075

```
1068 Если (!IsFromBaseEmitterCache.IsSet())
1070   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
1071   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
1074 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389199"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1077 · function

```
void FNiagaraHierarchyEventHandlerPropertiesViewModel::RefreshChildrenDataInternal()
```

AST · строки 1077–1117

```
1079 Объявляет — TArray<UHierarchyElement*> NewPropertiesChildren;
1115 Вызывает GetDataMutable()->GetChildrenMutable().Empty()
1116 Вызывает GetDataMutable()->GetChildrenMutable().Append(NewPropertiesChildren)
```

<a id="sym-389200"></a>

## FNiagaraHierarchyEventHandlerPropertiesViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1119 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchyEventHandlerPropertiesViewModel::IsEditableByUser()
```

AST · строки 1119–1124

```
1121 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
1122 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("EventHandlerPropertiesIsFromBaseEmitter", "This property item was added in the parent emitter and can not be edited.") : FText::GetEmpty()
1123 Возвращает CanEditResults
```

<a id="sym-389201"></a>

## FNiagaraHierarchySimStageViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1126 · function

```
FString FNiagaraHierarchySimStageViewModel::ToString() const
```

AST · строки 1126–1130

```
1128 Объявляет — UNiagaraSimulationStageBase* SimStage = GetSimStage();
1129 Возвращает SimStage != nullptr ? SimStage->SimulationStageName.ToString() : FString()
```

<a id="sym-389202"></a>

## FNiagaraHierarchySimStageViewModel::GetSimStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1132 · function

```
UNiagaraSimulationStageBase * FNiagaraHierarchySimStageViewModel::GetSimStage() const
```

AST · строки 1132–1150

```
1134 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
1135 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
1136 Объявляет — FGuid SimStageGuid = GetData()->GetPersistentIdentity().Guids[0];
1138 Объявляет — UNiagaraSimulationStageBase* MatchingSimStage = nullptr;
1139 Объявляет — const TArray<UNiagaraSimulationStageBase*> SimStages = SummaryViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetSimulationStages();
1140 Перебор — for(UNiagaraSimulationStageBase* SimStage : SimStages)
1142   Если (SimStage->GetMergeId() == SimStageGuid)
1144     Записывает в MatchingSimStage значение SimStage
1145     Выходит из ближайшего цикла или switch — break;
1149 Возвращает MatchingSimStage
```

<a id="sym-389203"></a>

## FNiagaraHierarchySimStageViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1152 · function

```
bool FNiagaraHierarchySimStageViewModel::IsFromBaseEmitter() const
```

AST · строки 1152–1161

```
1154 Если (!IsFromBaseEmitterCache.IsSet())
1156   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
1157   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
1160 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389204"></a>

## FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1163 · function

```
void FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal()
```

AST · строки 1163–1220

```
1165 Объявляет — TArray<UHierarchyElement*> NewChildren;
1168 Объявляет — FHierarchyElementIdentity PropertiesIdentity;
1169 Вызывает PropertiesIdentity.Guids.Add(GetSimStage()->GetMergeId())
1170 Вызывает PropertiesIdentity.Names.Add(FName("Category"))
1171 Вызывает PropertiesIdentity.Names.Add(FName("Properties"))
1173 Объявляет — auto* FoundProperties = GetDataMutable()->GetChildrenMutable().FindByPredicate([PropertiesIdentity](UHierarchyElement* Candidate) { return Candidate->GetPersistentIdentity() == PropertiesIdentity; });
1178 Объявляет — UNiagaraHierarchySimStageProperties* PropertiesCategory = nullptr;
1179 Если (FoundProperties == nullptr)
1181   Записывает в PropertiesCategory значение GetDataMutable()->AddChild<UNiagaraHierarchySimStageProperties>()
1182   Вызывает PropertiesCategory->Initialize(*GetSimStage())
1184 Иначе
1186   Записывает в PropertiesCategory значение CastChecked<UNiagaraHierarchySimStageProperties>(*FoundProperties)
1189 Вызывает NewChildren.Add(PropertiesCategory)
1192 Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
1193 Объявляет — TArray<UNiagaraNodeFunctionCall*> SimStageModules = FNiagaraStackGraphUtilities::FindModuleNodesForSimulationStage(*GetSimStage(), ViewModel->GetEmitterViewModel());
1195 Перебор — for(UNiagaraNodeFunctionCall* SimStageModule : SimStageModules)
1197   Объявляет — UNiagaraHierarchyModule* HierarchySimStageModule = nullptr;
1198   Объявляет — FHierarchyElementIdentity ModuleIdentity;
1199   Вызывает ModuleIdentity.Guids.Add(SimStageModule->NodeGuid)
1200   Объявляет — auto* FoundHierarchySimStageModule = GetDataMutable()->GetChildrenMutable().FindByPredicate([ModuleIdentity](UHierarchyElement* Candidate) { return Candidate->GetPersistentIdentity() == ModuleIdentity; });
1205   Если (FoundHierarchySimStageModule == nullptr)
1207     Записывает в HierarchySimStageModule значение GetDataMutable()->AddChild<UNiagaraHierarchyModule>()
1208     Вызывает HierarchySimStageModule->Initialize(*SimStageModule)
1210   Иначе
1212     Записывает в HierarchySimStageModule значение CastChecked<UNiagaraHierarchyModule>(*FoundHierarchySimStageModule)
1215   Вызывает NewChildren.Add(HierarchySimStageModule)
1218 Вызывает GetDataMutable()->GetChildrenMutable().Empty()
1219 Вызывает GetDataMutable()->GetChildrenMutable().Append(NewChildren)
```

<a id="sym-389205"></a>

## FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal::__anondde9e5b40a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1174 · function

```
FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal::__anondde9e5b40a02(UHierarchyElement* Candidate)
```

Лямбда AST · строки 1174–1176

```
1173 Захват лямбды — [PropertiesIdentity]
1175 Возвращает Candidate->GetPersistentIdentity() == PropertiesIdentity
```

<a id="sym-389206"></a>

## FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal::__anondde9e5b40b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1201 · function

```
FNiagaraHierarchySimStageViewModel::RefreshChildrenDataInternal::__anondde9e5b40b02(UHierarchyElement* Candidate)
```

Лямбда AST · строки 1201–1203

```
1200 Захват лямбды — [ModuleIdentity]
1202 Возвращает Candidate->GetPersistentIdentity() == ModuleIdentity
```

<a id="sym-389207"></a>

## FNiagaraHierarchySimStageViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1222 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchySimStageViewModel::IsEditableByUser()
```

AST · строки 1222–1227

```
1224 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
1225 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("SimStageIsFromBaseEmitter", "This simulation stage was added in the parent emitter and can not be edited.") : FText::GetEmpty()
1226 Возвращает CanEditResults
```

<a id="sym-389208"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1229 · function

```
FString FNiagaraHierarchySimStagePropertiesViewModel::ToString() const
```

AST · строки 1229–1232

```
1231 Возвращает GetSimStage()->SimulationStageName.ToString().Append(" Properties")
```

<a id="sym-389209"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::GetSimStage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1234 · function

```
UNiagaraSimulationStageBase * FNiagaraHierarchySimStagePropertiesViewModel::GetSimStage() const
```

AST · строки 1234–1252

```
1236 Объявляет — TWeakObjectPtr<UDataHierarchyViewModelBase> ViewModel = GetHierarchyViewModel();
1237 Объявляет — UNiagaraSummaryViewViewModel* SummaryViewModel = CastChecked<UNiagaraSummaryViewViewModel>(ViewModel.Get());
1238 Объявляет — FGuid SimStageGuid = GetData()->GetPersistentIdentity().Guids[0];
1240 Объявляет — UNiagaraSimulationStageBase* MatchingSimStage = nullptr;
1241 Объявляет — const TArray<UNiagaraSimulationStageBase*> SimStages = SummaryViewModel->GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetSimulationStages();
1242 Перебор — for(UNiagaraSimulationStageBase* SimStage : SimStages)
1244   Если (SimStage->GetMergeId() == SimStageGuid)
1246     Записывает в MatchingSimStage значение SimStage
1247     Выходит из ближайшего цикла или switch — break;
1251 Возвращает MatchingSimStage
```

<a id="sym-389210"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::IsFromBaseEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1254 · function

```
bool FNiagaraHierarchySimStagePropertiesViewModel::IsFromBaseEmitter() const
```

AST · строки 1254–1263

```
1256 Если (!IsFromBaseEmitterCache.IsSet())
1258   Объявляет — UNiagaraSummaryViewViewModel* ViewModel = Cast<UNiagaraSummaryViewViewModel>(GetHierarchyViewModel());
1259   Записывает в IsFromBaseEmitterCache значение GetIsFromBaseEmitter(ViewModel->GetEmitterViewModel()->GetEmitter(), GetData()->GetPersistentIdentity())
1262 Возвращает IsFromBaseEmitterCache.GetValue()
```

<a id="sym-389211"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::RefreshChildrenDataInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1265 · function

```
void FNiagaraHierarchySimStagePropertiesViewModel::RefreshChildrenDataInternal()
```

AST · строки 1265–1301

```
1267 Объявляет — TArray<UHierarchyElement*> NewPropertiesChildren;
1269 Цикл — for (TFieldIterator<FProperty> PropertyIterator(GetSimStage()->GetClass(), EFieldIteratorFlags::IncludeSuper); PropertyIterator; ++PropertyIterator)
1271   Если (PropertyIterator->HasAnyPropertyFlags(CPF_Edit))
1273     Объявляет — FString PropertyName = (*PropertyIterator)->GetName();
1275     Объявляет — FHierarchyElementIdentity PropertyIdentity;
1276     Вызывает PropertyIdentity.Guids.Add(GetSimStage()->GetMergeId())
1277     Вызывает PropertyIdentity.Names.Add(FName(PropertyName))
1279     Объявляет — auto* FoundPropertyItem = GetDataMutable()->GetChildrenMutable().FindByPredicate([PropertyIdentity](UHierarchyElement* Candidate) { return Candidate->GetPersistentIdentity() == PropertyIdentity; });
1284     Объявляет — UNiagaraHierarchyObjectProperty* SimStageProperty = nullptr;
1285     Если (FoundPropertyItem == nullptr)
1287       Записывает в SimStageProperty значение GetDataMutable()->AddChild<UNiagaraHierarchyObjectProperty>()
1288       Вызывает SimStageProperty->Initialize(GetSimStage()->GetMergeId(), PropertyName)
1290     Иначе
1292       Записывает в SimStageProperty значение CastChecked<UNiagaraHierarchyObjectProperty>(*FoundPropertyItem)
1295     Вызывает NewPropertiesChildren.Add(SimStageProperty)
1299 Вызывает GetDataMutable()->GetChildrenMutable().Empty()
1300 Вызывает GetDataMutable()->GetChildrenMutable().Append(NewPropertiesChildren)
```

<a id="sym-389212"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::RefreshChildrenDataInternal::__anondde9e5b40c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1280 · function

```
FNiagaraHierarchySimStagePropertiesViewModel::RefreshChildrenDataInternal::__anondde9e5b40c02(UHierarchyElement* Candidate)
```

Лямбда AST · строки 1280–1282

```
1279 Захват лямбды — [PropertyIdentity]
1281 Возвращает Candidate->GetPersistentIdentity() == PropertyIdentity
```

<a id="sym-389213"></a>

## FNiagaraHierarchySimStagePropertiesViewModel::IsEditableByUser

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1303 · function

```
FHierarchyElementViewModel::FResultWithUserFeedback FNiagaraHierarchySimStagePropertiesViewModel::IsEditableByUser()
```

AST · строки 1303–1308

```
1305 Объявляет — FResultWithUserFeedback CanEditResults(IsFromBaseEmitter() == false);
1306 Записывает в CanEditResults.UserFeedback значение CanEditResults.bResult == false ? LOCTEXT("RendererPropertiesIsFromBaseEmitter", "This renderer's properties were added in the parent emitter and can not be edited.") : FText::GetEmpty()
1307 Возвращает CanEditResults
```

<a id="sym-389214"></a>

## FNiagaraHierarchyInputParameterHierarchyDragDropOp::CreateCustomDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1310 · function

```
TSharedRef<SWidget> FNiagaraHierarchyInputParameterHierarchyDragDropOp::CreateCustomDecorator() const
```

AST · строки 1310–1343

```
1312 Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = GetDragContext().GetTopLevelEntries();
1314 Если (TopLevelEntries.Num() == 1 && TopLevelEntries[0].Element.IsValid())
1316   Объявляет — TSharedPtr<FNiagaraModuleInputViewModel> InputViewModel = StaticCastSharedPtr<FNiagaraModuleInputViewModel>(TopLevelEntries[0].Element.Pin());
1317   Если (TOptional<FInputData> InputData = InputViewModel->GetInputData())
1319     Возвращает FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable(InputData->Type, InputData->InputName), false, false)
1321   Возвращает SNullWidget::NullWidget
1324 Объявляет — TSharedRef<SVerticalBox> MultiDecorator = SNew(SVerticalBox);
1325 Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
1327   Если (Entry.Element.IsValid())
1329     Объявляет — TSharedPtr<FNiagaraModuleInputViewModel> InputViewModel = StaticCastSharedPtr<FNiagaraModuleInputViewModel>(Entry.Element.Pin());
1330     Если (TOptional<FInputData> InputData = InputViewModel->GetInputData())
1332       Операция — MultiDecorator->AddSlot() .AutoHeight() .Padding(1.f) [ FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable(InputData->Type, InputData->InputName), false, false) ]
1342 Возвращает MultiDecorator
```

<a id="sym-389215"></a>

## FNiagaraHierarchyPropertyViewModel::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1345 · function

```
FString FNiagaraHierarchyPropertyViewModel::ToString() const
```

AST · строки 1345–1348

```
1347 Возвращает GetData()->GetPersistentIdentity().Names[0].ToString()
```

<a id="sym-389216"></a>

## UNiagaraSummaryViewViewModel::GetHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1350 · function

```
UHierarchyRoot * UNiagaraSummaryViewViewModel::GetHierarchyRoot() const
```

AST · строки 1350–1356

```
1352 Объявляет — UHierarchyRoot* RootItem = GetEmitterViewModel()->GetEditorData().GetSummaryRoot();
1354 Вызывает ensure(RootItem != nullptr)
1355 Возвращает RootItem
```

<a id="sym-389217"></a>

## UNiagaraSummaryViewViewModel::CreateCustomViewModelForElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1358 · function

```
TSharedPtr<FHierarchyElementViewModel> UNiagaraSummaryViewViewModel::CreateCustomViewModelForElement(UHierarchyElement * ItemBase,TSharedPtr<FHierarchyElementViewModel> Parent)
```

AST · строки 1358–1406

```
1360 Если (UNiagaraHierarchyModuleInput* SummaryViewItem = Cast<UNiagaraHierarchyModuleInput>(ItemBase))
1362   Возвращает MakeShared<FNiagaraModuleInputViewModel>(SummaryViewItem, Parent.ToSharedRef(), this)
1364 Иначе
1364   Если (UNiagaraHierarchyModule* Module = Cast<UNiagaraHierarchyModule>(ItemBase))
1366     Возвращает MakeShared<FNiagaraFunctionViewModel>(Module, Parent.ToSharedRef(), this)
1368   Иначе
1368     Если (UNiagaraHierarchyRenderer* Renderer = Cast<UNiagaraHierarchyRenderer>(ItemBase))
1370       Возвращает MakeShared<FNiagaraHierarchyRendererViewModel>(Renderer, Parent.ToSharedRef(), this)
1372     Иначе
1372       Если (UNiagaraHierarchyEmitterProperties* EmitterProperties = Cast<UNiagaraHierarchyEmitterProperties>(ItemBase))
1374         Возвращает MakeShared<FNiagaraHierarchyEmitterPropertiesViewModel>(EmitterProperties, Parent.ToSharedRef(), this)
1376       Иначе
1376         Если (UNiagaraHierarchyEventHandler* EventHandler = Cast<UNiagaraHierarchyEventHandler>(ItemBase))
1378           Возвращает MakeShared<FNiagaraHierarchyEventHandlerViewModel>(EventHandler, Parent.ToSharedRef(), this)
1380         Иначе
1380           Если (UNiagaraHierarchyEventHandlerProperties* EventHandlerProperties = Cast<UNiagaraHierarchyEventHandlerProperties>(ItemBase))
1382             Возвращает MakeShared<FNiagaraHierarchyEventHandlerPropertiesViewModel>(EventHandlerProperties, Parent.ToSharedRef(), this)
1384           Иначе
1384             Если (UNiagaraHierarchySimStage* SimStage = Cast<UNiagaraHierarchySimStage>(ItemBase))
1386               Возвращает MakeShared<FNiagaraHierarchySimStageViewModel>(SimStage, Parent.ToSharedRef(), this)
1388             Иначе
1388               Если (UNiagaraHierarchySimStageProperties* SimStageProperties = Cast<UNiagaraHierarchySimStageProperties>(ItemBase))
1390                 Возвращает MakeShared<FNiagaraHierarchySimStagePropertiesViewModel>(SimStageProperties, Parent.ToSharedRef(), this)
1392               Иначе
1392                 Если (UNiagaraHierarchyObjectProperty* ObjectProperty = Cast<UNiagaraHierarchyObjectProperty>(ItemBase))
1394                   Возвращает MakeShared<FNiagaraHierarchyPropertyViewModel>(ObjectProperty, Parent.ToSharedRef(), this)
1396                 Иначе
1396                   Если (UNiagaraHierarchyAssignmentInput* AssignmentInput = Cast<UNiagaraHierarchyAssignmentInput>(ItemBase))
1398                     Возвращает MakeShared<FNiagaraAssignmentInputViewModel>(AssignmentInput, Parent.ToSharedRef(), this)
1400                   Иначе
1400                     Если (UHierarchyCategory* Category = Cast<UHierarchyCategory>(ItemBase))
1402                       Возвращает MakeShared<FNiagaraHierarchySummaryCategoryViewModel>(Category, Parent.ToSharedRef(), this)
1405 Возвращает nullptr
```

<a id="sym-389218"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1408 · function

```
void UNiagaraSummaryViewViewModel::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel> SourceRootViewModel)
```

AST · строки 1408–1642

```
1410 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = EmitterViewModelWeak.Pin();
1412 Объявляет — TArray<UHierarchyElement*> NewItems;
1413 Объявляет — TArray<UHierarchySection*> Sections;
1415 Вызывает FunctionCallCache.Empty()
1417 Объявляет — const FName EmitterSpawnSectionName = "Emitter Spawn";
1418 Объявляет — const FName EmitterUpdateSectionName = "Emitter Update";
1419 Объявляет — const FName ParticleSpawnSectionName = "Particle Spawn";
1420 Объявляет — const FName ParticleUpdateSectionName = "Particle Update";
1421 Объявляет — const FName EventsSectionName = "Events";
1422 Объявляет — const FName SimStagesSectionName = "Sim Stages";
1423 Объявляет — const FName RenderersSectionName = "Renderers";
1425 Объявляет — TMap<ENiagaraScriptUsage, FName> ScriptUsageSectionNameMap;
1426 Вызывает ScriptUsageSectionNameMap.Add(ENiagaraScriptUsage::EmitterSpawnScript, EmitterSpawnSectionName)
1427 Вызывает ScriptUsageSectionNameMap.Add(ENiagaraScriptUsage::EmitterUpdateScript, EmitterUpdateSectionName)
1428 Вызывает ScriptUsageSectionNameMap.Add(ENiagaraScriptUsage::ParticleSpawnScript, ParticleSpawnSectionName)
1429 Вызывает ScriptUsageSectionNameMap.Add(ENiagaraScriptUsage::ParticleUpdateScript, ParticleUpdateSectionName)
1431 Объявляет — TMap<FName, FName> ScriptUsageSectionIconMap;
1432 Вызывает ScriptUsageSectionIconMap.Add(ScriptUsageSectionNameMap[ENiagaraScriptUsage::EmitterSpawnScript], "NiagaraEditor.Emitter.SpawnIcon")
1433 Вызывает ScriptUsageSectionIconMap.Add(ScriptUsageSectionNameMap[ENiagaraScriptUsage::EmitterUpdateScript], "NiagaraEditor.Emitter.UpdateIcon")
1434 Вызывает ScriptUsageSectionIconMap.Add(ScriptUsageSectionNameMap[ENiagaraScriptUsage::ParticleSpawnScript], "NiagaraEditor.Particle.SpawnIcon")
1435 Вызывает ScriptUsageSectionIconMap.Add(ScriptUsageSectionNameMap[ENiagaraScriptUsage::ParticleUpdateScript], "NiagaraEditor.Particle.UpdateIcon")
1436 Вызывает ScriptUsageSectionIconMap.Add(EventsSectionName, "NiagaraEditor.EventIcon")
1437 Вызывает ScriptUsageSectionIconMap.Add(SimStagesSectionName, "NiagaraEditor.SimulationStageIcon")
1438 Вызывает ScriptUsageSectionIconMap.Add(RenderersSectionName, "NiagaraEditor.RenderIcon")
1440 Объявляет — auto CreateAndInitializeSectionData = [this, SourceRoot, &Sections](FName SectionName) -> UHierarchySection* { UHierarchySection* Section = nullptr; auto* FoundHierarchySection = SourceRoot->GetSectionDataMutable().FindByPredicate([SectionName](UHierarchySection* Candidate) { return Candidate->GetSectionName().IsEqual(SectionName); }); if(FoundHierarchySection == nullptr) { Section = NewObject<UHierarchySection>(SourceRoot, GetSectionDataClass()); Section->SetSectionName(SectionName); SourceRoot->GetSectionDataMutable().Add(Section); } else { Section = *FoundHierarchySection; } ensure(Section); Sections.Add(Section); return Section; };
1465 Перебор — for(auto& SectionNamePair : ScriptUsageSectionNameMap)
1467   Вызывает CreateAndInitializeSectionData(SectionNamePair.Value)
1470 Вызывает CreateAndInitializeSectionData(EventsSectionName)
1471 Вызывает CreateAndInitializeSectionData(SimStagesSectionName)
1472 Вызывает CreateAndInitializeSectionData(RenderersSectionName)
1475 Вызывает SourceRootViewModel->SyncViewModelsToData()
1477 Объявляет — TMap<FName, TSharedPtr<FHierarchySectionViewModel>> SectionViewModelMap;
1478 Объявляет — TMap<FName, int32> SectionElementCountMap;
1479 Перебор — for(TSharedPtr<FHierarchySectionViewModel> SectionViewModel : SourceRootViewModel->GetSectionViewModels())
1481   Вызывает SectionViewModelMap.Add(SectionViewModel->GetSectionName(), SectionViewModel)
1485 Перебор — for(const auto& SectionViewModelMapEntry : SectionViewModelMap)
1487   Вызывает SectionViewModelMapEntry.Value->SetSectionImage(FNiagaraEditorStyle::Get().GetBrush(ScriptUsageSectionIconMap[SectionViewModelMapEntry.Key]))
1491 Объявляет — TArray<UNiagaraHierarchyRenderer*> HierarchyRenderers;
1492 Объявляет — TArray<UNiagaraHierarchySimStage*> HierarchySimStages;
1493 Объявляет — TArray<UNiagaraHierarchyEventHandler*> HierarchyEventHandlers;
1495 Объявляет — TArray<UNiagaraNodeFunctionCall*> SimStageModules = FNiagaraStackGraphUtilities::GetAllSimStagesModuleNodes(EmitterViewModel.ToSharedRef());
1496 Объявляет — TArray<UNiagaraNodeFunctionCall*> EventHandlerModules = FNiagaraStackGraphUtilities::GetAllEventHandlerModuleNodes(EmitterViewModel.ToSharedRef());
1498 Объявляет — FHierarchyElementIdentity EmitterPropertiesIdentity;
1499 Вызывает EmitterPropertiesIdentity.Guids.Add(EmitterViewModel->GetEmitter().Version)
1500 Вызывает EmitterPropertiesIdentity.Names.Add("Category")
1501 Вызывает EmitterPropertiesIdentity.Names.Add("Properties")
1503 Объявляет — UNiagaraHierarchyEmitterProperties* EmitterProperties = SourceRoot->AddChild<UNiagaraHierarchyEmitterProperties>();
1504 Вызывает EmitterProperties->Initialize(EmitterViewModel->GetEmitter())
1506 Вызывает NewItems.Add(EmitterProperties)
1509 Перебор — for(UNiagaraNodeFunctionCall* ModuleNode : FNiagaraStackGraphUtilities::GetAllModuleNodes(EmitterViewModel.ToSharedRef()))
1512   Если (SimStageModules.Contains(ModuleNode) || EventHandlerModules.Contains(ModuleNode))
1514     Переходит к следующей итерации — continue;
1517   Объявляет — ENiagaraScriptUsage ScriptUsage = FNiagaraStackGraphUtilities::GetOutputNodeUsage(*ModuleNode);
1519   Объявляет — UNiagaraHierarchyModule* HierarchyModule = SourceRoot->AddChild<UNiagaraHierarchyModule>();
1520   Вызывает HierarchyModule->Initialize(*ModuleNode)
1521   Вызывает NewItems.Add(HierarchyModule)
1523   Если (TSharedPtr<FHierarchySectionViewModel> SectionViewModel = SectionViewModelMap[ScriptUsageSectionNameMap[ScriptUsage]])
1525     Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = HierarchyModule->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
1526     Записывает в SectionAssociation->Section значение Cast<UHierarchySection>(SectionViewModel->GetData())
1527     Операция — SectionElementCountMap.FindOrAdd(SectionViewModel->GetSectionName())++
1531 Перебор — for(const FNiagaraEventScriptProperties& ScriptPropertiesItem : EmitterViewModel->GetEmitter().GetEmitterData()->GetEventHandlers())
1533   Объявляет — UNiagaraHierarchyEventHandler* HierarchyEventHandler = nullptr;
1534   Объявляет — FHierarchyElementIdentity EventHandlerIdentity;
1535   Вызывает EventHandlerIdentity.Guids.Add(ScriptPropertiesItem.Script->GetUsageId())
1536   Вызывает EventHandlerIdentity.Guids.Add(ScriptPropertiesItem.SourceEmitterID)
1538   Объявляет — auto* FoundItem = SourceRoot->GetChildrenMutable().FindByPredicate([EventHandlerIdentity](UHierarchyElement* ItemBase) { return ItemBase->GetPersistentIdentity() == EventHandlerIdentity; });
1543   Если (FoundItem == nullptr)
1545     Записывает в HierarchyEventHandler значение SourceRoot->AddChild<UNiagaraHierarchyEventHandler>()
1546     Вызывает HierarchyEventHandler->Initialize(ScriptPropertiesItem)
1548   Иначе
1550     Записывает в HierarchyEventHandler значение CastChecked<UNiagaraHierarchyEventHandler>(*FoundItem)
1553   Вызывает NewItems.Add(HierarchyEventHandler)
1554   Вызывает HierarchyEventHandlers.Add(HierarchyEventHandler)
1556   Если (TSharedPtr<FHierarchySectionViewModel> SectionViewModel = SectionViewModelMap[EventsSectionName])
1558     Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = HierarchyEventHandler->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
1559     Записывает в SectionAssociation->Section значение Cast<UHierarchySection>(SectionViewModel->GetData())
1560     Операция — SectionElementCountMap.FindOrAdd(SectionViewModel->GetSectionName())++
1565 Перебор — for(UNiagaraSimulationStageBase* SimStage : EmitterViewModel->GetEmitter().GetEmitterData()->GetSimulationStages())
1567   Объявляет — UNiagaraHierarchySimStage* HierarchySimStage = nullptr;
1568   Объявляет — FHierarchyElementIdentity SimStageID;
1569   Вызывает SimStageID.Guids.Add(SimStage->GetMergeId())
1571   Объявляет — auto* FoundItem = SourceRoot->GetChildrenMutable().FindByPredicate([SimStageID](UHierarchyElement* ItemBase) { return ItemBase->GetPersistentIdentity() == SimStageID; });
1576   Если (FoundItem == nullptr)
1578     Записывает в HierarchySimStage значение SourceRoot->AddChild<UNiagaraHierarchySimStage>()
1579     Вызывает HierarchySimStage->Initialize(*SimStage)
1581   Иначе
1583     Записывает в HierarchySimStage значение CastChecked<UNiagaraHierarchySimStage>(*FoundItem)
1586   Вызывает NewItems.Add(HierarchySimStage)
1587   Вызывает HierarchySimStages.Add(HierarchySimStage)
1589   Если (TSharedPtr<FHierarchySectionViewModel> SectionViewModel = SectionViewModelMap[SimStagesSectionName])
1591     Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = HierarchySimStage->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
1592     Записывает в SectionAssociation->Section значение Cast<UHierarchySection>(SectionViewModel->GetData())
1593     Операция — SectionElementCountMap.FindOrAdd(SectionViewModel->GetSectionName())++
1598 Перебор — for(UNiagaraRendererProperties* RendererProperties : EmitterViewModel->GetEmitter().GetEmitterData()->GetRenderers())
1600   Объявляет — UNiagaraHierarchyRenderer* HierarchyRenderer = nullptr;
1601   Объявляет — FHierarchyElementIdentity RendererIdentity;
1602   Вызывает RendererIdentity.Guids.Add(RendererProperties->GetMergeId())
1604   Объявляет — auto* FoundItem = SourceRoot->GetChildrenMutable().FindByPredicate([RendererIdentity](UHierarchyElement* ItemBase) { return ItemBase->GetPersistentIdentity() == RendererIdentity; });
1609   Если (FoundItem == nullptr)
1611     Записывает в HierarchyRenderer значение SourceRoot->AddChild<UNiagaraHierarchyRenderer>()
1612     Вызывает HierarchyRenderer->Initialize(*RendererProperties)
1614   Иначе
1616     Записывает в HierarchyRenderer значение CastChecked<UNiagaraHierarchyRenderer>(*FoundItem)
1619   Вызывает NewItems.Add(HierarchyRenderer)
1620   Вызывает HierarchyRenderers.Add(HierarchyRenderer)
1622   Если (TSharedPtr<FHierarchySectionViewModel> SectionViewModel = SectionViewModelMap[RenderersSectionName])
1624     Объявляет — FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = HierarchyRenderer->FindOrAddMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
1625     Записывает в SectionAssociation->Section значение Cast<UHierarchySection>(SectionViewModel->GetData())
1626     Операция — SectionElementCountMap.FindOrAdd(SectionViewModel->GetSectionName())++
1631 Объявляет — TArray<TSharedPtr<FHierarchySectionViewModel>> TmpSectionViewModels = SourceRootViewModel->GetSectionViewModels();
1632 Цикл — for(auto It = TmpSectionViewModels.CreateIterator(); It; ++It)
1634   Объявляет — FName SectionName = (*It)->GetSectionName();
1635   Если (SectionElementCountMap.Contains(SectionName) == false || SectionElementCountMap[SectionName] == 0)
1637     Вызывает (*It)->Delete()
1641 Вызывает SourceRootViewModel->SyncViewModelsToData()
```

<a id="sym-389219"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b40d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1441 · function

```
UHierarchySection * UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b40d02(FName SectionName)
```

Лямбда AST · строки 1441–1463

```
1440 Захват лямбды — [this, SourceRoot, &Sections]
1442 Объявляет — UHierarchySection* Section = nullptr;
1444 Объявляет — auto* FoundHierarchySection = SourceRoot->GetSectionDataMutable().FindByPredicate([SectionName](UHierarchySection* Candidate) { return Candidate->GetSectionName().IsEqual(SectionName); });
1449 Если (FoundHierarchySection == nullptr)
1451   Записывает в Section значение NewObject<UHierarchySection>(SourceRoot, GetSectionDataClass())
1452   Вызывает Section->SetSectionName(SectionName)
1453   Вызывает SourceRoot->GetSectionDataMutable().Add(Section)
1455 Иначе
1457   Записывает в Section значение *FoundHierarchySection
1460 Вызывает ensure(Section)
1461 Вызывает Sections.Add(Section)
1462 Возвращает Section
```

<a id="sym-389220"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b40d02::__anondde9e5b40e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1445 · function

```
UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b40d02::__anondde9e5b40e02(UHierarchySection* Candidate)
```

Лямбда AST · строки 1445–1447

```
1444 Захват лямбды — [SectionName]
1446 Возвращает Candidate->GetSectionName().IsEqual(SectionName)
```

<a id="sym-389221"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b40f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1539 · function

```
UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b40f02(UHierarchyElement* ItemBase)
```

Лямбда AST · строки 1539–1541

```
1538 Захват лямбды — [EventHandlerIdentity]
1540 Возвращает ItemBase->GetPersistentIdentity() == EventHandlerIdentity
```

<a id="sym-389222"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b41002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1572 · function

```
UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b41002(UHierarchyElement* ItemBase)
```

Лямбда AST · строки 1572–1574

```
1571 Захват лямбды — [SimStageID]
1573 Возвращает ItemBase->GetPersistentIdentity() == SimStageID
```

<a id="sym-389223"></a>

## UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b41102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1605 · function

```
UNiagaraSummaryViewViewModel::PrepareSourceItems::__anondde9e5b41102(UHierarchyElement* ItemBase)
```

Лямбда AST · строки 1605–1607

```
1604 Захват лямбды — [RendererIdentity]
1606 Возвращает ItemBase->GetPersistentIdentity() == RendererIdentity
```

<a id="sym-389224"></a>

## UNiagaraSummaryViewViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1644 · function

```
void UNiagaraSummaryViewViewModel::SetupCommands()
```

AST · строки 1644–1647

```
1645 Пустое тело функции.
```

<a id="sym-389225"></a>

## UNiagaraSummaryViewViewModel::CreateDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1649 · function

```
TSharedRef<FHierarchyDragDropOp> UNiagaraSummaryViewViewModel::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

AST · строки 1649–1672

```
1652 Объявляет — bool bAllModuleInputs = !DragContext.IsEmpty();
1653 Перебор — for(const FDraggedElementEntry& Entry : DragContext.GetTopLevelEntries())
1655   Если (!Entry.Element.IsValid() || !Entry.Element.Pin()->GetData()->IsA<UNiagaraHierarchyModuleInput>())
1657     Записывает в bAllModuleInputs значение false
1658     Выходит из ближайшего цикла или switch — break;
1662 Если (bAllModuleInputs)
1664   Объявляет — TSharedRef<FNiagaraHierarchyInputParameterHierarchyDragDropOp> DragDropOp = MakeShared<FNiagaraHierarchyInputParameterHierarchyDragDropOp>(DragContext);
1665   Вызывает DragDropOp->Construct()
1666   Возвращает DragDropOp
1669 Объявляет — TSharedRef<FHierarchyDragDropOp> DragDropOp = MakeShared<FHierarchyDragDropOp>(DragContext);
1670 Вызывает DragDropOp->Construct()
1671 Возвращает DragDropOp
```

<a id="sym-389226"></a>

## UNiagaraSummaryViewViewModel::GetInstanceCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1674 · function

```
TArray<TTuple<UClass *,FOnGetDetailCustomizationInstance>> UNiagaraSummaryViewViewModel::GetInstanceCustomizations()
```

AST · строки 1674–1677

```
1676 Возвращает {}
```

<a id="sym-389227"></a>

## UNiagaraSummaryViewViewModel::GetObjectsForProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1679 · function

```
TMap<FGuid,UObject * > UNiagaraSummaryViewViewModel::GetObjectsForProperties()
```

AST · строки 1679–1693

```
1681 Объявляет — TMap<FGuid, UObject*> GuidToObjectMap;
1682 Перебор — for(UNiagaraRendererProperties* RendererProperties : GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetRenderers())
1684   Вызывает GuidToObjectMap.Add(RendererProperties->GetMergeId(), RendererProperties)
1687 Перебор — for(UNiagaraSimulationStageBase* SimulationStage : GetEmitterViewModel()->GetEmitter().GetEmitterData()->GetSimulationStages())
1689   Вызывает GuidToObjectMap.Add(SimulationStage->GetMergeId(), SimulationStage)
1692 Возвращает GuidToObjectMap
```

<a id="sym-389228"></a>

## UNiagaraSummaryViewViewModel::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1695 · function

```
void UNiagaraSummaryViewViewModel::OnScriptGraphChanged(const FEdGraphEditAction & Action,const UNiagaraScript & Script)
```

AST · строки 1695–1711

```
1699 Если ((Action.Action & EEdGraphActionType::GRAPHACTION_RemoveNode) != 0)
1701   Перебор — for(const UEdGraphNode* RemovedNode : Action.Nodes)
1703     Если (FunctionCallCache.Contains(RemovedNode->NodeGuid))
1705       Вызывает FunctionCallCache.Remove(RemovedNode->NodeGuid)
1710 Вызывает RequestFullRefreshNextFrame()
```

<a id="sym-389229"></a>

## UNiagaraSummaryViewViewModel::OnRenderersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1713 · function

```
void UNiagaraSummaryViewViewModel::OnRenderersChanged()
```

Передаёт управление RequestFullRefreshNextFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1713–1716

```
1715 Вызывает RequestFullRefreshNextFrame()
```

<a id="sym-389230"></a>

## UNiagaraSummaryViewViewModel::OnSimStagesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1718 · function

```
void UNiagaraSummaryViewViewModel::OnSimStagesChanged()
```

Передаёт управление RequestFullRefreshNextFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1718–1721

```
1720 Вызывает RequestFullRefreshNextFrame()
```

<a id="sym-389231"></a>

## UNiagaraSummaryViewViewModel::OnEventHandlersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1723 · function

```
void UNiagaraSummaryViewViewModel::OnEventHandlersChanged()
```

Передаёт управление RequestFullRefreshNextFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1723–1726

```
1725 Вызывает RequestFullRefreshNextFrame()
```

<a id="sym-389232"></a>

## UNiagaraSummaryViewViewModel::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1728 · function

```
UNiagaraNodeFunctionCall * UNiagaraSummaryViewViewModel::GetFunctionCallNode(const FGuid & NodeIdentity)
```

AST · строки 1728–1749

```
1730 Если (FunctionCallCache.Contains(NodeIdentity))
1732   Если (FunctionCallCache[NodeIdentity].IsValid())
1734     Возвращает FunctionCallCache[NodeIdentity].Get()
1736   Иначе
1738     Вызывает FunctionCallCache.Remove(NodeIdentity)
1742 Если (UNiagaraNodeFunctionCall* FoundFunctionCall = FNiagaraStackGraphUtilities::FindFunctionCallNode(NodeIdentity, GetEmitterViewModel()))
1744   Вызывает FunctionCallCache.Add(NodeIdentity, FoundFunctionCall)
1745   Возвращает FoundFunctionCall
1748 Возвращает nullptr
```

<a id="sym-389233"></a>

## UNiagaraSummaryViewViewModel::ClearFunctionCallNodeCache

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1751 · function

```
void UNiagaraSummaryViewViewModel::ClearFunctionCallNodeCache(const FGuid & NodeIdentity)
```

AST · строки 1751–1757

```
1753 Если (FunctionCallCache.Contains(NodeIdentity))
1755   Вызывает FunctionCallCache.Remove(NodeIdentity)
```

<a id="sym-389234"></a>

## UNiagaraSummaryViewViewModel::GetInputData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1759 · function

```
TOptional<FInputData> UNiagaraSummaryViewViewModel::GetInputData(const UNiagaraHierarchyModuleInput & Input)
```

AST · строки 1759–1780

```
1761 Если (UNiagaraNodeFunctionCall* FunctionCall = GetFunctionCallNode(Input.GetPersistentIdentity().Guids[0]))
1763   Если (UNiagaraGraph* CalledGraph = FunctionCall->GetCalledGraph())
1765     Если (UNiagaraScriptVariable* MatchingScriptVariable = CalledGraph->GetScriptVariable(Input.GetPersistentIdentity().Guids[1]))
1767       Объявляет — FInputData InputData;
1768       Записывает в InputData.InputName значение MatchingScriptVariable->Variable.GetName()
1769       Записывает в InputData.Type значение MatchingScriptVariable->Variable.GetType()
1770       Записывает в InputData.MetaData значение MatchingScriptVariable->Metadata
1771       Записывает в InputData.bIsStatic значение FNiagaraParameterHandle(InputData.InputName).IsModuleHandle() ? false : true
1772       Записывает в InputData.FunctionCallNode значение FunctionCall
1773       Записывает в InputData.ChildrenInputGuids значение CalledGraph->GetChildScriptVariableGuidsForInput(MatchingScriptVariable->Metadata.GetVariableGuid())
1774       Возвращает InputData
1779 Возвращает TOptional<FInputData>()
```

<a id="sym-389235"></a>

## SNiagaraHierarchyModule::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1782 · function

```
void SNiagaraHierarchyModule::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraFunctionViewModel> InModuleViewModel)
```

AST · строки 1782–1805

```
1784 Записывает в ModuleViewModel значение InModuleViewModel
1786 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Module.DynamicInput")) .ToolTipText(LOCTEXT("DynamicInputIconTooltip", "Dynamic Inputs can not be dragged directly into the hierarchy. Please use the entire module input or individual inputs beneath.")) .Visibility(InModuleViewModel->IsDynamicInput() ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Text(this, &SNiagaraHierarchyModule::GetModuleDisplayName) .IsReadOnly(true) ] ]
```

<a id="sym-389236"></a>

## SNiagaraHierarchyModule::GetModuleDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraSummaryViewViewModel.cpp, строка 1807 · function

```
FText SNiagaraHierarchyModule::GetModuleDisplayName() const
```

AST · строки 1807–1818

```
1809 Если (ModuleViewModel.IsValid())
1811   Если (ModuleViewModel.Pin()->GetFunctionCallNode().IsValid())
1813     Возвращает ModuleViewModel.Pin()->GetFunctionCallNode()->GetNodeTitle(ENodeTitleType::ListView)
1817 Возвращает FText::GetEmpty()
```

<a id="sym-389237"></a>

## UNiagaraHierarchyUserParameter::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 18 · function

```
void UNiagaraHierarchyUserParameter::Initialize(UNiagaraScriptVariable & InUserParameterScriptVariable)
```

AST · строки 18–22

```
20 Записывает в UserParameterScriptVariable значение &InUserParameterScriptVariable
21 Вызывает SetIdentity(FHierarchyElementIdentity({InUserParameterScriptVariable.Metadata.GetVariableGuid()}, {}))
```

<a id="sym-389238"></a>

## FNiagaraHierarchyUserParameterViewModel::GetObjectForEditing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 24 · function

```
UObject * FNiagaraHierarchyUserParameterViewModel::GetObjectForEditing()
```

AST · строки 24–32

```
26 Объявляет — UNiagaraHierarchyUserParameter* HierarchyUserParameter = Cast<UNiagaraHierarchyUserParameter>(GetDataMutable<UNiagaraHierarchyUserParameter>());
27 Объявляет — FNiagaraVariable ContainedVariable = HierarchyUserParameter->GetUserParameter();
28 Объявляет — UNiagaraUserParametersHierarchyViewModel* UserParametersHierarchyViewModel = Cast<UNiagaraUserParametersHierarchyViewModel>(GetHierarchyViewModel());
29 Вызывает UserParametersHierarchyViewModel->GetSystemViewModel()->GetSystem().GetExposedParameters().RedirectUserVariable(ContainedVariable)
30 Объявляет — TObjectPtr<UNiagaraScriptVariable> ScriptVariable = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(ContainedVariable, UserParametersHierarchyViewModel->GetSystemViewModel());
31 Возвращает ScriptVariable.Get()
```

<a id="sym-389239"></a>

## FNiagaraHierarchyUserParameterViewModel::DoesExternalDataStillExist

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 34 · function

```
bool FNiagaraHierarchyUserParameterViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 34–39

```
36 Объявляет — const UNiagaraHierarchyUserParameterRefreshContext* UserParameterRefreshContext = CastChecked<UNiagaraHierarchyUserParameterRefreshContext>(Context);
37 Объявляет — const UNiagaraSystem* System = UserParameterRefreshContext->GetSystem();
38 Возвращает FNiagaraEditorUtilities::UserParameters::FindScriptVariableForUserParameter(GetData()->GetPersistentIdentity().Guids[0], *System) != nullptr
```

<a id="sym-389240"></a>

## UNiagaraUserParametersHierarchyViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 41 · function

```
TSharedRef<FNiagaraSystemViewModel> UNiagaraUserParametersHierarchyViewModel::GetSystemViewModel() const
```

AST · строки 41–46

```
43 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModelPinned = SystemViewModelWeak.Pin();
44 Вызывает checkf(SystemViewModelPinned.IsValid(), TEXT("System view model destroyed before user parameters hierarchy view model."))
45 Возвращает SystemViewModelPinned.ToSharedRef()
```

<a id="sym-389241"></a>

## UNiagaraUserParametersHierarchyViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 48 · function

```
void UNiagaraUserParametersHierarchyViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 48–60

```
50 Записывает в SystemViewModelWeak значение InSystemViewModel
51 Вызывает UDataHierarchyViewModelBase::Initialize()
53 Объявляет — UNiagaraHierarchyUserParameterRefreshContext* UserParameterRefreshContext = NewObject<UNiagaraHierarchyUserParameterRefreshContext>(this);
54 Вызывает UserParameterRefreshContext->SetSystem(&InSystemViewModel->GetSystem())
56 Вызывает SetRefreshContext(UserParameterRefreshContext)
58 Объявляет — UNiagaraSystemEditorData& SystemEditorData = InSystemViewModel->GetEditorData();
59 Вызывает SystemEditorData.OnUserParameterScriptVariablesSynced().AddUObject(this, &UNiagaraUserParametersHierarchyViewModel::ForceFullRefresh)
```

<a id="sym-389242"></a>

## UNiagaraUserParametersHierarchyViewModel::FinalizeInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 62 · function

```
void UNiagaraUserParametersHierarchyViewModel::FinalizeInternal()
```

AST · строки 62–71

```
64 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
65 Если (SystemViewModel.IsValid())
67   Вызывает GetSystemViewModel()->GetSystem().GetExposedParameters().RemoveAllOnChangedHandlers(this)
68   Объявляет — UNiagaraSystemEditorData* SystemEditorData = Cast<UNiagaraSystemEditorData>(GetSystemViewModel()->GetSystem().GetEditorData());
69   Вызывает SystemEditorData->OnUserParameterScriptVariablesSynced().RemoveAll(this)
```

<a id="sym-389243"></a>

## FNiagaraUserParameterHierarchyDragDropOp::CreateCustomDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 73 · function

```
TSharedRef<SWidget> FNiagaraUserParameterHierarchyDragDropOp::CreateCustomDecorator() const
```

AST · строки 73–103

```
75 Объявляет — TArray<FDraggedElementEntry> TopLevelEntries = GetDragContext().GetTopLevelEntries();
77 Если (TopLevelEntries.Num() == 1 && TopLevelEntries[0].Element.IsValid())
79   Если (const UNiagaraHierarchyUserParameter* UserParameter = Cast<UNiagaraHierarchyUserParameter>(TopLevelEntries[0].Element.Pin()->GetData()))
81     Возвращает FNiagaraParameterUtilities::GetParameterWidget(UserParameter->GetUserParameter(), true, false)
85 Объявляет — TSharedRef<SVerticalBox> MultiDecorator = SNew(SVerticalBox);
86 Перебор — for(const FDraggedElementEntry& Entry : TopLevelEntries)
88   Если (Entry.Element.IsValid())
90     Если (const UNiagaraHierarchyUserParameter* UserParameter = Cast<UNiagaraHierarchyUserParameter>(Entry.Element.Pin()->GetData()))
92       Операция — MultiDecorator->AddSlot() .AutoHeight() .Padding(1.f) [ FNiagaraParameterUtilities::GetParameterWidget(UserParameter->GetUserParameter(), true, false) ]
102 Возвращает MultiDecorator
```

<a id="sym-389244"></a>

## UNiagaraUserParametersHierarchyViewModel::GetHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 105 · function

```
UHierarchyRoot * UNiagaraUserParametersHierarchyViewModel::GetHierarchyRoot() const
```

AST · строки 105–111

```
107 Объявляет — UHierarchyRoot* RootItem = GetSystemViewModel()->GetEditorData().UserParameterHierarchy;
109 Вызывает ensure(RootItem != nullptr)
110 Возвращает RootItem
```

<a id="sym-389245"></a>

## UNiagaraUserParametersHierarchyViewModel::CreateCustomViewModelForElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 113 · function

```
TSharedPtr<FHierarchyElementViewModel> UNiagaraUserParametersHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * ItemBase,TSharedPtr<FHierarchyElementViewModel> Parent)
```

AST · строки 113–121

```
115 Если (UNiagaraHierarchyUserParameter* UserParameter = Cast<UNiagaraHierarchyUserParameter>(ItemBase))
117   Возвращает MakeShared<FNiagaraHierarchyUserParameterViewModel>(UserParameter, Parent.ToSharedRef(), this)
120 Возвращает nullptr
```

<a id="sym-389246"></a>

## UNiagaraUserParametersHierarchyViewModel::PrepareSourceItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 123 · function

```
void UNiagaraUserParametersHierarchyViewModel::PrepareSourceItems(UHierarchyRoot * SourceRoot,TSharedPtr<FHierarchyRootViewModel>)
```

AST · строки 123–140

```
125 Объявляет — TArray<FNiagaraVariable> UserParameters;
126 Вызывает GetSystemViewModel()->GetSystem().GetExposedParameters().GetUserParameters(UserParameters)
129 Перебор — for(FNiagaraVariable& UserParameter : UserParameters)
131   Объявляет — FNiagaraVariable RedirectedUserParameter = UserParameter;
132   Вызывает GetSystemViewModel()->GetSystem().GetExposedParameters().RedirectUserVariable(RedirectedUserParameter)
133   Объявляет — TObjectPtr<UNiagaraScriptVariable> ScriptVariable = FNiagaraEditorUtilities::UserParameters::GetScriptVariableForUserParameter(RedirectedUserParameter, GetSystemViewModel());
136   Объявляет — UNiagaraHierarchyUserParameter* UserParameterHierarchyObject = NewObject<UNiagaraHierarchyUserParameter>(SourceRoot);
137   Вызывает UserParameterHierarchyObject->Initialize(*ScriptVariable.Get())
138   Вызывает SourceRoot->GetChildrenMutable().Add(UserParameterHierarchyObject)
```

<a id="sym-389247"></a>

## UNiagaraUserParametersHierarchyViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 142 · function

```
void UNiagaraUserParametersHierarchyViewModel::SetupCommands()
```

AST · строки 142–145

```
143 Пустое тело функции.
```

<a id="sym-389248"></a>

## UNiagaraUserParametersHierarchyViewModel::CreateDragDropOp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 147 · function

```
TSharedRef<FHierarchyDragDropOp> UNiagaraUserParametersHierarchyViewModel::CreateDragDropOp(const FDataHierarchyDragDropContext & DragContext)
```

AST · строки 147–152

```
149 Объявляет — TSharedRef<FNiagaraUserParameterHierarchyDragDropOp> DragDropOp = MakeShared<FNiagaraUserParameterHierarchyDragDropOp>(DragContext);
150 Вызывает DragDropOp->Construct()
151 Возвращает DragDropOp
```

<a id="sym-389249"></a>

## UNiagaraUserParametersHierarchyViewModel::GetInstanceCustomizations

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/HierarchyEditor/NiagaraUserParametersHierarchyViewModel.cpp, строка 154 · function

```
TArray<TTuple<UClass *,FOnGetDetailCustomizationInstance>> UNiagaraUserParametersHierarchyViewModel::GetInstanceCustomizations()
```

AST · строки 154–157

```
156 Возвращает {{UNiagaraScriptVariable::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraScriptVariableHierarchyDetails::MakeInstance)}}
```

<a id="sym-389250"></a>

## FNiagaraBakerViewModel::FNiagaraBakerViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 29 · function

```
FNiagaraBakerViewModel::FNiagaraBakerViewModel()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-389251"></a>

## FNiagaraBakerViewModel::~FNiagaraBakerViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 33 · function

```
FNiagaraBakerViewModel::~FNiagaraBakerViewModel()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-389252"></a>

## FNiagaraBakerViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 37 · function

```
void FNiagaraBakerViewModel::Initialize(TWeakPtr<FNiagaraSystemViewModel> InWeakSystemViewModel)
```

AST · строки 37–43

```
39 Записывает в WeakSystemViewModel значение InWeakSystemViewModel
41 Объявляет — UNiagaraSystem* NiagaraSystem = WeakSystemViewModel.Pin()->GetPreviewComponent()->GetAsset();
42 Вызывает BakerRenderer.Reset(new FNiagaraBakerRenderer(NiagaraSystem))
```

<a id="sym-389253"></a>

## FNiagaraBakerViewModel::SetDisplayTimeFromNormalized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 45 · function

```
void FNiagaraBakerViewModel::SetDisplayTimeFromNormalized(float NormalizeTime)
```

AST · строки 45–60

```
47 Если ( Widget )
49   Если (const UNiagaraBakerSettings* GeneratedSettings = GetBakerGeneratedSettings())
51     Объявляет — const float RelativeTime = FMath::Clamp(NormalizeTime, 0.0f, 1.0f) * GeneratedSettings->DurationSeconds;
52     Вызывает Widget->SetPreviewRelativeTime(RelativeTime)
54   Иначе
54     Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
56       Объявляет — const float RelativeTime = FMath::Clamp(NormalizeTime, 0.0f, 1.0f) * BakerSettings->DurationSeconds;
57       Вызывает Widget->SetPreviewRelativeTime(RelativeTime)
```

<a id="sym-389254"></a>

## FNiagaraBakerViewModel::GetWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 62 · function

```
TSharedPtr<class SWidget> FNiagaraBakerViewModel::GetWidget()
```

AST · строки 62–71

```
64 Если (!Widget.IsValid())
66   Записывает в Widget значение SNew(SNiagaraBakerWidget) .WeakViewModel(this->AsShared())
70 Возвращает Widget
```

<a id="sym-389255"></a>

## FNiagaraBakerViewModel::TogglePlaybackLooping

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 73 · function

```
void FNiagaraBakerViewModel::TogglePlaybackLooping()
```

AST · строки 73–81

```
75 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
77   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleLooping", "Toggle Looping"));
78   Вызывает BakerSettings->Modify()
79   Записывает в BakerSettings->bPreviewLooping значение !BakerSettings->bPreviewLooping
```

<a id="sym-389256"></a>

## FNiagaraBakerViewModel::IsPlaybackLooping

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 83 · function

```
bool FNiagaraBakerViewModel::IsPlaybackLooping() const
```

AST · строки 83–87

```
85 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
86 Возвращает BakerSettings ? BakerSettings->bPreviewLooping : false
```

<a id="sym-389257"></a>

## FNiagaraBakerViewModel::ShowRenderComponentOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 89 · function

```
bool FNiagaraBakerViewModel::ShowRenderComponentOnly() const
```

AST · строки 89–93

```
91 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
92 Возвращает BakerSettings ? BakerSettings->bRenderComponentOnly : false
```

<a id="sym-389258"></a>

## FNiagaraBakerViewModel::ToggleRenderComponentOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 95 · function

```
void FNiagaraBakerViewModel::ToggleRenderComponentOnly()
```

AST · строки 95–103

```
97 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
99   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetRenderComponentOnly", "Set Render Component Only"));
100   Вызывает BakerSettings->Modify()
101   Записывает в BakerSettings->bRenderComponentOnly значение !BakerSettings->bRenderComponentOnly
```

<a id="sym-389259"></a>

## FNiagaraBakerViewModel::PreviewLoopedOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 105 · function

```
bool FNiagaraBakerViewModel::PreviewLoopedOutput() const
```

AST · строки 105–109

```
107 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
108 Возвращает BakerSettings ? BakerSettings->bPreviewLoopedOutput : false
```

<a id="sym-389260"></a>

## FNiagaraBakerViewModel::TogglePreviewLoopedOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 111 · function

```
void FNiagaraBakerViewModel::TogglePreviewLoopedOutput()
```

AST · строки 111–119

```
113 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
115   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetRenderComponentOnly", "Set Render Component Only"));
116   Вызывает BakerSettings->Modify()
117   Записывает в BakerSettings->bPreviewLoopedOutput значение !BakerSettings->bPreviewLoopedOutput
```

<a id="sym-389261"></a>

## FNiagaraBakerViewModel::SetCameraSettingsIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 121 · function

```
void FNiagaraBakerViewModel::SetCameraSettingsIndex(int CamerSettingsIndex)
```

AST · строки 121–129

```
123 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
125   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCameraSettingsIndex", "Set Camera Settings Index"));
126   Вызывает BakerSettings->Modify()
127   Записывает в BakerSettings->CurrentCameraIndex значение FMath::Clamp(CamerSettingsIndex, 0, BakerSettings->CameraSettings.Num() - 1)
```

<a id="sym-389262"></a>

## FNiagaraBakerViewModel::IsCameraSettingIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 131 · function

```
bool FNiagaraBakerViewModel::IsCameraSettingIndex(int CamerSettingsIndex) const
```

AST · строки 131–135

```
133 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
134 Возвращает BakerSettings ? BakerSettings->CurrentCameraIndex == CamerSettingsIndex : false
```

<a id="sym-389263"></a>

## FNiagaraBakerViewModel::AddCameraBookmark

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 137 · function

```
void FNiagaraBakerViewModel::AddCameraBookmark()
```

AST · строки 137–146

```
139 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
141   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraBookmark", "Add Camera Bookmark"));
142   Вызывает BakerSettings->Modify()
143   Объявляет — FNiagaraBakerCameraSettings CameraSettings = BakerSettings->GetCurrentCamera();
144   Вызывает BakerSettings->CameraSettings.Emplace(CameraSettings)
```

<a id="sym-389264"></a>

## FNiagaraBakerViewModel::RemoveCameraBookmark

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 148 · function

```
void FNiagaraBakerViewModel::RemoveCameraBookmark(int32 CameraIndex)
```

AST с фрагментами · строки 148–158

```
150 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
152   Если (CameraIndex >= int32(ENiagaraBakerViewMode::Num) && CameraIndex < BakerSettings->CameraSettings.Num())
153     Вызывает Transaction(LOCTEXT("RemoveCameraBookmark", "Remove Camera Bookmark"))
154   Вызывает BakerSettings->Modify()
155   Вызывает BakerSettings->CameraSettings.RemoveAt(CameraIndex)
156   Записывает в BakerSettings->CurrentCameraIndex значение FMath::Clamp(BakerSettings->CurrentCameraIndex, 0, BakerSettings->CameraSettings.Num() - 1)
```

<a id="sym-389265"></a>

## FNiagaraBakerViewModel::GetCurrentCameraModeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 160 · function

```
FText FNiagaraBakerViewModel::GetCurrentCameraModeText() const
```

AST · строки 160–164

```
162 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
163 Возвращает BakerSettings ? GetCameraSettingsText(BakerSettings->CurrentCameraIndex) : FText::GetEmpty()
```

<a id="sym-389266"></a>

## FNiagaraBakerViewModel::GetCurrentCameraModeIconName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 166 · function

```
FName FNiagaraBakerViewModel::GetCurrentCameraModeIconName() const
```

AST · строки 166–170

```
168 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
169 Возвращает BakerSettings ? GetCameraSettingsIconName(BakerSettings->CurrentCameraIndex) : NAME_None
```

<a id="sym-389267"></a>

## FNiagaraBakerViewModel::GetCurrentCameraModeIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 172 · function

```
FSlateIcon FNiagaraBakerViewModel::GetCurrentCameraModeIcon() const
```

AST · строки 172–176

```
174 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
175 Возвращает BakerSettings ? GetCameraSettingsIcon(BakerSettings->CurrentCameraIndex) : FSlateIcon()
```

<a id="sym-389268"></a>

## FNiagaraBakerViewModel::GetCameraSettingsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 178 · function

```
FText FNiagaraBakerViewModel::GetCameraSettingsText(int32 CameraSettingsIndex) const
```

AST · строки 178–208

```
180 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
182   Если (BakerSettings->CameraSettings.IsValidIndex(CameraSettingsIndex))
184     Объявляет — FText ModeText;
185     Выбор ветви — switch (BakerSettings->CameraSettings[CameraSettingsIndex].ViewMode)
187       Ветка ENiagaraBakerViewMode::Perspective
187         Записывает в ModeText значение LOCTEXT("Perspective", "Perspective")
187         Выходит из ближайшего цикла или switch — break;
188       Ветка ENiagaraBakerViewMode::OrthoFront
188         Записывает в ModeText значение LOCTEXT("OrthoFront", "Front")
188         Выходит из ближайшего цикла или switch — break;
189       Ветка ENiagaraBakerViewMode::OrthoBack
189         Записывает в ModeText значение LOCTEXT("OrthoBack", "Back")
189         Выходит из ближайшего цикла или switch — break;
190       Ветка ENiagaraBakerViewMode::OrthoLeft
190         Записывает в ModeText значение LOCTEXT("OrthoLeft", "Left")
190         Выходит из ближайшего цикла или switch — break;
191       Ветка ENiagaraBakerViewMode::OrthoRight
191         Записывает в ModeText значение LOCTEXT("OrthoRight", "Right")
191         Выходит из ближайшего цикла или switch — break;
192       Ветка ENiagaraBakerViewMode::OrthoTop
192         Записывает в ModeText значение LOCTEXT("OrthoTop", "Top")
192         Выходит из ближайшего цикла или switch — break;
193       Ветка ENiagaraBakerViewMode::OrthoBottom
193         Записывает в ModeText значение LOCTEXT("OrthoBottom", "Bottom")
193         Выходит из ближайшего цикла или switch — break;
194       Ветка default
194         Записывает в ModeText значение LOCTEXT("Error", "Error")
194         Выходит из ближайшего цикла или switch — break;
197     Если (CameraSettingsIndex < int32(ENiagaraBakerViewMode::Num))
199       Возвращает ModeText
201     Иначе
203       Возвращает FText::Format(LOCTEXT("CameraBookmarkFormat", "Bookmark {0} - {1}"), FText::AsNumber(CameraSettingsIndex - int32(ENiagaraBakerViewMode::Num)), ModeText)
207 Возвращает FText::GetEmpty()
```

<a id="sym-389269"></a>

## FNiagaraBakerViewModel::GetCameraSettingsIconName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 210 · function

```
FName FNiagaraBakerViewModel::GetCameraSettingsIconName(int32 CameraSettingsIndex) const
```

AST · строки 210–238

```
212 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
214   Объявляет — static FName PerspectiveIcon("EditorViewport.Perspective");
215   Объявляет — static FName TopIcon("EditorViewport.Top");
216   Объявляет — static FName LeftIcon("EditorViewport.Left");
217   Объявляет — static FName FrontIcon("EditorViewport.Front");
218   Объявляет — static FName BottomIcon("EditorViewport.Bottom");
219   Объявляет — static FName RightIcon("EditorViewport.Right");
220   Объявляет — static FName BackIcon("EditorViewport.Back");
222   Если (BakerSettings->CameraSettings.IsValidIndex(CameraSettingsIndex))
224     Выбор ветви — switch (BakerSettings->CameraSettings[CameraSettingsIndex].ViewMode)
226       Ветка ENiagaraBakerViewMode::Perspective
226         Возвращает PerspectiveIcon
227       Ветка ENiagaraBakerViewMode::OrthoFront
227         Возвращает FrontIcon
228       Ветка ENiagaraBakerViewMode::OrthoBack
228         Возвращает BackIcon
229       Ветка ENiagaraBakerViewMode::OrthoLeft
229         Возвращает LeftIcon
230       Ветка ENiagaraBakerViewMode::OrthoRight
230         Возвращает RightIcon
231       Ветка ENiagaraBakerViewMode::OrthoTop
231         Возвращает TopIcon
232       Ветка ENiagaraBakerViewMode::OrthoBottom
232         Возвращает BottomIcon
233       Ветка default
233         Возвращает PerspectiveIcon
237 Возвращает NAME_None
```

<a id="sym-389270"></a>

## FNiagaraBakerViewModel::GetCameraSettingsIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 240 · function

```
FSlateIcon FNiagaraBakerViewModel::GetCameraSettingsIcon(int32 CameraSettingsIndex) const
```

AST · строки 240–243

```
242 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), GetCameraSettingsIconName(CameraSettingsIndex))
```

<a id="sym-389271"></a>

## FNiagaraBakerViewModel::IsCurrentCameraPerspective

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 245 · function

```
bool FNiagaraBakerViewModel::IsCurrentCameraPerspective() const
```

AST · строки 245–249

```
247 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
248 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().ViewMode == ENiagaraBakerViewMode::Perspective : true
```

<a id="sym-389272"></a>

## FNiagaraBakerViewModel::GetCurrentCameraLocation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 251 · function

```
FVector FNiagaraBakerViewModel::GetCurrentCameraLocation() const
```

AST · строки 251–255

```
253 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
254 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().ViewportLocation : FVector::ZeroVector
```

<a id="sym-389273"></a>

## FNiagaraBakerViewModel::SetCurrentCameraLocation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 257 · function

```
void FNiagaraBakerViewModel::SetCurrentCameraLocation(const FVector Value)
```

AST · строки 257–263

```
259 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
261   Записывает в BakerSettings->GetCurrentCamera().ViewportLocation значение Value
```

<a id="sym-389274"></a>

## FNiagaraBakerViewModel::GetCurrentCameraRotation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 265 · function

```
FRotator FNiagaraBakerViewModel::GetCurrentCameraRotation() const
```

AST · строки 265–269

```
267 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
268 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().ViewportRotation : FRotator::ZeroRotator
```

<a id="sym-389275"></a>

## FNiagaraBakerViewModel::SetCurrentCameraRotation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 271 · function

```
void FNiagaraBakerViewModel::SetCurrentCameraRotation(const FRotator Value) const
```

AST · строки 271–277

```
273 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
275   Записывает в BakerSettings->GetCurrentCamera().ViewportRotation значение Value
```

<a id="sym-389276"></a>

## FNiagaraBakerViewModel::GetCameraFOV

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 279 · function

```
float FNiagaraBakerViewModel::GetCameraFOV() const
```

AST · строки 279–283

```
281 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
282 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().FOV : 0.0f
```

<a id="sym-389277"></a>

## FNiagaraBakerViewModel::SetCameraFOV

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 285 · function

```
void FNiagaraBakerViewModel::SetCameraFOV(float InFOV)
```

AST · строки 285–293

```
287 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
289   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCameraFOV", "Set Camera FOV"));
290   Вызывает BakerSettings->Modify()
291   Записывает в BakerSettings->GetCurrentCamera().FOV значение InFOV
```

<a id="sym-389278"></a>

## FNiagaraBakerViewModel::GetCameraOrbitDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 295 · function

```
float FNiagaraBakerViewModel::GetCameraOrbitDistance() const
```

AST · строки 295–299

```
297 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
298 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().OrbitDistance : 0.0f
```

<a id="sym-389279"></a>

## FNiagaraBakerViewModel::SetCameraOrbitDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 301 · function

```
void FNiagaraBakerViewModel::SetCameraOrbitDistance(float InOrbitDistance)
```

AST · строки 301–309

```
303 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
305   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCameraOrbitDistance", "Set Camera Orbit Distance"));
306   Вызывает BakerSettings->Modify()
307   Записывает в BakerSettings->GetCurrentCamera().OrbitDistance значение InOrbitDistance
```

<a id="sym-389280"></a>

## FNiagaraBakerViewModel::GetCameraOrthoWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 311 · function

```
float FNiagaraBakerViewModel::GetCameraOrthoWidth() const
```

AST · строки 311–315

```
313 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
314 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().OrthoWidth : 0.0f
```

<a id="sym-389281"></a>

## FNiagaraBakerViewModel::SetCameraOrthoWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 317 · function

```
void FNiagaraBakerViewModel::SetCameraOrthoWidth(float InOrthoWidth)
```

AST · строки 317–325

```
319 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
321   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCameraOrthoWidth", "Set Camera Ortho Width"));
322   Вызывает BakerSettings->Modify()
323   Записывает в BakerSettings->GetCurrentCamera().OrthoWidth значение InOrthoWidth
```

<a id="sym-389282"></a>

## FNiagaraBakerViewModel::ToggleCameraAspectRatioEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 327 · function

```
void FNiagaraBakerViewModel::ToggleCameraAspectRatioEnabled()
```

AST · строки 327–335

```
329 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
331   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleUseCameraAspectRatio", "Toggle Use Camera Aspect Ratio"));
332   Вызывает BakerSettings->Modify()
333   Записывает в BakerSettings->GetCurrentCamera().bUseAspectRatio значение !BakerSettings->GetCurrentCamera().bUseAspectRatio
```

<a id="sym-389283"></a>

## FNiagaraBakerViewModel::IsCameraAspectRatioEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 337 · function

```
bool FNiagaraBakerViewModel::IsCameraAspectRatioEnabled() const
```

AST · строки 337–341

```
339 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
340 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().bUseAspectRatio : false
```

<a id="sym-389284"></a>

## FNiagaraBakerViewModel::GetCameraAspectRatio

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 343 · function

```
float FNiagaraBakerViewModel::GetCameraAspectRatio() const
```

AST · строки 343–347

```
345 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
346 Возвращает BakerSettings ? BakerSettings->GetCurrentCamera().AspectRatio : 0.0f
```

<a id="sym-389285"></a>

## FNiagaraBakerViewModel::SetCameraAspectRatio

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 349 · function

```
void FNiagaraBakerViewModel::SetCameraAspectRatio(float InAspectRatio)
```

AST · строки 349–357

```
351 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
353   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetCameraAspectRatio", "Set Camera Aspect Ratio"));
354   Вызывает BakerSettings->Modify()
355   Записывает в BakerSettings->GetCurrentCamera().AspectRatio значение InAspectRatio
```

<a id="sym-389286"></a>

## FNiagaraBakerViewModel::ResetCurrentCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 359 · function

```
void FNiagaraBakerViewModel::ResetCurrentCamera()
```

AST · строки 359–367

```
361 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
363   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetCamera", "Reset Camera"));
364   Вызывает BakerSettings->Modify()
365   Вызывает BakerSettings->GetCurrentCamera().ResetToDefault()
```

<a id="sym-389287"></a>

## FNiagaraBakerViewModel::IsBakeQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 369 · function

```
bool FNiagaraBakerViewModel::IsBakeQualityLevel(FName QualityLevel) const
```

AST · строки 369–373

```
371 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
372 Возвращает BakerSettings ? BakerSettings->BakeQualityLevel == QualityLevel : false
```

<a id="sym-389288"></a>

## FNiagaraBakerViewModel::SetBakeQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 375 · function

```
void FNiagaraBakerViewModel::SetBakeQualityLevel(FName QualityLevel)
```

AST · строки 375–383

```
377 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
379   Объявляет — const FScopedTransaction Transaction(LOCTEXT("BakeQualityLevel", "Set Bake Quality Level"));
380   Вызывает BakerSettings->Modify()
381   Записывает в BakerSettings->BakeQualityLevel значение QualityLevel
```

<a id="sym-389289"></a>

## FNiagaraBakerViewModel::IsSimTickRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 385 · function

```
bool FNiagaraBakerViewModel::IsSimTickRate(int TickRate) const
```

AST · строки 385–389

```
387 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
388 Возвращает BakerSettings ? BakerSettings->FramesPerSecond == TickRate : false
```

<a id="sym-389290"></a>

## FNiagaraBakerViewModel::GetSimTickRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 391 · function

```
int FNiagaraBakerViewModel::GetSimTickRate() const
```

AST · строки 391–395

```
393 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
394 Возвращает BakerSettings ? BakerSettings->FramesPerSecond : 60
```

<a id="sym-389291"></a>

## FNiagaraBakerViewModel::SetSimTickRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 397 · function

```
void FNiagaraBakerViewModel::SetSimTickRate(int TickRate)
```

AST · строки 397–409

```
399 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
401   Записывает в TickRate значение FMath::Max(TickRate, 1)
402   Если (BakerSettings->FramesPerSecond != TickRate)
404     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSimTickRate", "SetSimTickRate"));
405     Вызывает BakerSettings->Modify()
406     Записывает в BakerSettings->FramesPerSecond значение TickRate
```

<a id="sym-389292"></a>

## FNiagaraBakerViewModel::LockToSimulationFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 411 · function

```
bool FNiagaraBakerViewModel::LockToSimulationFrameRate() const
```

AST · строки 411–415

```
413 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
414 Возвращает BakerSettings ? BakerSettings->bLockToSimulationFrameRate : true
```

<a id="sym-389293"></a>

## FNiagaraBakerViewModel::ToggleLockToSimulationFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 417 · function

```
void FNiagaraBakerViewModel::ToggleLockToSimulationFrameRate()
```

AST · строки 417–425

```
419 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
421   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetAllowMultiTick", "SetAllowMultiTick"));
422   Вызывает BakerSettings->Modify()
423   Записывает в BakerSettings->bLockToSimulationFrameRate значение BakerSettings->bLockToSimulationFrameRate ? 0 : 1
```

<a id="sym-389294"></a>

## FNiagaraBakerViewModel::AddOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 427 · function

```
void FNiagaraBakerViewModel::AddOutput(UClass * Class)
```

AST · строки 427–440

```
429 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
431   Объявляет — UNiagaraBakerOutput* NewOutput = NewObject<UNiagaraBakerOutput>(BakerSettings, Class);
433   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddOutput", "Add Output"));
434   Вызывает BakerSettings->Modify()
435   Вызывает BakerSettings->Outputs.Add(NewOutput)
437   Записывает в CurrentOutputIndex значение BakerSettings->Outputs.Num() - 1
438   Вызывает OnCurrentOutputChanged.Broadcast()
```

<a id="sym-389295"></a>

## FNiagaraBakerViewModel::RemoveCurrentOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 442 · function

```
void FNiagaraBakerViewModel::RemoveCurrentOutput()
```

AST · строки 442–456

```
444 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
446   Если (BakerSettings->Outputs.IsValidIndex(CurrentOutputIndex))
448     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveOutput", "Remove Output"));
449     Вызывает BakerSettings->Modify()
450     Вызывает BakerSettings->Outputs[CurrentOutputIndex]->MarkAsGarbage()
451     Вызывает BakerSettings->Outputs.RemoveAt(CurrentOutputIndex)
452     Записывает в CurrentOutputIndex значение FMath::Max(0, CurrentOutputIndex - 1)
453     Вызывает OnCurrentOutputChanged.Broadcast()
```

<a id="sym-389296"></a>

## FNiagaraBakerViewModel::CanRemoveCurrentOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 458 · function

```
bool FNiagaraBakerViewModel::CanRemoveCurrentOutput() const
```

AST · строки 458–462

```
460 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
461 Возвращает BakerSettings && BakerSettings->Outputs.IsValidIndex(CurrentOutputIndex)
```

<a id="sym-389297"></a>

## FNiagaraBakerViewModel::GetCurrentOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 464 · function

```
UNiagaraBakerOutput * FNiagaraBakerViewModel::GetCurrentOutput() const
```

AST · строки 464–474

```
466 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
468   Если ( BakerSettings->Outputs.IsValidIndex(CurrentOutputIndex) )
470     Возвращает BakerSettings->Outputs[CurrentOutputIndex]
473 Возвращает nullptr
```

<a id="sym-389298"></a>

## FNiagaraBakerViewModel::SetCurrentOutputIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 476 · function

```
void FNiagaraBakerViewModel::SetCurrentOutputIndex(int32 OutputIndex)
```

AST · строки 476–490

```
478 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
480   Если (BakerSettings->Outputs.Num() > 0)
482     Записывает в CurrentOutputIndex значение FMath::Clamp(OutputIndex, 0, BakerSettings->Outputs.Num() - 1)
484   Иначе
486     Записывает в CurrentOutputIndex значение 0
488   Вызывает OnCurrentOutputChanged.Broadcast()
```

<a id="sym-389299"></a>

## FNiagaraBakerViewModel::GetOutputText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 492 · function

```
FText FNiagaraBakerViewModel::GetOutputText(int32 OutputIndex) const
```

AST · строки 492–503

```
494 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
495 Если ( BakerSettings && BakerSettings->Outputs.IsValidIndex(OutputIndex) )
497   Если (BakerSettings->Outputs[OutputIndex])
499     Возвращает FText::FromString(BakerSettings->Outputs[OutputIndex]->OutputName)
502 Возвращает FText::GetEmpty()
```

<a id="sym-389300"></a>

## FNiagaraBakerViewModel::GetCurrentOutputText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 505 · function

```
FText FNiagaraBakerViewModel::GetCurrentOutputText() const
```

Возвращает результат GetOutputText с аргументами CurrentOutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает GetOutputText(CurrentOutputIndex)
```

<a id="sym-389301"></a>

## FNiagaraBakerViewModel::GetCurrentOutputNumFrames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 510 · function

```
int FNiagaraBakerViewModel::GetCurrentOutputNumFrames() const
```

AST · строки 510–517

```
512 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
514   Возвращает BakerSettings->GetOutputNumFrames(CurrentOutputIndex)
516 Возвращает 1
```

<a id="sym-389302"></a>

## FNiagaraBakerViewModel::GetCurrentOutputFrameIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 519 · function

```
FNiagaraBakerOutputFrameIndices FNiagaraBakerViewModel::GetCurrentOutputFrameIndices(float RelativeTime) const
```

AST · строки 519–526

```
521 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
523   Возвращает BakerSettings->GetOutputFrameIndices(CurrentOutputIndex, RelativeTime)
525 Возвращает FNiagaraBakerOutputFrameIndices()
```

<a id="sym-389303"></a>

## FNiagaraBakerViewModel::GetTimelineStart

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 528 · function

```
float FNiagaraBakerViewModel::GetTimelineStart() const
```

AST · строки 528–532

```
530 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
531 Возвращает BakerSettings ? BakerSettings->StartSeconds : 0.0f
```

<a id="sym-389304"></a>

## FNiagaraBakerViewModel::SetTimelineStart

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 534 · function

```
void FNiagaraBakerViewModel::SetTimelineStart(float Value)
```

AST · строки 534–548

```
536 Если ( UNiagaraBakerSettings* BakerSettings = GetBakerSettings() )
538   Записывает в Value значение FMath::Max(Value, 0.0f)
539   Если ( BakerSettings->StartSeconds != Value )
541     Объявляет — const float EndSeconds = BakerSettings->StartSeconds + BakerSettings->DurationSeconds;
542     Объявляет — const FScopedTransaction Transaction(LOCTEXT("StartSeconds", "StartSeconds"));
543     Вызывает BakerSettings->Modify()
544     Записывает в BakerSettings->StartSeconds значение Value
545     Записывает в BakerSettings->DurationSeconds значение FMath::Max(EndSeconds - Value, 0.0f)
```

<a id="sym-389305"></a>

## FNiagaraBakerViewModel::GetDurationSeconds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 550 · function

```
float FNiagaraBakerViewModel::GetDurationSeconds() const
```

AST · строки 550–554

```
552 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
553 Возвращает BakerSettings ? BakerSettings->DurationSeconds : 0.0f
```

<a id="sym-389306"></a>

## FNiagaraBakerViewModel::GetTimelineEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 556 · function

```
float FNiagaraBakerViewModel::GetTimelineEnd() const
```

AST · строки 556–560

```
558 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
559 Возвращает BakerSettings ? BakerSettings->StartSeconds + BakerSettings->DurationSeconds : 0.0f
```

<a id="sym-389307"></a>

## FNiagaraBakerViewModel::SetTimelineEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 562 · function

```
void FNiagaraBakerViewModel::SetTimelineEnd(float Value)
```

AST · строки 562–574

```
564 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
566   Записывает в Value значение FMath::Max(Value - BakerSettings->StartSeconds, 0.0f)
567   Если (BakerSettings->DurationSeconds != Value)
569     Объявляет — const FScopedTransaction Transaction(LOCTEXT("EndSeconds", "EndSeconds"));
570     Вызывает BakerSettings->Modify()
571     Записывает в BakerSettings->DurationSeconds значение Value
```

<a id="sym-389308"></a>

## FNiagaraBakerViewModel::GetFramesOnX

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 576 · function

```
int32 FNiagaraBakerViewModel::GetFramesOnX() const
```

AST · строки 576–580

```
578 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
579 Возвращает BakerSettings ? BakerSettings->FramesPerDimension.X : 1
```

<a id="sym-389309"></a>

## FNiagaraBakerViewModel::SetFramesOnX

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 582 · function

```
void FNiagaraBakerViewModel::SetFramesOnX(int32 Value)
```

AST · строки 582–596

```
584 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
586   Если (BakerSettings->FramesPerDimension.X != Value)
588     Объявляет — const FScopedTransaction Transaction(LOCTEXT("FramesPerDimension", "FramesPerDimension"));
589     Вызывает BakerSettings->Modify()
590     Записывает в BakerSettings->FramesPerDimension.X значение Value
592     Объявляет — FPropertyChangedEvent PropertyEvent(UNiagaraBakerSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UNiagaraBakerSettings, FramesPerDimension)));
593     Вызывает BakerSettings->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-389310"></a>

## FNiagaraBakerViewModel::GetFramesOnY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 598 · function

```
int32 FNiagaraBakerViewModel::GetFramesOnY() const
```

AST · строки 598–602

```
600 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
601 Возвращает BakerSettings ? BakerSettings->FramesPerDimension.Y : 1
```

<a id="sym-389311"></a>

## FNiagaraBakerViewModel::SetFramesOnY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 604 · function

```
void FNiagaraBakerViewModel::SetFramesOnY(int32 Value)
```

AST · строки 604–618

```
606 Если (UNiagaraBakerSettings* BakerSettings = GetBakerSettings())
608   Если (BakerSettings->FramesPerDimension.Y != Value)
610     Объявляет — const FScopedTransaction Transaction(LOCTEXT("FramesPerDimension", "FramesPerDimension"));
611     Вызывает BakerSettings->Modify()
612     Записывает в BakerSettings->FramesPerDimension.Y значение Value
614     Объявляет — FPropertyChangedEvent PropertyEvent(UNiagaraBakerSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UNiagaraBakerSettings, FramesPerDimension)));
615     Вызывает BakerSettings->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-389312"></a>

## FNiagaraBakerViewModel::RenderBaker

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.cpp, строка 620 · function

```
FNiagaraBakerFeedbackContext FNiagaraBakerViewModel::RenderBaker()
```

AST · строки 620–739

```
622 Объявляет — FNiagaraBakerFeedbackContext FeedbackContext;
624 Объявляет — UNiagaraBakerSettings* BakerSettings = GetBakerSettings();
625 Объявляет — UNiagaraSystem* NiagaraSystem = BakerRenderer->GetNiagaraSystem();
626 Если ( BakerSettings == nullptr || NiagaraSystem == nullptr )
628   Вызывает FeedbackContext.Errors.Emplace(TEXT("Nothing to bake as we don't have valid settings or system to bake with."))
629   Возвращает FeedbackContext
632 Если ( BakerSettings->Outputs.Num() == 0 )
634   Вызывает NiagaraSystem->SetBakerGeneratedSettings(nullptr)
635   Вызывает FeedbackContext.Errors.Emplace(TEXT("Nothing to bake as we have no outputs."))
636   Возвращает FeedbackContext
640 Объявляет — TArray<TUniquePtr<FNiagaraBakerOutputRenderer>> OutputRenderers;
641 Вызывает OutputRenderers.Reserve(BakerSettings->Outputs.Num())
643 Объявляет — bool bHasValidRenderer = false;
644 Цикл — for ( int iOutput=0; iOutput < BakerSettings->Outputs.Num(); ++iOutput)
646   Объявляет — UNiagaraBakerOutput* Output = BakerSettings->Outputs[iOutput];
647   Вызывает OutputRenderers.Emplace(FNiagaraBakerRenderer::GetOutputRenderer(Output->GetClass()))
648   Если ( FNiagaraBakerOutputRenderer* OutputRenderer = OutputRenderers.Last().Get() )
650     Обновляет bHasValidRenderer операцией |= с OutputRenderer->BeginBake(FeedbackContext, Output)
655 Если ( !bHasValidRenderer )
657   Вызывает NiagaraSystem->SetBakerGeneratedSettings(nullptr)
658   Вызывает FeedbackContext.Errors.Emplace(TEXT("Nothing to bake as all outputs will not genreate any data."))
659   Возвращает FeedbackContext
664 Объявляет — const int32 TotalFrames = BakerSettings->FramesPerDimension.X * BakerSettings->FramesPerDimension.Y;
665 Объявляет — const float FrameDeltaSeconds = BakerSettings->DurationSeconds / float(TotalFrames);
667 Объявляет — FScopedSlowTask SlowTask(TotalFrames);
668 Вызывает SlowTask.MakeDialog()
670 Если (BakerSettings->BakeQualityLevel.IsNone() == false)
672   Объявляет — const UNiagaraSettings* NiagaraSettings = GetDefault<UNiagaraSettings>();
673   Цикл — for (int32 i=0; i < NiagaraSettings->QualityLevels.Num(); ++i)
675     Если (FName(NiagaraSettings->QualityLevels[i].ToString()) == BakerSettings->BakeQualityLevel)
677       Вызывает FNiagaraPlatformSet::SetNiagaraQualityLevelOverride(i)
678       Выходит из ближайшего цикла или switch — break;
683 Цикл — for ( int32 iFrame=0; iFrame < TotalFrames; ++iFrame )
685   Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("BakingFormat", "Baking Frame ({0} / {1})"), iFrame + 1, TotalFrames))
688   Объявляет — const float FrameTime = BakerSettings->StartSeconds + (float(iFrame) * FrameDeltaSeconds);
689   Вызывает BakerRenderer->SetAbsoluteTime(FrameTime)
692   Цикл — for ( int32 i=0; i < OutputRenderers.Num(); ++i )
694     Если (OutputRenderers[i].IsValid())
696       Вызывает OutputRenderers[i]->BakeFrame(FeedbackContext, BakerSettings->Outputs[i], iFrame, *BakerRenderer.Get())
701 Если (BakerSettings->BakeQualityLevel.IsNone() == false)
703   Вызывает FNiagaraPlatformSet::ClearNiagaraQualityLevelOverride()
708 Если ( UWorld* World = BakerRenderer->GetWorld() )
710   Если (FNiagaraWorldManager* WorldManager = FNiagaraWorldManager::Get(World))
712     Вызывает WorldManager->FlushComputeAndDeferredQueues(true)
718 Объявляет — FScopedSlowTask SlowTask(OutputRenderers.Num());
719 Вызывает SlowTask.MakeDialog()
721 Цикл — for (int32 i = 0; i < OutputRenderers.Num(); ++i)
723   Если (OutputRenderers[i].IsValid())
725     Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("FinishBakeFormat", "Finish Bake for Output '{0}'"), FText::FromString(BakerSettings->Outputs[i]->OutputName)))
727     Вызывает OutputRenderers[i]->EndBake(FeedbackContext, BakerSettings->Outputs[i])
733 Вызывает NiagaraSystem->SetBakerGeneratedSettings(DuplicateObject<UNiagaraBakerSettings>(BakerSettings, NiagaraSystem))
736 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
738 Возвращает FeedbackContext
```

<a id="sym-389313"></a>

## FNiagaraBakerViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 28 · prototype

```
FNiagaraBakerViewModel::DECLARE_MULTICAST_DELEGATE(FOnCurrentOutputChanged)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurrentOutputChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-389314"></a>

## FNiagaraBakerViewModel::FNiagaraBakerViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 30 · prototype

```
FNiagaraBakerViewModel::FNiagaraBakerViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389250)

<a id="sym-389315"></a>

## FNiagaraBakerViewModel::~FNiagaraBakerViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 31 · prototype

```
FNiagaraBakerViewModel::~FNiagaraBakerViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389251)

<a id="sym-389316"></a>

## FNiagaraBakerViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 33 · prototype

```
void FNiagaraBakerViewModel::Initialize(TWeakPtr<class FNiagaraSystemViewModel> WeakSystemViewModel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389252)

<a id="sym-389317"></a>

## FNiagaraBakerViewModel::GetWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 35 · prototype

```
TSharedPtr<class SWidget> FNiagaraBakerViewModel::GetWidget()
```

[Разбор связанной реализации](symbols-0390.md#sym-389254)

<a id="sym-389318"></a>

## FNiagaraBakerViewModel::RenderBaker

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 37 · prototype

```
FNiagaraBakerFeedbackContext FNiagaraBakerViewModel::RenderBaker()
```

[Разбор связанной реализации](symbols-0390.md#sym-389312)

<a id="sym-389319"></a>

## FNiagaraBakerViewModel::SetDisplayTimeFromNormalized

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 39 · prototype

```
void FNiagaraBakerViewModel::SetDisplayTimeFromNormalized(float NormalizeTime)
```

[Разбор связанной реализации](symbols-0390.md#sym-389253)

<a id="sym-389320"></a>

## FNiagaraBakerViewModel::GetBakerRenderer

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 41 · function

```
FNiagaraBakerRenderer & FNiagaraBakerViewModel::GetBakerRenderer() const
```

Границы Ctags · строки 41–41

```
41 Вызывает check(BakerRenderer.IsValid())
41 Возвращает *BakerRenderer.Get()
```

<a id="sym-389321"></a>

## FNiagaraBakerViewModel::GetBakerSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 42 · function

```
UNiagaraBakerSettings * FNiagaraBakerViewModel::GetBakerSettings() const
```

Возвращает результат BakerRenderer->GetBakerSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает BakerRenderer->GetBakerSettings()
```

<a id="sym-389322"></a>

## FNiagaraBakerViewModel::GetBakerGeneratedSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 43 · function

```
const UNiagaraBakerSettings * FNiagaraBakerViewModel::GetBakerGeneratedSettings()
```

Возвращает результат BakerRenderer->GetBakerGeneratedSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает BakerRenderer->GetBakerGeneratedSettings()
```

<a id="sym-389323"></a>

## FNiagaraBakerViewModel::IsChannelEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 45 · function

```
bool FNiagaraBakerViewModel::IsChannelEnabled(ENiagaraBakerColorChannel Channel) const
```

AST · строки 45–45

```
45 Возвращает bColorChannelEnabled[int(Channel)]
```

<a id="sym-389324"></a>

## FNiagaraBakerViewModel::ToggleChannelEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 46 · function

```
void FNiagaraBakerViewModel::ToggleChannelEnabled(ENiagaraBakerColorChannel Channel)
```

AST · строки 46–46

```
46 Записывает в bColorChannelEnabled[int(Channel)] значение !bColorChannelEnabled[int(Channel)]
```

<a id="sym-389325"></a>

## FNiagaraBakerViewModel::SetChannelEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 47 · function

```
void FNiagaraBakerViewModel::SetChannelEnabled(ENiagaraBakerColorChannel Channel,bool bEnabled)
```

AST · строки 47–47

```
47 Записывает в bColorChannelEnabled[int(Channel)] значение bEnabled
```

<a id="sym-389326"></a>

## FNiagaraBakerViewModel::TogglePlaybackLooping

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 49 · prototype

```
void FNiagaraBakerViewModel::TogglePlaybackLooping()
```

[Разбор связанной реализации](symbols-0390.md#sym-389255)

<a id="sym-389327"></a>

## FNiagaraBakerViewModel::IsPlaybackLooping

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 50 · prototype

```
bool FNiagaraBakerViewModel::IsPlaybackLooping() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389256)

<a id="sym-389328"></a>

## FNiagaraBakerViewModel::ShowRealtimePreview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 52 · function

```
bool FNiagaraBakerViewModel::ShowRealtimePreview() const
```

AST · строки 52–52

```
52 Возвращает bShowRealtimePreview
```

<a id="sym-389329"></a>

## FNiagaraBakerViewModel::ToggleRealtimePreview

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 53 · function

```
void FNiagaraBakerViewModel::ToggleRealtimePreview()
```

AST · строки 53–53

```
53 Записывает в bShowRealtimePreview значение !bShowRealtimePreview
```

<a id="sym-389330"></a>

## FNiagaraBakerViewModel::ShowBakedView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 55 · function

```
bool FNiagaraBakerViewModel::ShowBakedView() const
```

AST · строки 55–55

```
55 Возвращает bShowBakedView
```

<a id="sym-389331"></a>

## FNiagaraBakerViewModel::ToggleBakedView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 56 · function

```
void FNiagaraBakerViewModel::ToggleBakedView()
```

AST · строки 56–56

```
56 Записывает в bShowBakedView значение !bShowBakedView
```

<a id="sym-389332"></a>

## FNiagaraBakerViewModel::IsCheckerboardEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 58 · function

```
bool FNiagaraBakerViewModel::IsCheckerboardEnabled() const
```

AST · строки 58–58

```
58 Возвращает bCheckerboardEnabled
```

<a id="sym-389333"></a>

## FNiagaraBakerViewModel::ToggleCheckerboardEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 59 · function

```
void FNiagaraBakerViewModel::ToggleCheckerboardEnabled()
```

AST · строки 59–59

```
59 Записывает в bCheckerboardEnabled значение !bCheckerboardEnabled
```

<a id="sym-389334"></a>

## FNiagaraBakerViewModel::ShowInfoText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 61 · function

```
bool FNiagaraBakerViewModel::ShowInfoText() const
```

AST · строки 61–61

```
61 Возвращает bShowInfoText
```

<a id="sym-389335"></a>

## FNiagaraBakerViewModel::ToggleInfoText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 62 · function

```
void FNiagaraBakerViewModel::ToggleInfoText()
```

AST · строки 62–62

```
62 Записывает в bShowInfoText значение !bShowInfoText
```

<a id="sym-389336"></a>

## FNiagaraBakerViewModel::ShowRenderComponentOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 64 · prototype

```
bool FNiagaraBakerViewModel::ShowRenderComponentOnly() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389257)

<a id="sym-389337"></a>

## FNiagaraBakerViewModel::ToggleRenderComponentOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 65 · prototype

```
void FNiagaraBakerViewModel::ToggleRenderComponentOnly()
```

[Разбор связанной реализации](symbols-0390.md#sym-389258)

<a id="sym-389338"></a>

## FNiagaraBakerViewModel::PreviewLoopedOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 67 · prototype

```
bool FNiagaraBakerViewModel::PreviewLoopedOutput() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389259)

<a id="sym-389339"></a>

## FNiagaraBakerViewModel::TogglePreviewLoopedOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 68 · prototype

```
void FNiagaraBakerViewModel::TogglePreviewLoopedOutput()
```

[Разбор связанной реализации](symbols-0390.md#sym-389260)

<a id="sym-389340"></a>

## FNiagaraBakerViewModel::SetCameraSettingsIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 70 · prototype

```
void FNiagaraBakerViewModel::SetCameraSettingsIndex(int CamerSettingsIndex)
```

[Разбор связанной реализации](symbols-0390.md#sym-389261)

<a id="sym-389341"></a>

## FNiagaraBakerViewModel::IsCameraSettingIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 71 · prototype

```
bool FNiagaraBakerViewModel::IsCameraSettingIndex(int CamerSettingsIndex) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389262)

<a id="sym-389342"></a>

## FNiagaraBakerViewModel::AddCameraBookmark

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 73 · prototype

```
void FNiagaraBakerViewModel::AddCameraBookmark()
```

[Разбор связанной реализации](symbols-0390.md#sym-389263)

<a id="sym-389343"></a>

## FNiagaraBakerViewModel::RemoveCameraBookmark

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 74 · prototype

```
void FNiagaraBakerViewModel::RemoveCameraBookmark(int32 CameraIndex)
```

[Разбор связанной реализации](symbols-0390.md#sym-389264)

<a id="sym-389344"></a>

## FNiagaraBakerViewModel::GetCurrentCameraModeText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 76 · prototype

```
FText FNiagaraBakerViewModel::GetCurrentCameraModeText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389265)

<a id="sym-389345"></a>

## FNiagaraBakerViewModel::GetCurrentCameraModeIconName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 77 · prototype

```
FName FNiagaraBakerViewModel::GetCurrentCameraModeIconName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389266)

<a id="sym-389346"></a>

## FNiagaraBakerViewModel::GetCurrentCameraModeIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 78 · prototype

```
FSlateIcon FNiagaraBakerViewModel::GetCurrentCameraModeIcon() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389267)

<a id="sym-389347"></a>

## FNiagaraBakerViewModel::GetCameraSettingsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 80 · prototype

```
FText FNiagaraBakerViewModel::GetCameraSettingsText(int32 CameraSettingsIndex) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389268)

<a id="sym-389348"></a>

## FNiagaraBakerViewModel::GetCameraSettingsIconName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 81 · prototype

```
FName FNiagaraBakerViewModel::GetCameraSettingsIconName(int32 CameraSettingsIndex) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389269)

<a id="sym-389349"></a>

## FNiagaraBakerViewModel::GetCameraSettingsIcon

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 82 · prototype

```
FSlateIcon FNiagaraBakerViewModel::GetCameraSettingsIcon(int32 CameraSettingsIndex) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389270)

<a id="sym-389350"></a>

## FNiagaraBakerViewModel::IsCurrentCameraPerspective

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 84 · prototype

```
bool FNiagaraBakerViewModel::IsCurrentCameraPerspective() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389271)

<a id="sym-389351"></a>

## FNiagaraBakerViewModel::GetCurrentCameraLocation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 85 · prototype

```
FVector FNiagaraBakerViewModel::GetCurrentCameraLocation() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389272)

<a id="sym-389352"></a>

## FNiagaraBakerViewModel::SetCurrentCameraLocation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 86 · prototype

```
void FNiagaraBakerViewModel::SetCurrentCameraLocation(const FVector Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389273)

<a id="sym-389353"></a>

## FNiagaraBakerViewModel::GetCurrentCameraRotation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 87 · prototype

```
FRotator FNiagaraBakerViewModel::GetCurrentCameraRotation() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389274)

<a id="sym-389354"></a>

## FNiagaraBakerViewModel::SetCurrentCameraRotation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 88 · prototype

```
void FNiagaraBakerViewModel::SetCurrentCameraRotation(const FRotator Value) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389275)

<a id="sym-389355"></a>

## FNiagaraBakerViewModel::GetCameraFOV

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 90 · prototype

```
float FNiagaraBakerViewModel::GetCameraFOV() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389276)

<a id="sym-389356"></a>

## FNiagaraBakerViewModel::SetCameraFOV

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 91 · prototype

```
void FNiagaraBakerViewModel::SetCameraFOV(float InFOV)
```

[Разбор связанной реализации](symbols-0390.md#sym-389277)

<a id="sym-389357"></a>

## FNiagaraBakerViewModel::GetCameraOrbitDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 93 · prototype

```
float FNiagaraBakerViewModel::GetCameraOrbitDistance() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389278)

<a id="sym-389358"></a>

## FNiagaraBakerViewModel::SetCameraOrbitDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 94 · prototype

```
void FNiagaraBakerViewModel::SetCameraOrbitDistance(float InOrbitDistance)
```

[Разбор связанной реализации](symbols-0390.md#sym-389279)

<a id="sym-389359"></a>

## FNiagaraBakerViewModel::GetCameraOrthoWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 96 · prototype

```
float FNiagaraBakerViewModel::GetCameraOrthoWidth() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389280)

<a id="sym-389360"></a>

## FNiagaraBakerViewModel::SetCameraOrthoWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 97 · prototype

```
void FNiagaraBakerViewModel::SetCameraOrthoWidth(float InOrthoWidth)
```

[Разбор связанной реализации](symbols-0390.md#sym-389281)

<a id="sym-389361"></a>

## FNiagaraBakerViewModel::ToggleCameraAspectRatioEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 99 · prototype

```
void FNiagaraBakerViewModel::ToggleCameraAspectRatioEnabled()
```

[Разбор связанной реализации](symbols-0390.md#sym-389282)

<a id="sym-389362"></a>

## FNiagaraBakerViewModel::IsCameraAspectRatioEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 100 · prototype

```
bool FNiagaraBakerViewModel::IsCameraAspectRatioEnabled() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389283)

<a id="sym-389363"></a>

## FNiagaraBakerViewModel::GetCameraAspectRatio

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 101 · prototype

```
float FNiagaraBakerViewModel::GetCameraAspectRatio() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389284)

<a id="sym-389364"></a>

## FNiagaraBakerViewModel::SetCameraAspectRatio

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 102 · prototype

```
void FNiagaraBakerViewModel::SetCameraAspectRatio(float InAspectRatio)
```

[Разбор связанной реализации](symbols-0390.md#sym-389285)

<a id="sym-389365"></a>

## FNiagaraBakerViewModel::ResetCurrentCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 104 · prototype

```
void FNiagaraBakerViewModel::ResetCurrentCamera()
```

[Разбор связанной реализации](symbols-0390.md#sym-389286)

<a id="sym-389366"></a>

## FNiagaraBakerViewModel::IsBakeQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 106 · prototype

```
bool FNiagaraBakerViewModel::IsBakeQualityLevel(FName QualityLevel) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389287)

<a id="sym-389367"></a>

## FNiagaraBakerViewModel::SetBakeQualityLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 107 · prototype

```
void FNiagaraBakerViewModel::SetBakeQualityLevel(FName QualityLevel)
```

[Разбор связанной реализации](symbols-0390.md#sym-389288)

<a id="sym-389368"></a>

## FNiagaraBakerViewModel::IsSimTickRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 109 · prototype

```
bool FNiagaraBakerViewModel::IsSimTickRate(int TickRate) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389289)

<a id="sym-389369"></a>

## FNiagaraBakerViewModel::GetSimTickRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 110 · prototype

```
int FNiagaraBakerViewModel::GetSimTickRate() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389290)

<a id="sym-389370"></a>

## FNiagaraBakerViewModel::SetSimTickRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 111 · prototype

```
void FNiagaraBakerViewModel::SetSimTickRate(int TickRate)
```

[Разбор связанной реализации](symbols-0390.md#sym-389291)

<a id="sym-389371"></a>

## FNiagaraBakerViewModel::LockToSimulationFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 113 · prototype

```
bool FNiagaraBakerViewModel::LockToSimulationFrameRate() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389292)

<a id="sym-389372"></a>

## FNiagaraBakerViewModel::ToggleLockToSimulationFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 114 · prototype

```
void FNiagaraBakerViewModel::ToggleLockToSimulationFrameRate()
```

[Разбор связанной реализации](symbols-0390.md#sym-389293)

<a id="sym-389373"></a>

## FNiagaraBakerViewModel::AddOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 116 · prototype

```
void FNiagaraBakerViewModel::AddOutput(UClass * Class)
```

[Разбор связанной реализации](symbols-0390.md#sym-389294)

<a id="sym-389374"></a>

## FNiagaraBakerViewModel::RemoveCurrentOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 117 · prototype

```
void FNiagaraBakerViewModel::RemoveCurrentOutput()
```

[Разбор связанной реализации](symbols-0390.md#sym-389295)

<a id="sym-389375"></a>

## FNiagaraBakerViewModel::CanRemoveCurrentOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 118 · prototype

```
bool FNiagaraBakerViewModel::CanRemoveCurrentOutput() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389296)

<a id="sym-389376"></a>

## FNiagaraBakerViewModel::IsCurrentOutputIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 119 · function

```
bool FNiagaraBakerViewModel::IsCurrentOutputIndex(int32 OutputIndex) const
```

Результат определяет оператор == для левого операнда OutputIndex и правого операнда CurrentOutputIndex.

AST · строки 119–119

```
119 Возвращает OutputIndex == CurrentOutputIndex
```

<a id="sym-389377"></a>

## FNiagaraBakerViewModel::GetCurrentOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 120 · prototype

```
UNiagaraBakerOutput * FNiagaraBakerViewModel::GetCurrentOutput() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389297)

<a id="sym-389378"></a>

## FNiagaraBakerViewModel::GetCurrentOutputIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 121 · function

```
int32 FNiagaraBakerViewModel::GetCurrentOutputIndex() const
```

AST · строки 121–121

```
121 Возвращает CurrentOutputIndex
```

<a id="sym-389379"></a>

## FNiagaraBakerViewModel::SetCurrentOutputIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 122 · prototype

```
void FNiagaraBakerViewModel::SetCurrentOutputIndex(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0390.md#sym-389298)

<a id="sym-389380"></a>

## FNiagaraBakerViewModel::GetOutputText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 123 · prototype

```
FText FNiagaraBakerViewModel::GetOutputText(int32 OutputIndex) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389299)

<a id="sym-389381"></a>

## FNiagaraBakerViewModel::GetCurrentOutputText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 124 · prototype

```
FText FNiagaraBakerViewModel::GetCurrentOutputText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389300)

<a id="sym-389382"></a>

## FNiagaraBakerViewModel::GetCurrentOutputNumFrames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 125 · prototype

```
int FNiagaraBakerViewModel::GetCurrentOutputNumFrames() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389301)

<a id="sym-389383"></a>

## FNiagaraBakerViewModel::GetCurrentOutputFrameIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 126 · prototype

```
FNiagaraBakerOutputFrameIndices FNiagaraBakerViewModel::GetCurrentOutputFrameIndices(float RelativeTime) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389302)

<a id="sym-389384"></a>

## FNiagaraBakerViewModel::GetTimelineStart

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 128 · prototype

```
float FNiagaraBakerViewModel::GetTimelineStart() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389303)

<a id="sym-389385"></a>

## FNiagaraBakerViewModel::SetTimelineStart

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 129 · prototype

```
void FNiagaraBakerViewModel::SetTimelineStart(float Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389304)

<a id="sym-389386"></a>

## FNiagaraBakerViewModel::GetDurationSeconds

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 131 · prototype

```
float FNiagaraBakerViewModel::GetDurationSeconds() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389305)

<a id="sym-389387"></a>

## FNiagaraBakerViewModel::GetTimelineEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 133 · prototype

```
float FNiagaraBakerViewModel::GetTimelineEnd() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389306)

<a id="sym-389388"></a>

## FNiagaraBakerViewModel::SetTimelineEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 134 · prototype

```
void FNiagaraBakerViewModel::SetTimelineEnd(float Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389307)

<a id="sym-389389"></a>

## FNiagaraBakerViewModel::GetFramesOnX

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 136 · prototype

```
int32 FNiagaraBakerViewModel::GetFramesOnX() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389308)

<a id="sym-389390"></a>

## FNiagaraBakerViewModel::SetFramesOnX

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 137 · prototype

```
void FNiagaraBakerViewModel::SetFramesOnX(int32 Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389309)

<a id="sym-389391"></a>

## FNiagaraBakerViewModel::GetFramesOnY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 138 · prototype

```
int32 FNiagaraBakerViewModel::GetFramesOnY() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389310)

<a id="sym-389392"></a>

## FNiagaraBakerViewModel::SetFramesOnY

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 139 · prototype

```
void FNiagaraBakerViewModel::SetFramesOnY(int32 Value)
```

[Разбор связанной реализации](symbols-0390.md#sym-389311)

<a id="sym-389393"></a>

## FNiagaraBakerViewModel::GetPlaybackRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 141 · function

```
float FNiagaraBakerViewModel::GetPlaybackRate() const
```

AST · строки 141–141

```
141 Возвращает PlaybackRate
```

<a id="sym-389394"></a>

## FNiagaraBakerViewModel::SetPlaybackRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraBakerViewModel.h, строка 142 · function

```
void FNiagaraBakerViewModel::SetPlaybackRate(float Value)
```

AST · строки 142–142

```
142 Записывает в PlaybackRate значение FMath::Clamp(Value, 0.0f, 10.0f)
```

<a id="sym-389395"></a>

## FNiagaraCollectionParameterViewModel::FNiagaraCollectionParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 13 · function

```
FNiagaraCollectionParameterViewModel::FNiagaraCollectionParameterViewModel(const FNiagaraVariable & Variable,UNiagaraParameterCollectionInstance * CollectionInstance,ENiagaraParameterEditMode ParameterEditMode)
```

AST · строки 13–32

```
14 Инициализирует — : FNiagaraParameterViewModel(ParameterEditMode) , CollectionInst(CollectionInstance) , Parameter(Variable)
18 Если (Variable.IsDataInterface())
20   Записывает в DefaultValueType значение INiagaraParameterViewModel::EDefaultValueType::DataInterface
22 Иначе
22   Если (Variable.IsUObject())
24     Записывает в DefaultValueType значение INiagaraParameterViewModel::EDefaultValueType::ObjectAsset
26   Иначе
28     Записывает в DefaultValueType значение INiagaraParameterViewModel::EDefaultValueType::Struct
31 Вызывает RefreshParameterValue()
```

<a id="sym-389396"></a>

## FNiagaraCollectionParameterViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 34 · function

```
void FNiagaraCollectionParameterViewModel::Reset()
```

AST · строки 34–39

```
36 Вызывает OnNameChanged().RemoveAll(this)
37 Вызывает OnTypeChanged().RemoveAll(this)
38 Вызывает OnDefaultValueChanged().RemoveAll(this)
```

<a id="sym-389397"></a>

## FNiagaraCollectionParameterViewModel::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 41 · function

```
FNiagaraVariable FNiagaraCollectionParameterViewModel::GetVariable() const
```

AST · строки 41–44

```
43 Возвращает Parameter
```

<a id="sym-389398"></a>

## FNiagaraCollectionParameterViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 46 · function

```
FName FNiagaraCollectionParameterViewModel::GetName() const
```

AST · строки 46–56

```
48 Если (CollectionInst && CollectionInst->GetParent())
50   Возвращает CollectionInst->GetParent()->FriendlyNameFromParameterName(Parameter.GetName())
52 Иначе
54   Возвращает FName()
```

<a id="sym-389399"></a>

## FNiagaraCollectionParameterViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 58 · function

```
FText FNiagaraCollectionParameterViewModel::GetTypeDisplayName() const
```

AST · строки 58–61

```
60 Возвращает FText::Format(LOCTEXT("TypeTextFormat", "Type: {0}"), Parameter.GetType().GetNameText())
```

<a id="sym-389400"></a>

## FNiagaraCollectionParameterViewModel::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 63 · function

```
void FNiagaraCollectionParameterViewModel::NameTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

AST · строки 63–74

```
65 Объявляет — FName NewName = CollectionInst->GetParent()->ParameterNameFromFriendlyString(Name.ToString());
67 Объявляет — FName OldName = Parameter.GetName();
68 Если (!Parameter.GetName().IsEqual(NewName, ENameCase::CaseSensitive))
70   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditInputName", "Edit input name"));
71   Вызывает Parameter.SetName(NewName)
72   Вызывает OnNameChangedDelegate.Broadcast(OldName, NewName)
```

<a id="sym-389401"></a>

## FNiagaraCollectionParameterViewModel::VerifyNodeNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 76 · function

```
bool FNiagaraCollectionParameterViewModel::VerifyNodeNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

AST · строки 76–97

```
79 Если (NewText.IsEmpty())
81   Записывает в OutErrorMessage значение LOCTEXT("NPCNameEmptyWarn", "Cannot have empty name!")
82   Возвращает false
85 Объявляет — FName NewName = CollectionInst->GetParent()->ParameterNameFromFriendlyString(NewText.ToString());
87 Перебор — for (FNiagaraVariable& Var : CollectionInst->GetParent()->GetParameters())
89   Если (Var.GetName() == NewName)
91     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("NPCNameConflictWarn", "\"{0}\" is already the name of another parameter in this collection."), NewText)
92     Возвращает false
96 Возвращает true
```

<a id="sym-389402"></a>

## FNiagaraCollectionParameterViewModel::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 99 · function

```
FNiagaraTypeDefinition FNiagaraCollectionParameterViewModel::GetType() const
```

Возвращает результат Parameter.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Parameter.GetType()
```

<a id="sym-389403"></a>

## FNiagaraCollectionParameterViewModel::CanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 104 · function

```
bool FNiagaraCollectionParameterViewModel::CanChangeParameterType() const
```

Возвращает результат CollectionInst->IsDefaultInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает CollectionInst->IsDefaultInstance()
```

<a id="sym-389404"></a>

## FNiagaraCollectionParameterViewModel::IsEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 109 · function

```
bool FNiagaraCollectionParameterViewModel::IsEditingEnabled() const
```

AST · строки 109–112

```
111 Возвращает IsProvided() == ECheckBoxState::Checked && !CollectionInst->IsExternallyDriven(Parameter)
```

<a id="sym-389405"></a>

## FNiagaraCollectionParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 114 · function

```
bool FNiagaraCollectionParameterViewModel::CanChangeSortOrder() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–117

```
116 Возвращает false
```

<a id="sym-389406"></a>

## FNiagaraCollectionParameterViewModel::GetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 119 · function

```
int32 FNiagaraCollectionParameterViewModel::GetSortOrder() const
```

AST · строки 119–122

```
121 Возвращает 0
```

<a id="sym-389407"></a>

## FNiagaraCollectionParameterViewModel::SetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 124 · function

```
void FNiagaraCollectionParameterViewModel::SetSortOrder(int32 SortOrder)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает check(0)
```

<a id="sym-389408"></a>

## FNiagaraCollectionParameterViewModel::CanRenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 129 · function

```
bool FNiagaraCollectionParameterViewModel::CanRenameParameter() const
```

AST · строки 129–132

```
131 Возвращает !CollectionInst->IsExternallyDriven(Parameter) && CollectionInst->IsDefaultInstance()
```

<a id="sym-389409"></a>

## FNiagaraCollectionParameterViewModel::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 134 · function

```
FText FNiagaraCollectionParameterViewModel::GetTooltip() const
```

AST · строки 134–142

```
136 Если (CollectionInst->IsExternallyDriven(Parameter))
138   Возвращает FText::Format(LOCTEXT("NPCExternallyDrivenTip", "\"{0}\" can not be edited as it is being driven from the parent MaterialParameterCollection"), GetNameText())
141 Возвращает FNiagaraParameterViewModel::GetTooltip()
```

<a id="sym-389410"></a>

## FNiagaraCollectionParameterViewModel::IsOptional

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 144 · function

```
bool FNiagaraCollectionParameterViewModel::IsOptional() const
```

AST · строки 144–147

```
146 Возвращает !CollectionInst->IsExternallyDriven(Parameter) && !CollectionInst->IsDefaultInstance()
```

<a id="sym-389411"></a>

## FNiagaraCollectionParameterViewModel::IsProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 149 · function

```
ECheckBoxState FNiagaraCollectionParameterViewModel::IsProvided() const
```

AST · строки 149–153

```
151 Объявляет — ECheckBoxState State = CollectionInst->OverridesParameter(Parameter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
152 Возвращает State
```

<a id="sym-389412"></a>

## FNiagaraCollectionParameterViewModel::SetProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 155 · function

```
void FNiagaraCollectionParameterViewModel::SetProvided(ECheckBoxState CheckboxState)
```

AST · строки 155–175

```
157 Вызывает check(!CollectionInst->IsDefaultInstance())
160 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ChangeProvideParameter", "Provide Parameter Change"));
161 Вызывает CollectionInst->Modify()
163 Если (CheckboxState == ECheckBoxState::Checked)
165   Вызывает CollectionInst->SetOverridesParameter(Parameter, true)
167 Иначе
169   Вызывает CollectionInst->SetOverridesParameter(Parameter, false)
170   Вызывает CollectionInst->SyncWithCollectionParameters({ Parameter.GetName() })
174 Вызывает OnProvidedChangedDelegate.Broadcast()
```

<a id="sym-389413"></a>

## FNiagaraCollectionParameterViewModel::SelectedTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 177 · function

```
void FNiagaraCollectionParameterViewModel::SelectedTypeChanged(TSharedPtr<FNiagaraTypeDefinition> Item,ESelectInfo::Type SelectionType)
```

AST · строки 177–185

```
179 Если (Item.IsValid() && Parameter.GetType() != *Item)
181   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditParameterType", "Edit type"));
182   Вызывает Parameter.SetType(*Item)
183   Вызывает OnTypeChangedDelegate.Broadcast()
```

<a id="sym-389414"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 187 · function

```
INiagaraParameterViewModel::EDefaultValueType FNiagaraCollectionParameterViewModel::GetDefaultValueType()
```

AST · строки 187–190

```
189 Возвращает DefaultValueType
```

<a id="sym-389415"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 192 · function

```
TSharedRef<FStructOnScope> FNiagaraCollectionParameterViewModel::GetDefaultValueStruct()
```

Возвращает результат ParameterValue.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает ParameterValue.ToSharedRef()
```

<a id="sym-389416"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 197 · function

```
UNiagaraDataInterface * FNiagaraCollectionParameterViewModel::GetDefaultValueDataInterface()
```

AST · строки 197–200

```
199 Возвращает CollectionInst->GetParameterStore().GetDataInterface(Parameter)
```

<a id="sym-389417"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 202 · function

```
TObjectPtr<UObject> FNiagaraCollectionParameterViewModel::GetDefaultValueObjectAsset()
```

AST · строки 202–205

```
204 Возвращает CollectionInst->GetParameterStore().GetUObject(Parameter)
```

<a id="sym-389418"></a>

## FNiagaraCollectionParameterViewModel::SetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 207 · function

```
void FNiagaraCollectionParameterViewModel::SetDefaultValueObjectAsset(TObjectPtr<UObject> Object)
```

AST · строки 207–210

```
209 Вызывает CollectionInst->GetParameterStore().SetUObject(Object, Parameter)
```

<a id="sym-389419"></a>

## FNiagaraCollectionParameterViewModel::NotifyDefaultValuePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 212 · function

```
void FNiagaraCollectionParameterViewModel::NotifyDefaultValuePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 212–239

```
214 Если (!IsOptional() || IsProvided() == ECheckBoxState::Checked)
216   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditParameterValueProperty", "Edit parameter value"));
217   Вызывает CollectionInst->Modify()
218   Выбор ветви — switch (DefaultValueType)
221     Ветка INiagaraParameterViewModel::EDefaultValueType::Struct
222       Вызывает CollectionInst->GetParameterStore().SetParameterData(ParameterValue->GetStructMemory(), Parameter)
223       Выходит из ближайшего цикла или switch — break;
225     Ветка INiagaraParameterViewModel::EDefaultValueType::DataInterface
226       Если (UNiagaraDataInterface* Interface = CollectionInst->GetParameterStore().GetDataInterface(Parameter))
228         Вызывает Interface->Modify()
230       Выходит из ближайшего цикла или switch — break;
232     Ветка INiagaraParameterViewModel::EDefaultValueType::ObjectAsset
233     Ветка default
234       Вызывает checkNoEntry()
235       Выходит из ближайшего цикла или switch — break;
237   Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-389420"></a>

## FNiagaraCollectionParameterViewModel::NotifyBeginDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 241 · function

```
void FNiagaraCollectionParameterViewModel::NotifyBeginDefaultValueChange()
```

AST · строки 241–248

```
243 Если (!IsOptional() || IsProvided() == ECheckBoxState::Checked)
245   Вызывает GEditor->BeginTransaction(LOCTEXT("BeginEditParameterValue", "Edit parameter value"))
246   Вызывает CollectionInst->Modify()
```

<a id="sym-389421"></a>

## FNiagaraCollectionParameterViewModel::NotifyEndDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 250 · function

```
void FNiagaraCollectionParameterViewModel::NotifyEndDefaultValueChange()
```

AST · строки 250–256

```
252 Если (GEditor->IsTransactionActive())
254   Вызывает GEditor->EndTransaction()
```

<a id="sym-389422"></a>

## DataMatches

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 258 · function

```
bool DataMatches(const uint8 * DataA,const uint8 * DataB,int32 Length)
```

AST · строки 258–268

```
260 Цикл — for (int32 i = 0; i < Length; ++i)
262   Если (DataA[i] != DataB[i])
264     Возвращает false
267 Возвращает true
```

<a id="sym-389423"></a>

## FNiagaraCollectionParameterViewModel::NotifyDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 270 · function

```
void FNiagaraCollectionParameterViewModel::NotifyDefaultValueChanged()
```

AST · строки 270–287

```
272 Если (!IsOptional() || IsProvided() == ECheckBoxState::Checked)
274   Если (!Parameter.GetType().IsDataInterface() && !Parameter.GetType().IsUObject())
276     Объявляет — const uint8* ParamData = CollectionInst->GetParameterStore().GetParameterData(Parameter);
277     Вызывает check(ParamData)
278     Если (DataMatches(ParamData, ParameterValue->GetStructMemory(), Parameter.GetSizeInBytes()) == false)
280       Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("EditParameterValue", "Edit parameter value"));
281       Вызывает CollectionInst->Modify()
282       Вызывает CollectionInst->GetParameterStore().SetParameterData(ParameterValue->GetStructMemory(), Parameter)
285   Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-389424"></a>

## FNiagaraCollectionParameterViewModel::OnNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 289 · function

```
FNiagaraCollectionParameterViewModel::FOnNameChanged & FNiagaraCollectionParameterViewModel::OnNameChanged()
```

Границы Ctags · строки 289–292

```
291 Возвращает OnNameChangedDelegate
```

<a id="sym-389425"></a>

## FNiagaraCollectionParameterViewModel::RefreshParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.cpp, строка 294 · function

```
void FNiagaraCollectionParameterViewModel::RefreshParameterValue()
```

AST · строки 294–310

```
296 Объявляет — FNiagaraTypeDefinition Type = Parameter.GetType();
298 Если (!Type.IsDataInterface() && !Type.IsUObject())
300   Записывает в ParameterValue значение MakeShareable(new FStructOnScope(Parameter.GetType().GetStruct()))
302   Объявляет — const uint8* ParamData = CollectionInst->GetParameterStore().GetParameterData(Parameter);
304   Если (ParamData)
306     Вызывает FMemory::Memcpy(ParameterValue->GetStructMemory(), ParamData, Parameter.GetSizeInBytes())
307     Вызывает OnDefaultValueChangedDelegate.Broadcast()
```

<a id="sym-389426"></a>

## FNiagaraCollectionParameterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 12 · prototype

```
FNiagaraCollectionParameterViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnNameChanged,FName,FName)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNameChanged,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-389427"></a>

## FNiagaraCollectionParameterViewModel::FNiagaraCollectionParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 16 · prototype

```
FNiagaraCollectionParameterViewModel::FNiagaraCollectionParameterViewModel(const FNiagaraVariable & Variable,UNiagaraParameterCollectionInstance * CollectionInstance,ENiagaraParameterEditMode ParameterEditMode)
```

[Разбор связанной реализации](symbols-0390.md#sym-389395)

<a id="sym-389428"></a>

## FNiagaraCollectionParameterViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 18 · prototype

```
void FNiagaraCollectionParameterViewModel::Reset()
```

[Разбор связанной реализации](symbols-0390.md#sym-389396)

<a id="sym-389429"></a>

## FNiagaraCollectionParameterViewModel::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 21 · prototype

```
FNiagaraVariable FNiagaraCollectionParameterViewModel::GetVariable() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389397)

Комментарий исходника

```
~ INiagaraParameterViewmodel interface.
```

<a id="sym-389430"></a>

## FNiagaraCollectionParameterViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 22 · prototype

```
FName FNiagaraCollectionParameterViewModel::GetName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389398)

<a id="sym-389431"></a>

## FNiagaraCollectionParameterViewModel::NameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 23 · prototype

```
void FNiagaraCollectionParameterViewModel::NameTextCommitted(const FText & Name,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0390.md#sym-389400)

<a id="sym-389432"></a>

## FNiagaraCollectionParameterViewModel::VerifyNodeNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 24 · prototype

```
bool FNiagaraCollectionParameterViewModel::VerifyNodeNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0390.md#sym-389401)

<a id="sym-389433"></a>

## FNiagaraCollectionParameterViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 25 · prototype

```
FText FNiagaraCollectionParameterViewModel::GetTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389399)

<a id="sym-389434"></a>

## FNiagaraCollectionParameterViewModel::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 26 · prototype

```
FNiagaraTypeDefinition FNiagaraCollectionParameterViewModel::GetType() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389402)

<a id="sym-389435"></a>

## FNiagaraCollectionParameterViewModel::SelectedTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 27 · prototype

```
void FNiagaraCollectionParameterViewModel::SelectedTypeChanged(TSharedPtr<FNiagaraTypeDefinition> Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0390.md#sym-389413)

<a id="sym-389436"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 28 · prototype

```
EDefaultValueType FNiagaraCollectionParameterViewModel::GetDefaultValueType()
```

[Разбор связанной реализации](symbols-0390.md#sym-389414)

<a id="sym-389437"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 29 · prototype

```
TSharedRef<FStructOnScope> FNiagaraCollectionParameterViewModel::GetDefaultValueStruct()
```

[Разбор связанной реализации](symbols-0390.md#sym-389415)

<a id="sym-389438"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 30 · prototype

```
UNiagaraDataInterface * FNiagaraCollectionParameterViewModel::GetDefaultValueDataInterface()
```

[Разбор связанной реализации](symbols-0390.md#sym-389416)

<a id="sym-389439"></a>

## FNiagaraCollectionParameterViewModel::GetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 31 · prototype

```
TObjectPtr<UObject> FNiagaraCollectionParameterViewModel::GetDefaultValueObjectAsset()
```

[Разбор связанной реализации](symbols-0390.md#sym-389417)

<a id="sym-389440"></a>

## FNiagaraCollectionParameterViewModel::SetDefaultValueObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 32 · prototype

```
void FNiagaraCollectionParameterViewModel::SetDefaultValueObjectAsset(TObjectPtr<UObject>)
```

[Разбор связанной реализации](symbols-0390.md#sym-389418)

<a id="sym-389441"></a>

## FNiagaraCollectionParameterViewModel::NotifyDefaultValuePropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 33 · prototype

```
void FNiagaraCollectionParameterViewModel::NotifyDefaultValuePropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0390.md#sym-389419)

<a id="sym-389442"></a>

## FNiagaraCollectionParameterViewModel::NotifyBeginDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 34 · prototype

```
void FNiagaraCollectionParameterViewModel::NotifyBeginDefaultValueChange()
```

[Разбор связанной реализации](symbols-0390.md#sym-389420)

<a id="sym-389443"></a>

## FNiagaraCollectionParameterViewModel::NotifyEndDefaultValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 35 · prototype

```
void FNiagaraCollectionParameterViewModel::NotifyEndDefaultValueChange()
```

[Разбор связанной реализации](symbols-0390.md#sym-389421)

<a id="sym-389444"></a>

## FNiagaraCollectionParameterViewModel::NotifyDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 36 · prototype

```
void FNiagaraCollectionParameterViewModel::NotifyDefaultValueChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389423)

<a id="sym-389445"></a>

## FNiagaraCollectionParameterViewModel::CanChangeSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 37 · prototype

```
bool FNiagaraCollectionParameterViewModel::CanChangeSortOrder() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389405)

<a id="sym-389446"></a>

## FNiagaraCollectionParameterViewModel::GetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 38 · prototype

```
int32 FNiagaraCollectionParameterViewModel::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389406)

<a id="sym-389447"></a>

## FNiagaraCollectionParameterViewModel::SetSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 39 · prototype

```
void FNiagaraCollectionParameterViewModel::SetSortOrder(int32 SortOrder)
```

[Разбор связанной реализации](symbols-0390.md#sym-389407)

<a id="sym-389448"></a>

## FNiagaraCollectionParameterViewModel::CanRenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 40 · prototype

```
bool FNiagaraCollectionParameterViewModel::CanRenameParameter() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389408)

<a id="sym-389449"></a>

## FNiagaraCollectionParameterViewModel::GetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 41 · prototype

```
FText FNiagaraCollectionParameterViewModel::GetTooltip() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389409)

<a id="sym-389450"></a>

## FNiagaraCollectionParameterViewModel::CanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 44 · prototype

```
bool FNiagaraCollectionParameterViewModel::CanChangeParameterType() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389403)

<a id="sym-389451"></a>

## FNiagaraCollectionParameterViewModel::IsEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 45 · prototype

```
bool FNiagaraCollectionParameterViewModel::IsEditingEnabled() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389404)

<a id="sym-389452"></a>

## FNiagaraCollectionParameterViewModel::IsOptional

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 47 · prototype

```
bool FNiagaraCollectionParameterViewModel::IsOptional() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389410)

<a id="sym-389453"></a>

## FNiagaraCollectionParameterViewModel::IsProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 48 · prototype

```
ECheckBoxState FNiagaraCollectionParameterViewModel::IsProvided() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389411)

<a id="sym-389454"></a>

## FNiagaraCollectionParameterViewModel::SetProvided

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 49 · prototype

```
void FNiagaraCollectionParameterViewModel::SetProvided(ECheckBoxState CheckboxState)
```

[Разбор связанной реализации](symbols-0390.md#sym-389412)

<a id="sym-389455"></a>

## FNiagaraCollectionParameterViewModel::OnNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 52 · prototype

```
FOnNameChanged & FNiagaraCollectionParameterViewModel::OnNameChanged()
```

[Разбор связанной реализации](symbols-0390.md#sym-389424)

Комментарий исходника

```
Gets a multicast delegate which is called whenever the name of this parameter changes.
```

<a id="sym-389456"></a>

## FNiagaraCollectionParameterViewModel::RefreshParameterValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCollectionParameterViewModel.h, строка 56 · prototype

```
void FNiagaraCollectionParameterViewModel::RefreshParameterValue()
```

[Разбор связанной реализации](symbols-0390.md#sym-389425)

Комментарий исходника

```
Refreshes the parameter value struct from the variable data.
```

<a id="sym-389457"></a>

## FNiagaraConvertNodeViewModel::FNiagaraConvertNodeViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 11 · function

```
FNiagaraConvertNodeViewModel::FNiagaraConvertNodeViewModel(UNiagaraNodeConvert & InConvertNode)
```

AST · строки 11–16

```
12 Инициализирует — : ConvertNode(InConvertNode) , bPinViewModelsNeedRefresh(true) , bConnectionViewModelsNewRefresh(true)
15 Пустое тело функции.
```

<a id="sym-389458"></a>

## FNiagaraConvertNodeViewModel::GetInputPinViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 18 · function

```
const TArray<TSharedRef<FNiagaraConvertPinViewModel>> & FNiagaraConvertNodeViewModel::GetInputPinViewModels()
```

Границы Ctags · строки 18–25

```
20 Если (bPinViewModelsNeedRefresh)
22   Вызывает RefreshPinViewModels()
24 Возвращает InputPinViewModels
```

<a id="sym-389459"></a>

## FNiagaraConvertNodeViewModel::GetOutputPinViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 27 · function

```
const TArray<TSharedRef<FNiagaraConvertPinViewModel>> & FNiagaraConvertNodeViewModel::GetOutputPinViewModels()
```

Границы Ctags · строки 27–34

```
29 Если (bPinViewModelsNeedRefresh)
31   Вызывает RefreshPinViewModels()
33 Возвращает OutputPinViewModels
```

<a id="sym-389460"></a>

## FNiagaraConvertNodeViewModel::GetConnectionViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 36 · function

```
const TArray<TSharedRef<FNiagaraConvertConnectionViewModel>> FNiagaraConvertNodeViewModel::GetConnectionViewModels()
```

AST · строки 36–43

```
38 Если (bConnectionViewModelsNewRefresh)
40   Вызывает RefreshConnectionViewModels()
42 Возвращает ConnectionViewModels
```

<a id="sym-389461"></a>

## FNiagaraConvertNodeViewModel::GetDraggedSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 45 · function

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> FNiagaraConvertNodeViewModel::GetDraggedSocketViewModel() const
```

AST · строки 45–48

```
47 Возвращает DraggedSocketViewModel
```

<a id="sym-389462"></a>

## FNiagaraConvertNodeViewModel::SetDraggedSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 50 · function

```
void FNiagaraConvertNodeViewModel::SetDraggedSocketViewModel(TSharedPtr<FNiagaraConvertPinSocketViewModel> DraggedSocket)
```

Выполняет присваивание DraggedSocketViewModel из DraggedSocket. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в DraggedSocketViewModel значение DraggedSocket
```

<a id="sym-389463"></a>

## FNiagaraConvertNodeViewModel::IsSocketConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 55 · function

```
bool FNiagaraConvertNodeViewModel::IsSocketConnected(TSharedRef<const FNiagaraConvertPinSocketViewModel> Socket) const
```

AST · строки 55–80

```
57 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> SocketPinViewModel = Socket->GetOwnerPinViewModel();
58 Если (SocketPinViewModel.IsValid())
60   Объявляет — TArray<FName> SocketPath = Socket->GetPath();
61   Перебор — for (FNiagaraConvertConnection& Connection : ConvertNode.GetConnections())
63     Если (Socket->GetDirection() == EGPD_Input)
65       Если (SocketPinViewModel->GetPinId() == Connection.SourcePinId && SocketPath == Connection.SourcePath)
67         Возвращает true
70     Иначе
72       Если (SocketPinViewModel->GetPinId() == Connection.DestinationPinId && SocketPath == Connection.DestinationPath)
74         Возвращает true
79 Возвращает false
```

<a id="sym-389464"></a>

## FNiagaraConvertNodeViewModel::GetConnectedSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 82 · function

```
void FNiagaraConvertNodeViewModel::GetConnectedSockets(TSharedRef<const FNiagaraConvertPinSocketViewModel> Socket,TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & ConnectedSockets)
```

AST · строки 82–111

```
84 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> SocketPinViewModel = Socket->GetOwnerPinViewModel();
85 Если (SocketPinViewModel.IsValid())
87   Объявляет — TArray<FName> SocketPath = Socket->GetPath();
88   Объявляет — EEdGraphPinDirection ConnectedPinDirection = Socket->GetDirection() == EGPD_Input ? EGPD_Output : EGPD_Input;
89   Перебор — for (FNiagaraConvertConnection& Connection : ConvertNode.GetConnections())
91     Объявляет — FGuid ConnectedPinId;
92     Объявляет — TArray<FName>* ConnectedPinPath;
93     Если (Socket->GetDirection() == EGPD_Input)
95       Записывает в ConnectedPinId значение Connection.DestinationPinId
96       Записывает в ConnectedPinPath значение &Connection.DestinationPath
98     Иначе
100       Записывает в ConnectedPinId значение Connection.SourcePinId
101       Записывает в ConnectedPinPath значение &Connection.SourcePath
104     Объявляет — TSharedPtr<FNiagaraConvertPinSocketViewModel> ConnectedSocket = GetSocket(ConnectedPinId, *ConnectedPinPath, ConnectedPinDirection);
105     Если (ConnectedSocket.IsValid())
107       Вызывает ConnectedSockets.Add(ConnectedSocket.ToSharedRef())
```

<a id="sym-389465"></a>

## FNiagaraConvertNodeViewModel::CanConnectSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 113 · function

```
bool FNiagaraConvertNodeViewModel::CanConnectSockets(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketA,TSharedRef<FNiagaraConvertPinSocketViewModel> SocketB,FText & ConnectionMessage,bool & bMessageIsWarning)
```

AST · строки 113–153

```
115 Записывает в bMessageIsWarning значение false
116 Если (SocketA->GetOwnerConvertNodeViewModel().Get() != this || SocketB->GetOwnerConvertNodeViewModel().Get() != this)
118   Записывает в ConnectionMessage значение LOCTEXT("DifferentConvertNodeConnectionMessage", "Can only connect pins from the same convert node.")
119   Возвращает false
122 Если (SocketA->GetDirection() == SocketB->GetDirection())
124   Записывает в ConnectionMessage значение LOCTEXT("SamePinDirectionConnectionMessage", "Can only connect pins with different directions.")
125   Возвращает false
128 Если (SocketA->GetOwnerPinViewModel().IsValid() == false || SocketB->GetOwnerPinViewModel().IsValid() == false)
130   Записывает в ConnectionMessage значение LOCTEXT("InvalidPinStateConnectionMessage", "Can not connect due to invalid pin state.")
131   Возвращает false
134 Объявляет — FNiagaraTypeDefinition TypeA = SocketA->GetTypeDefinition();
135 Объявляет — FNiagaraTypeDefinition TypeB = SocketB->GetTypeDefinition();
136 Если (false == FNiagaraTypeDefinition::TypesAreAssignable(TypeA, TypeB))
138   Записывает в ConnectionMessage значение FText::Format(LOCTEXT("InvalidPinTypeConnectionMessage", "Cannot connect types: {0} to {1}"), TypeA.GetNameText(), TypeB.GetNameText())
139   Возвращает false
142 Если (FNiagaraTypeDefinition::IsLossyConversion(TypeA, TypeB))
144   Записывает в bMessageIsWarning значение true
145   Записывает в ConnectionMessage значение FText::Format(LOCTEXT("ConnectFormatLossy", "Possible lossy conversion {0} to {1}. Are you sure?"), TypeA.GetNameText(), TypeB.GetNameText())
147 Иначе
149   Записывает в ConnectionMessage значение FText::Format(LOCTEXT("ConnectFormat", "Connect '{0}' to '{1}'"), SocketA->GetDisplayPathText(), SocketB->GetDisplayPathText())
152 Возвращает true
```

<a id="sym-389466"></a>

## IsParent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 155 · function

```
bool IsParent(const TArray<FName> & PossibleParentPath,const TArray<FName> SrcPath)
```

AST · строки 155–194

```
157 Объявляет — int32 SrcIdx = 0;
158 Цикл — for (int32 i = 0; i < PossibleParentPath.Num(); i++)
160   Если (SrcPath.Num() > SrcIdx)
162     Если (PossibleParentPath[i] == SrcPath[SrcIdx])
164       Операция — SrcIdx++
165       Переходит к следующей итерации — continue;
168     Если (PossibleParentPath[i] == FName())
170       Переходит к следующей итерации — continue;
173     Если (SrcPath[SrcIdx] == FName())
175       Операция — SrcIdx++
176       Переходит к следующей итерации — continue;
179     Если (PossibleParentPath[i] != SrcPath[SrcIdx])
181       Возвращает false
186 Если (SrcPath.Num() == SrcIdx)
188   Возвращает false
190 Иначе
192   Возвращает true
```

<a id="sym-389467"></a>

## FNiagaraConvertNodeViewModel::ConnectSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 196 · function

```
void FNiagaraConvertNodeViewModel::ConnectSockets(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketA,TSharedRef<FNiagaraConvertPinSocketViewModel> SocketB)
```

AST · строки 196–238

```
198 Объявляет — TSharedRef<FNiagaraConvertPinSocketViewModel> InputSocket = SocketA->GetDirection() == EGPD_Input ? SocketA : SocketB;
199 Объявляет — TSharedRef<FNiagaraConvertPinSocketViewModel> OutputSocket = SocketA->GetDirection() == EGPD_Output ? SocketA : SocketB;
201 Объявляет — FGuid InputPinId = InputSocket->GetOwnerPinViewModel()->GetPinId();
202 Объявляет — TArray<FName> InputPath = InputSocket->GetPath();
204 Объявляет — FGuid OutputPinId = OutputSocket->GetOwnerPinViewModel()->GetPinId();
205 Объявляет — TArray<FName> OutputPath = OutputSocket->GetPath();
207 Вызывает ConvertNode.Modify()
209 Объявляет — TArray<FNiagaraConvertConnection>& Connections = ConvertNode.GetConnections();
212 Объявляет — auto RemovePredicate = [&](FNiagaraConvertConnection& Connection) { return Connection.DestinationPinId == OutputPinId && Connection.DestinationPath == OutputPath; };
216 Вызывает Connections.RemoveAll(RemovePredicate)
221 Цикл — for (int32 i = Connections.Num() - 1; i >= 0; i--)
223   Объявляет — FNiagaraConvertConnection& Connection = Connections[i];
224   Если (Connection.DestinationPinId == OutputPinId && IsParent(Connection.DestinationPath, OutputPath))
226     Вызывает Connections.RemoveAt(i)
228   Иначе
228     Если (Connection.DestinationPinId == OutputPinId && IsParent(OutputPath, Connection.DestinationPath))
230       Вызывает Connections.RemoveAt(i)
235 Вызывает Connections.Add(FNiagaraConvertConnection(InputPinId, InputPath, OutputPinId, OutputPath))
236 Вызывает ConvertNode.MarkNodeRequiresSynchronization(__FUNCTION__, true)
237 Вызывает InvalidateConnectionViewModels()
```

<a id="sym-389468"></a>

## FNiagaraConvertNodeViewModel::ConnectSockets::__anon51f1487d0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 213 · function

```
FNiagaraConvertNodeViewModel::ConnectSockets::__anon51f1487d0102(FNiagaraConvertConnection& Connection)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [&]
214 Возвращает Connection.DestinationPinId == OutputPinId && Connection.DestinationPath == OutputPath
```

<a id="sym-389469"></a>

## FNiagaraConvertNodeViewModel::DisconnectSocket

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 240 · function

```
void FNiagaraConvertNodeViewModel::DisconnectSocket(TSharedRef<FNiagaraConvertPinSocketViewModel> Socket)
```

AST · строки 240–258

```
242 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> OwnerPin = Socket->GetOwnerPinViewModel();
243 Если (OwnerPin.IsValid())
245   Вызывает ConvertNode.Modify()
247   Объявляет — TArray<FName> Path = Socket->GetPath();
248   Объявляет — auto RemovePredicate = [&](FNiagaraConvertConnection& Connection) { return (Connection.SourcePinId == OwnerPin->GetPinId() && Connection.SourcePath == Path) || (Connection.DestinationPinId == OwnerPin->GetPinId() && Connection.DestinationPath == Path); };
254   Вызывает ConvertNode.GetConnections().RemoveAll(RemovePredicate)
255   Вызывает ConvertNode.MarkNodeRequiresSynchronization(__FUNCTION__, true)
256   Вызывает InvalidateConnectionViewModels()
```

<a id="sym-389470"></a>

## FNiagaraConvertNodeViewModel::DisconnectSocket::__anon51f1487d0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 249 · function

```
FNiagaraConvertNodeViewModel::DisconnectSocket::__anon51f1487d0202(FNiagaraConvertConnection& Connection)
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [&]
250 Возвращает (Connection.SourcePinId == OwnerPin->GetPinId() && Connection.SourcePath == Path) || (Connection.DestinationPinId == OwnerPin->GetPinId() && Connection.DestinationPath == Path)
```

<a id="sym-389471"></a>

## FNiagaraConvertNodeViewModel::DisconnectSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 260 · function

```
void FNiagaraConvertNodeViewModel::DisconnectSockets(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketA,TSharedRef<FNiagaraConvertPinSocketViewModel> SocketB)
```

AST · строки 260–284

```
262 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> OwnerPinA = SocketA->GetOwnerPinViewModel();
263 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> OwnerPinB = SocketB->GetOwnerPinViewModel();
264 Если (OwnerPinA.IsValid() && OwnerPinB.IsValid())
266   Вызывает ConvertNode.Modify()
268   Объявляет — TArray<FName> PathA = SocketA->GetPath();
269   Объявляет — TArray<FName> PathB = SocketB->GetPath();
271   Объявляет — auto RemovePredicate = [&](FNiagaraConvertConnection& Connection) { bool SourceMatchesA = Connection.SourcePinId == OwnerPinA->GetPinId() && Connection.SourcePath == PathA; bool SourceMatchesB = Connection.SourcePinId == OwnerPinB->GetPinId() && Connection.SourcePath == PathB; bool DestinationMatchesA = Connection.DestinationPinId == OwnerPinA->GetPinId() && Connection.DestinationPath == PathA; bool DestinationMatchesB = Connection.DestinationPinId == OwnerPinB->GetPinId() && Connection.DestinationPath == PathB; return (SourceMatchesA && DestinationMatchesB) || (SourceMatchesB && DestinationMatchesA); };
280   Вызывает ConvertNode.GetConnections().RemoveAll(RemovePredicate)
281   Вызывает ConvertNode.MarkNodeRequiresSynchronization(__FUNCTION__, true)
282   Вызывает InvalidateConnectionViewModels()
```

<a id="sym-389472"></a>

## FNiagaraConvertNodeViewModel::DisconnectSockets::__anon51f1487d0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 272 · function

```
FNiagaraConvertNodeViewModel::DisconnectSockets::__anon51f1487d0302(FNiagaraConvertConnection& Connection)
```

Лямбда AST · строки 272–278

```
271 Захват лямбды — [&]
273 Объявляет — bool SourceMatchesA = Connection.SourcePinId == OwnerPinA->GetPinId() && Connection.SourcePath == PathA;
274 Объявляет — bool SourceMatchesB = Connection.SourcePinId == OwnerPinB->GetPinId() && Connection.SourcePath == PathB;
275 Объявляет — bool DestinationMatchesA = Connection.DestinationPinId == OwnerPinA->GetPinId() && Connection.DestinationPath == PathA;
276 Объявляет — bool DestinationMatchesB = Connection.DestinationPinId == OwnerPinB->GetPinId() && Connection.DestinationPath == PathB;
277 Возвращает (SourceMatchesA && DestinationMatchesB) || (SourceMatchesB && DestinationMatchesA)
```

<a id="sym-389473"></a>

## FNiagaraConvertNodeViewModel::RefreshPinViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 286 · function

```
void FNiagaraConvertNodeViewModel::RefreshPinViewModels()
```

AST · строки 286–319

```
288 Вызывает InputPinViewModels.Empty()
289 Вызывает OutputPinViewModels.Empty()
291 Объявляет — FPinCollectorArray InputPins;
292 Объявляет — FPinCollectorArray OutputPins;
293 Вызывает ConvertNode.GetInputPins(InputPins)
294 Вызывает ConvertNode.GetOutputPins(OutputPins)
296 Перебор — for (UEdGraphPin* InputPin : InputPins)
298   Если (InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticType || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryEnum || InputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticEnum)
303     Вызывает InputPinViewModels.Add(MakeShareable(new FNiagaraConvertPinViewModel(this->AsShared(), *InputPin)))
307 Перебор — for (UEdGraphPin* OutputPin : OutputPins)
309   Если (OutputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticType || OutputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryStaticEnum || OutputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryType || OutputPin->PinType.PinCategory == UEdGraphSchema_Niagara::PinCategoryEnum)
314     Вызывает OutputPinViewModels.Add(MakeShareable(new FNiagaraConvertPinViewModel(this->AsShared(), *OutputPin)))
318 Записывает в bPinViewModelsNeedRefresh значение false
```

<a id="sym-389474"></a>

## FNiagaraConvertNodeViewModel::InvalidateConnectionViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 321 · function

```
void FNiagaraConvertNodeViewModel::InvalidateConnectionViewModels()
```

Выполняет присваивание bConnectionViewModelsNewRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в bConnectionViewModelsNewRefresh значение true
```

<a id="sym-389475"></a>

## FNiagaraConvertNodeViewModel::RefreshConnectionViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 326 · function

```
void FNiagaraConvertNodeViewModel::RefreshConnectionViewModels()
```

AST · строки 326–349

```
328 Вызывает ConnectionViewModels.Empty()
330 Перебор — for (const FNiagaraConvertConnection& Connection : ConvertNode.GetConnections())
332   Объявляет — TSharedPtr<FNiagaraConvertPinSocketViewModel> SourceSocket = GetSocket(Connection.SourcePinId, Connection.SourcePath, EGPD_Input);
333   Объявляет — TSharedPtr<FNiagaraConvertPinSocketViewModel> DestinationSocket = GetSocket(Connection.DestinationPinId, Connection.DestinationPath, EGPD_Output);
334   Если (SourceSocket.IsValid() && DestinationSocket.IsValid())
336     Вызывает ConnectionViewModels.Add(MakeShareable(new FNiagaraConvertConnectionViewModel(SourceSocket.ToSharedRef(), DestinationSocket.ToSharedRef())))
338   Иначе
340     Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Invalid connection!")
348 Записывает в bConnectionViewModelsNewRefresh значение false
```

<a id="sym-389476"></a>

## GetSocketByPathRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 351 · function

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> GetSocketByPathRecursive(const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & SocketViewModels,const TArray<FName> & Path,int32 PathIndex)
```

AST · строки 351–369

```
353 Перебор — for (const TSharedRef<FNiagaraConvertPinSocketViewModel>& SocketViewModel : SocketViewModels)
355   Если (SocketViewModel->GetPath() == Path)
357     Возвращает SocketViewModel
359   Иначе
361     Объявляет — TSharedPtr<FNiagaraConvertPinSocketViewModel> ChildSocket = GetSocketByPathRecursive(SocketViewModel->GetChildSockets(), Path, PathIndex);
362     Если (ChildSocket.IsValid())
364       Возвращает ChildSocket
368 Возвращает TSharedPtr<FNiagaraConvertPinSocketViewModel>()
```

<a id="sym-389477"></a>

## FNiagaraConvertNodeViewModel::GetSocket

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 371 · function

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> FNiagaraConvertNodeViewModel::GetSocket(FGuid PinId,const TArray<FName> Path,EEdGraphPinDirection Direction)
```

AST · строки 371–395

```
373 Объявляет — const TArray<TSharedRef<FNiagaraConvertPinViewModel>> PinViewModels = Direction == EGPD_Input ? GetInputPinViewModels() : GetOutputPinViewModels();
377 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> PathPinViewModel;
378 Перебор — for (TSharedRef<FNiagaraConvertPinViewModel> PinViewModel : PinViewModels)
380   Если (PinViewModel->GetPinId() == PinId)
382     Записывает в PathPinViewModel значение PinViewModel
383     Выходит из ближайшего цикла или switch — break;
387 Если (PathPinViewModel.IsValid())
389   Возвращает GetSocketByPathRecursive(PathPinViewModel->GetSocketViewModels(), Path, 0)
391 Иначе
393   Возвращает TSharedPtr<FNiagaraConvertPinSocketViewModel>()
```

<a id="sym-389478"></a>

## FNiagaraConvertNodeViewModel::IsWiringShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 397 · function

```
bool FNiagaraConvertNodeViewModel::IsWiringShown() const
```

Возвращает результат ConvertNode.IsWiringShown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает ConvertNode.IsWiringShown()
```

<a id="sym-389479"></a>

## FNiagaraConvertNodeViewModel::RecordChildrenShowing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 402 · function

```
void FNiagaraConvertNodeViewModel::RecordChildrenShowing(bool bIsShowingChildren,FGuid PinId,const TArray<FName> & Path)
```

AST · строки 402–415

```
404 Объявляет — FNiagaraConvertPinRecord Record;
405 Записывает в Record.Path значение Path
406 Записывает в Record.PinId значение PinId
407 Если (bIsShowingChildren)
409   Вызывает ConvertNode.AddExpandedRecord(Record)
411 Иначе
413   Вызывает ConvertNode.RemoveExpandedRecord(Record)
```

<a id="sym-389480"></a>

## FNiagaraConvertNodeViewModel::AreChildrenShowing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.cpp, строка 417 · function

```
bool FNiagaraConvertNodeViewModel::AreChildrenShowing(FGuid PinId,const TArray<FName> & Path)
```

AST · строки 417–423

```
419 Объявляет — FNiagaraConvertPinRecord Record;
420 Записывает в Record.Path значение Path
421 Записывает в Record.PinId значение PinId
422 Возвращает ConvertNode.HasExpandedRecord(Record)
```

<a id="sym-389481"></a>

## FNiagaraConvertConnectionViewModel::FNiagaraConvertConnectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 21 · function

```
FNiagaraConvertConnectionViewModel::FNiagaraConvertConnectionViewModel(TSharedRef<FNiagaraConvertPinSocketViewModel> InSourceSocket,TSharedRef<FNiagaraConvertPinSocketViewModel> InDestinationSocket)
```

AST · строки 21–25

```
22 Инициализирует — : SourceSocket(InSourceSocket) , DestinationSocket(InDestinationSocket)
24 Пустое тело функции.
```

<a id="sym-389482"></a>

## FNiagaraConvertNodeViewModel::FNiagaraConvertNodeViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 32 · prototype

```
FNiagaraConvertNodeViewModel::FNiagaraConvertNodeViewModel(UNiagaraNodeConvert & InConvertNode)
```

[Разбор связанной реализации](symbols-0390.md#sym-389457)

<a id="sym-389483"></a>

## FNiagaraConvertNodeViewModel::GetInputPinViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 35 · prototype

```
const TArray<TSharedRef<FNiagaraConvertPinViewModel>> & FNiagaraConvertNodeViewModel::GetInputPinViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389458)

Комментарий исходника

```
Gets the view models for the input pins.
```

<a id="sym-389484"></a>

## FNiagaraConvertNodeViewModel::GetOutputPinViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 38 · prototype

```
const TArray<TSharedRef<FNiagaraConvertPinViewModel>> & FNiagaraConvertNodeViewModel::GetOutputPinViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389459)

Комментарий исходника

```
Gets the view models for the output pins.
```

<a id="sym-389485"></a>

## FNiagaraConvertNodeViewModel::GetConnectionViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 41 · prototype

```
const TArray<TSharedRef<FNiagaraConvertConnectionViewModel>> FNiagaraConvertNodeViewModel::GetConnectionViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389460)

Комментарий исходника

```
Gets the view models for the connections.
```

<a id="sym-389486"></a>

## FNiagaraConvertNodeViewModel::GetDraggedSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 44 · prototype

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> FNiagaraConvertNodeViewModel::GetDraggedSocketViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389461)

Комментарий исходника

```
Gets the view model for the currently dragged socket, if there is one.
```

<a id="sym-389487"></a>

## FNiagaraConvertNodeViewModel::SetDraggedSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 47 · prototype

```
void FNiagaraConvertNodeViewModel::SetDraggedSocketViewModel(TSharedPtr<FNiagaraConvertPinSocketViewModel> DraggedSocket)
```

[Разбор связанной реализации](symbols-0390.md#sym-389462)

Комментарий исходника

```
Sets the view model for the currently dragged socket.
```

<a id="sym-389488"></a>

## FNiagaraConvertNodeViewModel::CanConnectSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 50 · prototype

```
bool FNiagaraConvertNodeViewModel::CanConnectSockets(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketA,TSharedRef<FNiagaraConvertPinSocketViewModel> SocketB,FText & ConnectionMessage,bool & bIsWarningMessage)
```

[Разбор связанной реализации](symbols-0390.md#sym-389465)

Комментарий исходника

```
Determines whether two sockets can be connected giving a message about the connection.
```

<a id="sym-389489"></a>

## FNiagaraConvertNodeViewModel::ConnectSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 53 · prototype

```
void FNiagaraConvertNodeViewModel::ConnectSockets(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketA,TSharedRef<FNiagaraConvertPinSocketViewModel> SocketB)
```

[Разбор связанной реализации](symbols-0390.md#sym-389467)

Комментарий исходника

```
Connects two socket view models.
```

<a id="sym-389490"></a>

## FNiagaraConvertNodeViewModel::DisconnectSocket

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 56 · prototype

```
void FNiagaraConvertNodeViewModel::DisconnectSocket(TSharedRef<FNiagaraConvertPinSocketViewModel> Socket)
```

[Разбор связанной реализации](symbols-0390.md#sym-389469)

Комментарий исходника

```
Disconnects a socket from all other connected sockets.
```

<a id="sym-389491"></a>

## FNiagaraConvertNodeViewModel::DisconnectSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 59 · prototype

```
void FNiagaraConvertNodeViewModel::DisconnectSockets(TSharedRef<FNiagaraConvertPinSocketViewModel> SocketA,TSharedRef<FNiagaraConvertPinSocketViewModel> SocketB)
```

[Разбор связанной реализации](symbols-0390.md#sym-389471)

Комментарий исходника

```
Disconnects a socket from a specific socket.
```

<a id="sym-389492"></a>

## FNiagaraConvertNodeViewModel::IsSocketConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 62 · prototype

```
bool FNiagaraConvertNodeViewModel::IsSocketConnected(TSharedRef<const FNiagaraConvertPinSocketViewModel> Socket) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389463)

Комментарий исходника

```
Returns whether or not a socket is connected.
```

<a id="sym-389493"></a>

## FNiagaraConvertNodeViewModel::GetConnectedSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 65 · prototype

```
void FNiagaraConvertNodeViewModel::GetConnectedSockets(TSharedRef<const FNiagaraConvertPinSocketViewModel> Socket,TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & ConnectedSockets)
```

[Разбор связанной реализации](symbols-0390.md#sym-389464)

Комментарий исходника

```
Gets an array of sockets connected to a specific socket.
```

<a id="sym-389494"></a>

## FNiagaraConvertNodeViewModel::IsWiringShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 68 · prototype

```
bool FNiagaraConvertNodeViewModel::IsWiringShown() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389478)

Комментарий исходника

```
Do we show any of the switchboard UI?
```

<a id="sym-389495"></a>

## FNiagaraConvertNodeViewModel::RecordChildrenShowing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 71 · prototype

```
void FNiagaraConvertNodeViewModel::RecordChildrenShowing(bool bIsShowingChildren,FGuid PinId,const TArray<FName> & Path)
```

[Разбор связанной реализации](symbols-0390.md#sym-389479)

Комментарий исходника

```
Store off whether or not this socket is expanded.
```

<a id="sym-389496"></a>

## FNiagaraConvertNodeViewModel::AreChildrenShowing

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 74 · prototype

```
bool FNiagaraConvertNodeViewModel::AreChildrenShowing(FGuid PinId,const TArray<FName> & Path)
```

[Разбор связанной реализации](symbols-0390.md#sym-389480)

Комментарий исходника

```
Query whether or not htis socket is expanded.
```

<a id="sym-389497"></a>

## FNiagaraConvertNodeViewModel::RefreshPinViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 78 · prototype

```
void FNiagaraConvertNodeViewModel::RefreshPinViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389473)

Комментарий исходника

```
Rebuilds the pin view models.
```

<a id="sym-389498"></a>

## FNiagaraConvertNodeViewModel::InvalidateConnectionViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 81 · prototype

```
void FNiagaraConvertNodeViewModel::InvalidateConnectionViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389474)

Комментарий исходника

```
Marks the connection view models for rebuilding.
```

<a id="sym-389499"></a>

## FNiagaraConvertNodeViewModel::RefreshConnectionViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 84 · prototype

```
void FNiagaraConvertNodeViewModel::RefreshConnectionViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389475)

Комментарий исходника

```
Rebuilds the connection view models.
```

<a id="sym-389500"></a>

## FNiagaraConvertNodeViewModel::GetSocket

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertNodeViewModel.h, строка 87 · prototype

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> FNiagaraConvertNodeViewModel::GetSocket(FGuid PinId,const TArray<FName> Path,EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-0390.md#sym-389477)

Комментарий исходника

```
Gets a socket by it's pin id, path, and direction.
```

<a id="sym-389501"></a>

## FNiagaraConvertPinSocketViewModel::FNiagaraConvertPinSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 12 · function

```
FNiagaraConvertPinSocketViewModel::FNiagaraConvertPinSocketViewModel(TSharedRef<FNiagaraConvertPinViewModel> InOwnerPinViewModel,TSharedPtr<FNiagaraConvertPinSocketViewModel> InOwnerPinSocketViewModel,FName InName,FName InDisplayName,const FNiagaraTypeDefinition & InTypeDef,EEdGraphPinDirection InDirection,int32 InTypeTraversalDepth)
```

AST · строки 12–60

```
21 Записывает в OwnerPinViewModel значение InOwnerPinViewModel
22 Записывает в OwnerPinSocketViewModel значение InOwnerPinSocketViewModel
23 Записывает в Name значение InName
24 Записывает в DisplayName значение InDisplayName
25 Записывает в Direction значение InDirection
26 Записывает в TypeDefinition значение InTypeDef
27 Вызывает ConstructPathText()
28 Вызывает ConstructDisplayPathText()
29 Записывает в bIsConnectedNeedsRefresh значение true
30 Записывает в TypeTraversalDepth значение InTypeTraversalDepth
31 Записывает в bIsShowingChildren значение false
32 Записывает в AbsoluteConnectionPosition значение FVector2D(-FLT_MAX, -FLT_MAX)
33 Записывает в AbsoluteDragPosition значение FVector2D(-FLT_MAX, -FLT_MAX)
34 Если (TypeTraversalDepth <= 0)
36   Записывает в bIsSocketShown значение true
38 Иначе
40   Записывает в bIsSocketShown значение false
43 Записывает в ExpandedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Expanded")
44 Записывает в CollapsedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Collapsed")
47 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> ConvertVM = GetOwnerConvertNodeViewModel();
48 Если (ConvertVM->AreChildrenShowing(GetOwnerPinViewModel()->GetPinId(), GetPath()))
50   Записывает в bIsSocketShown значение true
51   Записывает в bIsShowingChildren значение true
52   Вызывает ExpandParents()
55 Объявляет — TSharedPtr<FNiagaraConvertPinSocketViewModel> Parent = GetOwnerPinSocketViewModel();
56 Если (Parent.IsValid() && Parent->bIsShowingChildren)
58   Записывает в bIsSocketShown значение true
```

<a id="sym-389502"></a>

## FNiagaraConvertPinSocketViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 62 · function

```
FName FNiagaraConvertPinSocketViewModel::GetName() const
```

AST · строки 62–65

```
64 Возвращает Name
```

<a id="sym-389503"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 67 · function

```
FName FNiagaraConvertPinSocketViewModel::GetDisplayName() const
```

AST · строки 67–70

```
69 Возвращает DisplayName
```

<a id="sym-389504"></a>

## FNiagaraConvertPinSocketViewModel::GetPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 72 · function

```
TArray<FName> FNiagaraConvertPinSocketViewModel::GetPath() const
```

AST · строки 72–87

```
74 Объявляет — TArray<FName> PathNames;
75 Объявляет — const FNiagaraConvertPinSocketViewModel* CurrentSocket = this;
76 Объявляет — int32 SocketLevel = TypeTraversalDepth;
77 Цикл с условием — while (CurrentSocket != nullptr)
79   Если (CurrentSocket->GetName() != FName()/* || TypeTraversalDepth == SocketLevel*/)
81     Вызывает PathNames.Insert(CurrentSocket->GetName(), 0)
83   Записывает в CurrentSocket значение CurrentSocket->GetOwnerPinSocketViewModel().Get()
84   Операция — SocketLevel--
86 Возвращает PathNames
```

<a id="sym-389505"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 89 · function

```
TArray<FName> FNiagaraConvertPinSocketViewModel::GetDisplayPath() const
```

AST · строки 89–104

```
91 Объявляет — TArray<FName> PathNames;
92 Объявляет — const FNiagaraConvertPinSocketViewModel* CurrentSocket = this;
93 Объявляет — int32 SocketLevel = TypeTraversalDepth;
94 Цикл с условием — while (CurrentSocket != nullptr)
96   Если (CurrentSocket->GetName() != FName() || TypeTraversalDepth == SocketLevel)
98     Вызывает PathNames.Insert(CurrentSocket->GetDisplayName(), 0)
100   Записывает в CurrentSocket значение CurrentSocket->GetOwnerPinSocketViewModel().Get()
101   Операция — SocketLevel--
103 Возвращает PathNames
```

<a id="sym-389506"></a>

## FNiagaraConvertPinSocketViewModel::GetPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 107 · function

```
FText FNiagaraConvertPinSocketViewModel::GetPathText() const
```

AST · строки 107–110

```
109 Возвращает PathText
```

<a id="sym-389507"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 112 · function

```
FText FNiagaraConvertPinSocketViewModel::GetDisplayPathText() const
```

AST · строки 112–115

```
114 Возвращает DisplayPathText
```

<a id="sym-389508"></a>

## FNiagaraConvertPinSocketViewModel::GetDirection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 117 · function

```
EEdGraphPinDirection FNiagaraConvertPinSocketViewModel::GetDirection() const
```

AST · строки 117–120

```
119 Возвращает Direction
```

<a id="sym-389509"></a>

## FNiagaraConvertPinSocketViewModel::GetIsConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 122 · function

```
bool FNiagaraConvertPinSocketViewModel::GetIsConnected() const
```

AST · строки 122–129

```
124 Если (bIsConnectedNeedsRefresh)
126   Вызывает RefreshIsConnected()
128 Возвращает bIsConnected
```

<a id="sym-389510"></a>

## FNiagaraConvertPinSocketViewModel::CanBeConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 131 · function

```
bool FNiagaraConvertPinSocketViewModel::CanBeConnected() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-389511"></a>

## FNiagaraConvertPinSocketViewModel::GetTypeDefinition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 136 · function

```
const FNiagaraTypeDefinition & FNiagaraConvertPinSocketViewModel::GetTypeDefinition() const
```

Границы Ctags · строки 136–139

```
138 Возвращает TypeDefinition
```

<a id="sym-389512"></a>

## FNiagaraConvertPinSocketViewModel::GetChildSlotMargin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 142 · function

```
FMargin FNiagaraConvertPinSocketViewModel::GetChildSlotMargin() const
```

AST · строки 142–145

```
144 Возвращает GetSocketVisibility() == EVisibility::Visible ? FMargin(0.0f, 0.0f, 0.0f, 5.0f) : FMargin()
```

<a id="sym-389513"></a>

## FNiagaraConvertPinSocketViewModel::GetSlotMargin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 147 · function

```
FMargin FNiagaraConvertPinSocketViewModel::GetSlotMargin() const
```

AST · строки 147–150

```
149 Возвращает GetSocketVisibility() == EVisibility::Visible ? FMargin(0.0f, 0.0f, 0.0f, 1.0f) : FMargin()
```

<a id="sym-389514"></a>

## FNiagaraConvertPinSocketViewModel::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 152 · function

```
FReply FNiagaraConvertPinSocketViewModel::ExpandButtonClicked()
```

AST · строки 152–163

```
154 Записывает в bIsShowingChildren значение !bIsShowingChildren
155 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> ConvertVM = GetOwnerConvertNodeViewModel();
156 Вызывает ConvertVM->RecordChildrenShowing(bIsShowingChildren, GetOwnerPinViewModel()->GetPinId(), GetPath())
158 Перебор — for (TSharedRef<FNiagaraConvertPinSocketViewModel>& ChildVM : ChildSockets)
160   Вызывает ChildVM->SetSocketShown(bIsShowingChildren)
162 Возвращает FReply::Handled()
```

<a id="sym-389515"></a>

## FNiagaraConvertPinSocketViewModel::OnMouseDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 165 · function

```
FReply FNiagaraConvertPinSocketViewModel::OnMouseDoubleClick(const FGeometry & Geom,const FPointerEvent & PtrEvent)
```

AST · строки 165–169

```
167 Вызывает ExpandButtonClicked()
168 Возвращает FReply::Handled()
```

<a id="sym-389516"></a>

## FNiagaraConvertPinSocketViewModel::SetSocketShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 171 · function

```
void FNiagaraConvertPinSocketViewModel::SetSocketShown(bool bInShown)
```

AST · строки 171–176

```
173 Записывает в bIsSocketShown значение bInShown
174 Вызывает CollapseChildren()
175 Вызывает ExpandParents()
```

<a id="sym-389517"></a>

## FNiagaraConvertPinSocketViewModel::CollapseChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 178 · function

```
void FNiagaraConvertPinSocketViewModel::CollapseChildren()
```

AST · строки 178–192

```
181 Если (bIsSocketShown == false && bIsShowingChildren == true)
183   Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> ConvertVM = GetOwnerConvertNodeViewModel();
184   Записывает в bIsShowingChildren значение bIsSocketShown
185   Вызывает ConvertVM->RecordChildrenShowing(bIsShowingChildren, GetOwnerPinViewModel()->GetPinId(), GetPath())
187   Перебор — for (TSharedRef<FNiagaraConvertPinSocketViewModel>& ChildVM : ChildSockets)
189     Вызывает ChildVM->SetSocketShown(bIsSocketShown)
```

<a id="sym-389518"></a>

## FNiagaraConvertPinSocketViewModel::ExpandParents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 194 · function

```
void FNiagaraConvertPinSocketViewModel::ExpandParents()
```

AST · строки 194–214

```
198 Если (bIsSocketShown == true)
200   Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> ConvertVM = GetOwnerConvertNodeViewModel();
201   Объявляет — TSharedPtr<FNiagaraConvertPinSocketViewModel> Parent = GetOwnerPinSocketViewModel();
202   Цикл с условием — while (Parent.IsValid())
204     Записывает в Parent->bIsSocketShown значение true
205     Если (Parent->bIsShowingChildren == false)
207       Записывает в Parent->bIsShowingChildren значение true
208       Вызывает ConvertVM->RecordChildrenShowing(Parent->bIsShowingChildren, Parent->GetOwnerPinViewModel()->GetPinId(), Parent->GetPath())
211     Записывает в Parent значение Parent->GetOwnerPinSocketViewModel()
```

<a id="sym-389519"></a>

## FNiagaraConvertPinSocketViewModel::GetExpansionBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 216 · function

```
const FSlateBrush * FNiagaraConvertPinSocketViewModel::GetExpansionBrush() const
```

AST · строки 216–226

```
218 Если (bIsShowingChildren)
220   Возвращает ExpandedImage
222 Иначе
224   Возвращает CollapsedImage
```

<a id="sym-389520"></a>

## FNiagaraConvertPinSocketViewModel::GetExpansionBrushVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 228 · function

```
EVisibility FNiagaraConvertPinSocketViewModel::GetExpansionBrushVisibility() const
```

AST · строки 228–231

```
230 Возвращает ChildSockets.Num() > 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-389521"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketPadding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 233 · function

```
FMargin FNiagaraConvertPinSocketViewModel::GetSocketPadding() const
```

Возвращает результат FMargin с аргументами 10 * TypeTraversalDepth, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FMargin(10 * TypeTraversalDepth, 0.0f, 0.0f, 0.0f)
```

<a id="sym-389522"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 238 · function

```
FText FNiagaraConvertPinSocketViewModel::GetDisplayNameText() const
```

Возвращает результат FText::FromName с аргументами DisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает FText::FromName(DisplayName)
```

<a id="sym-389523"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 243 · function

```
EVisibility FNiagaraConvertPinSocketViewModel::GetSocketVisibility() const
```

AST · строки 243–250

```
245 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> ConvertVM = GetOwnerConvertNodeViewModel();
247 Возвращает bIsSocketShown && ConvertVM->IsWiringShown() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-389524"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 252 · function

```
EVisibility FNiagaraConvertPinSocketViewModel::GetSocketIconVisibility() const
```

Возвращает результат GetSocketVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает GetSocketVisibility()
```

<a id="sym-389525"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 257 · function

```
EVisibility FNiagaraConvertPinSocketViewModel::GetSocketTextVisibility() const
```

Возвращает результат GetSocketVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает GetSocketVisibility()
```

<a id="sym-389526"></a>

## FNiagaraConvertPinSocketViewModel::GetAbsoluteConnectionPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 262 · function

```
FVector2D FNiagaraConvertPinSocketViewModel::GetAbsoluteConnectionPosition() const
```

AST · строки 262–265

```
264 Возвращает AbsoluteConnectionPosition
```

<a id="sym-389527"></a>

## FNiagaraConvertPinSocketViewModel::SetAbsoluteConnectionPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 267 · function

```
void FNiagaraConvertPinSocketViewModel::SetAbsoluteConnectionPosition(FVector2D Position)
```

Выполняет присваивание AbsoluteConnectionPosition из Position. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–270

```
269 Записывает в AbsoluteConnectionPosition значение Position
```

<a id="sym-389528"></a>

## FNiagaraConvertPinSocketViewModel::GetChildSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 272 · function

```
const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & FNiagaraConvertPinSocketViewModel::GetChildSockets() const
```

Границы Ctags · строки 272–275

```
274 Возвращает ChildSockets
```

<a id="sym-389529"></a>

## FNiagaraConvertPinSocketViewModel::SetChildSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 277 · function

```
void FNiagaraConvertPinSocketViewModel::SetChildSockets(const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & InChildSockets)
```

Выполняет присваивание ChildSockets из InChildSockets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в ChildSockets значение InChildSockets
```

<a id="sym-389530"></a>

## FNiagaraConvertPinSocketViewModel::GetOwnerPinSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 282 · function

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> FNiagaraConvertPinSocketViewModel::GetOwnerPinSocketViewModel() const
```

Возвращает результат OwnerPinSocketViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает OwnerPinSocketViewModel.Pin()
```

<a id="sym-389531"></a>

## FNiagaraConvertPinSocketViewModel::GetOwnerPinViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 287 · function

```
TSharedPtr<FNiagaraConvertPinViewModel> FNiagaraConvertPinSocketViewModel::GetOwnerPinViewModel() const
```

Возвращает результат OwnerPinViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает OwnerPinViewModel.Pin()
```

<a id="sym-389532"></a>

## FNiagaraConvertPinSocketViewModel::GetOwnerConvertNodeViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 292 · function

```
TSharedPtr<FNiagaraConvertNodeViewModel> FNiagaraConvertPinSocketViewModel::GetOwnerConvertNodeViewModel() const
```

AST · строки 292–300

```
294 Объявляет — TSharedPtr<FNiagaraConvertPinViewModel> PinnedOwnerPinViewModel = OwnerPinViewModel.Pin();
295 Если (PinnedOwnerPinViewModel.IsValid())
297   Возвращает PinnedOwnerPinViewModel->GetOwnerConvertNodeViewModel()
299 Возвращает TSharedPtr<FNiagaraConvertNodeViewModel>()
```

<a id="sym-389533"></a>

## FNiagaraConvertPinSocketViewModel::SetIsBeingDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 302 · function

```
void FNiagaraConvertPinSocketViewModel::SetIsBeingDragged(bool bInIsBeingDragged)
```

AST · строки 302–320

```
304 Записывает в bIsBeingDragged значение bInIsBeingDragged
305 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
306 Если (OwnerConvertNodeViewModel.IsValid())
308   Если (bIsBeingDragged)
310     Вызывает OwnerConvertNodeViewModel->SetDraggedSocketViewModel(this->AsShared())
312   Иначе
314     Если (OwnerConvertNodeViewModel->GetDraggedSocketViewModel().Get() == this)
316       Вызывает OwnerConvertNodeViewModel->SetDraggedSocketViewModel(TSharedPtr<FNiagaraConvertPinSocketViewModel>())
```

<a id="sym-389534"></a>

## FNiagaraConvertPinSocketViewModel::GetAbsoluteDragPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 322 · function

```
FVector2D FNiagaraConvertPinSocketViewModel::GetAbsoluteDragPosition() const
```

AST · строки 322–325

```
324 Возвращает AbsoluteDragPosition
```

<a id="sym-389535"></a>

## FNiagaraConvertPinSocketViewModel::SetAbsoluteDragPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 327 · function

```
void FNiagaraConvertPinSocketViewModel::SetAbsoluteDragPosition(FVector2D InAbsoluteDragPosition)
```

Выполняет присваивание AbsoluteDragPosition из InAbsoluteDragPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в AbsoluteDragPosition значение InAbsoluteDragPosition
```

<a id="sym-389536"></a>

## FNiagaraConvertPinSocketViewModel::CanConnect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 332 · function

```
bool FNiagaraConvertPinSocketViewModel::CanConnect(TSharedRef<FNiagaraConvertPinSocketViewModel> OtherSocket,FText & ConnectionMessage,bool & bMessageIsWarning)
```

AST · строки 332–345

```
334 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
335 Если (OwnerConvertNodeViewModel.IsValid())
337   Возвращает OwnerConvertNodeViewModel->CanConnectSockets(OtherSocket, this->AsShared(), ConnectionMessage, bMessageIsWarning)
339 Иначе
341   Записывает в bMessageIsWarning значение false
342   Записывает в ConnectionMessage значение LOCTEXT("InvalidSocketConnectionMessage", "Can not connect because socket is in an invalid state.")
343   Возвращает false
```

<a id="sym-389537"></a>

## FNiagaraConvertPinSocketViewModel::GetConnectedSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 347 · function

```
void FNiagaraConvertPinSocketViewModel::GetConnectedSockets(TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & ConnectedSockets)
```

AST · строки 347–354

```
349 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
350 Если (OwnerConvertNodeViewModel.IsValid())
352   Вызывает OwnerConvertNodeViewModel->GetConnectedSockets(this->AsShared(), ConnectedSockets)
```

<a id="sym-389538"></a>

## FNiagaraConvertPinSocketViewModel::Connect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 356 · function

```
void FNiagaraConvertPinSocketViewModel::Connect(TSharedRef<FNiagaraConvertPinSocketViewModel> OtherSocket)
```

AST · строки 356–369

```
358 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
359 Если (OwnerConvertNodeViewModel.IsValid())
361   Объявляет — FText ConnectionMessage;
362   Объявляет — bool bWarning = false;
363   Если (OwnerConvertNodeViewModel->CanConnectSockets(OtherSocket, this->AsShared(), ConnectionMessage, bWarning))
365     Вызывает OwnerConvertNodeViewModel->ConnectSockets(OtherSocket, this->AsShared())
366     Записывает в bIsConnectedNeedsRefresh значение true
```

<a id="sym-389539"></a>

## FNiagaraConvertPinSocketViewModel::DisconnectAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 371 · function

```
void FNiagaraConvertPinSocketViewModel::DisconnectAll()
```

AST · строки 371–379

```
373 Объявляет — FScopedTransaction DisconnectSpecificTransaction(LOCTEXT("DisconnectAllTransaction", "Break all inner links for pin."));
374 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
375 Если (OwnerConvertNodeViewModel.IsValid())
377   Вызывает OwnerConvertNodeViewModel->DisconnectSocket(this->AsShared())
```

<a id="sym-389540"></a>

## FNiagaraConvertPinSocketViewModel::DisconnectSpecific

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 381 · function

```
void FNiagaraConvertPinSocketViewModel::DisconnectSpecific(TSharedRef<FNiagaraConvertPinSocketViewModel> OtherSocket)
```

AST · строки 381–389

```
383 Объявляет — FScopedTransaction DisconnectSpecificTransaction(LOCTEXT("DisconnectSpecificTransaction", "Break specific inner link for pin."));
384 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
385 Если (OwnerConvertNodeViewModel.IsValid())
387   Вызывает OwnerConvertNodeViewModel->DisconnectSockets(this->AsShared(), OtherSocket)
```

<a id="sym-389541"></a>

## FNiagaraConvertPinSocketViewModel::ConstructPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 391 · function

```
void FNiagaraConvertPinSocketViewModel::ConstructPathText()
```

AST · строки 391–400

```
393 Объявляет — TArray<FName> PathNames = GetPath();
394 Объявляет — TArray<FString> PathStrings;
395 Перебор — for (const FName& PathName : PathNames)
397   Вызывает PathStrings.Add(PathName.ToString())
399 Записывает в PathText значение FText::FromString(FString::Join(PathStrings, TEXT(".")))
```

<a id="sym-389542"></a>

## FNiagaraConvertPinSocketViewModel::ConstructDisplayPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 402 · function

```
void FNiagaraConvertPinSocketViewModel::ConstructDisplayPathText()
```

AST · строки 402–414

```
404 Объявляет — TArray<FName> PathNames = GetDisplayPath();
405 Объявляет — TArray<FString> PathStrings;
406 Перебор — for (const FName& PathName : PathNames)
408   Если (PathName != FName())
410     Вызывает PathStrings.Add(PathName.ToString())
413 Записывает в DisplayPathText значение FText::FromString(FString::Join(PathStrings, TEXT(".")))
```

<a id="sym-389543"></a>

## FNiagaraConvertPinSocketViewModel::RefreshIsConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.cpp, строка 416 · function

```
void FNiagaraConvertPinSocketViewModel::RefreshIsConnected() const
```

AST · строки 416–420

```
418 Объявляет — TSharedPtr<FNiagaraConvertNodeViewModel> OwnerConvertNodeViewModel = GetOwnerConvertNodeViewModel();
419 Записывает в bIsConnected значение OwnerConvertNodeViewModel.IsValid() && OwnerConvertNodeViewModel->IsSocketConnected(this->AsShared())
```

<a id="sym-389544"></a>

## FNiagaraConvertPinSocketViewModel::FNiagaraConvertPinSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 22 · prototype

```
FNiagaraConvertPinSocketViewModel::FNiagaraConvertPinSocketViewModel(TSharedRef<FNiagaraConvertPinViewModel> InOwnerPinViewModel,TSharedPtr<FNiagaraConvertPinSocketViewModel> InOwnerPinSocketViewModel,FName InName,FName InDisplayName,const FNiagaraTypeDefinition & InTypeDef,EEdGraphPinDirection InDirection,int32 InTypeTraversalDepth)
```

[Разбор связанной реализации](symbols-0390.md#sym-389501)

<a id="sym-389545"></a>

## FNiagaraConvertPinSocketViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 32 · prototype

```
FName FNiagaraConvertPinSocketViewModel::GetName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389502)

Комментарий исходника

```
Gets the name of this socket which is the name of the property it represents.
```

<a id="sym-389546"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 35 · prototype

```
FName FNiagaraConvertPinSocketViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389503)

Комментарий исходника

```
Gets the display name of this socket which is the name of the property it represents
```

<a id="sym-389547"></a>

## FNiagaraConvertPinSocketViewModel::GetPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 38 · prototype

```
TArray<FName> FNiagaraConvertPinSocketViewModel::GetPath() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389504)

Комментарий исходника

```
Gets the path to this socket from the pin using the socket names.
```

<a id="sym-389548"></a>

## FNiagaraConvertPinSocketViewModel::GetPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 41 · prototype

```
FText FNiagaraConvertPinSocketViewModel::GetPathText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389506)

Комментарий исходника

```
Gets the path to this socket at text.
```

<a id="sym-389549"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayPath

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 44 · prototype

```
TArray<FName> FNiagaraConvertPinSocketViewModel::GetDisplayPath() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389505)

Комментарий исходника

```
Gets the display path to this socket from the pin using the socket display names.
```

<a id="sym-389550"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 47 · prototype

```
FText FNiagaraConvertPinSocketViewModel::GetDisplayPathText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389507)

Комментарий исходника

```
Gets the display path to this socket at text.
```

<a id="sym-389551"></a>

## FNiagaraConvertPinSocketViewModel::GetDirection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 50 · prototype

```
EEdGraphPinDirection FNiagaraConvertPinSocketViewModel::GetDirection() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389508)

Комментарий исходника

```
Gets the direction of this socket.
```

<a id="sym-389552"></a>

## FNiagaraConvertPinSocketViewModel::GetIsConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 53 · prototype

```
bool FNiagaraConvertPinSocketViewModel::GetIsConnected() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389509)

Комментарий исходника

```
Gets whether or not this socket is connected.
```

<a id="sym-389553"></a>

## FNiagaraConvertPinSocketViewModel::CanBeConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 56 · prototype

```
bool FNiagaraConvertPinSocketViewModel::CanBeConnected() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389510)

Комментарий исходника

```
Gets whether or not this socket can be connected.
```

<a id="sym-389554"></a>

## FNiagaraConvertPinSocketViewModel::GetTypeDefinition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 59 · prototype

```
const FNiagaraTypeDefinition & FNiagaraConvertPinSocketViewModel::GetTypeDefinition() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389511)

Комментарий исходника

```
Get the type associated with this pin.
```

<a id="sym-389555"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 62 · prototype

```
EVisibility FNiagaraConvertPinSocketViewModel::GetSocketIconVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389524)

Комментарий исходника

```
Gets the visibility of the connection icon for this socket.
```

<a id="sym-389556"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 65 · prototype

```
EVisibility FNiagaraConvertPinSocketViewModel::GetSocketTextVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389525)

Комментарий исходника

```
Gets the visibility of the connection text for this socket.
```

<a id="sym-389557"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 68 · prototype

```
EVisibility FNiagaraConvertPinSocketViewModel::GetSocketVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389523)

Комментарий исходника

```
Gets the visibility of the socket overall.
```

<a id="sym-389558"></a>

## FNiagaraConvertPinSocketViewModel::GetAbsoluteConnectionPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 71 · prototype

```
FVector2D FNiagaraConvertPinSocketViewModel::GetAbsoluteConnectionPosition() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389526)

Комментарий исходника

```
Gets the connection position for this socket in absolute coordinate space.
```

<a id="sym-389559"></a>

## FNiagaraConvertPinSocketViewModel::SetAbsoluteConnectionPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 74 · prototype

```
void FNiagaraConvertPinSocketViewModel::SetAbsoluteConnectionPosition(FVector2D Position)
```

[Разбор связанной реализации](symbols-0390.md#sym-389527)

Комментарий исходника

```
Sets the connection position for this socket in absolute coordinate space.
```

<a id="sym-389560"></a>

## FNiagaraConvertPinSocketViewModel::GetChildSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 77 · prototype

```
const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & FNiagaraConvertPinSocketViewModel::GetChildSockets() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389528)

Комментарий исходника

```
Gets the child sockets for this socket.
```

<a id="sym-389561"></a>

## FNiagaraConvertPinSocketViewModel::SetChildSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 80 · prototype

```
void FNiagaraConvertPinSocketViewModel::SetChildSockets(const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & InChildSockets)
```

[Разбор связанной реализации](symbols-0390.md#sym-389529)

Комментарий исходника

```
Sets the child sockets for this socket.
```

<a id="sym-389562"></a>

## FNiagaraConvertPinSocketViewModel::GetOwnerPinSocketViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 84 · prototype

```
TSharedPtr<FNiagaraConvertPinSocketViewModel> FNiagaraConvertPinSocketViewModel::GetOwnerPinSocketViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389530)

Комментарий исходника

```
Gets the view model for this socket that owns this socket view model.  May be null if this
is a root socket.
```

<a id="sym-389563"></a>

## FNiagaraConvertPinSocketViewModel::GetOwnerPinViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 87 · prototype

```
TSharedPtr<FNiagaraConvertPinViewModel> FNiagaraConvertPinSocketViewModel::GetOwnerPinViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389531)

Комментарий исходника

```
Gets the view model for the pin that owns this socket view model.
```

<a id="sym-389564"></a>

## FNiagaraConvertPinSocketViewModel::GetOwnerConvertNodeViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 90 · prototype

```
TSharedPtr<FNiagaraConvertNodeViewModel> FNiagaraConvertPinSocketViewModel::GetOwnerConvertNodeViewModel() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389532)

Комментарий исходника

```
Gets the view model for the convert node that owns the pin that owns this socket view model.
```

<a id="sym-389565"></a>

## FNiagaraConvertPinSocketViewModel::SetIsBeingDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 93 · prototype

```
void FNiagaraConvertPinSocketViewModel::SetIsBeingDragged(bool bInIsBeingDragged)
```

[Разбор связанной реализации](symbols-0390.md#sym-389533)

Комментарий исходника

```
Sets whether or not this socket is being dragged.
```

<a id="sym-389566"></a>

## FNiagaraConvertPinSocketViewModel::GetAbsoluteDragPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 96 · prototype

```
FVector2D FNiagaraConvertPinSocketViewModel::GetAbsoluteDragPosition() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389534)

Комментарий исходника

```
Gets the absolute position of this socket when it is being dragged.
```

<a id="sym-389567"></a>

## FNiagaraConvertPinSocketViewModel::SetAbsoluteDragPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 99 · prototype

```
void FNiagaraConvertPinSocketViewModel::SetAbsoluteDragPosition(FVector2D InAbsoluteDragPosition)
```

[Разбор связанной реализации](symbols-0390.md#sym-389535)

Комментарий исходника

```
Sets the absolute position of this socket when it is being dragged.
```

<a id="sym-389568"></a>

## FNiagaraConvertPinSocketViewModel::CanConnect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 102 · prototype

```
bool FNiagaraConvertPinSocketViewModel::CanConnect(TSharedRef<FNiagaraConvertPinSocketViewModel> OtherSocket,FText & ConnectionMessage,bool & bMessageIsWarning)
```

[Разбор связанной реализации](symbols-0390.md#sym-389536)

Комментарий исходника

```
Gets whether or not this socket can be connected to another socket and provides a message about the connection.
```

<a id="sym-389569"></a>

## FNiagaraConvertPinSocketViewModel::GetConnectedSockets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 105 · prototype

```
void FNiagaraConvertPinSocketViewModel::GetConnectedSockets(TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & ConnectedSockets)
```

[Разбор связанной реализации](symbols-0390.md#sym-389537)

Комментарий исходника

```
Gets all sockets which are connected to this socket.
```

<a id="sym-389570"></a>

## FNiagaraConvertPinSocketViewModel::Connect

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 108 · prototype

```
void FNiagaraConvertPinSocketViewModel::Connect(TSharedRef<FNiagaraConvertPinSocketViewModel> OtherSocket)
```

[Разбор связанной реализации](symbols-0390.md#sym-389538)

Комментарий исходника

```
Connects this socket to another socket.
```

<a id="sym-389571"></a>

## FNiagaraConvertPinSocketViewModel::DisconnectAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 111 · prototype

```
void FNiagaraConvertPinSocketViewModel::DisconnectAll()
```

[Разбор связанной реализации](symbols-0390.md#sym-389539)

Комментарий исходника

```
Disconnects all connections to this socket.
```

<a id="sym-389572"></a>

## FNiagaraConvertPinSocketViewModel::DisconnectSpecific

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 114 · prototype

```
void FNiagaraConvertPinSocketViewModel::DisconnectSpecific(TSharedRef<FNiagaraConvertPinSocketViewModel> OtherSocket)
```

[Разбор связанной реализации](symbols-0390.md#sym-389540)

Комментарий исходника

```
Disconnects this socket for a specific socket.
```

<a id="sym-389573"></a>

## FNiagaraConvertPinSocketViewModel::GetChildSlotMargin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 117 · prototype

```
FMargin FNiagaraConvertPinSocketViewModel::GetChildSlotMargin() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389512)

Комментарий исходника

```
Margin for the child slot.
```

<a id="sym-389574"></a>

## FNiagaraConvertPinSocketViewModel::GetSlotMargin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 120 · prototype

```
FMargin FNiagaraConvertPinSocketViewModel::GetSlotMargin() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389513)

Комментарий исходника

```
Margin for the overall slot.
```

<a id="sym-389575"></a>

## FNiagaraConvertPinSocketViewModel::ExpandButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 123 · prototype

```
FReply FNiagaraConvertPinSocketViewModel::ExpandButtonClicked()
```

[Разбор связанной реализации](symbols-0390.md#sym-389514)

Комментарий исходника

```
Toggles expansion of children.
```

<a id="sym-389576"></a>

## FNiagaraConvertPinSocketViewModel::OnMouseDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 126 · prototype

```
FReply FNiagaraConvertPinSocketViewModel::OnMouseDoubleClick(const FGeometry & Geom,const FPointerEvent & PtrEvent)
```

[Разбор связанной реализации](symbols-0390.md#sym-389515)

Комментарий исходника

```
Meant to toggle expansion of children.
```

<a id="sym-389577"></a>

## FNiagaraConvertPinSocketViewModel::GetExpansionBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 129 · prototype

```
const FSlateBrush * FNiagaraConvertPinSocketViewModel::GetExpansionBrush() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389519)

Комментарий исходника

```
Get which brush we should show Expanded/Collapsed?
```

<a id="sym-389578"></a>

## FNiagaraConvertPinSocketViewModel::GetExpansionBrushVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 132 · prototype

```
EVisibility FNiagaraConvertPinSocketViewModel::GetExpansionBrushVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389520)

Комментарий исходника

```
Get whether or not to show the expansion brush
```

<a id="sym-389579"></a>

## FNiagaraConvertPinSocketViewModel::GetSocketPadding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 135 · prototype

```
FMargin FNiagaraConvertPinSocketViewModel::GetSocketPadding() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389521)

Комментарий исходника

```
Get the spacing based on tree level
```

<a id="sym-389580"></a>

## FNiagaraConvertPinSocketViewModel::GetDisplayNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 138 · prototype

```
FText FNiagaraConvertPinSocketViewModel::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389522)

Комментарий исходника

```
Get this socket's display name (non-hierarchical)
```

<a id="sym-389581"></a>

## FNiagaraConvertPinSocketViewModel::SetSocketShown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 141 · prototype

```
void FNiagaraConvertPinSocketViewModel::SetSocketShown(bool bInShown)
```

[Разбор связанной реализации](symbols-0390.md#sym-389516)

Комментарий исходника

```
Helper to show this socket and handle making children and parents align.
```

<a id="sym-389582"></a>

## FNiagaraConvertPinSocketViewModel::ConstructPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 145 · prototype

```
void FNiagaraConvertPinSocketViewModel::ConstructPathText()
```

[Разбор связанной реализации](symbols-0390.md#sym-389541)

Комментарий исходника

```
Builds text representing the path to this socket from it's owning pin.
```

<a id="sym-389583"></a>

## FNiagaraConvertPinSocketViewModel::ConstructDisplayPathText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 148 · prototype

```
void FNiagaraConvertPinSocketViewModel::ConstructDisplayPathText()
```

[Разбор связанной реализации](symbols-0390.md#sym-389542)

Комментарий исходника

```
Builds text representing the display path to this socket from it's owning pin.
```

<a id="sym-389584"></a>

## FNiagaraConvertPinSocketViewModel::RefreshIsConnected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 151 · prototype

```
void FNiagaraConvertPinSocketViewModel::RefreshIsConnected() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389543)

Комментарий исходника

```
Refreshes whether or not this pin is connected.
```

<a id="sym-389585"></a>

## FNiagaraConvertPinSocketViewModel::ExpandParents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 154 · prototype

```
void FNiagaraConvertPinSocketViewModel::ExpandParents()
```

[Разбор связанной реализации](symbols-0390.md#sym-389518)

Комментарий исходника

```
Make all the parents expanded.
```

<a id="sym-389586"></a>

## FNiagaraConvertPinSocketViewModel::CollapseChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinSocketViewModel.h, строка 157 · prototype

```
void FNiagaraConvertPinSocketViewModel::CollapseChildren()
```

[Разбор связанной реализации](symbols-0390.md#sym-389517)

Комментарий исходника

```
Make all of the children hidden.
```

<a id="sym-389587"></a>

## FNiagaraConvertPinViewModel::FNiagaraConvertPinViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 10 · function

```
FNiagaraConvertPinViewModel::FNiagaraConvertPinViewModel(TSharedRef<FNiagaraConvertNodeViewModel> InOwnerConvertNodeViewModel,UEdGraphPin & InGraphPin)
```

AST · строки 10–15

```
11 Инициализирует — : OwnerConvertNodeViewModel(InOwnerConvertNodeViewModel) , GraphPin(InGraphPin) , bSocketViewModelsNeedRefresh(true)
14 Пустое тело функции.
```

<a id="sym-389588"></a>

## FNiagaraConvertPinViewModel::GetPinId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 17 · function

```
FGuid FNiagaraConvertPinViewModel::GetPinId() const
```

AST · строки 17–20

```
19 Возвращает GraphPin.PinId
```

<a id="sym-389589"></a>

## FNiagaraConvertPinViewModel::GetGraphPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 22 · function

```
UEdGraphPin & FNiagaraConvertPinViewModel::GetGraphPin()
```

Границы Ctags · строки 22–25

```
24 Возвращает GraphPin
```

<a id="sym-389590"></a>

## FNiagaraConvertPinViewModel::GetSocketViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 27 · function

```
const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & FNiagaraConvertPinViewModel::GetSocketViewModels()
```

Границы Ctags · строки 27–34

```
29 Если (bSocketViewModelsNeedRefresh)
31   Вызывает RefreshSocketViewModels()
33 Возвращает SocketViewModels
```

<a id="sym-389591"></a>

## FNiagaraConvertPinViewModel::GetOwnerConvertNodeViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 36 · function

```
TSharedPtr<FNiagaraConvertNodeViewModel> FNiagaraConvertPinViewModel::GetOwnerConvertNodeViewModel()
```

Возвращает результат OwnerConvertNodeViewModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает OwnerConvertNodeViewModel.Pin()
```

<a id="sym-389592"></a>

## GenerateSocketViewModelsRecursive

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 41 · function

```
void GenerateSocketViewModelsRecursive(const UEdGraphSchema_Niagara * Schema,TSharedPtr<FNiagaraConvertNodeViewModel> NodeViewModel,TSharedRef<FNiagaraConvertPinViewModel> OwnerPinViewModel,TSharedPtr<FNiagaraConvertPinSocketViewModel> OwnerPinSocketViewModel,EEdGraphPinDirection Direction,const FNiagaraTypeDefinition & TypeDef,TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & SocketViewModels,int32 TypeTraversalDepth=0)
```

AST · строки 41–112

```
43 Объявляет — int32 NumProperties = 0;
44 Объявляет — int32 NumStructProperties = 0;
45 Объявляет — const UStruct* Struct = TypeDef.GetStruct();
46 Цикл — for (TFieldIterator<FProperty> PropertyIterator(Struct); PropertyIterator; ++PropertyIterator)
48   Объявляет — FProperty* Property = *PropertyIterator;
49   Если (Property != nullptr)
51     Операция — NumProperties++
52     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
53     Если (StructProperty != nullptr)
55       Операция — NumStructProperties++
63 Объявляет — bool bAddedValueParent = false;
64 Если (TypeTraversalDepth == 0 && NumProperties > 1)
66   Объявляет — UEdGraphPin& Pin = OwnerPinViewModel->GetGraphPin();
67   Объявляет — FName Name = FName();
68   Объявляет — FName DisplayName = TEXT("Value");
70   Объявляет — TSharedRef<FNiagaraConvertPinSocketViewModel> SocketViewModel = MakeShareable(new FNiagaraConvertPinSocketViewModel(OwnerPinViewModel, OwnerPinSocketViewModel, Name, DisplayName, TypeDef, Direction, TypeTraversalDepth));
71   Вызывает SocketViewModels.Add(SocketViewModel)
72   Записывает в OwnerPinSocketViewModel значение SocketViewModel
73   Записывает в bAddedValueParent значение true
74   Операция — TypeTraversalDepth++
77 Объявляет — TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> OwnerChildSocketViewModels;
80 Цикл — for (TFieldIterator<FProperty> PropertyIterator(Struct); PropertyIterator; ++PropertyIterator)
82   Объявляет — FProperty* Property = *PropertyIterator;
83   Если (Schema->IsValidNiagaraPropertyType(Property))
85     Объявляет — FNiagaraTypeDefinition ChildTypeDef = Schema->GetTypeDefForProperty(Property);
86     Объявляет — TSharedRef<FNiagaraConvertPinSocketViewModel> SocketViewModel = MakeShareable(new FNiagaraConvertPinSocketViewModel(OwnerPinViewModel, OwnerPinSocketViewModel, Property->GetFName(), FName(*Property->GetDisplayNameText().ToString()), ChildTypeDef, Direction, TypeTraversalDepth));
88     Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
89     Если (StructProperty != nullptr)
91       Объявляет — TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> ChildSocketViewModels;
92       Вызывает GenerateSocketViewModelsRecursive(Schema, NodeViewModel, OwnerPinViewModel, SocketViewModel, Direction, ChildTypeDef, ChildSocketViewModels, TypeTraversalDepth + 1)
93       Вызывает SocketViewModel->SetChildSockets(ChildSocketViewModels)
96     Если (bAddedValueParent)
98       Вызывает OwnerChildSocketViewModels.Add(SocketViewModel)
100     Иначе
102       Вызывает SocketViewModels.Add(SocketViewModel)
108 Если (bAddedValueParent)
110   Вызывает OwnerPinSocketViewModel->SetChildSockets(OwnerChildSocketViewModels)
```

<a id="sym-389593"></a>

## FNiagaraConvertPinViewModel::RefreshSocketViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.cpp, строка 114 · function

```
void FNiagaraConvertPinViewModel::RefreshSocketViewModels()
```

AST · строки 114–120

```
116 Вызывает SocketViewModels.Empty()
117 Объявляет — const UEdGraphSchema_Niagara* Schema = Cast<UEdGraphSchema_Niagara>(GraphPin.GetSchema());
118 Вызывает GenerateSocketViewModelsRecursive(Schema, GetOwnerConvertNodeViewModel(), this->AsShared(), TSharedPtr<FNiagaraConvertPinSocketViewModel>(), GraphPin.Direction, Schema->PinToTypeDefinition(&GraphPin), SocketViewModels)
119 Записывает в bSocketViewModelsNeedRefresh значение false
```

<a id="sym-389594"></a>

## FNiagaraConvertPinViewModel::FNiagaraConvertPinViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.h, строка 14 · prototype

```
FNiagaraConvertPinViewModel::FNiagaraConvertPinViewModel(TSharedRef<FNiagaraConvertNodeViewModel> InOwnerConvertNodeViewModel,UEdGraphPin & InGraphPin)
```

[Разбор связанной реализации](symbols-0390.md#sym-389587)

<a id="sym-389595"></a>

## FNiagaraConvertPinViewModel::GetPinId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.h, строка 17 · prototype

```
FGuid FNiagaraConvertPinViewModel::GetPinId() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389588)

Комментарий исходника

```
Gets the id for the pin.
```

<a id="sym-389596"></a>

## FNiagaraConvertPinViewModel::GetGraphPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.h, строка 20 · prototype

```
UEdGraphPin & FNiagaraConvertPinViewModel::GetGraphPin()
```

[Разбор связанной реализации](symbols-0390.md#sym-389589)

Комментарий исходника

```
Gets the graph pin which is represented by this view model.
```

<a id="sym-389597"></a>

## FNiagaraConvertPinViewModel::GetSocketViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.h, строка 23 · prototype

```
const TArray<TSharedRef<FNiagaraConvertPinSocketViewModel>> & FNiagaraConvertPinViewModel::GetSocketViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389590)

Комментарий исходника

```
Gets the root socket view models for the socket tree which represents the properties on the type this pin represents.
```

<a id="sym-389598"></a>

## FNiagaraConvertPinViewModel::GetOwnerConvertNodeViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.h, строка 26 · prototype

```
TSharedPtr<FNiagaraConvertNodeViewModel> FNiagaraConvertPinViewModel::GetOwnerConvertNodeViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389591)

Комментарий исходника

```
Gets the convert node view model which owns this pin view model.
```

<a id="sym-389599"></a>

## FNiagaraConvertPinViewModel::RefreshSocketViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraConvertPinViewModel.h, строка 30 · prototype

```
void FNiagaraConvertPinViewModel::RefreshSocketViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389593)

Комментарий исходника

```
Rebuilds the socket view models.
```

<a id="sym-389600"></a>

## FNiagaraCurveSelectionTreeNodeDataId::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 34 · function

```
bool FNiagaraCurveSelectionTreeNodeDataId::operator ==(const FNiagaraCurveSelectionTreeNodeDataId & Other) const
```

AST · строки 34–39

```
36 Возвращает UniqueName == Other.UniqueName && Guid == Other.Guid && Object == Other.Object
```

<a id="sym-389601"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 41 · function

```
FNiagaraCurveSelectionTreeNodeDataId FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName(FName UniqueName)
```

AST · строки 41–46

```
43 Объявляет — FNiagaraCurveSelectionTreeNodeDataId Identifier;
44 Записывает в Identifier.UniqueName значение UniqueName
45 Возвращает Identifier
```

<a id="sym-389602"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FromGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 48 · function

```
FNiagaraCurveSelectionTreeNodeDataId FNiagaraCurveSelectionTreeNodeDataId::FromGuid(FGuid Guid)
```

AST · строки 48–53

```
50 Объявляет — FNiagaraCurveSelectionTreeNodeDataId Identifier;
51 Записывает в Identifier.Guid значение Guid
52 Возвращает Identifier
```

<a id="sym-389603"></a>

## FNiagaraCurveSelectionTreeNodeDataId::FromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 55 · function

```
FNiagaraCurveSelectionTreeNodeDataId FNiagaraCurveSelectionTreeNodeDataId::FromObject(UObject * Object)
```

AST · строки 55–60

```
57 Объявляет — FNiagaraCurveSelectionTreeNodeDataId Identifier;
58 Записывает в Identifier.Object значение Object
59 Возвращает Identifier
```

<a id="sym-389604"></a>

## FNiagaraCurveSelectionTreeNode::FNiagaraCurveSelectionTreeNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 62 · function

```
FNiagaraCurveSelectionTreeNode::FNiagaraCurveSelectionTreeNode()
```

AST · строки 62–71

```
63 Инициализирует — : NodeUniqueId(FGuid::NewGuid()) , CurveDataInterface(nullptr) , Curve(nullptr) , bIsParameter(false) , bShowInTree(false) , bIsExpanded(false) , bIsEnabled(true)
70 Пустое тело функции.
```

<a id="sym-389605"></a>

## FNiagaraCurveSelectionTreeNode::GetNodeUniqueId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 73 · function

```
FGuid FNiagaraCurveSelectionTreeNode::GetNodeUniqueId() const
```

AST · строки 73–76

```
75 Возвращает NodeUniqueId
```

<a id="sym-389606"></a>

## FNiagaraCurveSelectionTreeNode::GetDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 78 · function

```
const FNiagaraCurveSelectionTreeNodeDataId & FNiagaraCurveSelectionTreeNode::GetDataId() const
```

Границы Ctags · строки 78–81

```
80 Возвращает DataId
```

<a id="sym-389607"></a>

## FNiagaraCurveSelectionTreeNode::SetDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 83 · function

```
void FNiagaraCurveSelectionTreeNode::SetDataId(const FNiagaraCurveSelectionTreeNodeDataId & InDataId)
```

Выполняет присваивание DataId из InDataId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в DataId значение InDataId
```

<a id="sym-389608"></a>

## FNiagaraCurveSelectionTreeNode::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 88 · function

```
FText FNiagaraCurveSelectionTreeNode::GetDisplayName() const
```

AST · строки 88–91

```
90 Возвращает DisplayName
```

<a id="sym-389609"></a>

## FNiagaraCurveSelectionTreeNode::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 93 · function

```
void FNiagaraCurveSelectionTreeNode::SetDisplayName(FText InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в DisplayName значение InDisplayName
```

<a id="sym-389610"></a>

## FNiagaraCurveSelectionTreeNode::GetSecondDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 98 · function

```
FText FNiagaraCurveSelectionTreeNode::GetSecondDisplayName() const
```

AST · строки 98–101

```
100 Возвращает SecondDisplayName
```

<a id="sym-389611"></a>

## FNiagaraCurveSelectionTreeNode::SetSecondDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 103 · function

```
void FNiagaraCurveSelectionTreeNode::SetSecondDisplayName(FText InSecondDisplayName)
```

Выполняет присваивание SecondDisplayName из InSecondDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в SecondDisplayName значение InSecondDisplayName
```

<a id="sym-389612"></a>

## FNiagaraCurveSelectionTreeNode::GetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 108 · function

```
FText FNiagaraCurveSelectionTreeNode::GetToolTipText() const
```

AST · строки 108–111

```
110 Возвращает ToolTipText
```

<a id="sym-389613"></a>

## FNiagaraCurveSelectionTreeNode::SetToolTipText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 113 · function

```
void FNiagaraCurveSelectionTreeNode::SetToolTipText(FText InToolTipText)
```

Выполняет присваивание ToolTipText из InToolTipText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в ToolTipText значение InToolTipText
```

<a id="sym-389614"></a>

## FNiagaraCurveSelectionTreeNode::GetStyleMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 118 · function

```
ENiagaraCurveSelectionNodeStyleMode FNiagaraCurveSelectionTreeNode::GetStyleMode() const
```

AST · строки 118–121

```
120 Возвращает StyleMode
```

<a id="sym-389615"></a>

## FNiagaraCurveSelectionTreeNode::GetExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 123 · function

```
FName FNiagaraCurveSelectionTreeNode::GetExecutionCategory() const
```

AST · строки 123–126

```
125 Возвращает ExecutionCategory
```

<a id="sym-389616"></a>

## FNiagaraCurveSelectionTreeNode::GetExecutionSubcategory

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 128 · function

```
FName FNiagaraCurveSelectionTreeNode::GetExecutionSubcategory() const
```

AST · строки 128–131

```
130 Возвращает ExecutionSubcategory
```

<a id="sym-389617"></a>

## FNiagaraCurveSelectionTreeNode::GetIsParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 133 · function

```
bool FNiagaraCurveSelectionTreeNode::GetIsParameter() const
```

AST · строки 133–136

```
135 Возвращает bIsParameter
```

<a id="sym-389618"></a>

## FNiagaraCurveSelectionTreeNode::SetStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 138 · function

```
void FNiagaraCurveSelectionTreeNode::SetStyle(ENiagaraCurveSelectionNodeStyleMode InStyleMode,FName InExecutionCategory,FName InExecutionSubcategory,bool bInIsParameter)
```

AST · строки 138–144

```
140 Записывает в StyleMode значение InStyleMode
141 Записывает в ExecutionCategory значение InExecutionCategory
142 Записывает в ExecutionSubcategory значение InExecutionSubcategory
143 Записывает в bIsParameter значение bInIsParameter
```

<a id="sym-389619"></a>

## FNiagaraCurveSelectionTreeNode::GetParent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 146 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> FNiagaraCurveSelectionTreeNode::GetParent() const
```

Возвращает результат ParentWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает ParentWeak.Pin()
```

<a id="sym-389620"></a>

## FNiagaraCurveSelectionTreeNode::SetParent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 151 · function

```
void FNiagaraCurveSelectionTreeNode::SetParent(TSharedPtr<FNiagaraCurveSelectionTreeNode> InParent)
```

Выполняет присваивание ParentWeak из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в ParentWeak значение InParent
```

<a id="sym-389621"></a>

## FNiagaraCurveSelectionTreeNode::GetChildNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 156 · function

```
const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & FNiagaraCurveSelectionTreeNode::GetChildNodes() const
```

Границы Ctags · строки 156–159

```
158 Возвращает ChildNodes
```

<a id="sym-389622"></a>

## FNiagaraCurveSelectionTreeNode::SetChildNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 161 · function

```
void FNiagaraCurveSelectionTreeNode::SetChildNodes(const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> InChildNodes)
```

AST · строки 161–172

```
163 Перебор — for (TSharedRef<FNiagaraCurveSelectionTreeNode> ChildNode : ChildNodes)
165   Вызывает ChildNode->SetParent(TSharedPtr<FNiagaraCurveSelectionTreeNode>())
167 Записывает в ChildNodes значение InChildNodes
168 Перебор — for (TSharedRef<FNiagaraCurveSelectionTreeNode> ChildNode : ChildNodes)
170   Вызывает ChildNode->SetParent(this->AsShared())
```

<a id="sym-389623"></a>

## FNiagaraCurveSelectionTreeNode::FindNodeWithDataId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 174 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & Nodes,FNiagaraCurveSelectionTreeNodeDataId DataId)
```

AST · строки 174–180

```
176 Объявляет — const TSharedRef<FNiagaraCurveSelectionTreeNode>* NodeWithDataIdPtr = Nodes.FindByPredicate( [&DataId](const TSharedRef<FNiagaraCurveSelectionTreeNode>& Node) { return Node.Get().GetDataId() == DataId; });
179 Возвращает NodeWithDataIdPtr != nullptr ? *NodeWithDataIdPtr : TSharedPtr<FNiagaraCurveSelectionTreeNode>()
```

<a id="sym-389624"></a>

## FNiagaraCurveSelectionTreeNode::FindNodeWithDataId::__anonfaeb68210102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 177 · function

```
FNiagaraCurveSelectionTreeNode::FindNodeWithDataId::__anonfaeb68210102(const TSharedRef<FNiagaraCurveSelectionTreeNode>& Node)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [&DataId]
177 Возвращает Node.Get().GetDataId() == DataId
```

<a id="sym-389625"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 182 · function

```
TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> FNiagaraCurveSelectionTreeNode::GetCurveDataInterface() const
```

AST · строки 182–185

```
184 Возвращает CurveDataInterface
```

<a id="sym-389626"></a>

## FNiagaraCurveSelectionTreeNode::GetCurve

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 187 · function

```
FRichCurve * FNiagaraCurveSelectionTreeNode::GetCurve() const
```

AST · строки 187–190

```
189 Возвращает Curve
```

<a id="sym-389627"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 192 · function

```
FName FNiagaraCurveSelectionTreeNode::GetCurveName() const
```

AST · строки 192–195

```
194 Возвращает CurveName
```

<a id="sym-389628"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 197 · function

```
FLinearColor FNiagaraCurveSelectionTreeNode::GetCurveColor() const
```

AST · строки 197–200

```
199 Возвращает CurveColor
```

<a id="sym-389629"></a>

## FNiagaraCurveSelectionTreeNode::GetCurveIsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 202 · function

```
bool FNiagaraCurveSelectionTreeNode::GetCurveIsReadOnly() const
```

AST · строки 202–205

```
204 Возвращает Curve != nullptr && GetIsEnabledAndParentIsEnabled() == false
```

<a id="sym-389630"></a>

## FNiagaraCurveSelectionTreeNode::SetCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 207 · function

```
void FNiagaraCurveSelectionTreeNode::SetCurveDataInterface(UNiagaraDataInterfaceCurveBase * InCurveDataInterface)
```

Выполняет присваивание CurveDataInterface из InCurveDataInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в CurveDataInterface значение InCurveDataInterface
```

<a id="sym-389631"></a>

## FNiagaraCurveSelectionTreeNode::SetPlaceholderDataInterfaceHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 212 · function

```
void FNiagaraCurveSelectionTreeNode::SetPlaceholderDataInterfaceHandle(TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle> InPlaceholderDataInterfaceHandle)
```

Выполняет присваивание PlaceholderDataInterfaceHandle из InPlaceholderDataInterfaceHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в PlaceholderDataInterfaceHandle значение InPlaceholderDataInterfaceHandle
```

<a id="sym-389632"></a>

## FNiagaraCurveSelectionTreeNode::SetCurveData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 217 · function

```
void FNiagaraCurveSelectionTreeNode::SetCurveData(UNiagaraDataInterfaceCurveBase * InCurveDataInterface,FRichCurve * InCurve,FName InCurveName,FLinearColor InCurveColor)
```

AST · строки 217–223

```
219 Записывает в CurveDataInterface значение InCurveDataInterface
220 Записывает в Curve значение InCurve
221 Записывает в CurveName значение InCurveName
222 Записывает в CurveColor значение InCurveColor
```

<a id="sym-389633"></a>

## FNiagaraCurveSelectionTreeNode::GetDisplayedObjectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 225 · function

```
const TOptional<FObjectKey> & FNiagaraCurveSelectionTreeNode::GetDisplayedObjectKey() const
```

Границы Ctags · строки 225–228

```
227 Возвращает DisplayedObjectKey
```

<a id="sym-389634"></a>

## FNiagaraCurveSelectionTreeNode::SetDisplayedObjectKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 230 · function

```
void FNiagaraCurveSelectionTreeNode::SetDisplayedObjectKey(FObjectKey InDisplayedObjectKey)
```

Выполняет присваивание DisplayedObjectKey из InDisplayedObjectKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в DisplayedObjectKey значение InDisplayedObjectKey
```

<a id="sym-389635"></a>

## FNiagaraCurveSelectionTreeNode::GetOnCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 235 · function

```
FSimpleMulticastDelegate & FNiagaraCurveSelectionTreeNode::GetOnCurveChanged()
```

Границы Ctags · строки 235–238

```
237 Возвращает OnCurveChangedDelegate
```

<a id="sym-389636"></a>

## FNiagaraCurveSelectionTreeNode::GetShowInTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 240 · function

```
bool FNiagaraCurveSelectionTreeNode::GetShowInTree() const
```

AST · строки 240–243

```
242 Возвращает bShowInTree
```

<a id="sym-389637"></a>

## FNiagaraCurveSelectionTreeNode::SetShowInTree

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 245 · function

```
void FNiagaraCurveSelectionTreeNode::SetShowInTree(bool bInShowInTree)
```

Выполняет присваивание bShowInTree из bInShowInTree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в bShowInTree значение bInShowInTree
```

<a id="sym-389638"></a>

## FNiagaraCurveSelectionTreeNode::GetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 250 · function

```
bool FNiagaraCurveSelectionTreeNode::GetIsExpanded() const
```

AST · строки 250–253

```
252 Возвращает bIsExpanded
```

<a id="sym-389639"></a>

## FNiagaraCurveSelectionTreeNode::SetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 255 · function

```
void FNiagaraCurveSelectionTreeNode::SetIsExpanded(bool bInIsExpanded)
```

Выполняет присваивание bIsExpanded из bInIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в bIsExpanded значение bInIsExpanded
```

<a id="sym-389640"></a>

## FNiagaraCurveSelectionTreeNode::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 260 · function

```
bool FNiagaraCurveSelectionTreeNode::GetIsEnabled() const
```

AST · строки 260–263

```
262 Возвращает bIsEnabled
```

<a id="sym-389641"></a>

## FNiagaraCurveSelectionTreeNode::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 265 · function

```
void FNiagaraCurveSelectionTreeNode::SetIsEnabled(bool bInIsEnabled)
```

Выполняет присваивание bIsEnabled из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–268

```
267 Записывает в bIsEnabled значение bInIsEnabled
```

<a id="sym-389642"></a>

## FNiagaraCurveSelectionTreeNode::GetIsEnabledAndParentIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 270 · function

```
bool FNiagaraCurveSelectionTreeNode::GetIsEnabledAndParentIsEnabled() const
```

AST · строки 270–277

```
272 Если (bIsEnabledAndParentIsEnabledCache.IsSet() == false)
274   Записывает в bIsEnabledAndParentIsEnabledCache значение bIsEnabled && (GetParent().IsValid() == false || GetParent()->GetIsEnabledAndParentIsEnabled())
276 Возвращает bIsEnabledAndParentIsEnabledCache.GetValue()
```

<a id="sym-389643"></a>

## FNiagaraCurveSelectionTreeNode::GetSortIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 279 · function

```
const TArray<int32> & FNiagaraCurveSelectionTreeNode::GetSortIndices() const
```

Границы Ctags · строки 279–282

```
281 Возвращает SortIndices
```

<a id="sym-389644"></a>

## FNiagaraCurveSelectionTreeNode::UpdateSortIndices

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 284 · function

```
void FNiagaraCurveSelectionTreeNode::UpdateSortIndices(int32 Index)
```

AST · строки 284–301

```
286 Вызывает SortIndices.Empty()
288 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> Parent = GetParent();
289 Если (Parent.IsValid())
291   Вызывает SortIndices.Append(Parent->GetSortIndices())
294 Вызывает SortIndices.Add(Index)
296 Объявляет — int32 ChildIndex = 0;
297 Перебор — for (const TSharedRef<FNiagaraCurveSelectionTreeNode>& Child : ChildNodes)
299   Вызывает Child->UpdateSortIndices(++ChildIndex)
```

<a id="sym-389645"></a>

## FNiagaraCurveSelectionTreeNode::ResetCachedEnabledState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 303 · function

```
void FNiagaraCurveSelectionTreeNode::ResetCachedEnabledState()
```

AST · строки 303–310

```
305 Вызывает bIsEnabledAndParentIsEnabledCache.Reset()
306 Перебор — for (const TSharedRef<FNiagaraCurveSelectionTreeNode>& Child : ChildNodes)
308   Вызывает Child->ResetCachedEnabledState()
```

<a id="sym-389646"></a>

## FNiagaraCurveSelectionTreeNode::NotifyCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 312 · function

```
void FNiagaraCurveSelectionTreeNode::NotifyCurveChanged()
```

Передаёт управление OnCurveChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает OnCurveChangedDelegate.Broadcast()
```

<a id="sym-389647"></a>

## UNiagaraCurveSelectionViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 317 · function

```
void UNiagaraCurveSelectionViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 317–325

```
319 Записывает в SystemViewModelWeak значение InSystemViewModel
320 Вызывает InSystemViewModel->GetSystem().GetExposedParameters().AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateUObject(this, &UNiagaraCurveSelectionViewModel::UserParametersChanged))
322 Записывает в RootCurveSelectionTreeNode значение MakeShared<FNiagaraCurveSelectionTreeNode>()
323 Записывает в bHandlingInternalCurveChanged значение false
324 Записывает в bRefreshPending значение true
```

<a id="sym-389648"></a>

## UNiagaraCurveSelectionViewModel::Finalize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 327 · function

```
void UNiagaraCurveSelectionViewModel::Finalize()
```

AST · строки 327–335

```
329 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
330 Если (SystemViewModel.IsValid())
332   Вызывает SystemViewModel->GetSystem().GetExposedParameters().RemoveAllOnChangedHandlers(this)
334 Вызывает SystemViewModelWeak.Reset()
```

<a id="sym-389649"></a>

## UNiagaraCurveSelectionViewModel::GetRootNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 337 · function

```
const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & UNiagaraCurveSelectionViewModel::GetRootNodes()
```

Возвращает результат RootCurveSelectionTreeNode->GetChildNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 337–340

```
339 Возвращает RootCurveSelectionTreeNode->GetChildNodes()
```

<a id="sym-389650"></a>

## UNiagaraCurveSelectionViewModel::FocusAndSelectCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 342 · function

```
void UNiagaraCurveSelectionViewModel::FocusAndSelectCurveDataInterface(UNiagaraDataInterfaceCurveBase & CurveDataInterface)
```

AST · строки 342–371

```
344 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
345 Если (SystemViewModel.IsValid())
347   Объявляет — FGuid IdOfNodeToSelect;
348   Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> TreeNodesToCheck;
349   Вызывает TreeNodesToCheck.Append(RootCurveSelectionTreeNode->GetChildNodes())
350   Цикл с условием — while (IdOfNodeToSelect.IsValid() == false && TreeNodesToCheck.Num() != 0)
352     Объявляет — TSharedRef<FNiagaraCurveSelectionTreeNode> TreeNodeToCheck = TreeNodesToCheck[0];
353     Вызывает TreeNodesToCheck.RemoveAt(0)
355     Если (TreeNodeToCheck->GetCurveDataInterface() == &CurveDataInterface)
357       Записывает в IdOfNodeToSelect значение TreeNodeToCheck->GetNodeUniqueId()
359     Иначе
361       Вызывает TreeNodesToCheck.Append(TreeNodeToCheck->GetChildNodes())
365   Если (IdOfNodeToSelect.IsValid())
367     Вызывает SystemViewModel->FocusTab(FNiagaraSystemToolkitModeBase::CurveEditorTabID)
368     Вызывает OnRequestSelectNodeDelegate.Broadcast(IdOfNodeToSelect)
```

<a id="sym-389651"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForCurveDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 373 · function

```
TSharedRef<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForCurveDataInterface(const FNiagaraCurveSelectionTreeNodeDataId & DataId,UNiagaraDataInterfaceCurveBase & CurveDataInterface,bool bIsParameter) const
```

AST · строки 373–428

```
375 Объявляет — TSharedRef<FNiagaraCurveSelectionTreeNode> DataInterfaceNode = MakeShared<FNiagaraCurveSelectionTreeNode>();
376 Вызывает DataInterfaceNode->SetDataId(DataId)
377 Вызывает DataInterfaceNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::DataInterface, NAME_None, NAME_None, bIsParameter)
378 Вызывает DataInterfaceNode->SetCurveDataInterface(&CurveDataInterface)
379 Вызывает DataInterfaceNode->SetDisplayedObjectKey(FObjectKey(&CurveDataInterface))
380 Вызывает DataInterfaceNode->SetShowInTree(true)
382 Объявляет — TArray<UNiagaraDataInterfaceCurveBase::FCurveData> InterfaceCurveData;
383 Вызывает CurveDataInterface.GetCurveData(InterfaceCurveData)
385 Если (InterfaceCurveData.Num() == 1)
387   Вызывает DataInterfaceNode->SetCurveData(&CurveDataInterface, InterfaceCurveData[0].Curve, InterfaceCurveData[0].Name, InterfaceCurveData[0].Color)
388   Вызывает DataInterfaceNode->GetOnCurveChanged().AddUObject(this, &UNiagaraCurveSelectionViewModel::DataInterfaceCurveChanged, TWeakObjectPtr<UNiagaraDataInterfaceCurveBase>(&CurveDataInterface))
390 Иначе
392   Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> CurveNodes;
393   Объявляет — int32 CurveComponentIndex = 0;
394   Перебор — for (UNiagaraDataInterfaceCurveBase::FCurveData& CurveData : InterfaceCurveData)
396     Объявляет — FText CurveDisplayName;
397     Объявляет — FText CurveToolTipText;
398     Объявляет — FLinearColor CurveDisplayColor;
400     Объявляет — EAxisList::Type CurveAxis = FNiagaraEditorUtilities::VectorComponentToAxis(InterfaceCurveData.Num(), CurveComponentIndex);
401     Если (CurveAxis != EAxisList::None)
403       Записывает в CurveDisplayName значение AxisDisplayInfo::GetAxisDisplayNameShort(CurveAxis)
404       Записывает в CurveToolTipText значение AxisDisplayInfo::GetAxisDisplayName(CurveAxis)
405       Записывает в CurveDisplayColor значение AxisDisplayInfo::GetAxisColor(CurveAxis)
407     Иначе
409       Записывает в CurveDisplayName значение FText::FromName(CurveData.Name)
410       Записывает в CurveDisplayColor значение CurveData.Color
413     Объявляет — TSharedRef<FNiagaraCurveSelectionTreeNode> CurveNode = MakeShared<FNiagaraCurveSelectionTreeNode>();
414     Вызывает CurveNode->SetDataId(FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName(CurveData.Name))
415     Вызывает CurveNode->SetDisplayName(CurveDisplayName)
416     Вызывает CurveNode->SetToolTipText(CurveToolTipText)
417     Вызывает CurveNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::CurveComponent, NAME_None, NAME_None, false)
418     Вызывает CurveNode->SetCurveData(&CurveDataInterface, CurveData.Curve, CurveData.Name, CurveDisplayColor)
419     Вызывает CurveNode->SetDisplayedObjectKey(FObjectKey(&CurveDataInterface))
420     Вызывает CurveNode->SetShowInTree(true)
421     Вызывает CurveNode->GetOnCurveChanged().AddUObject(this, &UNiagaraCurveSelectionViewModel::DataInterfaceCurveChanged, TWeakObjectPtr<UNiagaraDataInterfaceCurveBase>(&CurveDataInterface))
422     Вызывает CurveNodes.Add(CurveNode)
423     Операция — CurveComponentIndex++
425   Вызывает DataInterfaceNode->SetChildNodes(CurveNodes)
427 Возвращает DataInterfaceNode
```

<a id="sym-389652"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForUserParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 430 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForUserParameters(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraSystem & System) const
```

AST · строки 430–486

```
432 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> NewUserNode;
433 Если (System.GetExposedParameters().Num() > 0)
435   Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldUserChildNodes;
436   Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> NewUserChildNodes;
438   Объявляет — FNiagaraCurveSelectionTreeNodeDataId UserDataId = FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName(FNiagaraConstants::UserNamespace);
439   Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> OldUserNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldParentChildNodes, UserDataId);
440   Если (OldUserNode.IsValid())
442     Записывает в OldUserChildNodes значение OldUserNode->GetChildNodes()
445   Объявляет — TArray<FNiagaraVariable> UserParameters;
446   Вызывает System.GetExposedParameters().GetParameters(UserParameters)
448   Перебор — for (const FNiagaraVariable& UserParameter : UserParameters)
450     Если (UserParameter.IsDataInterface() && UserParameter.GetType().GetClass()->IsChildOf<UNiagaraDataInterfaceCurveBase>())
452       Объявляет — UNiagaraDataInterfaceCurveBase* CurveDataInterface = Cast<UNiagaraDataInterfaceCurveBase>(System.GetExposedParameters().GetDataInterface(UserParameter));
453       Если (CurveDataInterface != nullptr)
455         Объявляет — FNiagaraCurveSelectionTreeNodeDataId UserParameterDataId = FNiagaraCurveSelectionTreeNodeDataId::FromObject(CurveDataInterface);
456         Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> UserParameterNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldUserChildNodes, UserParameterDataId);
457         Если (UserParameterNode.IsValid() == false)
459           Записывает в UserParameterNode значение CreateNodeForCurveDataInterface(UserParameterDataId, *CurveDataInterface, true)
461         Вызывает UserParameterNode->SetDisplayName(FText::FromName(UserParameter.GetName()))
462         Вызывает UserParameterNode->SetSecondDisplayName(CurveDataInterface->GetClass()->GetDisplayNameText())
463         Вызывает NewUserChildNodes.Add(UserParameterNode.ToSharedRef())
468   Если (NewUserChildNodes.Num() > 0)
470     Если (OldUserNode.IsValid())
472       Записывает в NewUserNode значение OldUserNode
474     Иначе
476       Записывает в NewUserNode значение MakeShared<FNiagaraCurveSelectionTreeNode>()
477       Вызывает NewUserNode->SetDataId(UserDataId)
478       Вызывает NewUserNode->SetDisplayName(FText::FromName(FNiagaraConstants::UserNamespace))
479       Вызывает NewUserNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::Script, UNiagaraStackEntry::FExecutionCategoryNames::System, UNiagaraStackEntry::FExecutionSubcategoryNames::Settings, false)
480       Вызывает NewUserNode->SetDisplayedObjectKey(FObjectKey(&System))
482     Вызывает NewUserNode->SetChildNodes(NewUserChildNodes)
485 Возвращает NewUserNode
```

<a id="sym-389653"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 488 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForFunction(const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraNodeFunctionCall & FunctionCallNode,UNiagaraStackEditorData & StackEditorData,FName ExecutionCategory,FName ExecutionSubCategory,FName InputName,bool bIsParameterDynamicInput,FCompileConstantResolver & ConstantResolver,FGuid & OwningEmitterHandleId) const
```

AST · строки 488–646

```
495 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> NewFunctionNode;
497 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldFunctionChildNodes;
498 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> NewFunctionChildNodes;
500 Объявляет — FNiagaraCurveSelectionTreeNodeDataId FunctionDataId = FNiagaraCurveSelectionTreeNodeDataId::FromObject(&FunctionCallNode);
501 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> OldFunctionNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldParentChildNodes, FunctionDataId);
502 Если (OldFunctionNode.IsValid())
504   Записывает в OldFunctionChildNodes значение OldFunctionNode->GetChildNodes()
507 Объявляет — bool bIsParameterInput = FunctionCallNode.IsA<UNiagaraNodeAssignment>();
510 Объявляет — TMap<FName, UNiagaraDataInterfaceCurveBase*> InputNameToOverrideCurveDataInterface;
511 Объявляет — UNiagaraNodeParameterMapSet* OverrideNode = FNiagaraStackGraphUtilities::GetStackFunctionOverrideNode(FunctionCallNode);
512 Если (OverrideNode != nullptr)
514   Объявляет — TArray<UEdGraphPin*> OverridePins = FNiagaraStackGraphUtilities::GetOverridePinsForFunction(*OverrideNode, FunctionCallNode);
515   Перебор — for (UEdGraphPin* OverridePin : OverridePins)
517     Если (OverridePin->LinkedTo.Num() == 1)
519       Объявляет — FNiagaraParameterHandle InputHandle(OverridePin->PinName);
520       Объявляет — UNiagaraNodeFunctionCall* InputFunctionCallNode = Cast<UNiagaraNodeFunctionCall>(OverridePin->LinkedTo[0]->GetOwningNode());
521       Если (InputFunctionCallNode != nullptr)
523         Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> FunctionInputNode = CreateNodeForFunction( OldFunctionChildNodes, *InputFunctionCallNode, StackEditorData, NAME_None, NAME_None, InputHandle.GetName(), bIsParameterInput, ConstantResolver, OwningEmitterHandleId);
527         Если (FunctionInputNode.IsValid())
529           Вызывает NewFunctionChildNodes.Add(FunctionInputNode.ToSharedRef())
532       Иначе
534         Объявляет — UNiagaraNodeInput* InputNode = Cast<UNiagaraNodeInput>(OverridePin->LinkedTo[0]->GetOwningNode());
535         Если (InputNode != nullptr && InputNode->GetDataInterface() != nullptr && InputNode->GetDataInterface()->IsA<UNiagaraDataInterfaceCurveBase>())
537           Вызывает InputNameToOverrideCurveDataInterface.Add(InputHandle.GetName(), CastChecked<UNiagaraDataInterfaceCurveBase>(InputNode->GetDataInterface()))
544 Объявляет — TArray<FNiagaraVariable> InputVariables;
545 Объявляет — TSet<FNiagaraVariable> HiddenVariables;
546 Вызывает FNiagaraStackGraphUtilities::GetStackFunctionInputs(FunctionCallNode, InputVariables, HiddenVariables, ConstantResolver, FNiagaraStackGraphUtilities::ENiagaraGetStackFunctionInputPinsOptions::ModuleInputsOnly)
547 Перебор — for (FNiagaraVariable InputVariable : InputVariables)
549   Если (HiddenVariables.Contains(InputVariable))
551     Переходит к следующей итерации — continue;
554   Если (InputVariable.IsValid() && InputVariable.GetType().IsDataInterface() && InputVariable.GetType().GetClass()->IsChildOf(UNiagaraDataInterfaceCurveBase::StaticClass()))
556     Объявляет — UNiagaraDataInterfaceCurveBase* DataInterfaceToDisplay = nullptr;
557     Объявляет — TSharedPtr<FNiagaraPlaceholderDataInterfaceHandle> PlaceholderDataInterfaceHandle;
559     Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
560     Объявляет — FNiagaraParameterHandle InputHandle(InputVariable.GetName());
561     Объявляет — UNiagaraDataInterfaceCurveBase** OverrideCurveDataInterfacePtr = InputNameToOverrideCurveDataInterface.Find(InputHandle.GetName());
562     Если (OverrideCurveDataInterfacePtr != nullptr)
564       Записывает в PlaceholderDataInterfaceHandle значение SystemViewModel->GetPlaceholderDataInterfaceManager()->GetPlaceholderDataInterface(OwningEmitterHandleId, FunctionCallNode, InputHandle)
565       Если (PlaceholderDataInterfaceHandle.IsValid())
569         Записывает в DataInterfaceToDisplay значение CastChecked<UNiagaraDataInterfaceCurveBase>(PlaceholderDataInterfaceHandle->GetDataInterface())
571       Иначе
573         Записывает в DataInterfaceToDisplay значение *OverrideCurveDataInterfacePtr
576     Иначе
578       Записывает в PlaceholderDataInterfaceHandle значение SystemViewModel->GetPlaceholderDataInterfaceManager()->GetOrCreatePlaceholderDataInterface( OwningEmitterHandleId, FunctionCallNode, InputHandle, InputVariable.GetType().GetClass())
580       Записывает в DataInterfaceToDisplay значение CastChecked<UNiagaraDataInterfaceCurveBase>(PlaceholderDataInterfaceHandle->GetDataInterface())
583     Объявляет — FNiagaraCurveSelectionTreeNodeDataId InputCurveDataInterfaceDataId = FNiagaraCurveSelectionTreeNodeDataId::FromObject(DataInterfaceToDisplay);
584     Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> FunctionInputNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldFunctionChildNodes, InputCurveDataInterfaceDataId);
585     Если (FunctionInputNode.IsValid() == false)
587       Записывает в FunctionInputNode значение CreateNodeForCurveDataInterface(InputCurveDataInterfaceDataId, *DataInterfaceToDisplay, bIsParameterInput)
590     Вызывает FunctionInputNode->SetPlaceholderDataInterfaceHandle(PlaceholderDataInterfaceHandle)
591     Вызывает FunctionInputNode->SetDisplayName(FText::FromName(InputHandle.GetName()))
592     Вызывает FunctionInputNode->SetSecondDisplayName(DataInterfaceToDisplay->GetClass()->GetDisplayNameText())
594     Вызывает NewFunctionChildNodes.Add(FunctionInputNode.ToSharedRef())
598 Если (NewFunctionChildNodes.Num() > 0)
600   Если (OldFunctionNode.IsValid())
602     Записывает в NewFunctionNode значение OldFunctionNode
604   Иначе
606     Записывает в NewFunctionNode значение MakeShared<FNiagaraCurveSelectionTreeNode>()
607     Вызывает NewFunctionNode->SetDataId(FunctionDataId)
608     Вызывает NewFunctionNode->SetDisplayedObjectKey(FObjectKey(&FunctionCallNode))
610     Если (InputName != NAME_None)
612       Вызывает NewFunctionNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::DynamicInput, ExecutionCategory, ExecutionSubCategory, bIsParameterDynamicInput)
614     Иначе
616       Вызывает NewFunctionNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::Module, ExecutionCategory, ExecutionSubCategory, bIsParameterDynamicInput)
620   Объявляет — FText FunctionDisplayName = FunctionCallNode.GetNodeTitle(ENodeTitleType::ListView);
621   Если (InputName != NAME_None)
623     Вызывает NewFunctionNode->SetDisplayName(FText::FromName(InputName))
624     Вызывает NewFunctionNode->SetSecondDisplayName(FunctionDisplayName)
626   Иначе
628     Объявляет — const FText* DisplayName = StackEditorData.GetStackEntryDisplayName(FNiagaraStackGraphUtilities::StackKeys::GenerateStackModuleEditorDataKey(FunctionCallNode));
629     Если (DisplayName != nullptr)
631       Вызывает NewFunctionNode->SetDisplayName(*DisplayName)
632       Вызывает NewFunctionNode->SetSecondDisplayName(FunctionDisplayName)
634     Иначе
636       Вызывает NewFunctionNode->SetDisplayName(FunctionDisplayName)
637       Вызывает NewFunctionNode->SetSecondDisplayName(FText())
641   Вызывает NewFunctionNode->SetIsEnabled(FunctionCallNode.GetDesiredEnabledState() != ENodeEnabledState::Disabled)
642   Вызывает NewFunctionNode->SetShowInTree(InputName == NAME_None || (NewFunctionChildNodes.Num() != 1 || NewFunctionChildNodes[0]->GetStyleMode() != ENiagaraCurveSelectionNodeStyleMode::DataInterface))
643   Вызывает NewFunctionNode->SetChildNodes(NewFunctionChildNodes)
645 Возвращает NewFunctionNode
```

<a id="sym-389654"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForScript

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 648 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForScript(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraScript & Script,FString ScriptDisplayName,UNiagaraStackEditorData & StackEditorData,FName ExecutionCategory,FName ExecutionSubcategory,const FNiagaraEmitterHandle * OwningEmitterHandle) const
```

AST · строки 648–714

```
654 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> NewScriptNode;
656 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldScriptChildNodes;
657 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> NewScriptChildNodes;
659 Объявляет — FNiagaraCurveSelectionTreeNodeDataId ScriptDataId = FNiagaraCurveSelectionTreeNodeDataId::FromObject(&Script);
660 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> OldScriptNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldParentChildNodes, ScriptDataId);
661 Если (OldScriptNode != nullptr)
663   Записывает в OldScriptChildNodes значение OldScriptNode->GetChildNodes()
666 Объявляет — UNiagaraScriptSource* ScriptSource = Cast<UNiagaraScriptSource>(Script.GetLatestSource());
667 Если (ScriptSource != nullptr)
669   Объявляет — UNiagaraNodeOutput* OutputNode = ScriptSource->NodeGraph->FindEquivalentOutputNode(Script.GetUsage(), Script.GetUsageId());
670   Если (OutputNode != nullptr)
672     Объявляет — FCompileConstantResolver ConstantResolver = OwningEmitterHandle == nullptr ? FCompileConstantResolver(&SystemViewModelWeak.Pin()->GetSystem(), Script.GetUsage()) : FCompileConstantResolver(OwningEmitterHandle->GetInstance(), Script.GetUsage());
675     Объявляет — FGuid OwningEmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid();
677     Объявляет — TArray<FNiagaraStackGraphUtilities::FStackNodeGroup> ScriptGroups;
678     Вызывает FNiagaraStackGraphUtilities::GetStackNodeGroups(*OutputNode, ScriptGroups)
680     Перебор — for (const FNiagaraStackGraphUtilities::FStackNodeGroup& ScriptGroup : ScriptGroups)
682       Объявляет — UNiagaraNodeFunctionCall* ModuleFunctionCallNode = Cast<UNiagaraNodeFunctionCall>(ScriptGroup.EndNode);
683       Если (ModuleFunctionCallNode != nullptr)
685         Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> ModuleNode = CreateNodeForFunction( OldScriptChildNodes, *ModuleFunctionCallNode, StackEditorData, ExecutionCategory, ExecutionSubcategory, NAME_None, false, ConstantResolver, OwningEmitterHandleId);
688         Если (ModuleNode.IsValid())
690           Вызывает NewScriptChildNodes.Add(ModuleNode.ToSharedRef())
697 Если (NewScriptChildNodes.Num() > 0)
699   Если (OldScriptNode.IsValid())
701     Записывает в NewScriptNode значение OldScriptNode
703   Иначе
705     Записывает в NewScriptNode значение MakeShared<FNiagaraCurveSelectionTreeNode>()
706     Вызывает NewScriptNode->SetDataId(ScriptDataId)
707     Вызывает NewScriptNode->SetDisplayName(FText::FromString(ScriptDisplayName))
708     Вызывает NewScriptNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::Script, ExecutionCategory, ExecutionSubcategory, false)
709     Вызывает NewScriptNode->SetDisplayedObjectKey(FObjectKey(&Script))
711   Вызывает NewScriptNode->SetChildNodes(NewScriptChildNodes)
713 Возвращает NewScriptNode
```

<a id="sym-389655"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 716 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForSystem(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,UNiagaraSystem & System) const
```

AST · строки 716–786

```
718 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> NewSystemNode;
720 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldSystemChildNodes;
721 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> NewSystemChildNodes;
723 Объявляет — FNiagaraCurveSelectionTreeNodeDataId SystemDataId = FNiagaraCurveSelectionTreeNodeDataId::FromUniqueName(System.GetFName());
724 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> OldSystemNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldParentChildNodes, SystemDataId);
725 Если (OldSystemNode.IsValid())
727   Записывает в OldSystemChildNodes значение OldSystemNode->GetChildNodes()
730 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> UserNode = CreateNodeForUserParameters(OldSystemChildNodes, System);
731 Если (UserNode.IsValid())
733   Вызывает NewSystemChildNodes.Add(UserNode.ToSharedRef())
736 Объявляет — UNiagaraStackEditorData& StackEditorData = CastChecked<UNiagaraSystemEditorData>(System.GetEditorData())->GetStackEditorData();
738 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> SystemSpawnNode = CreateNodeForScript( OldSystemChildNodes, *System.GetSystemSpawnScript(), TEXT("System Spawn"), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::System, UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn, nullptr);
742 Если (SystemSpawnNode.IsValid())
744   Вызывает NewSystemChildNodes.Add(SystemSpawnNode.ToSharedRef())
747 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> SystemUpdateNode = CreateNodeForScript( OldSystemChildNodes, *System.GetSystemUpdateScript(), TEXT("System Update"), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::System, UNiagaraStackEntry::FExecutionSubcategoryNames::Update, nullptr);
751 Если (SystemUpdateNode.IsValid())
753   Вызывает NewSystemChildNodes.Add(SystemUpdateNode.ToSharedRef())
756 Если (NewSystemChildNodes.Num() > 0)
758   Если (OldSystemNode.IsValid())
760     Записывает в NewSystemNode значение OldSystemNode
762   Иначе
764     Записывает в NewSystemNode значение MakeShared<FNiagaraCurveSelectionTreeNode>()
765     Вызывает NewSystemNode->SetDataId(SystemDataId)
766     Вызывает NewSystemNode->SetSecondDisplayName(FText::FromName(FNiagaraConstants::SystemNamespace))
767     Вызывает NewSystemNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::TopLevelObject, UNiagaraStackEntry::FExecutionCategoryNames::System, UNiagaraStackEntry::FExecutionSubcategoryNames::Settings, false)
768     Вызывает NewSystemNode->SetDisplayedObjectKey(FObjectKey(&System))
769     Вызывает NewSystemNode->SetShowInTree(true)
770     Вызывает NewSystemNode->SetIsExpanded(true)
774     Вызывает StackEditorData.OnPersistentDataChanged().AddUObject(const_cast<UNiagaraCurveSelectionViewModel*>(this), &UNiagaraCurveSelectionViewModel::StackEditorDataChanged)
777   Вызывает NewSystemNode->SetDisplayName(FText::FromName(System.GetFName()))
778   Вызывает NewSystemNode->SetChildNodes(NewSystemChildNodes)
780 Иначе
780   Если (OldSystemNode.IsValid())
783     Вызывает StackEditorData.OnPersistentDataChanged().RemoveAll(this)
785 Возвращает NewSystemNode
```

<a id="sym-389656"></a>

## UNiagaraCurveSelectionViewModel::CreateNodeForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 788 · function

```
TSharedPtr<FNiagaraCurveSelectionTreeNode> UNiagaraCurveSelectionViewModel::CreateNodeForEmitter(TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldParentChildNodes,const FNiagaraEmitterHandle & EmitterHandle) const
```

AST · строки 788–902

```
790 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> NewEmitterNode;
792 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldEmitterChildNodes;
793 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> NewEmitterChildNodes;
795 Объявляет — FNiagaraCurveSelectionTreeNodeDataId EmitterDataId = FNiagaraCurveSelectionTreeNodeDataId::FromGuid(EmitterHandle.GetId());
796 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> OldEmitterNode = FNiagaraCurveSelectionTreeNode::FindNodeWithDataId(OldParentChildNodes, EmitterDataId);
797 Если (OldEmitterNode.IsValid())
799   Записывает в OldEmitterChildNodes значение OldEmitterNode->GetChildNodes()
803 Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
804 Если (EmitterData == nullptr)
806   Вызывает ensureMsgf(OldEmitterNode.IsValid(), TEXT("Old emitter node was valid and new one is not, this is not expected"))
807   Возвращает NewEmitterNode
810 Объявляет — UNiagaraStackEditorData& StackEditorData = CastChecked<UNiagaraEmitterEditorData>(EmitterData->GetEditorData())->GetStackEditorData();
811 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> EmitterSpawnNode = CreateNodeForScript( OldEmitterChildNodes, *EmitterData->EmitterSpawnScriptProps.Script, TEXT("Emitter Spawn"), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::Emitter, UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn, &EmitterHandle);
815 Если (EmitterSpawnNode.IsValid())
817   Вызывает NewEmitterChildNodes.Add(EmitterSpawnNode.ToSharedRef())
820 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> EmitterUpdateNode = CreateNodeForScript( OldEmitterChildNodes, *EmitterData->EmitterUpdateScriptProps.Script, TEXT("Emitter Update"), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::Emitter, UNiagaraStackEntry::FExecutionSubcategoryNames::Update, &EmitterHandle);
824 Если (EmitterUpdateNode.IsValid())
826   Вызывает NewEmitterChildNodes.Add(EmitterUpdateNode.ToSharedRef())
829 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> ParticleSpawnNode = CreateNodeForScript( OldEmitterChildNodes, *EmitterData->SpawnScriptProps.Script, TEXT("Particle Spawn"), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::Particle, UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn, &EmitterHandle);
833 Если (ParticleSpawnNode.IsValid())
835   Вызывает NewEmitterChildNodes.Add(ParticleSpawnNode.ToSharedRef())
838 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> ParticleUpdateNode = CreateNodeForScript( OldEmitterChildNodes, *EmitterData->UpdateScriptProps.Script, TEXT("Particle Update"), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::Particle, UNiagaraStackEntry::FExecutionSubcategoryNames::Update, &EmitterHandle);
842 Если (ParticleUpdateNode.IsValid())
844   Вызывает NewEmitterChildNodes.Add(ParticleUpdateNode.ToSharedRef())
847 Перебор — for (const FNiagaraEventScriptProperties& EventScriptProps : EmitterData->GetEventHandlers())
849   Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> EmitterEventNode = CreateNodeForScript( OldEmitterChildNodes, *EventScriptProps.Script, FString::Printf(TEXT("Event Handler - %s"), *EventScriptProps.SourceEventName.ToString()), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::Particle, UNiagaraStackEntry::FExecutionSubcategoryNames::Event, &EmitterHandle);
853   Если (EmitterEventNode.IsValid())
855     Вызывает NewEmitterChildNodes.Add(EmitterEventNode.ToSharedRef())
859 Перебор — for (UNiagaraSimulationStageBase* SimulationStage : EmitterData->GetSimulationStages())
861   Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> EmitterSimulationStageNode = CreateNodeForScript( OldEmitterChildNodes, *SimulationStage->Script, FString::Printf(TEXT("Simulation Stage - %s"), *SimulationStage->SimulationStageName.ToString()), StackEditorData, UNiagaraStackEntry::FExecutionCategoryNames::Particle, UNiagaraStackEntry::FExecutionSubcategoryNames::SimulationStage, &EmitterHandle);
865   Если (EmitterSimulationStageNode.IsValid())
867     Вызывает NewEmitterChildNodes.Add(EmitterSimulationStageNode.ToSharedRef())
871 Если (NewEmitterChildNodes.Num() > 0)
873   Если (OldEmitterNode.IsValid())
875     Записывает в NewEmitterNode значение OldEmitterNode
877   Иначе
879     Записывает в NewEmitterNode значение MakeShared<FNiagaraCurveSelectionTreeNode>()
880     Вызывает NewEmitterNode->SetDataId(EmitterDataId)
881     Вызывает NewEmitterNode->SetSecondDisplayName(FText::FromName(FNiagaraConstants::EmitterNamespace))
882     Вызывает NewEmitterNode->SetStyle(ENiagaraCurveSelectionNodeStyleMode::TopLevelObject, UNiagaraStackEntry::FExecutionCategoryNames::Emitter, UNiagaraStackEntry::FExecutionSubcategoryNames::Settings, false)
883     Вызывает NewEmitterNode->SetDisplayedObjectKey(FObjectKey(EmitterHandle.GetInstance().Emitter))
884     Вызывает NewEmitterNode->SetShowInTree(true)
885     Вызывает NewEmitterNode->SetIsExpanded(true)
889     Вызывает StackEditorData.OnPersistentDataChanged().AddUObject(const_cast<UNiagaraCurveSelectionViewModel*>(this), &UNiagaraCurveSelectionViewModel::StackEditorDataChanged)
892   Вызывает NewEmitterNode->SetIsEnabled(EmitterHandle.GetIsEnabled())
893   Вызывает NewEmitterNode->SetDisplayName(FText::FromName(EmitterHandle.GetName()))
894   Вызывает NewEmitterNode->SetChildNodes(NewEmitterChildNodes)
896 Иначе
896   Если (OldEmitterNode.IsValid())
899     Вызывает StackEditorData.OnPersistentDataChanged().RemoveAll(this)
901 Возвращает NewEmitterNode
```

<a id="sym-389657"></a>

## UNiagaraCurveSelectionViewModel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 904 · function

```
void UNiagaraCurveSelectionViewModel::Refresh()
```

AST · строки 904–945

```
906 Если (bHandlingInternalCurveChanged)
908   Завершает вызов без значения
911 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
912 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> OldRootChildNodes = RootCurveSelectionTreeNode->GetChildNodes();
913 Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> NewRootChildNodes;
915 Если (SystemViewModel.IsValid())
917   Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
918   Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> SystemNode = CreateNodeForSystem(OldRootChildNodes, System);
919   Если (SystemNode.IsValid())
921     Вызывает NewRootChildNodes.Add(SystemNode.ToSharedRef())
924   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
927     Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
928     Если (EmitterHandle && EmitterHandle->GetEmitterData() && EmitterHandle->GetEmitterData()->GetEditorData())
930       Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> EmitterNode = CreateNodeForEmitter(OldRootChildNodes, *EmitterHandle);
931       Если (EmitterNode.IsValid())
933         Вызывает NewRootChildNodes.Add(EmitterNode.ToSharedRef())
939 Вызывает RootCurveSelectionTreeNode->SetChildNodes(NewRootChildNodes)
940 Вызывает RootCurveSelectionTreeNode->UpdateSortIndices(0)
941 Вызывает RootCurveSelectionTreeNode->ResetCachedEnabledState()
943 Записывает в bRefreshPending значение false
944 Вызывает OnRefreshedDelegate.Broadcast()
```

<a id="sym-389658"></a>

## UNiagaraCurveSelectionViewModel::RefreshDeferred

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 947 · function

```
void UNiagaraCurveSelectionViewModel::RefreshDeferred()
```

Выполняет присваивание bRefreshPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 947–950

```
949 Записывает в bRefreshPending значение true
```

<a id="sym-389659"></a>

## UNiagaraCurveSelectionViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 952 · function

```
void UNiagaraCurveSelectionViewModel::Tick()
```

AST · строки 952–958

```
954 Если (bRefreshPending)
956   Вызывает Refresh()
```

<a id="sym-389660"></a>

## UNiagaraCurveSelectionViewModel::OnRefreshed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 960 · function

```
FSimpleMulticastDelegate & UNiagaraCurveSelectionViewModel::OnRefreshed()
```

Границы Ctags · строки 960–963

```
962 Возвращает OnRefreshedDelegate
```

<a id="sym-389661"></a>

## UNiagaraCurveSelectionViewModel::OnRequestSelectNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 965 · function

```
UNiagaraCurveSelectionViewModel::FOnRequestSelectNode & UNiagaraCurveSelectionViewModel::OnRequestSelectNode()
```

Границы Ctags · строки 965–968

```
967 Возвращает OnRequestSelectNodeDelegate
```

<a id="sym-389662"></a>

## UNiagaraCurveSelectionViewModel::DataInterfaceCurveChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 970 · function

```
void UNiagaraCurveSelectionViewModel::DataInterfaceCurveChanged(TWeakObjectPtr<UNiagaraDataInterfaceCurveBase> ChangedCurveDataInterfaceWeak) const
```

AST · строки 970–984

```
972 Объявляет — UNiagaraDataInterfaceCurveBase* ChangedCurveDataInterface = ChangedCurveDataInterfaceWeak.Get();
973 Если (ChangedCurveDataInterface != nullptr)
975   Вызывает ChangedCurveDataInterface->UpdateLUT()
976   Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = SystemViewModelWeak.Pin();
977   Если (SystemViewModel.IsValid())
979     Объявляет — TGuardValue<bool> RefreshGuard(bHandlingInternalCurveChanged, true);
980     Объявляет — TArray<UObject*> ChangedObjects = { ChangedCurveDataInterface };
981     Вызывает SystemViewModel->NotifyDataObjectChanged(ChangedObjects, ENiagaraDataObjectChange::Changed)
```

<a id="sym-389663"></a>

## UNiagaraCurveSelectionViewModel::StackEditorDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 986 · function

```
void UNiagaraCurveSelectionViewModel::StackEditorDataChanged()
```

AST · строки 986–992

```
988 Если (SystemViewModelWeak.IsValid())
990   Записывает в bRefreshPending значение true
```

<a id="sym-389664"></a>

## UNiagaraCurveSelectionViewModel::UserParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraCurveSelectionViewModel.cpp, строка 994 · function

```
void UNiagaraCurveSelectionViewModel::UserParametersChanged()
```

AST · строки 994–1000

```
996 Если (SystemViewModelWeak.IsValid())
998   Записывает в bRefreshPending значение true
```

<a id="sym-389665"></a>

## FNiagaraEmitterHandleViewModel::FNiagaraEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 24 · function

```
FNiagaraEmitterHandleViewModel::FNiagaraEmitterHandleViewModel(bool bInIsForDataProcessingOnly)
```

AST · строки 24–31

```
25 Инициализирует — : EmitterHandleIndex(INDEX_NONE) , EmitterHandle(nullptr) , EmitterViewModel(MakeShared<FNiagaraEmitterViewModel>(bInIsForDataProcessingOnly)) , EmitterStackViewModel(NewObject<UNiagaraStackViewModel>(GetTransientPackage())) , bIsRenamePending(false)
30 Пустое тело функции.
```

<a id="sym-389666"></a>

## FNiagaraEmitterHandleViewModel::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 33 · function

```
bool FNiagaraEmitterHandleViewModel::IsValid() const
```

AST · строки 33–45

```
35 Если (EmitterHandleIndex != INDEX_NONE && EmitterHandle != nullptr)
37   Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = OwningSystemViewModelWeak.Pin();
38   Если (SystemViewModel.IsValid() && SystemViewModel->IsValid())
40     Объявляет — UNiagaraSystem& System = SystemViewModel->GetSystem();
41     Возвращает EmitterHandleIndex < System.GetNumEmitters() && &System.GetEmitterHandle(EmitterHandleIndex) == EmitterHandle
44 Возвращает false
```

<a id="sym-389667"></a>

## FNiagaraEmitterHandleViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 47 · function

```
void FNiagaraEmitterHandleViewModel::Cleanup()
```

AST · строки 47–55

```
49 Вызывает EmitterViewModel->Cleanup()
50 Если (EmitterStackViewModel != nullptr)
52   Вызывает EmitterStackViewModel->Finalize()
53   Записывает в EmitterStackViewModel значение nullptr
```

<a id="sym-389668"></a>

## FNiagaraEmitterHandleViewModel::GetRendererEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 57 · function

```
void FNiagaraEmitterHandleViewModel::GetRendererEntries(TArray<UNiagaraStackEntry * > & InRenderingEntries)
```

AST · строки 57–77

```
59 Вызывает InRenderingEntries.Empty()
60 Объявляет — UNiagaraStackRoot* StackRoot = Cast<UNiagaraStackRoot>(EmitterStackViewModel->GetRootEntry());
61 Если (StackRoot)
63   Объявляет — TArray<UNiagaraStackEntry*> Children;
64   Объявляет — UNiagaraStackRenderItemGroup* RendererGroup = StackRoot->GetRenderGroup();
65   Если (RendererGroup != nullptr)
67     Вызывает RendererGroup->GetUnfilteredChildren(Children)
68     Перебор — for (UNiagaraStackEntry* Child : Children)
70       Если (UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(Child))
72         Вызывает InRenderingEntries.Add(Child)
```

<a id="sym-389669"></a>

## FNiagaraEmitterHandleViewModel::GetOwningSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 79 · function

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraEmitterHandleViewModel::GetOwningSystemViewModel() const
```

AST · строки 79–84

```
81 Объявляет — TSharedPtr<FNiagaraSystemViewModel> OwningSystemViewModelPinned = OwningSystemViewModelWeak.Pin();
82 Вызывает checkf(OwningSystemViewModelPinned.IsValid(), TEXT("Owning system view model was destroyed before child handle view model."))
83 Возвращает OwningSystemViewModelPinned.ToSharedRef()
```

<a id="sym-389670"></a>

## FNiagaraEmitterHandleViewModel::AddMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 86 · function

```
FGuid FNiagaraEmitterHandleViewModel::AddMessage(UNiagaraMessageData * NewMessage,const FGuid & InNewGuid) const
```

AST · строки 86–96

```
88 Если (ensureMsgf(EmitterHandle != nullptr, TEXT("EmitterHandleViewModel had a null EmitterHandle!")))
90   Объявляет — const FGuid NewGuid = InNewGuid.IsValid() ? InNewGuid : FGuid::NewGuid();
92   Вызывает EmitterHandle->GetInstance().Emitter->GetMessageStore().AddMessage(NewGuid, NewMessage)
93   Возвращает NewGuid
95 Возвращает FGuid()
```

<a id="sym-389671"></a>

## FNiagaraEmitterHandleViewModel::RemoveMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 98 · function

```
void FNiagaraEmitterHandleViewModel::RemoveMessage(const FGuid & MessageKey) const
```

AST · строки 98–104

```
100 Если (ensureMsgf(EmitterHandle != nullptr, TEXT("EmitterHandleViewModel had a null EmitterHandle!")))
102   Вызывает EmitterHandle->GetInstance().Emitter->GetMessageStore().RemoveMessage(MessageKey)
```

<a id="sym-389672"></a>

## FNiagaraEmitterHandleViewModel::~FNiagaraEmitterHandleViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 106 · function

```
FNiagaraEmitterHandleViewModel::~FNiagaraEmitterHandleViewModel()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Cleanup()
```

<a id="sym-389673"></a>

## FNiagaraEmitterHandleViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 112 · function

```
void FNiagaraEmitterHandleViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InOwningSystemViewModel,int32 InEmitterHandleIndex,TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

AST · строки 112–121

```
114 Записывает в OwningSystemViewModelWeak значение InOwningSystemViewModel
115 Записывает в EmitterHandleIndex значение InEmitterHandleIndex
116 Записывает в EmitterHandle значение &InOwningSystemViewModel->GetSystem().GetEmitterHandle(InEmitterHandleIndex)
117 Объявляет — FVersionedNiagaraEmitter Emitter = EmitterHandle != nullptr ? EmitterHandle->GetInstance() : FVersionedNiagaraEmitter();
118 Вызывает EmitterViewModel->Initialize(Emitter, InSimulation)
119 Вызывает EmitterViewModel->OnEmitterSelectionRequested().BindSP(this, &FNiagaraEmitterHandleViewModel::RequestEmitterSelection)
120 Вызывает EmitterStackViewModel->InitializeWithViewModels(InOwningSystemViewModel, this->AsShared(), FNiagaraStackViewModelOptions(false, true))
```

<a id="sym-389674"></a>

## FNiagaraEmitterHandleViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 123 · function

```
void FNiagaraEmitterHandleViewModel::Reset()
```

AST · строки 123–131

```
125 Вызывает EmitterStackViewModel->Reset()
126 Вызывает OwningSystemViewModelWeak.Reset()
127 Записывает в EmitterHandleIndex значение INDEX_NONE
128 Записывает в EmitterHandle значение nullptr
129 Вызывает EmitterViewModel->OnEmitterSelectionRequested().Unbind()
130 Вызывает EmitterViewModel->Reset()
```

<a id="sym-389675"></a>

## FNiagaraEmitterHandleViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 133 · function

```
void FNiagaraEmitterHandleViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 133–139

```
135 Если (EmitterStackViewModel != nullptr)
137   Вызывает Collector.AddReferencedObject(EmitterStackViewModel)
```

<a id="sym-389676"></a>

## FNiagaraEmitterHandleViewModel::SetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 141 · function

```
void FNiagaraEmitterHandleViewModel::SetSimulation(TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

Передаёт управление EmitterViewModel->SetSimulation с аргументами InSimulation. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает EmitterViewModel->SetSimulation(InSimulation)
```

<a id="sym-389677"></a>

## FNiagaraEmitterHandleViewModel::GetId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 146 · function

```
FGuid FNiagaraEmitterHandleViewModel::GetId() const
```

AST · строки 146–153

```
148 Если (EmitterHandle)
150   Возвращает EmitterHandle->GetId()
152 Возвращает FGuid()
```

<a id="sym-389678"></a>

## FNiagaraEmitterHandleViewModel::GetErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 155 · function

```
FText FNiagaraEmitterHandleViewModel::GetErrorText() const
```

AST · строки 155–167

```
157 Выбор ветви — switch (EmitterViewModel->GetLatestCompileStatus())
159   Ветка ENiagaraScriptCompileStatus::NCS_Unknown
160   Ветка ENiagaraScriptCompileStatus::NCS_BeingCreated
161     Возвращает LOCTEXT("NiagaraEmitterHandleCompileStatusUnknown", "Needs compilation & refresh.")
162   Ветка ENiagaraScriptCompileStatus::NCS_UpToDate
163     Возвращает LOCTEXT("NiagaraEmitterHandleCompileStatusUpToDate", "Compiled")
164   Ветка default
165     Возвращает LOCTEXT("NiagaraEmitterHandleCompileStatusError", "Error! Needs compilation & refresh.")
```

<a id="sym-389679"></a>

## FNiagaraEmitterHandleViewModel::GetErrorTextColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 169 · function

```
FSlateColor FNiagaraEmitterHandleViewModel::GetErrorTextColor() const
```

AST · строки 169–181

```
171 Выбор ветви — switch (EmitterViewModel->GetLatestCompileStatus())
173   Ветка ENiagaraScriptCompileStatus::NCS_Unknown
174   Ветка ENiagaraScriptCompileStatus::NCS_BeingCreated
175     Возвращает FSlateColor(FLinearColor::Yellow)
176   Ветка ENiagaraScriptCompileStatus::NCS_UpToDate
177     Возвращает FSlateColor(FLinearColor::Green)
178   Ветка default
179     Возвращает FSlateColor(FLinearColor::Red)
```

<a id="sym-389680"></a>

## FNiagaraEmitterHandleViewModel::GetErrorTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 183 · function

```
EVisibility FNiagaraEmitterHandleViewModel::GetErrorTextVisibility() const
```

AST · строки 183–186

```
185 Возвращает EmitterViewModel->GetLatestCompileStatus() != ENiagaraScriptCompileStatus::NCS_UpToDate ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-389681"></a>

## FNiagaraEmitterHandleViewModel::GetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 188 · function

```
FName FNiagaraEmitterHandleViewModel::GetName() const
```

AST · строки 188–195

```
190 Если (EmitterHandle)
192   Возвращает EmitterHandle->GetName()
194 Возвращает FName()
```

<a id="sym-389682"></a>

## FNiagaraEmitterHandleViewModel::SetName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 197 · function

```
void FNiagaraEmitterHandleViewModel::SetName(FName InName)
```

AST · строки 197–213

```
199 Если (EmitterHandle && EmitterHandle->GetName().IsEqual(InName, ENameCase::CaseSensitive, false))
201   Завершает вызов без значения
204 Если (EmitterHandle)
206   Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("NiagaraEmitterEditor", "EditEmitterNameTransaction", "Edit emitter name"));
207   Объявляет — UNiagaraSystem& System = GetOwningSystemViewModel()->GetSystem();
208   Вызывает System.Modify()
209   Вызывает EmitterHandle->SetName(InName, System)
210   Вызывает OnPropertyChangedDelegate.Broadcast()
211   Вызывает OnNameChangedDelegate.Broadcast()
```

<a id="sym-389683"></a>

## FNiagaraEmitterHandleViewModel::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 215 · function

```
FText FNiagaraEmitterHandleViewModel::GetNameText() const
```

AST · строки 215–222

```
217 Если (EmitterHandle)
219   Возвращает FText::FromName(EmitterHandle->GetName())
221 Возвращает FText()
```

<a id="sym-389684"></a>

## FNiagaraEmitterHandleViewModel::CanRenameEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 224 · function

```
bool FNiagaraEmitterHandleViewModel::CanRenameEmitter() const
```

AST · строки 224–227

```
226 Возвращает GetOwningSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset
```

<a id="sym-389685"></a>

## FNiagaraEmitterHandleViewModel::OnNameTextComitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 229 · function

```
void FNiagaraEmitterHandleViewModel::OnNameTextComitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 229–232

```
231 Вызывает SetName(*InText.ToString())
```

<a id="sym-389686"></a>

## FNiagaraEmitterHandleViewModel::VerifyNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 234 · function

```
bool FNiagaraEmitterHandleViewModel::VerifyNameTextChanged(const FText & NewText,FText & OutErrorMessage)
```

AST · строки 234–260

```
236 Объявляет — static const FString ReservedNames[] = { TEXT("Particles"), TEXT("Local"), TEXT("Engine"), TEXT("Transient"), TEXT("User"), TEXT("Emitter"), TEXT("Module"), TEXT("NPC") };
248 Объявляет — FString NewString = NewText.ToString();
249 Если (NewText.IsEmptyOrWhitespace())
251   Записывает в OutErrorMessage значение NSLOCTEXT("NiagaraEmitterEditor", "NiagaraInputNameEmptyWarn", "Cannot have empty name!")
252   Возвращает false
254 Иначе
254   Если (Algo::Find(ReservedNames, NewString) != nullptr)
256     Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("NiagaraEmitterEditor", "NiagaraInputNameReservedWarn", "Cannot use reserved name \"{0}\"!"), NewText)
257     Возвращает false
259 Возвращает true
```

<a id="sym-389687"></a>

## FNiagaraEmitterHandleViewModel::GetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 262 · function

```
bool FNiagaraEmitterHandleViewModel::GetIsEnabled() const
```

AST · строки 262–269

```
264 Если (EmitterHandle)
266   Возвращает EmitterHandle->GetIsEnabled()
268 Возвращает false
```

<a id="sym-389688"></a>

## FNiagaraEmitterHandleViewModel::SetIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 271 · function

```
bool FNiagaraEmitterHandleViewModel::SetIsEnabled(bool bInIsEnabled,bool bRequestRecompile)
```

AST · строки 271–284

```
273 Если (EmitterHandle && EmitterHandle->GetIsEnabled() != bInIsEnabled)
275   Объявляет — FScopedTransaction ScopedTransaction(NSLOCTEXT("NiagaraEmitterEditor", "EditEmitterEnabled", "Change emitter enabled state"));
276   Вызывает GetOwningSystemViewModel()->GetSystem().Modify()
277   Вызывает EmitterHandle->SetIsEnabled(bInIsEnabled, GetOwningSystemViewModel()->GetSystem(), bRequestRecompile)
278   Вызывает OnPropertyChangedDelegate.Broadcast()
280   Возвращает true
283 Возвращает false
```

<a id="sym-389689"></a>

## FNiagaraEmitterHandleViewModel::GetIsIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 286 · function

```
bool FNiagaraEmitterHandleViewModel::GetIsIsolated() const
```

AST · строки 286–289

```
288 Возвращает EmitterHandle != nullptr && EmitterHandle->IsIsolated()
```

<a id="sym-389690"></a>

## FNiagaraEmitterHandleViewModel::SetIsIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 291 · function

```
void FNiagaraEmitterHandleViewModel::SetIsIsolated(bool bInIsIsolated)
```

AST · строки 291–307

```
293 Объявляет — bool bWasIsolated = GetIsIsolated();
294 Объявляет — bool bStateChanged = bWasIsolated != bInIsIsolated;
296 Объявляет — TArray<FGuid> EmitterIds;
298 Если (bStateChanged)
300   Если (bInIsIsolated)
302     Вызывает EmitterIds.Add(EmitterHandle->GetId())
305   Вызывает GetOwningSystemViewModel()->IsolateEmitters(EmitterIds)
```

<a id="sym-389691"></a>

## FNiagaraEmitterHandleViewModel::ToggleIsIsolated

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 309 · function

```
void FNiagaraEmitterHandleViewModel::ToggleIsIsolated()
```

AST · строки 309–312

```
311 Вызывает GetOwningSystemViewModel()->ToggleEmitterIsolation(AsShared())
```

<a id="sym-389692"></a>

## FNiagaraEmitterHandleViewModel::RequestCaptureThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 314 · function

```
void FNiagaraEmitterHandleViewModel::RequestCaptureThumbnail()
```

AST · строки 314–317

```
316 Вызывает GetOwningSystemViewModel()->OnEmitterThumbnailRequested().ExecuteIfBound(GetEmitterHandle()->GetId())
```

<a id="sym-389693"></a>

## FNiagaraEmitterHandleViewModel::GetOwningSystemEditMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 319 · function

```
ENiagaraSystemViewModelEditMode FNiagaraEmitterHandleViewModel::GetOwningSystemEditMode() const
```

AST · строки 319–322

```
321 Возвращает GetOwningSystemViewModel()->GetEditMode()
```

<a id="sym-389694"></a>

## FNiagaraEmitterHandleViewModel::GetIsEnabledCheckState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 324 · function

```
ECheckBoxState FNiagaraEmitterHandleViewModel::GetIsEnabledCheckState() const
```

AST · строки 324–331

```
326 Если (EmitterHandle)
328   Возвращает EmitterHandle->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
330 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-389695"></a>

## FNiagaraEmitterHandleViewModel::OnIsEnabledCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 333 · function

```
void FNiagaraEmitterHandleViewModel::OnIsEnabledCheckStateChanged(ECheckBoxState InCheckState)
```

Передаёт управление SetIsEnabled с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает SetIsEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-389696"></a>

## FNiagaraEmitterHandleViewModel::GetEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 338 · function

```
FNiagaraEmitterHandle * FNiagaraEmitterHandleViewModel::GetEmitterHandle()
```

AST · строки 338–341

```
340 Возвращает EmitterHandle
```

<a id="sym-389697"></a>

## FNiagaraEmitterHandleViewModel::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 343 · function

```
TSharedRef<FNiagaraEmitterViewModel> FNiagaraEmitterHandleViewModel::GetEmitterViewModel()
```

AST · строки 343–346

```
345 Возвращает EmitterViewModel
```

<a id="sym-389698"></a>

## FNiagaraEmitterHandleViewModel::GetEmitterStackViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 348 · function

```
UNiagaraStackViewModel * FNiagaraEmitterHandleViewModel::GetEmitterStackViewModel()
```

AST · строки 348–351

```
350 Возвращает EmitterStackViewModel
```

<a id="sym-389699"></a>

## FNiagaraEmitterHandleViewModel::GetIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 353 · function

```
bool FNiagaraEmitterHandleViewModel::GetIsRenamePending() const
```

AST · строки 353–356

```
355 Возвращает bIsRenamePending
```

<a id="sym-389700"></a>

## FNiagaraEmitterHandleViewModel::SetIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 358 · function

```
void FNiagaraEmitterHandleViewModel::SetIsRenamePending(bool bInIsRenamePending)
```

Выполняет присваивание bIsRenamePending из bInIsRenamePending. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в bIsRenamePending значение bInIsRenamePending
```

<a id="sym-389701"></a>

## FNiagaraEmitterHandleViewModel::RequestEmitterSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 363 · function

```
void FNiagaraEmitterHandleViewModel::RequestEmitterSelection(bool bClearSelection)
```

AST · строки 363–366

```
365 Вызывает GetOwningSystemViewModel()->GetSelectionViewModel()->UpdateSelectedEntries({GetEmitterStackViewModel()->GetRootEntry()}, {}, bClearSelection)
```

<a id="sym-389702"></a>

## FNiagaraEmitterHandleViewModel::BeginDebugEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 368 · function

```
void FNiagaraEmitterHandleViewModel::BeginDebugEmitter()
```

AST · строки 368–375

```
371 Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
372   Если (EmitterHandle)
373     Вызывает SNiagaraDebugger::InvokeDebugger(*EmitterHandle)
```

<a id="sym-389703"></a>

## FNiagaraEmitterHandleViewModel::OnPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 377 · function

```
FNiagaraEmitterHandleViewModel::FOnPropertyChanged & FNiagaraEmitterHandleViewModel::OnPropertyChanged()
```

Границы Ctags · строки 377–380

```
379 Возвращает OnPropertyChangedDelegate
```

<a id="sym-389704"></a>

## FNiagaraEmitterHandleViewModel::OnNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterHandleViewModel.cpp, строка 382 · function

```
FNiagaraEmitterHandleViewModel::FOnNameChanged & FNiagaraEmitterHandleViewModel::OnNameChanged()
```

Границы Ctags · строки 382–385

```
384 Возвращает OnNameChangedDelegate
```

<a id="sym-389705"></a>

## FNiagaraEmitterViewModel::FNiagaraEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 42 · function

```
FNiagaraEmitterViewModel::FNiagaraEmitterViewModel(bool bInIsForDataProcessingOnly)
```

AST · строки 42–49

```
43 Инициализирует — : EmitterWeakPtr(FVersionedNiagaraEmitterWeakPtr(nullptr, FGuid())) , SharedScriptViewModel(MakeShareable(new FNiagaraScriptViewModel(LOCTEXT("SharedDisplayName", "Graph"), ENiagaraParameterEditMode::EditAll, bInIsForDataProcessingOnly))) , SummaryViewHierarchyViewModel(NewObject<UNiagaraSummaryViewViewModel>()) , bUpdatingSelectionInternally(false) , ExecutionStateEnum(StaticEnum<ENiagaraExecutionState>())
48 Пустое тело функции.
```

<a id="sym-389706"></a>

## FNiagaraEmitterViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 51 · function

```
void FNiagaraEmitterViewModel::Cleanup()
```

AST · строки 51–82

```
53 Если (NewParentWindow.IsValid())
55   Вызывает NewParentWindow.Reset()
58 Если (EmitterWeakPtr.Emitter.IsValid())
60   Вызывает EmitterWeakPtr.Emitter->OnEmitterVMCompiled().RemoveAll(this)
61   Вызывает EmitterWeakPtr.Emitter->OnPropertiesChanged().RemoveAll(this)
64 Если (SharedScriptViewModel.IsValid())
66   Вызывает SharedScriptViewModel->GetGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().RemoveAll(this)
67   Вызывает SharedScriptViewModel.Reset()
70 Если (SummaryViewHierarchyViewModel != nullptr)
72   Вызывает SummaryViewHierarchyViewModel->Finalize()
73   Записывает в SummaryViewHierarchyViewModel значение nullptr
76 Если (EmitterWeakPtr.IsValid())
78   Вызывает GetEditorData().OnPersistentDataChanged().RemoveAll(this)
81 Вызывает RemoveScriptEventHandlers()
```

<a id="sym-389707"></a>

## FNiagaraEmitterViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 84 · function

```
bool FNiagaraEmitterViewModel::Initialize(const FVersionedNiagaraEmitter & InEmitter,TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

AST · строки 84–92

```
86 Вызывает SetEmitter(InEmitter)
87 Вызывает SetSimulation(InSimulation)
88 Вызывает SummaryViewHierarchyViewModel->Initialize(AsShared())
89 Вызывает SummaryViewHierarchyViewModel->GetOnHierarchyChangedDelegate().AddSP(this, &FNiagaraEmitterViewModel::OnSummaryViewHierarchyChanged)
90 Вызывает GetEditorData().OnSummaryViewStateChanged().AddSP(this, &FNiagaraEmitterViewModel::UpdateSelectionOnSummaryViewStateChanged)
91 Возвращает true
```

<a id="sym-389708"></a>

## FNiagaraEmitterViewModel::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 94 · function

```
void FNiagaraEmitterViewModel::Reset()
```

AST · строки 94–99

```
96 Вызывает SetEmitter(FVersionedNiagaraEmitter())
97 Вызывает SummaryViewHierarchyViewModel->GetOnHierarchyChangedDelegate().RemoveAll(this)
98 Вызывает SetSimulation(nullptr)
```

<a id="sym-389709"></a>

## FNiagaraEmitterViewModel::GetParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 101 · function

```
INiagaraParameterDefinitionsSubscriber * FNiagaraEmitterViewModel::GetParameterDefinitionsSubscriber()
```

AST · строки 101–104

```
103 Возвращает GetEmitter().Emitter
```

<a id="sym-389710"></a>

## FNiagaraEmitterViewModel::~FNiagaraEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 106 · function

```
FNiagaraEmitterViewModel::~FNiagaraEmitterViewModel()
```

AST · строки 106–112

```
108 Вызывает Cleanup()
109 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
```

<a id="sym-389711"></a>

## FNiagaraEmitterViewModel::SetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 114 · function

```
void FNiagaraEmitterViewModel::SetEmitter(FVersionedNiagaraEmitter InEmitter)
```

AST · строки 114–145

```
116 Если (EmitterWeakPtr.IsValid())
118   Вызывает EmitterWeakPtr.Emitter->OnEmitterVMCompiled().RemoveAll(this)
119   Вызывает EmitterWeakPtr.Emitter->OnEmitterGPUCompiled().RemoveAll(this)
120   Вызывает EmitterWeakPtr.Emitter->OnPropertiesChanged().RemoveAll(this)
121   Вызывает UnregisterViewModelWithMap(RegisteredHandle)
124 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
126 Вызывает RemoveScriptEventHandlers()
128 Записывает в EmitterWeakPtr значение InEmitter.ToWeakPtr()
130 Если (EmitterWeakPtr.IsValid())
132   Вызывает EmitterWeakPtr.Emitter->OnEmitterVMCompiled().AddSP(this, &FNiagaraEmitterViewModel::OnVMCompiled)
133   Вызывает EmitterWeakPtr.Emitter->OnPropertiesChanged().AddSP(this, &FNiagaraEmitterViewModel::OnEmitterPropertiesChanged)
134   Вызывает EmitterWeakPtr.Emitter->OnEmitterGPUCompiled().AddSP(this, &FNiagaraEmitterViewModel::OnGPUCompiled)
137 Вызывает AddScriptEventHandlers()
139 Записывает в RegisteredHandle значение RegisterViewModelWithMap(InEmitter.Emitter, this)
141 Вызывает check(SharedScriptViewModel.IsValid())
142 Вызывает SharedScriptViewModel->SetScripts(InEmitter)
144 Вызывает OnEmitterChanged().Broadcast()
```

<a id="sym-389712"></a>

## FNiagaraEmitterViewModel::GetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 147 · function

```
TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> FNiagaraEmitterViewModel::GetSimulation() const
```

AST · строки 147–150

```
149 Возвращает Simulation
```

<a id="sym-389713"></a>

## FNiagaraEmitterViewModel::SetSimulation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 152 · function

```
void FNiagaraEmitterViewModel::SetSimulation(TWeakPtr<FNiagaraEmitterInstance,ESPMode::ThreadSafe> InSimulation)
```

Выполняет присваивание Simulation из InSimulation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в Simulation значение InSimulation
```

<a id="sym-389714"></a>

## FNiagaraEmitterViewModel::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 157 · function

```
FVersionedNiagaraEmitter FNiagaraEmitterViewModel::GetEmitter()
```

Возвращает результат EmitterWeakPtr.ResolveWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает EmitterWeakPtr.ResolveWeakPtr()
```

<a id="sym-389715"></a>

## FNiagaraEmitterViewModel::HasParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 162 · function

```
bool FNiagaraEmitterViewModel::HasParentEmitter() const
```

AST · строки 162–165

```
164 Возвращает EmitterWeakPtr.IsValid() && EmitterWeakPtr.GetEmitterData()->GetParent().Emitter != nullptr
```

<a id="sym-389716"></a>

## FNiagaraEmitterViewModel::GetParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 167 · function

```
FVersionedNiagaraEmitter FNiagaraEmitterViewModel::GetParentEmitter() const
```

AST · строки 167–171

```
169 Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterWeakPtr.GetEmitterData();
170 Возвращает EmitterData ? EmitterData->GetParent() : FVersionedNiagaraEmitter()
```

<a id="sym-389717"></a>

## FNiagaraEmitterViewModel::GetParentNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 173 · function

```
FText FNiagaraEmitterViewModel::GetParentNameText() const
```

AST · строки 173–180

```
175 Если (EmitterWeakPtr.IsValid() && EmitterWeakPtr.GetEmitterData()->GetParent().Emitter != nullptr)
177   Возвращает FText::FromString(EmitterWeakPtr.GetEmitterData()->GetParent().Emitter->GetName())
179 Возвращает FText()
```

<a id="sym-389718"></a>

## FNiagaraEmitterViewModel::GetParentPathNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 182 · function

```
FText FNiagaraEmitterViewModel::GetParentPathNameText() const
```

AST · строки 182–189

```
184 Если (EmitterWeakPtr.IsValid() && EmitterWeakPtr.GetEmitterData()->GetParent().Emitter != nullptr)
186   Возвращает FText::FromString(EmitterWeakPtr.GetEmitterData()->GetParent().Emitter->GetPathName())
188 Возвращает FText()
```

<a id="sym-389719"></a>

## FNiagaraEmitterViewModel::CreateNewParentWindow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 191 · function

```
void FNiagaraEmitterViewModel::CreateNewParentWindow(TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 191–220

```
193 Объявляет — FAssetPickerConfig AssetPickerConfig;
194 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::SingleToggle
195 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
196 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UNiagaraEmitter::StaticClass()->GetClassPathName())
197 Вызывает AssetPickerConfig.OnAssetsActivated.BindSP(this, &FNiagaraEmitterViewModel::UpdateParentEmitter, EmitterHandleViewModel)
199 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
200 Объявляет — TSharedRef<SWidget> AssetPicker = ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig);
202 Объявляет — const FText TitleText = LOCTEXT("NewParentEmitter", "New Parent Emitter");
204 Вызывает SAssignNew(NewParentWindow, SWindow) .Title(TitleText) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(700.f, 300.f)) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false)
210 Вызывает NewParentWindow->SetContent(AssetPicker)
211 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
212 Если (RootWindow.IsValid())
214   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewParentWindow.ToSharedRef(), RootWindow.ToSharedRef())
216 Иначе
218   Вызывает FSlateApplication::Get().AddWindow(NewParentWindow.ToSharedRef())
```

<a id="sym-389720"></a>

## FNiagaraEmitterViewModel::UpdateParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 222 · function

```
void FNiagaraEmitterViewModel::UpdateParentEmitter(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod,TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel)
```

AST · строки 222–243

```
224 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("RemoveParentEmitterTransaction", "Remove Parent Emitter"));
225 Если ((ActivationMethod == EAssetTypeActivationMethod::DoubleClicked || ActivationMethod == EAssetTypeActivationMethod::Opened) && ActivatedAssets.Num() == 1)
227   Если (EmitterWeakPtr.IsValid())
229     Объявляет — FAssetData NewParentData = ActivatedAssets[0];
230     Объявляет — UNiagaraEmitter* NewParentPtr = Cast<UNiagaraEmitter>(NewParentData.GetAsset());
231     Объявляет — UNiagaraEmitter* Emitter = EmitterWeakPtr.Emitter.Get();
232     Если (NewParentPtr && NewParentPtr != Emitter)
234       Вызывает Emitter->PreEditChange(nullptr)
235       Вызывает EmitterWeakPtr.GetEmitterData()->Reparent(FVersionedNiagaraEmitter(NewParentPtr, NewParentPtr->GetExposedVersion().VersionGuid))
236       Вызывает Emitter->MergeChangesFromParent()
237       Вызывает Emitter->PostEditChange()
238       Вызывает EmitterHandleViewModel->GetOwningSystemViewModel()->ResetStack()
239       Вызывает NewParentWindow->RequestDestroyWindow()
```

<a id="sym-389721"></a>

## FNiagaraEmitterViewModel::RemoveParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 245 · function

```
void FNiagaraEmitterViewModel::RemoveParentEmitter()
```

AST · строки 245–251

```
247 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("RemoveParentEmitterTransaction", "Remove Parent Emitter"));
248 Вызывает EmitterWeakPtr.Emitter->Modify()
249 Вызывает EmitterWeakPtr.GetEmitterData()->RemoveParent()
250 Вызывает OnParentRemovedDelegate.Broadcast()
```

<a id="sym-389722"></a>

## FNiagaraEmitterViewModel::GetStatsText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 253 · function

```
FText FNiagaraEmitterViewModel::GetStatsText() const
```

AST · строки 253–318

```
255 Если (Simulation.IsValid())
257   Объявляет — FNiagaraEmitterInstancePtr SimInstance = Simulation.Pin();
258   Если (SimInstance.IsValid())
260     Объявляет — static const FNumberFormattingOptions FractionalFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
264     Объявляет — FNiagaraEmitterInstanceImpl* StatefulSimInstance = SimInstance->AsStateful();
265     Объявляет — const bool bSystemCompiling = SimInstance->GetParentSystemInstance()->GetSystem()->HasOutstandingCompilationRequests();
266     Если (bSystemCompiling || (StatefulSimInstance && !StatefulSimInstance->IsReadyToRun()))
268       Возвращает LOCTEXT("PendingCompile", "Compilation in progress...")
271     Объявляет — const FNiagaraEmitterHandle& Handle = SimInstance->GetEmitterHandle();
272     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
274       Если (Handle.IsValid() == false)
276         Возвращает LOCTEXT("InvalidHandle", "Invalid handle")
279       Если (Handle.GetIsEnabled() == false)
281         Возвращает LOCTEXT("DisabledSimulation", "Emitter is not enabled. Excluded from code.")
284       Если (!Handle.GetEmitterData()->IsValid())
286         Возвращает LOCTEXT("InvalidInstance", "Invalid Emitter! May have compile errors.")
289       Объявляет — int32 QualityLevel = FNiagaraPlatformSet::GetQualityLevel();
290       Если (!EmitterData->IsAllowedByScalability())
292         Возвращает FText::Format(ParticleDisabledDueToScalability, FNiagaraPlatformSet::GetQualityLevelText(QualityLevel))
295       Если (NiagaraCommands::EmitterStatsFormat->GetInt() == 1)
297         Возвращает FText::Format(StatsParticleCountFormat, FText::AsNumber(SimInstance->GetNumParticles()))
299       Иначе
301         Объявляет — constexpr double Megabyte = 1024 * 1024;
302         Объявляет — const float TickTimeMS = FPlatformTime::ToMilliseconds(SimInstance->GetTickTimeCycles());
303         Возвращает FText::Format(StatsFormat, FText::AsNumber(SimInstance->GetNumParticles()), FText::AsNumber(TickTimeMS, &FractionalFormatOptions), FText::AsNumber(static_cast<double>(SimInstance->GetTotalBytesUsed()) / Megabyte, &FractionalFormatOptions), ExecutionStateEnum->GetDisplayNameTextByValue(static_cast<int32>(SimInstance->GetExecutionState())))
312 Иначе
312   Если (!EmitterWeakPtr.GetEmitterData()->IsReadyToRun())
314     Возвращает LOCTEXT("SimulationNotReady", "Preparing simulation...")
317 Возвращает LOCTEXT("NoActivePreview", "No running preview...")
```

<a id="sym-389723"></a>

## FNiagaraEmitterViewModel::GetSharedScriptViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 320 · function

```
TSharedRef<FNiagaraScriptViewModel> FNiagaraEmitterViewModel::GetSharedScriptViewModel()
```

Возвращает результат SharedScriptViewModel.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает SharedScriptViewModel.ToSharedRef()
```

<a id="sym-389724"></a>

## FNiagaraEmitterViewModel::GetSummaryHierarchyViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 325 · function

```
UNiagaraSummaryViewViewModel * FNiagaraEmitterViewModel::GetSummaryHierarchyViewModel()
```

AST · строки 325–328

```
327 Возвращает SummaryViewHierarchyViewModel
```

<a id="sym-389725"></a>

## FNiagaraEmitterViewModel::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 330 · function

```
const UNiagaraEmitterEditorData & FNiagaraEmitterViewModel::GetEditorData() const
```

Границы Ctags · строки 330–338

```
332 Если (EmitterWeakPtr.Emitter.IsValid())
334   Возвращает *CastChecked<UNiagaraEmitterEditorData>(EmitterWeakPtr.GetEmitterData()->GetEditorData())
337 Возвращает *GetDefault<UNiagaraEmitterEditorData>()
```

<a id="sym-389726"></a>

## FNiagaraEmitterViewModel::GetEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 340 · function

```
UNiagaraEmitterEditorData & FNiagaraEmitterViewModel::GetEditorData()
```

Границы Ctags · строки 340–348

```
342 Если (EmitterWeakPtr.IsValid())
344   Возвращает *CastChecked<UNiagaraEmitterEditorData>(EmitterWeakPtr.GetEmitterData()->GetEditorData())
347 Возвращает *GetMutableDefault<UNiagaraEmitterEditorData>()
```

<a id="sym-389727"></a>

## FNiagaraEmitterViewModel::GetEmitterMessageStores

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 350 · function

```
void FNiagaraEmitterViewModel::GetEmitterMessageStores(TArray<FNiagaraMessageSourceAndStore> & OutMessageStores)
```

AST · строки 350–362

```
352 Если (EmitterWeakPtr.IsValid())
354   Вызывает OutMessageStores.Add(FNiagaraMessageSourceAndStore(*EmitterWeakPtr.Emitter, EmitterWeakPtr.Emitter->GetMessageStore()))
355   Объявляет — TArray<UNiagaraScript*> Scripts;
356   Вызывает EmitterWeakPtr.GetEmitterData()->GetScripts(Scripts, false)
357   Перебор — for (UNiagaraScript* Script : Scripts)
359     Вызывает FNiagaraEditorUtilities::GetScriptMessageStores(Script, OutMessageStores)
```

<a id="sym-389728"></a>

## FNiagaraEmitterViewModel::AddEventHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 364 · function

```
void FNiagaraEmitterViewModel::AddEventHandler(FNiagaraEventScriptProperties & EventScriptProperties,bool bResetGraphForOutput)
```

AST · строки 364–375

```
366 Записывает в EventScriptProperties.Script значение NewObject<UNiagaraScript>(GetEmitter().Emitter, MakeUniqueObjectName(GetEmitter().Emitter, UNiagaraScript::StaticClass(), "EventScript"), EObjectFlags::RF_Transactional)
367 Вызывает EventScriptProperties.Script->SetUsage(ENiagaraScriptUsage::ParticleEventScript)
368 Вызывает EventScriptProperties.Script->SetUsageId(FGuid::NewGuid())
369 Вызывает EventScriptProperties.Script->SetLatestSource(GetSharedScriptViewModel()->GetGraphViewModel()->GetScriptSource())
370 Вызывает EmitterWeakPtr.Emitter->AddEventHandler(EventScriptProperties, EmitterWeakPtr.Version)
371 Если (bResetGraphForOutput)
373   Вызывает FNiagaraStackGraphUtilities::ResetGraphForOutput(*GetSharedScriptViewModel()->GetGraphViewModel()->GetGraph(), ENiagaraScriptUsage::ParticleEventScript, EventScriptProperties.Script->GetUsageId())
```

<a id="sym-389729"></a>

## FNiagaraEmitterViewModel::OnGPUCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 377 · function

```
void FNiagaraEmitterViewModel::OnGPUCompiled(FVersionedNiagaraEmitter InEmitter)
```

Передаёт управление OnVMCompiled с аргументами InEmitter. Сам вызов записан как отдельная инструкция.

AST · строки 377–381

```
380 Вызывает OnVMCompiled(InEmitter)
```

<a id="sym-389730"></a>

## FNiagaraEmitterViewModel::OnVMCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 383 · function

```
void FNiagaraEmitterViewModel::OnVMCompiled(FVersionedNiagaraEmitter InEmitter)
```

AST · строки 383–486

```
385 Объявляет — FVersionedNiagaraEmitter Emitter = EmitterWeakPtr.ResolveWeakPtr();
386 Если (InEmitter == Emitter)
388   Объявляет — TArray<ENiagaraScriptCompileStatus> CompileStatuses;
389   Объявляет — TArray<FString> CompileErrors;
390   Объявляет — TArray<FString> CompilePaths;
391   Объявляет — TArray<TPair<ENiagaraScriptUsage, int32> > Usages;
393   Объявляет — ENiagaraScriptCompileStatus AggregateStatus = ENiagaraScriptCompileStatus::NCS_UpToDate;
394   Объявляет — FString AggregateErrors;
396   Объявляет — TArray<UNiagaraScript*> Scripts;
397   Объявляет — FVersionedNiagaraEmitterData* EmitterData = Emitter.GetEmitterData();
398   Вызывает EmitterData->GetScripts(Scripts, true)
400   Объявляет — int32 EventsFound = 0;
401   Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
403     Объявляет — UNiagaraScript* Script = Scripts[i];
404     Если (Script != nullptr && Script->GetVMExecutableData().IsValid())
406       Вызывает CompileStatuses.Add(Script->GetVMExecutableData().LastCompileStatus)
407       Вызывает CompileErrors.Add(Script->GetVMExecutableData().ErrorMsg)
408       Вызывает CompilePaths.Add(Script->GetPathName())
410       Если (Script->GetUsage() == ENiagaraScriptUsage::ParticleEventScript)
412         Вызывает Usages.Add(TPair<ENiagaraScriptUsage, int32>(Script->GetUsage(), EventsFound))
413         Операция — EventsFound++
415       Иначе
417         Вызывает Usages.Add(TPair<ENiagaraScriptUsage, int32>(Script->GetUsage(), 0))
420     Иначе
422       Вызывает CompileStatuses.Add(ENiagaraScriptCompileStatus::NCS_Unknown)
423       Вызывает CompileErrors.Add(TEXT("Invalid script pointer!"))
424       Вызывает CompilePaths.Add(TEXT("Unknown..."))
425       Вызывает Usages.Add(TPair<ENiagaraScriptUsage, int32>(ENiagaraScriptUsage::Function, 0))
431   Объявляет — TArray<UNiagaraScript*> GPUScripts;
435   Объявляет — UNiagaraScript* GPUScript = EmitterData->GetGPUComputeScript();
436   Вызывает GPUScripts.Add(GPUScript)
440   Перебор — for (UNiagaraScript* GPUScript : GPUScripts)
442     Если (GPUScript)
444       Объявляет — const FNiagaraShaderScript* ShaderScript = GPUScript->GetRenderThreadScript();
445       Если (!ShaderScript)
446         Завершает вызов без значения
448       Цикл — for (int32 i = 0; i < Scripts.Num(); i++)
450         Если (CompileStatuses.Num() > i && CompileErrors.Num() > i && Scripts[i] != nullptr && GPUScript->ContainsUsage(Scripts[i]->Usage))
452           Объявляет — const TArray<FString>& NewErrors = ShaderScript->GetCompileErrors();
453           Объявляет — bool bErrors = false;
454           Перебор — for (const FString& ErrorStr : NewErrors)
456             Если (ErrorStr.Contains(TEXT("err0r")))
458               Обновляет CompileErrors[i] операцией += с ErrorStr + TEXT("\n")
459               Записывает в bErrors значение true
463           Если (bErrors)
465             Записывает в CompileStatuses[i] значение ENiagaraScriptCompileStatus::NCS_Error
473   Цикл — for (int32 i = 0; i < CompileStatuses.Num(); i++)
475     Записывает в AggregateStatus значение FNiagaraEditorUtilities::UnionCompileStatus(AggregateStatus, CompileStatuses[i])
476     Обновляет AggregateErrors операцией += с CompilePaths[i] + TEXT(" ") + FNiagaraEditorUtilities::StatusToText(CompileStatuses[i]).ToString() + TEXT("\n")
477     Обновляет AggregateErrors операцией += с CompileErrors[i] + TEXT("\n")
480   Если (SharedScriptViewModel.IsValid())
482     Вызывает SharedScriptViewModel->UpdateCompileStatus(AggregateStatus, AggregateErrors, CompileStatuses, CompileErrors, CompilePaths, Scripts)
485 Вызывает OnScriptCompiled().Broadcast(nullptr, FGuid())
```

<a id="sym-389731"></a>

## FNiagaraEmitterViewModel::GetLatestCompileStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 488 · function

```
ENiagaraScriptCompileStatus FNiagaraEmitterViewModel::GetLatestCompileStatus()
```

AST · строки 488–505

```
490 Вызывает check(SharedScriptViewModel.IsValid())
491 Объявляет — ENiagaraScriptCompileStatus UnionStatus = SharedScriptViewModel->GetLatestCompileStatus();
493 Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterWeakPtr.GetEmitterData();
494 Если (EmitterData && EmitterData->SimTarget == ENiagaraSimTarget::GPUComputeSim)
496   Если (UnionStatus != ENiagaraScriptCompileStatus::NCS_Dirty)
498     Если (!EmitterData->GetGPUComputeScript()->AreScriptAndSourceSynchronized())
500       Записывает в UnionStatus значение ENiagaraScriptCompileStatus::NCS_Dirty
504 Возвращает UnionStatus
```

<a id="sym-389732"></a>

## FNiagaraEmitterViewModel::OnEmitterChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 508 · function

```
FNiagaraEmitterViewModel::FOnEmitterChanged & FNiagaraEmitterViewModel::OnEmitterChanged()
```

Границы Ctags · строки 508–511

```
510 Возвращает OnEmitterChangedDelegate
```

<a id="sym-389733"></a>

## FNiagaraEmitterViewModel::OnPropertyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 513 · function

```
FNiagaraEmitterViewModel::FOnPropertyChanged & FNiagaraEmitterViewModel::OnPropertyChanged()
```

Границы Ctags · строки 513–516

```
515 Возвращает OnPropertyChangedDelegate
```

<a id="sym-389734"></a>

## FNiagaraEmitterViewModel::OnScriptCompiled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 518 · function

```
FNiagaraEmitterViewModel::FOnScriptCompiled & FNiagaraEmitterViewModel::OnScriptCompiled()
```

Границы Ctags · строки 518–521

```
520 Возвращает OnScriptCompiledDelegate
```

<a id="sym-389735"></a>

## FNiagaraEmitterViewModel::OnParentRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 523 · function

```
FNiagaraEmitterViewModel::FOnParentRemoved & FNiagaraEmitterViewModel::OnParentRemoved()
```

Границы Ctags · строки 523–526

```
525 Возвращает OnParentRemovedDelegate
```

<a id="sym-389736"></a>

## FNiagaraEmitterViewModel::OnScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 528 · function

```
FNiagaraEmitterViewModel::FOnScriptGraphChanged & FNiagaraEmitterViewModel::OnScriptGraphChanged()
```

Границы Ctags · строки 528–531

```
530 Возвращает OnScriptGraphChangedDelegate
```

<a id="sym-389737"></a>

## FNiagaraEmitterViewModel::OnScriptParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 533 · function

```
FNiagaraEmitterViewModel::FOnScriptParameterStoreChanged & FNiagaraEmitterViewModel::OnScriptParameterStoreChanged()
```

Границы Ctags · строки 533–536

```
535 Возвращает OnScriptParameterStoreChangedDelegate
```

<a id="sym-389738"></a>

## FNiagaraEmitterViewModel::OnEmitterSelectionRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 538 · function

```
FNiagaraEmitterViewModel::FOnEmitterSelectionRequested & FNiagaraEmitterViewModel::OnEmitterSelectionRequested()
```

Границы Ctags · строки 538–541

```
540 Возвращает OnEmitterSelectionRequestedDelegate
```

<a id="sym-389739"></a>

## FNiagaraEmitterViewModel::AddScriptEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 543 · function

```
void FNiagaraEmitterViewModel::AddScriptEventHandlers()
```

AST · строки 543–566

```
545 Если (FVersionedNiagaraEmitterData* EmitterData = EmitterWeakPtr.GetEmitterData())
547   Объявляет — TArray<UNiagaraScript*> Scripts;
548   Вызывает EmitterData->GetScripts(Scripts, false)
549   Перебор — for (UNiagaraScript* Script : Scripts)
551     Объявляет — UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script->GetLatestSource());
552     Объявляет — FDelegateHandle OnGraphChangedHandle = ScriptSource->NodeGraph->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateThreadSafeSP(this->AsShared(), &FNiagaraEmitterViewModel::ScriptGraphChanged, (const UNiagaraScript*)Script));
554     Объявляет — FDelegateHandle OnGraphNeedRecompileHandle = ScriptSource->NodeGraph->AddOnGraphNeedsRecompileHandler( FOnGraphChanged::FDelegate::CreateThreadSafeSP(this->AsShared(), &FNiagaraEmitterViewModel::ScriptGraphChanged, (const UNiagaraScript*)Script));
557     Вызывает ScriptToOnGraphChangedHandleMap.Add(FObjectKey(Script), OnGraphChangedHandle)
558     Вызывает ScriptToRecompileHandleMap.Add(FObjectKey(Script), OnGraphNeedRecompileHandle)
560     Объявляет — FDelegateHandle OnParameterStoreChangedHandle = Script->RapidIterationParameters.AddOnChangedHandler( FNiagaraParameterStore::FOnChanged::FDelegate::CreateThreadSafeSP( this->AsShared(), &FNiagaraEmitterViewModel::ScriptParameterStoreChanged, (const FNiagaraParameterStore*)&Script->RapidIterationParameters, (const UNiagaraScript*)Script));
563     Вызывает ScriptToOnParameterStoreChangedHandleMap.Add(FObjectKey(Script), OnParameterStoreChangedHandle)
```

<a id="sym-389740"></a>

## FNiagaraEmitterViewModel::RemoveScriptEventHandlers

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 568 · function

```
void FNiagaraEmitterViewModel::RemoveScriptEventHandlers()
```

AST · строки 568–601

```
570 Если (FVersionedNiagaraEmitterData* EmitterData = EmitterWeakPtr.GetEmitterData())
572   Объявляет — TArray<UNiagaraScript*> Scripts;
573   Вызывает EmitterData->GetScripts(Scripts, false)
574   Перебор — for (UNiagaraScript* Script : Scripts)
576     Объявляет — FDelegateHandle* OnGraphChangedHandle = ScriptToOnGraphChangedHandleMap.Find(FObjectKey(Script));
577     Если (OnGraphChangedHandle != nullptr)
579       Объявляет — UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script->GetLatestSource());
580       Вызывает ScriptSource->NodeGraph->RemoveOnGraphChangedHandler(*OnGraphChangedHandle)
583     Объявляет — FDelegateHandle* OnGraphRecompileHandle = ScriptToRecompileHandleMap.Find(FObjectKey(Script));
584     Если (OnGraphRecompileHandle != nullptr)
586       Объявляет — UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(Script->GetLatestSource());
587       Вызывает ScriptSource->NodeGraph->RemoveOnGraphNeedsRecompileHandler(*OnGraphRecompileHandle)
590     Объявляет — FDelegateHandle* OnParameterStoreChangedHandle = ScriptToOnParameterStoreChangedHandleMap.Find(FObjectKey(Script));
591     Если (OnParameterStoreChangedHandle != nullptr)
593       Вызывает Script->RapidIterationParameters.RemoveOnChangedHandler(*OnParameterStoreChangedHandle)
598 Вызывает ScriptToOnGraphChangedHandleMap.Empty()
599 Вызывает ScriptToRecompileHandleMap.Empty()
600 Вызывает ScriptToOnParameterStoreChangedHandleMap.Empty()
```

<a id="sym-389741"></a>

## FNiagaraEmitterViewModel::ScriptGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 603 · function

```
void FNiagaraEmitterViewModel::ScriptGraphChanged(const FEdGraphEditAction & InAction,const UNiagaraScript * OwningScript)
```

Передаёт управление OnScriptGraphChangedDelegate.Broadcast с аргументами InAction, *OwningScript. Сам вызов записан как отдельная инструкция.

AST · строки 603–606

```
605 Вызывает OnScriptGraphChangedDelegate.Broadcast(InAction, *OwningScript)
```

<a id="sym-389742"></a>

## FNiagaraEmitterViewModel::ScriptParameterStoreChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 608 · function

```
void FNiagaraEmitterViewModel::ScriptParameterStoreChanged(const FNiagaraParameterStore * ChangedParameterStore,const UNiagaraScript * OwningScript)
```

Передаёт управление OnScriptParameterStoreChangedDelegate.Broadcast с аргументами *ChangedParameterStore, *OwningScript. Сам вызов записан как отдельная инструкция.

AST · строки 608–611

```
610 Вызывает OnScriptParameterStoreChangedDelegate.Broadcast(*ChangedParameterStore, *OwningScript)
```

<a id="sym-389743"></a>

## FNiagaraEmitterViewModel::OnEmitterPropertiesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 613 · function

```
void FNiagaraEmitterViewModel::OnEmitterPropertiesChanged()
```

AST · строки 613–622

```
616 Если (SharedScriptViewModel.IsValid() && EmitterWeakPtr.Emitter.IsValid())
619   Вызывает SharedScriptViewModel->SetScripts(EmitterWeakPtr.ResolveWeakPtr())
620   Вызывает OnPropertyChangedDelegate.Broadcast()
```

<a id="sym-389744"></a>

## FNiagaraEmitterViewModel::OnSummaryViewHierarchyChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 624 · function

```
void FNiagaraEmitterViewModel::OnSummaryViewHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

AST · строки 624–627

```
626 Вызывает GetEditorData().OnPersistentDataChanged().Broadcast()
```

<a id="sym-389745"></a>

## FNiagaraEmitterViewModel::UpdateSelectionOnSummaryViewStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 629 · function

```
void FNiagaraEmitterViewModel::UpdateSelectionOnSummaryViewStateChanged() const
```

AST · строки 629–635

```
631 Если (GetEditorData().ShouldShowSummaryView())
633   Вызывает OnEmitterSelectionRequestedDelegate.ExecuteIfBound(false)
```

<a id="sym-389746"></a>

## FNiagaraEmitterViewModel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 637 · function

```
FString FNiagaraEmitterViewModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "EmitterViewModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает TEXT("EmitterViewModel")
```

<a id="sym-389747"></a>

## FNiagaraEmitterViewModel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraEmitterViewModel.cpp, строка 642 · function

```
void FNiagaraEmitterViewModel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 642–648

```
644 Если (SummaryViewHierarchyViewModel != nullptr)
646   Вызывает Collector.AddReferencedObject(SummaryViewHierarchyViewModel)
```

<a id="sym-389748"></a>

## FNiagaraMessageLogViewModel::FNiagaraMessageLogViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.cpp, строка 9 · function

```
FNiagaraMessageLogViewModel::FNiagaraMessageLogViewModel(const FName & InMessageLogName,const FGuid & InMessageLogGuidKey,TSharedPtr<class SWidget> & OutMessageLogWidget)
```

AST · строки 9–47

```
10 Инициализирует — : MessageLogGuidKey(InMessageLogGuidKey)
12 Объявляет — FNiagaraMessageManager* MessageManager = FNiagaraMessageManager::Get();
13 Объявляет — TArray<FName> MessageTopicsToSubscribe;
14 Вызывает MessageTopicsToSubscribe.Add(FNiagaraMessageTopics::CompilerTopicName)
15 Вызывает MessageTopicsToSubscribe.Append(MessageManager->GetAdditionalMessageLogTopics())
17 Вызывает FNiagaraMessageManager::Get()->SubscribeToAssetMessagesByTopic( FText::FromString("MessageLogViewModel") , InMessageLogGuidKey , MessageTopicsToSubscribe , MessageManagerRegistrationKey ).BindRaw(this, &FNiagaraMessageLogViewModel::RefreshMessageLog)
24 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
27 Объявляет — auto CreateMessageLogListing = [&MessageLogModule](const FName& LogName)->TSharedRef<IMessageLogListing> { FMessageLogInitializationOptions LogOptions; // Show Pages so that user is never allowed to clear log messages LogOptions.bShowPages = false; LogOptions.bShowFilters = false; LogOptions.bAllowClear = false; LogOptions.MaxPageCount = 1; if (MessageLogModule.IsRegisteredLogListing(LogName)) { return MessageLogModule.GetLogListing(LogName); } else { return MessageLogModule.CreateLogListing(LogName, LogOptions); } };
45 Записывает в MessageLogListing значение CreateMessageLogListing(InMessageLogName)
46 Записывает в OutMessageLogWidget значение MessageLogModule.CreateLogListingWidget(MessageLogListing.ToSharedRef())
```

<a id="sym-389749"></a>

## FNiagaraMessageLogViewModel::FNiagaraMessageLogViewModel::__anon8b1f45dd0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.cpp, строка 27 · function

```
TSharedRef<IMessageLogListing> FNiagaraMessageLogViewModel::FNiagaraMessageLogViewModel::__anon8b1f45dd0102(const FName& LogName)
```

Лямбда AST · строки 27–43

```
27 Захват лямбды — [&MessageLogModule]
28 Объявляет — FMessageLogInitializationOptions LogOptions;
30 Записывает в LogOptions.bShowPages значение false
31 Записывает в LogOptions.bShowFilters значение false
32 Записывает в LogOptions.bAllowClear значение false
33 Записывает в LogOptions.MaxPageCount значение 1
35 Если (MessageLogModule.IsRegisteredLogListing(LogName))
37   Возвращает MessageLogModule.GetLogListing(LogName)
39 Иначе
41   Возвращает MessageLogModule.CreateLogListing(LogName, LogOptions)
```

<a id="sym-389750"></a>

## FNiagaraMessageLogViewModel::~FNiagaraMessageLogViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.cpp, строка 49 · function

```
FNiagaraMessageLogViewModel::~FNiagaraMessageLogViewModel()
```

AST · строки 49–54

```
51 Объявляет — FNiagaraMessageManager* MessageManager = FNiagaraMessageManager::Get();
52 Вызывает MessageManager->Unsubscribe(FText::FromString("MessageLogViewModel"), MessageLogGuidKey, MessageManagerRegistrationKey)
53 Вызывает MessageManager->ClearAssetMessages(MessageLogGuidKey)
```

<a id="sym-389751"></a>

## FNiagaraMessageLogViewModel::RefreshMessageLog

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.cpp, строка 56 · function

```
void FNiagaraMessageLogViewModel::RefreshMessageLog(const TArray<TSharedRef<const INiagaraMessage>> & InNewMessages)
```

AST · строки 56–65

```
58 Вызывает MessageLogListing->ClearMessages()
59 Объявляет — TArray<TSharedRef<FTokenizedMessage>> NewTokenizedMessages;
60 Перебор — for (const TSharedRef<const INiagaraMessage>& NewMessage : InNewMessages)
62   Вызывает NewTokenizedMessages.Add(NewMessage->GenerateTokenizedMessage())
64 Вызывает MessageLogListing->AddMessages(NewTokenizedMessages)
```

<a id="sym-389752"></a>

## FNiagaraMessageLogViewModel::SetMessageLogGuidKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.cpp, строка 67 · function

```
void FNiagaraMessageLogViewModel::SetMessageLogGuidKey(const FGuid & InViewedAssetObjectKey)
```

Выполняет присваивание MessageLogGuidKey из InViewedAssetObjectKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в MessageLogGuidKey значение InViewedAssetObjectKey
```

<a id="sym-389753"></a>

## FNiagaraMessageLogViewModel::FNiagaraMessageLogViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.h, строка 14 · prototype

```
FNiagaraMessageLogViewModel::FNiagaraMessageLogViewModel(const FName & InMessageLogName,const FGuid & InMessageLogGuidKey,TSharedPtr<class SWidget> & OutMessageLogWidget)
```

[Разбор связанной реализации](symbols-0390.md#sym-389748)

<a id="sym-389754"></a>

## FNiagaraMessageLogViewModel::~FNiagaraMessageLogViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.h, строка 16 · prototype

```
FNiagaraMessageLogViewModel::~FNiagaraMessageLogViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389750)

<a id="sym-389755"></a>

## FNiagaraMessageLogViewModel::RefreshMessageLog

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.h, строка 18 · prototype

```
void FNiagaraMessageLogViewModel::RefreshMessageLog(const TArray<TSharedRef<const INiagaraMessage>> & InNewMessages)
```

[Разбор связанной реализации](symbols-0390.md#sym-389751)

<a id="sym-389756"></a>

## FNiagaraMessageLogViewModel::SetMessageLogGuidKey

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraMessageLogViewModel.h, строка 20 · prototype

```
void FNiagaraMessageLogViewModel::SetMessageLogGuidKey(const FGuid & InMessageLogGuidKey)
```

[Разбор связанной реализации](symbols-0390.md#sym-389752)

<a id="sym-389757"></a>

## FNiagaraOverviewGraphViewModel::FNiagaraOverviewGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 26 · function

```
FNiagaraOverviewGraphViewModel::FNiagaraOverviewGraphViewModel()
```

AST · строки 26–32

```
27 Инициализирует — : Commands(MakeShareable(new FUICommandList())) , NodeSelection(MakeShareable(new FNiagaraObjectSelection())) , bUpdatingSystemSelectionFromGraph(false) , bUpdatingGraphSelectionFromSystem(false)
31 Пустое тело функции.
```

<a id="sym-389758"></a>

## FNiagaraOverviewGraphViewModel::~FNiagaraOverviewGraphViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 34 · function

```
FNiagaraOverviewGraphViewModel::~FNiagaraOverviewGraphViewModel()
```

AST · строки 34–49

```
36 Если (bIsForDataProcessingOnly == false)
38   Вызывает GEditor->UnregisterForUndo(this)
41 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModelPinned = SystemViewModel.Pin();
42 Если (SystemViewModelPinned.IsValid())
44   Если (SystemViewModelPinned->GetSelectionViewModel() != nullptr)
46     Вызывает SystemViewModelPinned->GetSelectionViewModel()->OnEntrySelectionChanged().RemoveAll(this)
```

<a id="sym-389759"></a>

## FNiagaraOverviewGraphViewModel::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 51 · function

```
void FNiagaraOverviewGraphViewModel::Initialize(TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 51–67

```
53 Записывает в SystemViewModel значение InSystemViewModel
54 Записывает в OverviewGraph значение InSystemViewModel->GetEditorData().GetSystemOverviewGraph()
55 Записывает в bIsForDataProcessingOnly значение InSystemViewModel->GetIsForDataProcessingOnly()
57 Если (bIsForDataProcessingOnly == false)
59   Вызывает SetupCommands()
60   Вызывает GEditor->RegisterForUndo(this)
63 Вызывает NodeSelection->OnSelectedObjectsChanged().AddSP(this, &FNiagaraOverviewGraphViewModel::GraphSelectionChanged)
64 Вызывает InSystemViewModel->GetSelectionViewModel()->OnEntrySelectionChanged().AddSP(this, &FNiagaraOverviewGraphViewModel::SystemSelectionChanged)
66 Вызывает UpdateOverviewGraphNodes()
```

<a id="sym-389760"></a>

## FNiagaraOverviewGraphViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 69 · function

```
FText FNiagaraOverviewGraphViewModel::GetDisplayName() const
```

AST · строки 69–76

```
71 Если (DisplayNameCache.IsSet() == false)
73   Записывает в DisplayNameCache значение GetDisplayNameInternal()
75 Возвращает DisplayNameCache.GetValue()
```

<a id="sym-389761"></a>

## FNiagaraOverviewGraphViewModel::GetGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 78 · function

```
UEdGraph * FNiagaraOverviewGraphViewModel::GetGraph() const
```

AST · строки 78–85

```
80 Если (SystemViewModel.IsValid())
82   Возвращает SystemViewModel.Pin()->GetEditorData().GetSystemOverviewGraph()
84 Возвращает nullptr
```

<a id="sym-389762"></a>

## FNiagaraOverviewGraphViewModel::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 87 · function

```
TSharedRef<FUICommandList> FNiagaraOverviewGraphViewModel::GetCommands()
```

AST · строки 87–90

```
89 Возвращает Commands
```

<a id="sym-389763"></a>

## FNiagaraOverviewGraphViewModel::GetNodeSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 92 · function

```
TSharedRef<FNiagaraObjectSelection> FNiagaraOverviewGraphViewModel::GetNodeSelection()
```

AST · строки 92–95

```
94 Возвращает NodeSelection
```

<a id="sym-389764"></a>

## FNiagaraOverviewGraphViewModel::GetViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 97 · function

```
const FNiagaraGraphViewSettings & FNiagaraOverviewGraphViewModel::GetViewSettings() const
```

Границы Ctags · строки 97–100

```
99 Возвращает GetSystemViewModel()->GetEditorData().GetSystemOverviewGraphViewSettings()
```

<a id="sym-389765"></a>

## FNiagaraOverviewGraphViewModel::SetViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 102 · function

```
void FNiagaraOverviewGraphViewModel::SetViewSettings(const FNiagaraGraphViewSettings & InOverviewGraphViewSettings)
```

AST · строки 102–105

```
104 Вызывает GetSystemViewModel()->GetEditorData().SetSystemOverviewGraphViewSettings(InOverviewGraphViewSettings)
```

<a id="sym-389766"></a>

## FNiagaraOverviewGraphViewModel::OnNodesPasted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 107 · function

```
FNiagaraOverviewGraphViewModel::FOnNodesPasted & FNiagaraOverviewGraphViewModel::OnNodesPasted()
```

Границы Ctags · строки 107–110

```
109 Возвращает OnNodesPastedDelegate
```

<a id="sym-389767"></a>

## FNiagaraOverviewGraphViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 112 · function

```
TSharedRef<FNiagaraSystemViewModel> FNiagaraOverviewGraphViewModel::GetSystemViewModel()
```

AST · строки 112–117

```
114 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModelPinned = SystemViewModel.Pin();
115 Вызывает checkf(SystemViewModelPinned.IsValid(), TEXT("System view model destroyed before overview graph view model."))
116 Возвращает SystemViewModelPinned.ToSharedRef()
```

<a id="sym-389768"></a>

## FNiagaraOverviewGraphViewModel::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 119 · function

```
const TSharedRef<FNiagaraSystemViewModel> FNiagaraOverviewGraphViewModel::GetSystemViewModel() const
```

AST · строки 119–124

```
121 Объявляет — TSharedPtr<FNiagaraSystemViewModel> SystemViewModelPinned = SystemViewModel.Pin();
122 Вызывает checkf(SystemViewModelPinned.IsValid(), TEXT("System view model destroyed before overview graph view model."))
123 Возвращает SystemViewModelPinned.ToSharedRef()
```

<a id="sym-389769"></a>

## FNiagaraOverviewGraphViewModel::UpdateOverviewGraphNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 126 · function

```
void FNiagaraOverviewGraphViewModel::UpdateOverviewGraphNodes()
```

AST · строки 126–135

```
128 Перебор — for(UEdGraphNode* Node : OverviewGraph->Nodes)
130   Если (UNiagaraOverviewNode* OverviewNode = Cast<UNiagaraOverviewNode>(Node))
132     Вызывает OverviewNode->UpdateStatus()
```

<a id="sym-389770"></a>

## FNiagaraOverviewGraphViewModel::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 137 · function

```
void FNiagaraOverviewGraphViewModel::SetupCommands()
```

AST · строки 137–172

```
139 Вызывает Commands->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::SelectAllNodes))
143 Вызывает Commands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::DeleteSelectedNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CanDeleteNodes))
148 Вызывает Commands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CopySelectedNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CanCopyNodes))
153 Вызывает Commands->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CutSelectedNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CanCutNodes))
158 Вызывает Commands->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::PasteNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CanPasteNodes))
163 Вызывает Commands->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::DuplicateNodes), FCanExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CanDuplicateNodes))
168 Вызывает Commands->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::RenameNode), FCanExecuteAction::CreateRaw(this, &FNiagaraOverviewGraphViewModel::CanRenameNode))
```

<a id="sym-389771"></a>

## FNiagaraOverviewGraphViewModel::SelectAllNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 174 · function

```
void FNiagaraOverviewGraphViewModel::SelectAllNodes()
```

AST · строки 174–185

```
176 Объявляет — UEdGraph* Graph = GetGraph();
177 Если (Graph != nullptr)
179   Объявляет — TArray<UObject*> AllNodes;
180   Вызывает Graph->GetNodesOfClass<UObject>(AllNodes)
181   Объявляет — TSet<UObject*> AllNodeSet;
182   Вызывает AllNodeSet.Append(AllNodes)
183   Вызывает NodeSelection->SetSelectedObjects(AllNodeSet)
```

<a id="sym-389772"></a>

## FNiagaraOverviewGraphViewModel::DeleteSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 187 · function

```
void FNiagaraOverviewGraphViewModel::DeleteSelectedNodes()
```

AST · строки 187–221

```
189 Объявляет — UEdGraph* Graph = GetGraph();
190 Если (Graph != nullptr)
192   Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Delete->GetDescription());
193   Вызывает Graph->Modify()
195   Объявляет — TSet<UObject*> ObjectsToDelete = NodeSelection->GetSelectedObjectsResolved();
196   Вызывает NodeSelection->ClearSelectedObjects()
198   Объявляет — TSet<FGuid> EmitterGuidsToDelete;
199   Перебор — for (UObject* ObjectToDelete : ObjectsToDelete)
201     Объявляет — UEdGraphNode* NodeToDelete = Cast<UEdGraphNode>(ObjectToDelete);
202     Если (NodeToDelete != nullptr && NodeToDelete->CanUserDeleteNode())
204       Вызывает NodeToDelete->Modify()
205       Объявляет — UNiagaraOverviewNode* OverviewNodeToDelete = Cast<UNiagaraOverviewNode>(NodeToDelete);
206       Если (OverviewNodeToDelete != nullptr)
209         Вызывает EmitterGuidsToDelete.Add(OverviewNodeToDelete->GetEmitterHandleGuid())
211       Иначе
214         Вызывает NodeToDelete->DestroyNode()
219   Вызывает SystemViewModel.Pin()->DeleteEmitters(EmitterGuidsToDelete)
```

<a id="sym-389773"></a>

## FNiagaraOverviewGraphViewModel::CanDeleteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 223 · function

```
bool FNiagaraOverviewGraphViewModel::CanDeleteNodes() const
```

AST · строки 223–238

```
225 Объявляет — UEdGraph* Graph = GetGraph();
226 Если (Graph != nullptr)
228   Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
230     Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
231     Если (SelectedGraphNode != nullptr && SelectedGraphNode->CanUserDeleteNode())
233       Возвращает true
237 Возвращает false
```

<a id="sym-389774"></a>

## FNiagaraOverviewGraphViewModel::CutSelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 240 · function

```
void FNiagaraOverviewGraphViewModel::CutSelectedNodes()
```

AST · строки 240–266

```
243 Объявляет — TSet<UObject*> CanBeDuplicatedAndDeleted;
244 Объявляет — TSet<UObject*> CanNotBeDuplicatedAndDeleted;
245 Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
247   Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
248   Если (SelectedGraphNode != nullptr)
250     Если (SelectedGraphNode->CanDuplicateNode() && SelectedGraphNode->CanUserDeleteNode())
252       Вызывает CanBeDuplicatedAndDeleted.Add(SelectedNode)
254     Иначе
256       Вызывает CanNotBeDuplicatedAndDeleted.Add(SelectedNode)
262 Вызывает NodeSelection->SetSelectedObjects(CanBeDuplicatedAndDeleted)
263 Вызывает CopySelectedNodes()
264 Вызывает DeleteSelectedNodes()
265 Вызывает NodeSelection->SetSelectedObjects(CanNotBeDuplicatedAndDeleted)
```

<a id="sym-389775"></a>

## FNiagaraOverviewGraphViewModel::CanCutNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 268 · function

```
bool FNiagaraOverviewGraphViewModel::CanCutNodes() const
```

AST · строки 268–271

```
270 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-389776"></a>

## FNiagaraOverviewGraphViewModel::CopySelectedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 273 · function

```
void FNiagaraOverviewGraphViewModel::CopySelectedNodes()
```

AST · строки 273–292

```
275 Объявляет — TSet<UObject*> NodesToCopy;
276 Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
278   Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
279   Если (SelectedGraphNode != nullptr)
281     Если (SelectedGraphNode->CanDuplicateNode())
283       Вызывает SelectedGraphNode->PrepareForCopying()
284       Вызывает NodesToCopy.Add(SelectedNode)
289 Объявляет — FString ExportedText;
290 Вызывает FEdGraphUtilities::ExportNodesToText(NodesToCopy, ExportedText)
291 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-389777"></a>

## FNiagaraOverviewGraphViewModel::CanCopyNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 294 · function

```
bool FNiagaraOverviewGraphViewModel::CanCopyNodes() const
```

AST · строки 294–318

```
296 Объявляет — UEdGraph* Graph = GetGraph();
301 Если (GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
303   Возвращает false
306 Если (Graph != nullptr)
308   Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
310     Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode);
311     Если (SelectedGraphNode != nullptr && SelectedGraphNode->CanDuplicateNode())
313       Возвращает true
317 Возвращает false
```

<a id="sym-389778"></a>

## FNiagaraOverviewGraphViewModel::PasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 321 · function

```
void FNiagaraOverviewGraphViewModel::PasteNodes()
```

AST · строки 321–368

```
323 Объявляет — UEdGraph* Graph = GetGraph();
324 Если (Graph != nullptr)
326   Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
326   Операция — ;
327   Вызывает Graph->Modify()
329   Вызывает NodeSelection->ClearSelectedObjects()
332   Объявляет — FString TextToImport;
333   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
336   Объявляет — TSet<UEdGraphNode*> PastedNodes;
337   Вызывает FEdGraphUtilities::ImportNodesFromText(Graph, TextToImport, PastedNodes)
339   Объявляет — TArray<FNiagaraSystemViewModel::FEmitterHandleToDuplicate> EmitterHandlesToDuplicate;
340   Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
342     Вызывает PastedNode->CreateNewGuid()
343     Объявляет — UNiagaraOverviewNode* OverviewNode = Cast<UNiagaraOverviewNode>(PastedNode);
345     Если (OverviewNode != nullptr)
347       Если (OverviewNode->GetOwningSystem() == nullptr)
350         Вызывает FNiagaraEditorUtilities::InfoWithToastAndLog(LOCTEXT("PasteFromEmitterAsset", "Cannot paste emitters from emitter assets. Please use Add Emitter from the right click menu instead."))
351         Вызывает OverviewNode->DestroyNode()
353       Иначе
353         Если (OverviewNode->GetEmitterHandleGuid().IsValid())
355           Объявляет — FNiagaraSystemViewModel::FEmitterHandleToDuplicate EmitterHandleToDuplicate;
356           Записывает в EmitterHandleToDuplicate.SystemPath значение OverviewNode->GetOwningSystem()->GetPathName()
357           Записывает в EmitterHandleToDuplicate.EmitterHandleId значение OverviewNode->GetEmitterHandleGuid()
358           Записывает в EmitterHandleToDuplicate.OverviewNode значение OverviewNode
359           Вызывает EmitterHandlesToDuplicate.Add(EmitterHandleToDuplicate)
364   Вызывает OnNodesPastedDelegate.Broadcast(PastedNodes)
366   Вызывает GetSystemViewModel()->DuplicateEmitters(EmitterHandlesToDuplicate)
```

<a id="sym-389779"></a>

## FNiagaraOverviewGraphViewModel::CanPasteNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 370 · function

```
bool FNiagaraOverviewGraphViewModel::CanPasteNodes() const
```

AST · строки 370–388

```
372 Объявляет — UEdGraph* Graph = GetGraph();
373 Если (Graph == nullptr)
375   Возвращает false
379 Если (GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
381   Возвращает false
384 Объявляет — FString ClipboardContent;
385 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
387 Возвращает FEdGraphUtilities::CanImportNodesFromText(Graph, ClipboardContent)
```

<a id="sym-389780"></a>

## FNiagaraOverviewGraphViewModel::DuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 390 · function

```
void FNiagaraOverviewGraphViewModel::DuplicateNodes()
```

AST · строки 390–394

```
392 Вызывает CopySelectedNodes()
393 Вызывает PasteNodes()
```

<a id="sym-389781"></a>

## FNiagaraOverviewGraphViewModel::CanDuplicateNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 396 · function

```
bool FNiagaraOverviewGraphViewModel::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает CanCopyNodes()
```

<a id="sym-389782"></a>

## FNiagaraOverviewGraphViewModel::RenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 401 · function

```
void FNiagaraOverviewGraphViewModel::RenameNode()
```

AST · строки 401–415

```
403 Если (GetGraph())
405   Перебор — for (UObject* SelectedNode : NodeSelection->GetSelectedObjectsResolved())
407     Объявляет — UNiagaraOverviewNode* SelectedOverviewNode = Cast<UNiagaraOverviewNode>(SelectedNode);
408     Если (SelectedOverviewNode != nullptr)
410       Вызывает SelectedOverviewNode->RequestRename()
411       Завершает вызов без значения
```

<a id="sym-389783"></a>

## FNiagaraOverviewGraphViewModel::CanRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 417 · function

```
bool FNiagaraOverviewGraphViewModel::CanRenameNode() const
```

AST · строки 417–436

```
419 Если (GetGraph())
421   Объявляет — TSet<UObject*> SelectedNodes = NodeSelection->GetSelectedObjectsResolved();
422   Если (SelectedNodes.Num() == 1)
424     Перебор — for (UObject* SelectedNode : SelectedNodes)
426       Объявляет — UNiagaraOverviewNode* SelectedOverviewNode = Cast<UNiagaraOverviewNode>(SelectedNode);
427       Если (SelectedOverviewNode != nullptr && SelectedOverviewNode->GetCanRenameNode())
429         Возвращает true
435 Возвращает false
```

<a id="sym-389784"></a>

## FNiagaraOverviewGraphViewModel::GetDisplayNameInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 438 · function

```
FText FNiagaraOverviewGraphViewModel::GetDisplayNameInternal() const
```

AST · строки 438–460

```
440 Вызывает ensureMsgf(SystemViewModel.IsValid(), TEXT("SystemViewModel was not initialized before InitDisplayName!"))
441 Объявляет — TSharedPtr<FNiagaraSystemViewModel> WeakSystemViewModel = SystemViewModel.Pin();
442 Объявляет — ENiagaraSystemViewModelEditMode SystemEditMode = WeakSystemViewModel->GetEditMode();
443 Если (SystemEditMode == ENiagaraSystemViewModelEditMode::EmitterAsset)
445   Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EditedEmitterHandleViewModels = WeakSystemViewModel->GetEmitterHandleViewModels();
446   Если (ensureMsgf(EditedEmitterHandleViewModels.Num() > 0, TEXT("SystemViewModel did not have any EmitterHandleViewModels! Cannot get currently edited Emitter's Name.")))
448     Возвращает FText::FromName(WeakSystemViewModel->GetEmitterHandleViewModels()[0]->GetEmitterHandle()->GetName())
451 Иначе
451   Если (SystemEditMode == ENiagaraSystemViewModelEditMode::SystemAsset)
453     Возвращает FText::FromString(WeakSystemViewModel->GetSystem().GetName())
455   Иначе
457     Вызывает ensureMsgf(false, TEXT("Encountered unexpected SystemViewModel edit mode!"))
459 Возвращает LOCTEXT("NiagaraOverview_FallbackTitlebar", "Niagara")
```

<a id="sym-389785"></a>

## FNiagaraOverviewGraphViewModel::GraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 462 · function

```
void FNiagaraOverviewGraphViewModel::GraphSelectionChanged()
```

AST · строки 462–535

```
464 Если (bUpdatingGraphSelectionFromSystem == false)
466   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingSystemSelectionFromGraph, true);
467   Объявляет — bool bClearCurrentSelection = FSlateApplication::Get().GetModifierKeys().IsControlDown() == false;
469   Объявляет — UNiagaraStackEntry* RootEntry = GetSystemViewModel()->GetSystemStackViewModel()->GetRootEntry();
470   Объявляет — UNiagaraStackCommentCollection* CommentCollection = nullptr;
473   Если (UNiagaraStackRoot* AsRoot = Cast<UNiagaraStackRoot>(RootEntry))
475     Записывает в CommentCollection значение AsRoot->GetCommentCollection()
476     Если (CommentCollection != nullptr)
478       Вызывает CommentCollection->RefreshChildren()
482   Объявляет — TArray<UNiagaraStackEntry*> EntriesToSelect;
483   Объявляет — TArray<UNiagaraStackEntry*> EntriesToDeselect;
485   Объявляет — TArray<FGuid> SelectedGuids;
486   Объявляет — TArray<TObjectPtr<UNiagaraStackObject>> NewTempEntries;
488   Перебор — for (UObject* SelectedObject : NodeSelection->GetSelectedObjectsResolved())
490     Если (UNiagaraOverviewNode* SelectedOverviewNode = Cast<UNiagaraOverviewNode>(SelectedObject))
492       Вызывает SelectedGuids.AddUnique(SelectedOverviewNode->GetEmitterHandleGuid())
496     Иначе
496       Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(SelectedObject))
498         Если (CommentCollection == nullptr)
500           Переходит к следующей итерации — continue;
503         Если (UNiagaraStackObject* CommentStackObject = CommentCollection->FindStackObjectForCommentNode(CommentNode))
505           Вызывает EntriesToSelect.Add(CommentStackObject)
510   Объявляет — UNiagaraStackEntry* SystemRootEntry = GetSystemViewModel()->GetSystemStackViewModel()->GetRootEntry();
511   Если (SelectedGuids.Contains(FGuid()))
513     Вызывает EntriesToSelect.Add(SystemRootEntry)
515   Иначе
517     Вызывает EntriesToDeselect.Add(SystemRootEntry)
520   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel : GetSystemViewModel()->GetEmitterHandleViewModels())
522     Объявляет — UNiagaraStackEntry* EmitterRootEntry = EmitterHandleViewModel->GetEmitterStackViewModel()->GetRootEntry();
523     Если (SelectedGuids.Contains(EmitterHandleViewModel->GetId()))
525       Вызывает EntriesToSelect.Add(EmitterRootEntry)
527     Иначе
529       Вызывает EntriesToDeselect.Add(EmitterRootEntry)
533   Вызывает GetSystemViewModel()->GetSelectionViewModel()->UpdateSelectedEntries(EntriesToSelect, EntriesToDeselect, bClearCurrentSelection)
```

<a id="sym-389786"></a>

## FNiagaraOverviewGraphViewModel::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 537 · function

```
void FNiagaraOverviewGraphViewModel::SystemSelectionChanged()
```

AST · строки 537–568

```
539 Если (bUpdatingSystemSelectionFromGraph == false)
541   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingGraphSelectionFromSystem, true);
543   Объявляет — TArray<UObject*> SelectedNodes;
544   Объявляет — TArray<UNiagaraOverviewNode*> OverviewNodes;
545   Вызывает OverviewGraph->GetNodesOfClass<UNiagaraOverviewNode>(OverviewNodes)
546   Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
547   Вызывает GetSystemViewModel()->GetSelectionViewModel()->GetSelectedEntries(SelectedEntries)
548   Перебор — for (UNiagaraOverviewNode* OverviewNode : OverviewNodes)
550     Если (OverviewNode->GetEmitterHandleGuid().IsValid())
552       Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleviewModel = GetSystemViewModel()->GetEmitterHandleViewModelById(OverviewNode->GetEmitterHandleGuid());
553       Если (EmitterHandleviewModel.IsValid() && SelectedEntries.Contains(EmitterHandleviewModel->GetEmitterStackViewModel()->GetRootEntry()))
555         Вызывает SelectedNodes.Add(OverviewNode)
558     Иначе
560       Если (SelectedEntries.Contains(GetSystemViewModel()->GetSystemStackViewModel()->GetRootEntry()))
562         Вызывает SelectedNodes.Add(OverviewNode)
566   Вызывает NodeSelection->SetSelectedObjects(SelectedNodes)
```

<a id="sym-389787"></a>

## FNiagaraOverviewGraphViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraOverviewGraphViewModel.cpp, строка 570 · function

```
void FNiagaraOverviewGraphViewModel::PostUndo(bool bSuccess)
```

AST · строки 570–578

```
574 Если (OverviewGraph.IsValid())
576   Вызывает OverviewGraph->NotifyGraphChanged()
```

<a id="sym-389788"></a>

## FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 23 · function

```
FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel(UNiagaraParameterCollection * InCollection,FText InDisplayName,ENiagaraParameterEditMode InParameterEditMode)
```

AST · строки 23–38

```
24 Инициализирует — : FNiagaraParameterCollectionViewModel(InParameterEditMode) , DisplayName(InDisplayName) , Collection(InCollection) , Instance(InCollection->GetDefaultInstance())
29 Вызывает check(Collection && Instance)
31 Записывает в RegisteredHandle значение RegisterViewModelWithMap(Collection, this)
32 Вызывает GEditor->RegisterForUndo(this)
34 Записывает в ExternalChangeHandle значение Collection->OnCollectionChangedDelegate.AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally)
35 Записывает в ParameterValuesChangedHandle значение Instance->ParameterValuesChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels)
37 Вызывает RefreshParameterViewModels()
```

<a id="sym-389789"></a>

## FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 40 · function

```
FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel(UNiagaraParameterCollectionInstance * InInstance,FText InDisplayName,ENiagaraParameterEditMode InParameterEditMode)
```

AST · строки 40–59

```
41 Инициализирует — : FNiagaraParameterCollectionViewModel(InParameterEditMode) , DisplayName(InDisplayName) , Collection(InInstance->GetParent()) , Instance(InInstance)
46 Вызывает check(Instance)
48 Вызывает GEditor->RegisterForUndo(this)
50 Если (Collection)
52   Записывает в RegisteredHandle значение RegisterViewModelWithMap(Collection, this)
53   Записывает в ExternalChangeHandle значение Collection->OnCollectionChangedDelegate.AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally)
56 Записывает в ParameterValuesChangedHandle значение Instance->ParameterValuesChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels)
58 Вызывает RefreshParameterViewModels()
```

<a id="sym-389790"></a>

## FNiagaraParameterCollectionAssetViewModel::~FNiagaraParameterCollectionAssetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 61 · function

```
FNiagaraParameterCollectionAssetViewModel::~FNiagaraParameterCollectionAssetViewModel()
```

AST · строки 61–84

```
63 Цикл — for (int32 i = 0; i < ParameterViewModels.Num(); i++)
65   Объявляет — FNiagaraCollectionParameterViewModel* ParameterViewModel = (FNiagaraCollectionParameterViewModel*)(&ParameterViewModels[i].Get());
66   Если (ParameterViewModel != nullptr)
68     Вызывает ParameterViewModel->OnNameChanged().RemoveAll(this)
69     Вызывает ParameterViewModel->OnTypeChanged().RemoveAll(this)
70     Вызывает ParameterViewModel->OnDefaultValueChanged().RemoveAll(this)
73 Вызывает ParameterViewModels.Empty()
75 Вызывает GEditor->UnregisterForUndo(this)
76 Вызывает UnregisterViewModelWithMap(RegisteredHandle)
78 Если (Collection)
80   Вызывает Collection->OnCollectionChangedDelegate.Remove(ExternalChangeHandle)
83 Вызывает Instance->ParameterValuesChanged().Remove(ParameterValuesChangedHandle)
```

<a id="sym-389791"></a>

## FNiagaraParameterCollectionAssetViewModel::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 86 · function

```
void FNiagaraParameterCollectionAssetViewModel::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 86–101

```
88 Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraParameterCollectionInstance, Collection))
90   Вызывает GEditor->BeginTransaction(LOCTEXT("ChangeNPCInstanceParent", "Change Parent"))
92   Если (Collection)
94     Вызывает Collection->OnCollectionChangedDelegate.Remove(ExternalChangeHandle)
95     Вызывает UnregisterViewModelWithMap(RegisteredHandle)
98   Вызывает Instance->ParameterValuesChanged().Remove(ParameterValuesChangedHandle)
99   Вызывает Instance->Empty()
```

<a id="sym-389792"></a>

## FNiagaraParameterCollectionAssetViewModel::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 103 · function

```
void FNiagaraParameterCollectionAssetViewModel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 103–122

```
105 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraParameterCollectionInstance, Collection))
108   Вызывает check(!Instance->IsDefaultInstance())
109   Записывает в Collection значение Instance->GetParent()
111   Если (Collection)
113     Записывает в RegisteredHandle значение RegisterViewModelWithMap(Collection, this)
114     Записывает в ExternalChangeHandle значение Collection->OnCollectionChangedDelegate.AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally)
117   Записывает в ParameterValuesChangedHandle значение Instance->ParameterValuesChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels)
119   Вызывает RefreshParameterViewModels()
120   Вызывает GEditor->EndTransaction()
```

<a id="sym-389793"></a>

## FNiagaraParameterCollectionAssetViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 124 · function

```
FText FNiagaraParameterCollectionAssetViewModel::GetDisplayName() const
```

AST · строки 124–127

```
126 Возвращает DisplayName
```

<a id="sym-389794"></a>

## FNiagaraParameterCollectionAssetViewModel::GenerateNewName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 129 · function

```
FName FNiagaraParameterCollectionAssetViewModel::GenerateNewName(FNiagaraTypeDefinition Type) const
```

AST · строки 129–142

```
131 Вызывает check(Collection && Instance)
133 Объявляет — FName ProposedName = FName(Type.GetName());
134 Объявляет — TSet<FName> Existing;
135 Вызывает Existing.Reserve(ParameterViewModels.Num())
136 Перебор — for (TSharedRef<INiagaraParameterViewModel> ParameterViewModel : ParameterViewModels)
138   Вызывает Existing.Add(ParameterViewModel->GetName())
141 Возвращает Collection->ConditionalAddFullNamespace(FNiagaraUtilities::GetUniqueName(ProposedName, Existing))
```

<a id="sym-389795"></a>

## FNiagaraParameterCollectionAssetViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 144 · function

```
void FNiagaraParameterCollectionAssetViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

AST · строки 144–175

```
146 Вызывает check(Collection && Instance)
148 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddNPCParameter", "Add Parameter"));
149 Вызывает Collection->Modify()
151 Объявляет — FNiagaraTypeDefinition Type = *ParameterType.Get();
152 Объявляет — FName NewName = GenerateNewName(Type);
154 Объявляет — int32 ParamIdx = Collection->AddParameter(NewName, Type);
157 Если (!Type.IsDataInterface() && !Type.IsUObject())
159   Объявляет — TArray<uint8> DefaultData;
160   Вызывает FNiagaraEditorUtilities::GetTypeDefaultValue(Type, DefaultData)
161   Вызывает Instance->GetParameterStore().SetParameterData(DefaultData.GetData(), Collection->GetParameters()[ParamIdx])
164 Вызывает CollectionChanged(false)
165 Вызывает RefreshParameterViewModels()
167 Перебор — for (TSharedRef<INiagaraParameterViewModel> ParameterViewModel : ParameterViewModels)
169   Если (ParameterViewModel->GetName() == NewName)
171     Вызывает GetSelection().SetSelectedObject(ParameterViewModel)
172     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-389796"></a>

## FNiagaraParameterCollectionAssetViewModel::UpdateOpenInstances

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 177 · function

```
void FNiagaraParameterCollectionAssetViewModel::UpdateOpenInstances()
```

AST · строки 177–192

```
179 Объявляет — TArray<TSharedPtr<FNiagaraParameterCollectionAssetViewModel>> ViewModels;
180 Если (FNiagaraParameterCollectionAssetViewModel::GetAllViewModelsForObject(Collection, ViewModels))
182   Перебор — for (TSharedPtr<FNiagaraParameterCollectionAssetViewModel> ViewModel : ViewModels)
184     Если (ViewModel.Get() != this)
188       Вызывает ViewModel->RefreshParameterViewModels()
```

<a id="sym-389797"></a>

## FNiagaraParameterCollectionAssetViewModel::UpdateParameterSelectionFromSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 194 · function

```
void FNiagaraParameterCollectionAssetViewModel::UpdateParameterSelectionFromSearch(const FText & InSearchText)
```

AST · строки 194–215

```
196 Вызывает GetSelection().ClearSelectedObjects()
198 Записывает в SearchText значение InSearchText
200 Вызывает RefreshParameterViewModels()
202 Если (!SearchText.IsEmpty())
204   Объявляет — TArray<TSharedRef<INiagaraParameterViewModel>> MatchingParameters;
205   Перебор — for(TSharedRef<INiagaraParameterViewModel> Parameter : ParameterViewModels)
207     Если (Parameter->GetName().ToString().Contains(SearchText.ToString()))
209       Вызывает MatchingParameters.Add(Parameter)
213   Вызывает GetSelection().SetSelectedObjects(MatchingParameters)
```

<a id="sym-389798"></a>

## FNiagaraParameterCollectionAssetViewModel::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 217 · function

```
void FNiagaraParameterCollectionAssetViewModel::RemoveParameter(FNiagaraVariable & Parameter)
```

AST · строки 217–225

```
219 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("RemoveNPCParameter", "Remove Parameter"));
220 Вызывает Collection->RemoveParameter(Parameter)
222 Вызывает CollectionChanged(true)
224 Вызывает RefreshParameterViewModels()
```

<a id="sym-389799"></a>

## FNiagaraParameterCollectionAssetViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 227 · function

```
void FNiagaraParameterCollectionAssetViewModel::PostUndo(bool bSuccess)
```

AST · строки 227–233

```
229 Записывает в Collection значение Instance->GetParent()
230 Вызывает CollectionChanged(true)
232 Вызывает RefreshParameterViewModels()
```

<a id="sym-389800"></a>

## FNiagaraParameterCollectionAssetViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 235 · function

```
void FNiagaraParameterCollectionAssetViewModel::DeleteSelectedParameters()
```

AST · строки 235–249

```
237 Вызывает check(Collection && Instance)
238 Если (GetSelection().GetSelectedObjects().Num() > 0)
240   Объявляет — TSet<FNiagaraVariable> VarsToDelete;
241   Перебор — for (TSharedRef<INiagaraParameterViewModel> Parameter : GetSelection().GetSelectedObjects())
243     Вызывает VarsToDelete.Add(Parameter->GetVariable())
245   Вызывает GetSelection().ClearSelectedObjects()
247   Вызывает DeleteParameters(VarsToDelete.Array())
```

<a id="sym-389801"></a>

## FNiagaraParameterCollectionAssetViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 251 · function

```
void FNiagaraParameterCollectionAssetViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

AST · строки 251–270

```
253 Вызывает check(Collection && Instance)
255 Объявляет — TSet<FNiagaraVariableBase> ResolvedParametersToDelete;
256 Перебор — for(const FNiagaraVariableBase& Parameter : ParametersToDelete)
258   Объявляет — FNiagaraVariableBase ToDelete(Parameter.GetType(), Collection->ConditionalAddFullNamespace(Parameter.GetName()));
259   Вызывает ResolvedParametersToDelete.Add(ToDelete)
262 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DeleteNPCParameter", "Delete Parameter"));
263 Перебор — for (FNiagaraVariable ParamToDelete : ResolvedParametersToDelete)
265   Вызывает Collection->RemoveParameter(ParamToDelete)
268 Вызывает CollectionChanged(true)
269 Вызывает RefreshParameterViewModels()
```

<a id="sym-389802"></a>

## FNiagaraParameterCollectionAssetViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 272 · function

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & FNiagaraParameterCollectionAssetViewModel::GetParameters()
```

Границы Ctags · строки 272–275

```
274 Возвращает ParameterViewModels
```

<a id="sym-389803"></a>

## FNiagaraParameterCollectionAssetViewModel::GetAddButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 277 · function

```
EVisibility FNiagaraParameterCollectionAssetViewModel::GetAddButtonVisibility() const
```

AST · строки 277–280

```
279 Возвращает Instance->IsDefaultInstance() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-389804"></a>

## FNiagaraParameterCollectionAssetViewModel::CollectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 282 · function

```
void FNiagaraParameterCollectionAssetViewModel::CollectionChanged(bool bRecompile)
```

AST · строки 282–309

```
284 Цикл — for (TObjectIterator<UNiagaraParameterCollectionInstance> It; It; ++It)
286   Если (It->Collection == Collection)
288     Вызывает It->SyncWithCollection()
293 Вызывает UpdateOpenInstances()
304 Если (bRecompile)
307   Объявляет — FNiagaraSystemUpdateContext Context(Collection, true);
```

<a id="sym-389805"></a>

## FNiagaraParameterCollectionAssetViewModel::CreateParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 311 · function

```
TSharedPtr<FNiagaraCollectionParameterViewModel> FNiagaraParameterCollectionAssetViewModel::CreateParameterViewModel(const FNiagaraVariable & Var)
```

AST · строки 311–321

```
313 Объявляет — TSharedPtr<FNiagaraCollectionParameterViewModel> ParameterViewModel = MakeShareable(new FNiagaraCollectionParameterViewModel(Var, Instance, ParameterEditMode));
315 Вызывает ParameterViewModel->OnNameChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnParameterNameChanged, Var)
316 Вызывает ParameterViewModel->OnTypeChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnParameterTypeChanged, Var)
317 Вызывает ParameterViewModel->OnDefaultValueChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnParameterValueChangedInternal, ParameterViewModel.ToSharedRef())
318 Вызывает ParameterViewModel->OnProvidedChanged().AddRaw(this, &FNiagaraParameterCollectionAssetViewModel::OnParameterProvidedChanged, Var)
320 Возвращает ParameterViewModel
```

<a id="sym-389806"></a>

## FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 323 · function

```
void FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels()
```

AST · строки 323–376

```
325 Если (!Collection)
327   Вызывает ParameterViewModels.Empty()
328   Вызывает OnCollectionChangedDelegate.Broadcast()
329   Завершает вызов без значения
332 Цикл — for (int32 i = 0; i < ParameterViewModels.Num(); i++)
334   Объявляет — FNiagaraCollectionParameterViewModel* ParameterViewModel = (FNiagaraCollectionParameterViewModel*)(&ParameterViewModels[i].Get());
335   Если (ParameterViewModel != nullptr)
337     Вызывает ParameterViewModel->Reset()
341 Вызывает ParameterViewModels.Empty()
343 Объявляет — bool bSearchTextIsEmpty = SearchText.IsEmpty();
345 Объявляет — TArray<FString> SearchTerms;
346 Если (bSearchTextIsEmpty == false)
348   Вызывает SearchText.ToString().ParseIntoArray(SearchTerms, TEXT(" "))
350 Цикл — for (int32 i = 0; i < Collection->GetParameters().Num(); ++i)
352   Объявляет — FNiagaraVariable& Var = Collection->GetParameters()[i];
354   Если (bSearchTextIsEmpty == false)
356     Объявляет — bool bMatchFound = false;
357     Перебор — for(const FString& SearchTerm : SearchTerms)
359       Если (Var.GetName().ToString().Contains(SearchTerm))
361         Записывает в bMatchFound значение true
362         Выходит из ближайшего цикла или switch — break;
366     Если (!bMatchFound)
368       Переходит к следующей итерации — continue;
372   Вызывает ParameterViewModels.Add(CreateParameterViewModel(Var).ToSharedRef())
375 Вызывает OnCollectionChangedDelegate.Broadcast()
```

<a id="sym-389807"></a>

## FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 378 · function

```
void FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels(TConstArrayView<FName> ChangedParameters)
```

AST · строки 378–402

```
380 Объявляет — bool bChangeMade = false;
382 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
384   Объявляет — FNiagaraVariable Var = ParameterViewModel->GetVariable();
385   Если (ChangedParameters.Contains(Var.GetName()))
387     Если (FNiagaraCollectionParameterViewModel* CastParameterViewModel = (FNiagaraCollectionParameterViewModel*)(&ParameterViewModel.Get()))
389       Вызывает CastParameterViewModel->Reset()
392     Записывает в ParameterViewModel значение CreateParameterViewModel(Var).ToSharedRef()
394     Записывает в bChangeMade значение true
398 Если (bChangeMade)
400   Вызывает OnCollectionChangedDelegate.Broadcast()
```

<a id="sym-389808"></a>

## FNiagaraParameterCollectionAssetViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 404 · function

```
bool FNiagaraParameterCollectionAssetViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

AST · строки 404–407

```
406 Возвращает Type != FNiagaraTypeDefinition::GetGenericNumericDef() && !Type.IsInternalType()
```

<a id="sym-389809"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 409 · function

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterNameChanged(FName OldName,FName NewName,FNiagaraVariable ParameterVariable)
```

AST · строки 409–422

```
413 Объявляет — int32 Index = Collection->IndexOfParameter(ParameterVariable);
414 Вызывает check(Index != INDEX_NONE)
416 Объявляет — FName ParamName = Collection->ConditionalAddFullNamespace(GetParameters()[Index]->GetName());
417 Вызывает Collection->GetParameters()[Index].SetName(ParamName)
418 Вызывает Instance->RenameParameter(ParameterVariable, ParamName)
419 Вызывает CollectionChanged(false)
421 Вызывает RefreshParameterViewModels()
```

<a id="sym-389810"></a>

## FNiagaraParameterCollectionAssetViewModel::SetAllParametersEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 424 · function

```
void FNiagaraParameterCollectionAssetViewModel::SetAllParametersEditingEnabled(bool bInEnabled)
```

AST · строки 424–430

```
426 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
428   Вызывает ParameterViewModel->SetEditingEnabled(bInEnabled)
```

<a id="sym-389811"></a>

## FNiagaraParameterCollectionAssetViewModel::SetAllParametersTooltipOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 432 · function

```
void FNiagaraParameterCollectionAssetViewModel::SetAllParametersTooltipOverrides(const FText & Override)
```

AST · строки 432–438

```
434 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
436   Вызывает ParameterViewModel->SetTooltipOverride(Override)
```

<a id="sym-389812"></a>

## FNiagaraParameterCollectionAssetViewModel::GetParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 440 · function

```
TSharedPtr<INiagaraParameterViewModel> FNiagaraParameterCollectionAssetViewModel::GetParameterViewModel(const FName & Name)
```

AST · строки 440–450

```
442 Перебор — for (TSharedRef<INiagaraParameterViewModel>& ParameterViewModel : ParameterViewModels)
444   Если (ParameterViewModel->GetName() == Name)
446     Возвращает TSharedPtr<INiagaraParameterViewModel>(ParameterViewModel)
449 Возвращает TSharedPtr<INiagaraParameterViewModel>()
```

<a id="sym-389813"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 452 · function

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterTypeChanged(FNiagaraVariable ParameterVariable)
```

AST · строки 452–477

```
454 Объявляет — int32 Index = Collection->IndexOfParameter(ParameterVariable);
455 Вызывает check(Index != INDEX_NONE)
457 Вызывает Collection->Modify()
459 Вызывает Collection->GetDefaultInstance()->RemoveParameter(ParameterVariable)
461 Объявляет — FNiagaraTypeDefinition Type = ParameterViewModels[Index]->GetType();
462 Вызывает Collection->GetParameters()[Index].SetType(Type)
464 Вызывает Collection->GetDefaultInstance()->AddParameter(Collection->GetParameters()[Index])
467 Если (!Type.IsDataInterface() && !Type.IsUObject())
469   Объявляет — TArray<uint8> DefaultData;
470   Вызывает FNiagaraEditorUtilities::GetTypeDefaultValue(Type, DefaultData)
471   Вызывает Collection->GetDefaultInstance()->GetParameterStore().SetParameterData(DefaultData.GetData(), Collection->GetParameters()[Index])
474 Вызывает CollectionChanged(true)
476 Вызывает RefreshParameterViewModels()
```

<a id="sym-389814"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterProvidedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 479 · function

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterProvidedChanged(FNiagaraVariable ParameterVariable)
```

AST · строки 479–497

```
484 Вызывает RefreshParameterViewModels()
489 Если (Instance && Collection && !Instance->OverridesParameter(ParameterVariable))
491   Если (const uint8* CollectionParameterValue = Collection->GetDefaultInstance()->GetParameterStore().GetParameterData(ParameterVariable))
493     Вызывает Instance->GetParameterStore().SetParameterData(CollectionParameterValue, ParameterVariable)
494     Вызывает Instance->GetParameterStore().Tick()
```

<a id="sym-389815"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterValueChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 499 · function

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterValueChangedInternal(TSharedRef<FNiagaraCollectionParameterViewModel> ChangedParameter)
```

AST · строки 499–513

```
502 Объявляет — FNiagaraSystemUpdateContext UpdateContext(Collection, true);
504 Вызывает OnParameterValueChanged().Broadcast({ ChangedParameter->GetName() })
506 Если (Collection->GetDefaultInstance() == Instance)
508   Вызывает Collection->OnParameterValuesEdited.Broadcast({ ChangedParameter->GetVariable().GetName() })
512 Вызывает Instance->GetParameterStore().Tick()
```

<a id="sym-389816"></a>

## FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.cpp, строка 515 · function

```
void FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally()
```

AST · строки 515–519

```
517 Вызывает CollectionChanged(true)
518 Вызывает RefreshParameterViewModels()
```

<a id="sym-389817"></a>

## FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 24 · prototype

```
FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel(UNiagaraParameterCollection * InCollection,FText InDisplayName,ENiagaraParameterEditMode InParameterEditMode)
```

[Разбор связанной реализации](symbols-0390.md#sym-389788)

<a id="sym-389818"></a>

## FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 25 · prototype

```
FNiagaraParameterCollectionAssetViewModel::FNiagaraParameterCollectionAssetViewModel(UNiagaraParameterCollectionInstance * InInstance,FText InDisplayName,ENiagaraParameterEditMode InParameterEditMode)
```

[Разбор связанной реализации](symbols-0390.md#sym-389789)

<a id="sym-389819"></a>

## FNiagaraParameterCollectionAssetViewModel::~FNiagaraParameterCollectionAssetViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 27 · prototype

```
FNiagaraParameterCollectionAssetViewModel::~FNiagaraParameterCollectionAssetViewModel()
```

[Разбор связанной реализации](symbols-0390.md#sym-389790)

<a id="sym-389820"></a>

## FNiagaraParameterCollectionAssetViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 30 · prototype

```
FText FNiagaraParameterCollectionAssetViewModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389793)

Комментарий исходника

```
~ INiagaraParameterCollectionViewModel interface
```

<a id="sym-389821"></a>

## FNiagaraParameterCollectionAssetViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 31 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

[Разбор связанной реализации](symbols-0390.md#sym-389795)

<a id="sym-389822"></a>

## FNiagaraParameterCollectionAssetViewModel::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 32 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::RemoveParameter(FNiagaraVariable & Parameter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389798)

<a id="sym-389823"></a>

## FNiagaraParameterCollectionAssetViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 33 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::DeleteSelectedParameters()
```

[Разбор связанной реализации](symbols-0390.md#sym-389800)

<a id="sym-389824"></a>

## FNiagaraParameterCollectionAssetViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 34 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

[Разбор связанной реализации](symbols-0390.md#sym-389801)

<a id="sym-389825"></a>

## FNiagaraParameterCollectionAssetViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 35 · prototype

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & FNiagaraParameterCollectionAssetViewModel::GetParameters()
```

[Разбор связанной реализации](symbols-0390.md#sym-389802)

<a id="sym-389826"></a>

## FNiagaraParameterCollectionAssetViewModel::GetAddButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 36 · prototype

```
EVisibility FNiagaraParameterCollectionAssetViewModel::GetAddButtonVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389803)

<a id="sym-389827"></a>

## FNiagaraParameterCollectionAssetViewModel::UpdateOpenInstances

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 38 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::UpdateOpenInstances()
```

[Разбор связанной реализации](symbols-0390.md#sym-389796)

<a id="sym-389828"></a>

## FNiagaraParameterCollectionAssetViewModel::UpdateParameterSelectionFromSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 40 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::UpdateParameterSelectionFromSearch(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0390.md#sym-389797)

<a id="sym-389829"></a>

## FNiagaraParameterCollectionAssetViewModel::NotifyPreChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 43 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0390.md#sym-389791)

Комментарий исходника

```
~ FNotifyHook interface
```

<a id="sym-389830"></a>

## FNiagaraParameterCollectionAssetViewModel::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 44 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0390.md#sym-389792)

<a id="sym-389831"></a>

## FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 47 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels()
```

[Разбор связанной реализации](symbols-0390.md#sym-389806)

Комментарий исходника

```
Rebuilds the parameter view models.
```

<a id="sym-389832"></a>

## FNiagaraParameterCollectionAssetViewModel::CollectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 49 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::CollectionChanged(bool bRecompile)
```

[Разбор связанной реализации](symbols-0390.md#sym-389804)

<a id="sym-389833"></a>

## FNiagaraParameterCollectionAssetViewModel::GetParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 52 · prototype

```
TSharedPtr<INiagaraParameterViewModel> FNiagaraParameterCollectionAssetViewModel::GetParameterViewModel(const FName & Name)
```

[Разбор связанной реализации](symbols-0390.md#sym-389812)

Комментарий исходника

```
Gets the parameter view model associated with a given Id.
```

<a id="sym-389834"></a>

## FNiagaraParameterCollectionAssetViewModel::SetAllParametersEditingEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 55 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::SetAllParametersEditingEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0390.md#sym-389810)

Комментарий исходника

```
Sets all parameter view models editable state to the input value.
```

<a id="sym-389835"></a>

## FNiagaraParameterCollectionAssetViewModel::SetAllParametersTooltipOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 58 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::SetAllParametersTooltipOverrides(const FText & Override)
```

[Разбор связанной реализации](symbols-0390.md#sym-389811)

Комментарий исходника

```
Sets the tooltip overrides on all parameters.
```

<a id="sym-389836"></a>

## FNiagaraParameterCollectionAssetViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 61 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0390.md#sym-389799)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-389837"></a>

## FNiagaraParameterCollectionAssetViewModel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 62 · function

```
void FNiagaraParameterCollectionAssetViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает PostUndo(bSuccess)
```

<a id="sym-389838"></a>

## FNiagaraParameterCollectionAssetViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 66 · prototype

```
bool FNiagaraParameterCollectionAssetViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389808)

Комментарий исходника

```
~ FNiagaraParameterCollectionViewModel interface.
```

<a id="sym-389839"></a>

## FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 68 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::RefreshParameterViewModels(TConstArrayView<FName> ChangedParameters)
```

[Разбор связанной реализации](symbols-0390.md#sym-389807)

<a id="sym-389840"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterNameChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 72 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterNameChanged(FName OldName,FName NewName,FNiagaraVariable ParameterVariable)
```

[Разбор связанной реализации](symbols-0390.md#sym-389809)

Комментарий исходника

```
Handles when the name on a parameter changes.
```

<a id="sym-389841"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 75 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterTypeChanged(FNiagaraVariable ParameterVariable)
```

[Разбор связанной реализации](symbols-0390.md#sym-389813)

Комментарий исходника

```
Handles when the type on a parameter changes.
```

<a id="sym-389842"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterProvidedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 78 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterProvidedChanged(FNiagaraVariable ParameterVariable)
```

[Разбор связанной реализации](symbols-0390.md#sym-389814)

Комментарий исходника

```
Handled when an optional parameter is toggled between provided and not.
```

<a id="sym-389843"></a>

## FNiagaraParameterCollectionAssetViewModel::OnParameterValueChangedInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 80 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::OnParameterValueChangedInternal(TSharedRef<FNiagaraCollectionParameterViewModel> ChangedParameter)
```

[Разбор связанной реализации](symbols-0390.md#sym-389815)

<a id="sym-389844"></a>

## FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 83 · prototype

```
void FNiagaraParameterCollectionAssetViewModel::OnCollectionChangedExternally()
```

[Разбор связанной реализации](symbols-0390.md#sym-389816)

Комментарий исходника

```
Called if the Collection is changed external to the UI and needs refereshing
```

<a id="sym-389845"></a>

## FNiagaraParameterCollectionAssetViewModel::GenerateNewName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 85 · prototype

```
FName FNiagaraParameterCollectionAssetViewModel::GenerateNewName(FNiagaraTypeDefinition Type) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389794)

<a id="sym-389846"></a>

## FNiagaraParameterCollectionAssetViewModel::CreateParameterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionAssetViewModel.h, строка 88 · prototype

```
TSharedPtr<FNiagaraCollectionParameterViewModel> FNiagaraParameterCollectionAssetViewModel::CreateParameterViewModel(const FNiagaraVariable & Var)
```

[Разбор связанной реализации](symbols-0390.md#sym-389805)

<a id="sym-389847"></a>

## INiagaraParameterCollectionViewModel::SortViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 10 · function

```
void INiagaraParameterCollectionViewModel::SortViewModels(TArray<TSharedRef<INiagaraParameterViewModel>> & InOutViewModels)
```

AST · строки 10–27

```
12 Объявляет — auto SortVars = [](const TSharedRef<INiagaraParameterViewModel>& A, const TSharedRef<INiagaraParameterViewModel>& B) { if (A->GetSortOrder() < B->GetSortOrder()) { return true; } else if (A->GetSortOrder() > B->GetSortOrder()) { return false; } //If equal priority, sort lexicographically. return A->GetName().ToString() < B->GetName().ToString(); };
26 Вызывает InOutViewModels.Sort(SortVars)
```

<a id="sym-389848"></a>

## INiagaraParameterCollectionViewModel::SortViewModels::__anon19c71e830102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 13 · function

```
INiagaraParameterCollectionViewModel::SortViewModels::__anon19c71e830102(const TSharedRef<INiagaraParameterViewModel>& A, const TSharedRef<INiagaraParameterViewModel>& B)
```

Лямбда AST · строки 13–25

```
12 Захват лямбды — []
14 Если (A->GetSortOrder() < B->GetSortOrder())
16   Возвращает true
18 Иначе
18   Если (A->GetSortOrder() > B->GetSortOrder())
20     Возвращает false
24 Возвращает A->GetName().ToString() < B->GetName().ToString()
```

<a id="sym-389849"></a>

## INiagaraParameterCollectionViewModel::GetAvailableTypesSorted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 29 · function

```
TArray<TSharedPtr<FNiagaraTypeDefinition>> INiagaraParameterCollectionViewModel::GetAvailableTypesSorted()
```

AST · строки 29–38

```
31 Объявляет — TArray<TSharedPtr<FNiagaraTypeDefinition>> AvailableTypes = GetAvailableTypes();
32 Объявляет — FText::FSortPredicate SortPredicate;
33 Вызывает AvailableTypes.Sort([SortPredicate](const TSharedPtr<FNiagaraTypeDefinition>& A, const TSharedPtr<FNiagaraTypeDefinition>& B) { return SortPredicate(A->GetNameText(), B->GetNameText()); })
37 Возвращает AvailableTypes
```

<a id="sym-389850"></a>

## INiagaraParameterCollectionViewModel::GetAvailableTypesSorted::__anon19c71e830202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 34 · function

```
INiagaraParameterCollectionViewModel::GetAvailableTypesSorted::__anon19c71e830202(const TSharedPtr<FNiagaraTypeDefinition>& A, const TSharedPtr<FNiagaraTypeDefinition>& B)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [SortPredicate]
35 Возвращает SortPredicate(A->GetNameText(), B->GetNameText())
```

<a id="sym-389851"></a>

## FNiagaraParameterCollectionViewModel::FNiagaraParameterCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 40 · function

```
FNiagaraParameterCollectionViewModel::FNiagaraParameterCollectionViewModel(ENiagaraParameterEditMode InParameterEditMode)
```

AST · строки 40–45

```
41 Инициализирует — : ParameterEditMode(InParameterEditMode) , bNeedsRefresh(false) , bIsExpanded(true)
44 Пустое тело функции.
```

<a id="sym-389852"></a>

## FNiagaraParameterCollectionViewModel::GetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 47 · function

```
bool FNiagaraParameterCollectionViewModel::GetIsExpanded() const
```

AST · строки 47–50

```
49 Возвращает bIsExpanded
```

<a id="sym-389853"></a>

## FNiagaraParameterCollectionViewModel::SetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 52 · function

```
void FNiagaraParameterCollectionViewModel::SetIsExpanded(bool bInIsExpanded)
```

AST · строки 52–59

```
54 Если (bIsExpanded != bInIsExpanded)
56   Записывает в bIsExpanded значение bInIsExpanded
57   Вызывает OnExpandedChangedDelegate.Broadcast()
```

<a id="sym-389854"></a>

## FNiagaraParameterCollectionViewModel::GetAddButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 61 · function

```
EVisibility FNiagaraParameterCollectionViewModel::GetAddButtonVisibility() const
```

AST · строки 61–64

```
63 Возвращает ParameterEditMode == ENiagaraParameterEditMode::EditAll ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-389855"></a>

## FNiagaraParameterCollectionViewModel::GetAddButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 66 · function

```
FText FNiagaraParameterCollectionViewModel::GetAddButtonText() const
```

Возвращает результат LOCTEXT с аргументами "AddButtonText", "Add Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LOCTEXT("AddButtonText", "Add Parameter")
```

<a id="sym-389856"></a>

## FNiagaraParameterCollectionViewModel::CanDeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 71 · function

```
bool FNiagaraParameterCollectionViewModel::CanDeleteParameters() const
```

Результат определяет оператор == для левого операнда ParameterEditMode и правого операнда ENiagaraParameterEditMode::EditAll.

AST · строки 71–74

```
73 Возвращает ParameterEditMode == ENiagaraParameterEditMode::EditAll
```

<a id="sym-389857"></a>

## FNiagaraParameterCollectionViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 76 · function

```
void FNiagaraParameterCollectionViewModel::Tick(float DeltaTime)
```

AST · строки 76–83

```
78 Если (bNeedsRefresh)
80   Вызывает RefreshParameterViewModels()
81   Записывает в bNeedsRefresh значение false
```

<a id="sym-389858"></a>

## FNiagaraParameterCollectionViewModel::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 85 · function

```
bool FNiagaraParameterCollectionViewModel::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-389859"></a>

## FNiagaraParameterCollectionViewModel::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 90 · function

```
TStatId FNiagaraParameterCollectionViewModel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraParameterCollectionViewModel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraParameterCollectionViewModel, STATGROUP_Tickables)
```

<a id="sym-389860"></a>

## FNiagaraParameterCollectionViewModel::GetParameterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 95 · function

```
TSet<FName> FNiagaraParameterCollectionViewModel::GetParameterNames()
```

AST · строки 95–103

```
97 Объявляет — TSet<FName> ParameterNames;
98 Перебор — for (TSharedRef<INiagaraParameterViewModel> Parameter : GetParameters())
100   Вызывает ParameterNames.Add(Parameter->GetName())
102 Возвращает ParameterNames
```

<a id="sym-389861"></a>

## FNiagaraParameterCollectionViewModel::GetAvailableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 105 · function

```
const TArray<TSharedPtr<FNiagaraTypeDefinition>> & FNiagaraParameterCollectionViewModel::GetAvailableTypes()
```

Границы Ctags · строки 105–112

```
107 Если (AvailableTypes.IsValid() == false)
109   Вызывает RefreshAvailableTypes()
111 Возвращает *AvailableTypes
```

<a id="sym-389862"></a>

## FNiagaraParameterCollectionViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 114 · function

```
FText FNiagaraParameterCollectionViewModel::GetTypeDisplayName(TSharedPtr<FNiagaraTypeDefinition> Type) const
```

AST · строки 114–117

```
116 Возвращает Type->GetStruct()->GetDisplayNameText()
```

<a id="sym-389863"></a>

## FNiagaraParameterCollectionViewModel::RefreshAvailableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 119 · function

```
void FNiagaraParameterCollectionViewModel::RefreshAvailableTypes()
```

AST · строки 119–136

```
121 Если (AvailableTypes.IsValid() == false)
123   Записывает в AvailableTypes значение MakeShareable(new TArray<TSharedPtr<FNiagaraTypeDefinition>>())
126 Вызывает AvailableTypes->Empty()
127 Объявляет — TArray<FNiagaraTypeDefinition> AllowedParameterTypes;
128 Вызывает FNiagaraEditorUtilities::GetAllowedParameterTypes(AllowedParameterTypes)
129 Перебор — for (const FNiagaraTypeDefinition& RegisteredType : AllowedParameterTypes)
131   Если (SupportsType(RegisteredType))
133     Вызывает AvailableTypes->Add(MakeShareable(new FNiagaraTypeDefinition(RegisteredType)))
```

<a id="sym-389864"></a>

## FNiagaraParameterCollectionViewModel::NotifyParameterChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.cpp, строка 138 · function

```
void FNiagaraParameterCollectionViewModel::NotifyParameterChangedExternally(FName ParameterName)
```

AST · строки 138–147

```
140 Перебор — for (TSharedRef<INiagaraParameterViewModel> ParameterViewModel : GetParameters())
142   Если (ParameterViewModel->GetName() == ParameterName)
144     Вызывает ParameterViewModel->NotifyDefaultValueChanged()
```

<a id="sym-389865"></a>

## INiagaraParameterCollectionViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 21 · prototype

```
INiagaraParameterCollectionViewModel::DECLARE_MULTICAST_DELEGATE(FOnCollectionChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCollectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-389866"></a>

## INiagaraParameterCollectionViewModel::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 22 · prototype

```
INiagaraParameterCollectionViewModel::DECLARE_MULTICAST_DELEGATE(FOnExpandedChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExpandedChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-389867"></a>

## INiagaraParameterCollectionViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 23 · prototype

```
INiagaraParameterCollectionViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParameterValueChanged,TConstArrayView<FName>)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParameterValueChanged,TConstArrayView<FName>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-389868"></a>

## INiagaraParameterCollectionViewModel::~INiagaraParameterCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 26 · prototype

```
INiagaraParameterCollectionViewModel::~INiagaraParameterCollectionViewModel()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-389869"></a>

## INiagaraParameterCollectionViewModel::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 29 · prototype

```
FText INiagaraParameterCollectionViewModel::GetDisplayName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389870"></a>

## INiagaraParameterCollectionViewModel::GetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 32 · prototype

```
bool INiagaraParameterCollectionViewModel::GetIsExpanded() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389871"></a>

## INiagaraParameterCollectionViewModel::SetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 35 · prototype

```
void INiagaraParameterCollectionViewModel::SetIsExpanded(bool bInIsExpanded)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389872"></a>

## INiagaraParameterCollectionViewModel::GetAddButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 38 · prototype

```
EVisibility INiagaraParameterCollectionViewModel::GetAddButtonVisibility() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389873"></a>

## INiagaraParameterCollectionViewModel::GetAddButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 41 · prototype

```
FText INiagaraParameterCollectionViewModel::GetAddButtonText() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389874"></a>

## INiagaraParameterCollectionViewModel::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 44 · prototype

```
void INiagaraParameterCollectionViewModel::AddParameter(TSharedPtr<FNiagaraTypeDefinition> ParameterType)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389875"></a>

## INiagaraParameterCollectionViewModel::CanDeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 47 · prototype

```
bool INiagaraParameterCollectionViewModel::CanDeleteParameters() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389876"></a>

## INiagaraParameterCollectionViewModel::DeleteSelectedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 50 · prototype

```
void INiagaraParameterCollectionViewModel::DeleteSelectedParameters()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389877"></a>

## INiagaraParameterCollectionViewModel::DeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 52 · prototype

```
void INiagaraParameterCollectionViewModel::DeleteParameters(TArray<FNiagaraVariable> ParametersToDelete)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389878"></a>

## INiagaraParameterCollectionViewModel::GetParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 55 · prototype

```
const TArray<TSharedRef<INiagaraParameterViewModel>> & INiagaraParameterCollectionViewModel::GetParameters()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389879"></a>

## INiagaraParameterCollectionViewModel::GetAvailableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 58 · prototype

```
const TArray<TSharedPtr<FNiagaraTypeDefinition>> & INiagaraParameterCollectionViewModel::GetAvailableTypes()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389880"></a>

## INiagaraParameterCollectionViewModel::GetAvailableTypesSorted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 61 · prototype

```
TArray<TSharedPtr<FNiagaraTypeDefinition>> INiagaraParameterCollectionViewModel::GetAvailableTypesSorted()
```

[Разбор связанной реализации](symbols-0390.md#sym-389849)

Комментарий исходника

```
Gets the available types which can be used with the parameter view models, sorted ascending by name.
```

<a id="sym-389881"></a>

## INiagaraParameterCollectionViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 64 · prototype

```
FText INiagaraParameterCollectionViewModel::GetTypeDisplayName(TSharedPtr<FNiagaraTypeDefinition> Type) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389882"></a>

## INiagaraParameterCollectionViewModel::GetSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 67 · prototype

```
FParameterSelection & INiagaraParameterCollectionViewModel::GetSelection()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389883"></a>

## INiagaraParameterCollectionViewModel::GetSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 70 · prototype

```
const FParameterSelection & INiagaraParameterCollectionViewModel::GetSelection() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389884"></a>

## INiagaraParameterCollectionViewModel::OnCollectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 73 · prototype

```
FOnCollectionChanged & INiagaraParameterCollectionViewModel::OnCollectionChanged()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389885"></a>

## INiagaraParameterCollectionViewModel::OnExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 76 · prototype

```
FOnExpandedChanged & INiagaraParameterCollectionViewModel::OnExpandedChanged()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389886"></a>

## INiagaraParameterCollectionViewModel::OnParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 79 · prototype

```
FOnParameterValueChanged & INiagaraParameterCollectionViewModel::OnParameterValueChanged()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389887"></a>

## INiagaraParameterCollectionViewModel::RefreshParameterViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 82 · prototype

```
void INiagaraParameterCollectionViewModel::RefreshParameterViewModels()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389888"></a>

## INiagaraParameterCollectionViewModel::NotifyParameterChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 85 · prototype

```
void INiagaraParameterCollectionViewModel::NotifyParameterChangedExternally(FName ParameterName)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-389889"></a>

## INiagaraParameterCollectionViewModel::SortViewModels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 88 · prototype

```
void INiagaraParameterCollectionViewModel::SortViewModels(TArray<TSharedRef<INiagaraParameterViewModel>> & InOutViewModels)
```

[Разбор связанной реализации](symbols-0390.md#sym-389847)

Комментарий исходника

```
Helper function to sort view models via their name and sort order.
```

<a id="sym-389890"></a>

## FNiagaraParameterCollectionViewModel::FNiagaraParameterCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 96 · prototype

```
FNiagaraParameterCollectionViewModel::FNiagaraParameterCollectionViewModel(ENiagaraParameterEditMode InParameterEditMode)
```

[Разбор связанной реализации](symbols-0390.md#sym-389851)

<a id="sym-389891"></a>

## FNiagaraParameterCollectionViewModel::~FNiagaraParameterCollectionViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 98 · prototype

```
FNiagaraParameterCollectionViewModel::~FNiagaraParameterCollectionViewModel()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-389892"></a>

## FNiagaraParameterCollectionViewModel::GetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 101 · prototype

```
bool FNiagaraParameterCollectionViewModel::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389852)

Комментарий исходника

```
~ INiagaraParameterCollectionViewModel interface.
```

<a id="sym-389893"></a>

## FNiagaraParameterCollectionViewModel::SetIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 102 · prototype

```
void FNiagaraParameterCollectionViewModel::SetIsExpanded(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0390.md#sym-389853)

<a id="sym-389894"></a>

## FNiagaraParameterCollectionViewModel::GetAddButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 103 · prototype

```
EVisibility FNiagaraParameterCollectionViewModel::GetAddButtonVisibility() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389854)

<a id="sym-389895"></a>

## FNiagaraParameterCollectionViewModel::GetAddButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 104 · prototype

```
FText FNiagaraParameterCollectionViewModel::GetAddButtonText() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389855)

<a id="sym-389896"></a>

## FNiagaraParameterCollectionViewModel::CanDeleteParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 105 · prototype

```
bool FNiagaraParameterCollectionViewModel::CanDeleteParameters() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389856)

<a id="sym-389897"></a>

## FNiagaraParameterCollectionViewModel::GetAvailableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 106 · prototype

```
const TArray<TSharedPtr<FNiagaraTypeDefinition>> & FNiagaraParameterCollectionViewModel::GetAvailableTypes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389861)

<a id="sym-389898"></a>

## FNiagaraParameterCollectionViewModel::GetTypeDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 107 · prototype

```
FText FNiagaraParameterCollectionViewModel::GetTypeDisplayName(TSharedPtr<FNiagaraTypeDefinition> Type) const
```

[Разбор связанной реализации](symbols-0390.md#sym-389862)

<a id="sym-389899"></a>

## FNiagaraParameterCollectionViewModel::GetSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 108 · function

```
FParameterSelection & FNiagaraParameterCollectionViewModel::GetSelection()
```

Границы Ctags · строки 108–108

```
108 Возвращает ParameterSelection
```

<a id="sym-389900"></a>

## FNiagaraParameterCollectionViewModel::GetSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 109 · function

```
const FParameterSelection & FNiagaraParameterCollectionViewModel::GetSelection() const
```

Границы Ctags · строки 109–109

```
109 Возвращает ParameterSelection
```

<a id="sym-389901"></a>

## FNiagaraParameterCollectionViewModel::OnCollectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 110 · function

```
FOnCollectionChanged & FNiagaraParameterCollectionViewModel::OnCollectionChanged()
```

Границы Ctags · строки 110–110

```
110 Возвращает OnCollectionChangedDelegate
```

<a id="sym-389902"></a>

## FNiagaraParameterCollectionViewModel::OnExpandedChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 111 · function

```
FOnExpandedChanged & FNiagaraParameterCollectionViewModel::OnExpandedChanged()
```

Границы Ctags · строки 111–111

```
111 Возвращает OnExpandedChangedDelegate
```

<a id="sym-389903"></a>

## FNiagaraParameterCollectionViewModel::OnParameterValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 112 · function

```
FOnParameterValueChanged & FNiagaraParameterCollectionViewModel::OnParameterValueChanged()
```

Границы Ctags · строки 112–112

```
112 Возвращает OnParameterValueChangedDelegate
```

<a id="sym-389904"></a>

## FNiagaraParameterCollectionViewModel::NotifyParameterChangedExternally

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 113 · prototype

```
void FNiagaraParameterCollectionViewModel::NotifyParameterChangedExternally(FName ParameterName)
```

[Разбор связанной реализации](symbols-0390.md#sym-389864)

<a id="sym-389905"></a>

## FNiagaraParameterCollectionViewModel::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 116 · prototype

```
void FNiagaraParameterCollectionViewModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0390.md#sym-389857)

Комментарий исходника

```
~ FTickableEditorObject interface
```

<a id="sym-389906"></a>

## FNiagaraParameterCollectionViewModel::IsTickable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 117 · prototype

```
bool FNiagaraParameterCollectionViewModel::IsTickable() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389858)

<a id="sym-389907"></a>

## FNiagaraParameterCollectionViewModel::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 118 · prototype

```
TStatId FNiagaraParameterCollectionViewModel::GetStatId() const
```

[Разбор связанной реализации](symbols-0390.md#sym-389859)

<a id="sym-389908"></a>

## FNiagaraParameterCollectionViewModel::GetParameterNames

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 122 · prototype

```
TSet<FName> FNiagaraParameterCollectionViewModel::GetParameterNames()
```

[Разбор связанной реализации](symbols-0390.md#sym-389860)

Комментарий исходника

```
Gets a set containing the names of the parameters.
```

<a id="sym-389909"></a>

## FNiagaraParameterCollectionViewModel::SupportsType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 125 · function

```
bool FNiagaraParameterCollectionViewModel::SupportsType(const FNiagaraTypeDefinition & Type) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-389910"></a>

## FNiagaraParameterCollectionViewModel::RefreshAvailableTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterCollectionViewModel.h, строка 129 · prototype

```
void FNiagaraParameterCollectionViewModel::RefreshAvailableTypes()
```

[Разбор связанной реализации](symbols-0390.md#sym-389863)

Комментарий исходника

```
Refreshes the list of available types.
```

<a id="sym-389911"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetEditableScriptVariablesWithName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 35 · function

```
const TArray<UNiagaraScriptVariable * > INiagaraParameterDefinitionsPanelViewModel::GetEditableScriptVariablesWithName(const FName ParameterName) const
```

AST · строки 35–47

```
37 Объявляет — TArray<UNiagaraScriptVariable*> EditableScriptVariables;
38 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
40   Объявляет — UNiagaraScriptVariable* ParameterScriptVariable = Graph->GetScriptVariable(ParameterName);
41   Если (ParameterScriptVariable != nullptr)
43     Вызывает EditableScriptVariables.Add(ParameterScriptVariable)
46 Возвращает EditableScriptVariables
```

<a id="sym-389912"></a>

## INiagaraParameterDefinitionsPanelViewModel::GetGraphParameterReferencesForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 49 · function

```
const TArray<FNiagaraGraphParameterReference> INiagaraParameterDefinitionsPanelViewModel::GetGraphParameterReferencesForItem(const FNiagaraParameterPanelItemBase & Item) const
```

AST · строки 49–61

```
51 Объявляет — TArray<FNiagaraGraphParameterReference> ParameterReferences;
52 Перебор — for (const UNiagaraGraph* Graph : GetEditableGraphsConst())
54   Объявляет — const FNiagaraGraphParameterReferenceCollection* GraphParameterReferenceCollectionPtr = Graph->GetParameterReferenceMap().Find(Item.GetVariable());
55   Если (GraphParameterReferenceCollectionPtr)
57     Вызывает ParameterReferences.Append(GraphParameterReferenceCollectionPtr->ParameterReferences)
60 Возвращает ParameterReferences
```

<a id="sym-389913"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FNiagaraScriptToolkitParameterDefinitionsPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 68 · function

```
FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FNiagaraScriptToolkitParameterDefinitionsPanelViewModel(const TSharedPtr<FNiagaraStandaloneScriptViewModel> & InScriptViewModel)
```

AST · строки 68–72

```
70 Записывает в ScriptViewModel значение InScriptViewModel
71 Записывает в VariableObjectSelection значение ScriptViewModel->GetVariableSelection()
```

<a id="sym-389914"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 74 · function

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Cleanup()
```

AST · строки 74–77

```
76 Вызывает ScriptViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().RemoveAll(this)
```

<a id="sym-389915"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 79 · function

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Init(const FScriptToolkitUIContext & InUIContext)
```

AST · строки 79–84

```
81 Записывает в UIContext значение InUIContext
83 Вызывает ScriptViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().AddSP(this, &FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::Refresh)
```

<a id="sym-389916"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 86 · function

```
const TArray<UNiagaraGraph * > FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst() const
```

AST · строки 86–94

```
88 Объявляет — TArray<UNiagaraGraph*> EditableGraphs;
89 Если (UNiagaraGraph* Graph = ScriptViewModel->GetGraphViewModel()->GetGraph())
91   Вызывает EditableGraphs.Add(Graph)
93 Возвращает EditableGraphs
```

<a id="sym-389917"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 96 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets(bool bSkipSubscribedParameterDefinitions) const
```

Возвращает результат ScriptViewModel->GetAvailableParameterDefinitions с аргументами bSkipSubscribedParameterDefinitions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает ScriptViewModel->GetAvailableParameterDefinitions(bSkipSubscribedParameterDefinitions)
```

<a id="sym-389918"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 101 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets() const
```

Возвращает результат ScriptViewModel->GetSubscribedParameterDefinitions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает ScriptViewModel->GetSubscribedParameterDefinitions()
```

<a id="sym-389919"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 106 · function

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

AST · строки 106–114

```
108 Объявляет — FScopedTransaction AddTransaction(Loctext_AddDefinitionsAssetTransaction);
109 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
110 Вызывает ScriptViewModel->SubscribeToParameterDefinitions(NewParameterDefinitions)
111 Вызывает Refresh()
112 Вызывает UIContext.RefreshParameterPanel()
113 Вызывает UIContext.RefreshSelectionDetailsViewPanel()
```

<a id="sym-389920"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 116 · function

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete) const
```

AST · строки 116–124

```
118 Объявляет — FScopedTransaction RemoveTransaction(Loctext_RemoveDefinitionsAssetTransaction);
119 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
120 Вызывает ScriptViewModel->UnsubscribeFromParameterDefinitions(CategoryToDelete.ParameterDefinitionsUniqueId)
121 Вызывает Refresh()
122 Вызывает UIContext.RefreshParameterPanel()
123 Вызывает UIContext.RefreshSelectionDetailsViewPanel()
```

<a id="sym-389921"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 126 · function

```
bool FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete,FText & OutCanUnsubscribeLibraryToolTip) const
```

AST · строки 126–136

```
128 Если (CategoryToDelete.ParameterDefinitionsUniqueId.IsValid() == false)
130   Записывает в OutCanUnsubscribeLibraryToolTip значение FText::FromString("")
131   Возвращает false
134 Записывает в OutCanUnsubscribeLibraryToolTip значение Loctext_UnsubscribeFromParameterDefinitionsToolTip
135 Возвращает true
```

<a id="sym-389922"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 138 · function

```
const UNiagaraParameterDefinitions * FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById(const FGuid & DefinitionsId) const
```

Возвращает результат ScriptViewModel->FindSubscribedParameterDefinitionsById с аргументами DefinitionsId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает ScriptViewModel->FindSubscribedParameterDefinitionsById(DefinitionsId)
```

<a id="sym-389923"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 143 · function

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe) const
```

AST · строки 143–152

```
145 Объявляет — FScopedTransaction SubscribeAllParametersTransaction(Loctext_SubscribeAllParametersToDefinitionsTransaction);
146 Вызывает ScriptViewModel->GetStandaloneScript().Script->Modify()
147 Вызывает ScriptViewModel->SubscribeAllParametersToDefinitions(CategoryToSubscribe.ParameterDefinitionsUniqueId)
149 Вызывает Refresh()
150 Вызывает UIContext.RefreshParameterPanel()
151 Вызывает UIContext.RefreshSelectionDetailsViewPanel()
```

<a id="sym-389924"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 154 · function

```
bool FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe,FText & OutCanSubscribeParametersToolTip) const
```

AST · строки 154–176

```
156 Объявляет — const UNiagaraParameterDefinitions* ParameterDefinitions = FindSubscribedParameterDefinitionsById(CategoryToSubscribe.ParameterDefinitionsUniqueId);
157 Если (ParameterDefinitions == nullptr)
159   Вызывает ensureMsgf(false, TEXT("Tried to set all parameters to link to definition but could not find definition asset by ID!"))
160   Возвращает false
163 Объявляет — const TArray<UNiagaraScriptVariable*> LibraryScriptVars = ParameterDefinitions->GetParametersConst();
164 Перебор — for (const UNiagaraScriptVariable* ScriptVar : ScriptViewModel->GetAllScriptVars())
166   Объявляет — const FNiagaraVariable& CandidateVariable = ScriptVar->Variable;
167   Если (LibraryScriptVars.ContainsByPredicate([&CandidateVariable](const UNiagaraScriptVariable* LibraryScriptVar){ return LibraryScriptVar->Variable == CandidateVariable; }))
169     Записывает в OutCanSubscribeParametersToolTip значение Loctext_SubscribeAllParametersToDefinitionsToolTip
170     Возвращает true
174 Записывает в OutCanSubscribeParametersToolTip значение Loctext_CannotSubscribeAllParametersToDefinitionsToolTip_NoCandidates
175 Возвращает false
```

<a id="sym-389925"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip::__anon6d48fbc30102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 167 · function

```
FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip::__anon6d48fbc30102(const UNiagaraScriptVariable* LibraryScriptVar)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [&CandidateVariable]
167 Возвращает LibraryScriptVar->Variable == CandidateVariable
```

<a id="sym-389926"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 178 · function

```
void FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemSelected(const FNiagaraParameterDefinitionsPanelItem & SelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 178–188

```
180 Перебор — for (UNiagaraParameterDefinitions* ParameterDefinitions : GetParameterDefinitionsAssets())
182   Если (UNiagaraScriptVariable* SelectedScriptVariable = ParameterDefinitions->GetScriptVariable(SelectedItem.GetVariable()))
184     Вызывает VariableObjectSelection->SetSelectedObject(SelectedScriptVariable)
185     Завершает вызов без значения
```

<a id="sym-389927"></a>

## FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 190 · function

```
FReply FNiagaraScriptToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

AST · строки 190–206

```
192 Если (DraggedItems.Num() == 1)
194   Объявляет — const FNiagaraParameterDefinitionsPanelItem& DraggedItem = DraggedItems[0];
195   Объявляет — const FNiagaraVariable& DraggedItemVariable = DraggedItem.GetVariable();
197   Возвращает FNiagaraScriptToolkitParameterPanelUtilities::CreateDragEventForParameterItem( DraggedItem, MouseEvent, GetGraphParameterReferencesForItem(DraggedItem), nullptr )
205 Возвращает FReply::Handled()
```

<a id="sym-389928"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FNiagaraSystemToolkitParameterDefinitionsPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 212 · function

```
FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FNiagaraSystemToolkitParameterDefinitionsPanelViewModel(const TSharedPtr<FNiagaraSystemViewModel> & InSystemViewModel)
```

AST · строки 212–216

```
214 Записывает в SystemViewModel значение InSystemViewModel
215 Записывает в SystemGraphSelectionViewModelWeak значение SystemViewModel->GetSystemGraphSelectionViewModel()
```

<a id="sym-389929"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Cleanup

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 218 · function

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Cleanup()
```

AST · строки 218–221

```
220 Вызывает SystemViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().RemoveAll(this)
```

<a id="sym-389930"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 223 · function

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Init(const FSystemToolkitUIContext & InUIContext)
```

AST · строки 223–228

```
225 Записывает в UIContext значение InUIContext
227 Вызывает SystemViewModel->GetOnSubscribedParameterDefinitionsChangedDelegate().AddSP(this, &FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::Refresh)
```

<a id="sym-389931"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 230 · function

```
const TArray<UNiagaraGraph * > FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetEditableGraphsConst() const
```

Возвращает результат SystemViewModel->GetSelectedGraphs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает SystemViewModel->GetSelectedGraphs()
```

<a id="sym-389932"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 235 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetAvailableParameterDefinitionsAssets(bool bSkipSubscribedParameterDefinitions) const
```

Возвращает результат SystemViewModel->GetAvailableParameterDefinitions с аргументами bSkipSubscribedParameterDefinitions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SystemViewModel->GetAvailableParameterDefinitions(bSkipSubscribedParameterDefinitions)
```

<a id="sym-389933"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 240 · function

```
const TArray<UNiagaraParameterDefinitions * > FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetParameterDefinitionsAssets() const
```

Возвращает результат SystemViewModel->GetSubscribedParameterDefinitions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает SystemViewModel->GetSubscribedParameterDefinitions()
```

<a id="sym-389934"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 245 · function

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::AddParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions) const
```

AST · строки 245–251

```
247 Объявляет — FScopedTransaction AddTransaction(Loctext_AddDefinitionsAssetTransaction);
248 Вызывает SystemViewModel->SubscribeToParameterDefinitions(NewParameterDefinitions)
249 Вызывает Refresh()
250 Вызывает UIContext.RefreshParameterPanel()
```

<a id="sym-389935"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 253 · function

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::RemoveParameterDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete) const
```

AST · строки 253–259

```
255 Объявляет — FScopedTransaction RemoveTransaction(Loctext_RemoveDefinitionsAssetTransaction);
256 Вызывает SystemViewModel->UnsubscribeFromParameterDefinitions(CategoryToDelete.ParameterDefinitionsUniqueId)
257 Вызывает Refresh()
258 Вызывает UIContext.RefreshParameterPanel()
```

<a id="sym-389936"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 261 · function

```
bool FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanRemoveParameterDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToDelete,FText & OutCanUnsubscribeLibraryToolTip) const
```

AST · строки 261–271

```
263 Если (CategoryToDelete.ParameterDefinitionsUniqueId.IsValid() == false)
265   Записывает в OutCanUnsubscribeLibraryToolTip значение FText::FromString("")
266   Возвращает false
269 Записывает в OutCanUnsubscribeLibraryToolTip значение Loctext_UnsubscribeFromParameterDefinitionsToolTip
270 Возвращает true
```

<a id="sym-389937"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 273 · function

```
const UNiagaraParameterDefinitions * FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::FindSubscribedParameterDefinitionsById(const FGuid & DefinitionsId) const
```

Возвращает результат SystemViewModel->FindSubscribedParameterDefinitionsById с аргументами DefinitionsId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает SystemViewModel->FindSubscribedParameterDefinitionsById(DefinitionsId)
```

<a id="sym-389938"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 278 · function

```
void FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::SubscribeAllParametersToDefinitions(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe) const
```

AST · строки 278–286

```
280 Объявляет — FScopedTransaction SubscribeAllParametersTransaction(Loctext_SubscribeAllParametersToDefinitionsTransaction);
281 Вызывает SystemViewModel->GetSystem().Modify()
282 Вызывает SystemViewModel->SubscribeAllParametersToDefinitions(CategoryToSubscribe.ParameterDefinitionsUniqueId)
284 Вызывает Refresh()
285 Вызывает UIContext.RefreshParameterPanel()
```

<a id="sym-389939"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 288 · function

```
bool FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip(const FNiagaraParameterDefinitionsPanelCategory & CategoryToSubscribe,FText & OutCanSubscribeParametersToolTip) const
```

AST · строки 288–310

```
290 Объявляет — const UNiagaraParameterDefinitions* ParameterDefinitions = FindSubscribedParameterDefinitionsById(CategoryToSubscribe.ParameterDefinitionsUniqueId);
291 Если (ParameterDefinitions == nullptr)
293   Вызывает ensureMsgf(false, TEXT("Tried to set all parameters to subscribe to definition but could not find definition asset by ID!"))
294   Возвращает false
297 Объявляет — const TArray<UNiagaraScriptVariable*> LibraryScriptVars = ParameterDefinitions->GetParametersConst();
298 Перебор — for (const UNiagaraScriptVariable* ScriptVar : SystemViewModel->GetAllScriptVars())
300   Объявляет — const FNiagaraVariable& CandidateVariable = ScriptVar->Variable;
301   Если (LibraryScriptVars.ContainsByPredicate([&CandidateVariable](const UNiagaraScriptVariable* LibraryScriptVar) { return LibraryScriptVar->Variable == CandidateVariable; }))
303     Записывает в OutCanSubscribeParametersToolTip значение Loctext_SubscribeAllParametersToDefinitionsToolTip
304     Возвращает true
308 Записывает в OutCanSubscribeParametersToolTip значение Loctext_CannotSubscribeAllParametersToDefinitionsToolTip_NoCandidates
309 Возвращает false
```

<a id="sym-389940"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip::__anon6d48fbc30202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 301 · function

```
FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::GetCanSubscribeAllParametersToDefinitionsAndToolTip::__anon6d48fbc30202(const UNiagaraScriptVariable* LibraryScriptVar)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [&CandidateVariable]
301 Возвращает LibraryScriptVar->Variable == CandidateVariable
```

<a id="sym-389941"></a>

## FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsPanelViewModel.cpp, строка 312 · function

```
FReply FNiagaraSystemToolkitParameterDefinitionsPanelViewModel::OnParameterItemsDragged(const TArray<FNiagaraParameterDefinitionsPanelItem> & DraggedItems,const FPointerEvent & MouseEvent) const
```

AST · строки 312–326

```
314 Если (DraggedItems.Num() == 1)
316   Объявляет — const FNiagaraParameterDefinitionsPanelItem& DraggedItem = DraggedItems[0];
317   Возвращает FNiagaraSystemToolkitParameterPanelUtilities::CreateDragEventForParameterItem( DraggedItem, MouseEvent, GetGraphParameterReferencesForItem(DraggedItem), nullptr )
325 Возвращает FReply::Handled()
```

<a id="sym-389942"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SubscribeToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 16 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::SubscribeToParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions)
```

AST · строки 16–19

```
18 Вызывает GetParameterDefinitionsSubscriber()->SubscribeToParameterDefinitions(NewParameterDefinitions)
```

<a id="sym-389943"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::UnsubscribeFromParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 21 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::UnsubscribeFromParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveUniqueId)
```

AST · строки 21–31

```
23 Объявляет — UNiagaraParameterDefinitions* DefinitionsToRemove = FindSubscribedParameterDefinitionsById(ParameterDefinitionsToRemoveUniqueId);
24 Если (DefinitionsToRemove != nullptr)
26   Вызывает DefinitionsToRemove->GetOnParameterDefinitionsChanged().RemoveAll(this)
30 Вызывает GetParameterDefinitionsSubscriber()->UnsubscribeFromParameterDefinitions(ParameterDefinitionsToRemoveUniqueId)
```

<a id="sym-389944"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 33 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeWithParameterDefinitions(FSynchronizeWithParameterDefinitionsArgs Args)
```

AST · строки 33–36

```
35 Вызывает GetParameterDefinitionsSubscriber()->SynchronizeWithParameterDefinitions(Args)
```

<a id="sym-389945"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeScriptVarWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 38 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::SynchronizeScriptVarWithParameterDefinitions(UNiagaraScriptVariable * ScriptVarToSynchronize,bool bForce)
```

AST · строки 38–45

```
40 Объявляет — FSynchronizeWithParameterDefinitionsArgs Args = FSynchronizeWithParameterDefinitionsArgs();
41 Вызывает Args.SpecificDestScriptVarIds.Add(ScriptVarToSynchronize->Metadata.GetVariableGuid())
42 Записывает в Args.bForceGatherDefinitions значение bForce
43 Записывает в Args.bForceSynchronizeParameters значение bForce
44 Вызывает SynchronizeWithParameterDefinitions(Args)
```

<a id="sym-389946"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SubscribeAllParametersToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 47 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::SubscribeAllParametersToDefinitions(const FGuid & DefinitionsUniqueId)
```

AST · строки 47–84

```
49 Объявляет — const UNiagaraParameterDefinitions* LibraryToSynchronize = FindSubscribedParameterDefinitionsById(DefinitionsUniqueId);
50 Если (LibraryToSynchronize == nullptr)
52   Вызывает ensureMsgf(false, TEXT("Tried to link all name matching parameters to definition but failed to find definition asset by ID!"))
53   Завершает вызов без значения
56 Объявляет — const TArray<UNiagaraScriptVariable*>& LibraryScriptVars = LibraryToSynchronize->GetParametersConst();
59 Объявляет — bool bNeedSynchronize = false;
60 Перебор — for (UNiagaraScriptVariable* DestScriptVar : GetAllScriptVars())
63   Если (DestScriptVar->GetIsSubscribedToParameterDefinitions())
65     Переходит к следующей итерации — continue;
68   Объявляет — const FName& DestScriptVarName = DestScriptVar->Variable.GetName();
69   Если (UNiagaraScriptVariable* const* LibraryScriptVarPtr = LibraryScriptVars.FindByPredicate([&DestScriptVarName](const UNiagaraScriptVariable* LibraryScriptVar) { return LibraryScriptVar->Variable.GetName() == DestScriptVarName; }))
72     Объявляет — UNiagaraScriptVariable* LibraryScriptVar = *LibraryScriptVarPtr;
73     Вызывает DestScriptVar->Modify()
74     Вызывает DestScriptVar->SetIsSubscribedToParameterDefinitions(true)
75     Вызывает DestScriptVar->Metadata.SetVariableGuid(LibraryScriptVar->Metadata.GetVariableGuid())
76     Записывает в bNeedSynchronize значение true
80 Если (bNeedSynchronize)
82   Вызывает SynchronizeWithParameterDefinitions()
```

<a id="sym-389947"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SubscribeAllParametersToDefinitions::__anon906b0f670102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 69 · function

```
INiagaraParameterDefinitionsSubscriberViewModel::SubscribeAllParametersToDefinitions::__anon906b0f670102(const UNiagaraScriptVariable* LibraryScriptVar)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [&DestScriptVarName]
69 Возвращает LibraryScriptVar->Variable.GetName() == DestScriptVarName
```

<a id="sym-389948"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 86 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions(const FGuid & ScriptVarId,bool bIsSynchronizing)
```

AST · строки 86–144

```
89 Объявляет — TArray<UNiagaraScriptVariable*> ScriptVars = GetAllScriptVars();
91 Объявляет — UNiagaraScriptVariable* const* ScriptVarPtr = ScriptVars.FindByPredicate([&ScriptVarId](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Metadata.GetVariableGuid() == ScriptVarId; });
92 Если (ScriptVarPtr == nullptr)
94   Вызывает ensureMsgf(false, TEXT("Tried to link parameter to definition but failed to find parameter by Id!"))
95   Завершает вызов без значения
97 Объявляет — UNiagaraScriptVariable* ScriptVar = *ScriptVarPtr;
99 Объявляет — auto TrySynchronizeScriptVarToLibraries = [this](UNiagaraScriptVariable* ScriptVar, TArray<UNiagaraParameterDefinitions*> ParameterDefinitions)->UNiagaraParameterDefinitions* /*FoundLibrary*/ { for (UNiagaraParameterDefinitions* ParameterDefinitionsItr : ParameterDefinitions) { for (const UNiagaraScriptVariable* LibraryScriptVar : ParameterDefinitionsItr->GetParametersConst()) { if (LibraryScriptVar->Variable == ScriptVar->Variable) { ScriptVar->Modify(); ScriptVar->SetIsSubscribedToParameterDefinitions(true); ScriptVar->SetIsOverridingParameterDefinitionsDefaultValue(false); ScriptVar->Metadata.SetVariableGuid(LibraryScriptVar->Metadata.GetVariableGuid()); ScriptVar->Metadata.Description = LibraryScriptVar->Metadata.Description; // The parameter may be in a UNiagaraEditorParametersAdapter; Only apply changes to the underlying graph is there is one to apply to. if (ScriptVar->GetOuter()->IsA<UNiagaraGraph>()) { FNiagaraStackGraphUtilities::SynchronizeVariableToLibraryAndApplyToGraph(ScriptVar); } return ParameterDefinitionsItr; } } } return nullptr; };
124 Если (bIsSynchronizing == false)
126   Вызывает ScriptVar->Modify()
127   Вызывает ScriptVar->SetIsSubscribedToParameterDefinitions(false)
129 Иначе
131   Объявляет — const bool bSkipSubscribed = true;
132   Если (const UNiagaraParameterDefinitions* FoundSubscribedLibrary = TrySynchronizeScriptVarToLibraries(ScriptVar, GetSubscribedParameterDefinitions()))
134     Завершает вызов без значения
136   Иначе
136     Если (UNiagaraParameterDefinitions* FoundAvailableLibrary = TrySynchronizeScriptVarToLibraries(ScriptVar, GetAvailableParameterDefinitions(bSkipSubscribed)))
138       Вызывает SubscribeToParameterDefinitions(FoundAvailableLibrary)
139       Завершает вызов без значения
142   Вызывает ensureMsgf(false, TEXT("Tried to set parameter to synchronize with parameter definitions but definition parameter could not be found! Definition cache out of date!"))
```

<a id="sym-389949"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions::__anon906b0f670202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 91 · function

```
INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions::__anon906b0f670202(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [&ScriptVarId]
91 Возвращает ScriptVar->Metadata.GetVariableGuid() == ScriptVarId
```

<a id="sym-389950"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions::__anon906b0f670302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 99 · function

```
UNiagaraParameterDefinitions * INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsSubscribedToDefinitions::__anon906b0f670302(UNiagaraScriptVariable* ScriptVar, TArray<UNiagaraParameterDefinitions*> ParameterDefinitions)
```

Лямбда AST · строки 99–122

```
99 Захват лямбды — [this]
100 Перебор — for (UNiagaraParameterDefinitions* ParameterDefinitionsItr : ParameterDefinitions)
102   Перебор — for (const UNiagaraScriptVariable* LibraryScriptVar : ParameterDefinitionsItr->GetParametersConst())
104     Если (LibraryScriptVar->Variable == ScriptVar->Variable)
106       Вызывает ScriptVar->Modify()
107       Вызывает ScriptVar->SetIsSubscribedToParameterDefinitions(true)
108       Вызывает ScriptVar->SetIsOverridingParameterDefinitionsDefaultValue(false)
109       Вызывает ScriptVar->Metadata.SetVariableGuid(LibraryScriptVar->Metadata.GetVariableGuid())
110       Записывает в ScriptVar->Metadata.Description значение LibraryScriptVar->Metadata.Description
113       Если (ScriptVar->GetOuter()->IsA<UNiagaraGraph>())
115         Вызывает FNiagaraStackGraphUtilities::SynchronizeVariableToLibraryAndApplyToGraph(ScriptVar)
117       Возвращает ParameterDefinitionsItr
121 Возвращает nullptr
```

<a id="sym-389951"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsOverridingLibraryDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 146 · function

```
void INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsOverridingLibraryDefaultValue(const FGuid & ScriptVarId,bool bIsOverriding)
```

AST · строки 146–170

```
149 Объявляет — TArray<UNiagaraScriptVariable*> ScriptVars = GetAllScriptVars();
151 Объявляет — UNiagaraScriptVariable* const* ScriptVarPtr = ScriptVars.FindByPredicate([&ScriptVarId](const UNiagaraScriptVariable* ScriptVar) { return ScriptVar->Metadata.GetVariableGuid() == ScriptVarId; });
152 Если (ScriptVarPtr == nullptr)
154   Вызывает ensureMsgf(false, TEXT("Tried to link parameter to definition but failed to find parameter by Id!"))
155   Завершает вызов без значения
157 Объявляет — UNiagaraScriptVariable* ScriptVar = *ScriptVarPtr;
159 Если (ScriptVar->GetIsSubscribedToParameterDefinitions() == false)
161   Вызывает ensureMsgf(false, TEXT("Tried to set parameter to override definition default value but it was linked to a definition!"))
162   Завершает вызов без значения
165 Вызывает ScriptVar->SetIsOverridingParameterDefinitionsDefaultValue(bIsOverriding)
166 Если (bIsOverriding == false)
168   Вызывает FNiagaraStackGraphUtilities::SynchronizeVariableToLibraryAndApplyToGraph(ScriptVar)
```

<a id="sym-389952"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsOverridingLibraryDefaultValue::__anon906b0f670402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 151 · function

```
INiagaraParameterDefinitionsSubscriberViewModel::SetParameterIsOverridingLibraryDefaultValue::__anon906b0f670402(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [&ScriptVarId]
151 Возвращает ScriptVar->Metadata.GetVariableGuid() == ScriptVarId
```

<a id="sym-389953"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 172 · function

```
TArray<UNiagaraParameterDefinitions * > INiagaraParameterDefinitionsSubscriberViewModel::GetSubscribedParameterDefinitions()
```

AST · строки 172–175

```
174 Возвращает FNiagaraEditorUtilities::DowncastParameterDefinitionsBaseArray(GetParameterDefinitionsSubscriber()->GetSubscribedParameterDefinitions())
```

<a id="sym-389954"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 177 · function

```
TArray<UNiagaraParameterDefinitions * > INiagaraParameterDefinitionsSubscriberViewModel::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions)
```

AST · строки 177–193

```
179 Объявляет — TArray<UNiagaraParameterDefinitions*> OutParameterDefinitions = FNiagaraEditorUtilities::GetAllParameterDefinitions();
180 Если (bSkipSubscribedParameterDefinitions)
182   Объявляет — const TArray<FParameterDefinitionsSubscription>& Subscriptions = GetParameterDefinitionsSubscriber()->GetParameterDefinitionsSubscriptions();
183   Цикл — for (int32 Idx = OutParameterDefinitions.Num() - 1; Idx > -1; --Idx)
185     Объявляет — const UNiagaraParameterDefinitions* Definition = OutParameterDefinitions[Idx];
186     Если (Subscriptions.ContainsByPredicate([Definition](const FParameterDefinitionsSubscription& Subscription) { return Subscription.Definitions == Definition; }))
188       Вызывает OutParameterDefinitions.RemoveAtSwap(Idx)
192 Возвращает OutParameterDefinitions
```

<a id="sym-389955"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetAvailableParameterDefinitions::__anon906b0f670502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 186 · function

```
INiagaraParameterDefinitionsSubscriberViewModel::GetAvailableParameterDefinitions::__anon906b0f670502(const FParameterDefinitionsSubscription& Subscription)
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [Definition]
186 Возвращает Subscription.Definitions == Definition
```

<a id="sym-389956"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetAllScriptVars

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 195 · function

```
TArray<UNiagaraScriptVariable * > INiagaraParameterDefinitionsSubscriberViewModel::GetAllScriptVars()
```

AST · строки 195–210

```
197 Объявляет — TArray<UNiagaraScriptVariable*> OutScriptVars;
198 Перебор — for (UNiagaraScriptSourceBase* SourceScript : GetParameterDefinitionsSubscriber()->GetAllSourceScripts())
200   Объявляет — TArray<TObjectPtr<UNiagaraScriptVariable>> TempScriptVars;
201   Вызывает CastChecked<UNiagaraScriptSource>(SourceScript)->NodeGraph->GetAllMetaData().GenerateValueArray(TempScriptVars)
202   Вызывает OutScriptVars.Append(TempScriptVars)
204 Перебор — for (UNiagaraEditorParametersAdapterBase* EditorOnlyParametersAdapter : GetParameterDefinitionsSubscriber()->GetEditorOnlyParametersAdapters())
206   Вызывает OutScriptVars.Append(CastChecked<UNiagaraEditorParametersAdapter>(EditorOnlyParametersAdapter)->GetParameters())
209 Возвращает OutScriptVars
```

<a id="sym-389957"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 212 · function

```
UNiagaraParameterDefinitions * INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsById(const FGuid & LibraryId)
```

AST · строки 212–220

```
214 Объявляет — UNiagaraParameterDefinitionsBase* FoundParameterDefinitions = GetParameterDefinitionsSubscriber()->FindSubscribedParameterDefinitionsById(LibraryId);
215 Если (FoundParameterDefinitions != nullptr)
217   Возвращает CastChecked<UNiagaraParameterDefinitions>(FoundParameterDefinitions)
219 Возвращает nullptr
```

<a id="sym-389958"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindScriptVarById

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 222 · function

```
UNiagaraScriptVariable * INiagaraParameterDefinitionsSubscriberViewModel::FindScriptVarById(const FGuid & ScriptVarId)
```

AST · строки 222–226

```
224 Объявляет — UNiagaraScriptVariable* const* ScriptVarPtr = GetAllScriptVars().FindByPredicate([&ScriptVarId](const UNiagaraScriptVariable* ScriptVar){ return ScriptVar->Metadata.GetVariableGuid() == ScriptVarId; });
225 Возвращает ScriptVarPtr != nullptr ? *ScriptVarPtr : nullptr
```

<a id="sym-389959"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindScriptVarById::__anon906b0f670602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 224 · function

```
INiagaraParameterDefinitionsSubscriberViewModel::FindScriptVarById::__anon906b0f670602(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [&ScriptVarId]
224 Возвращает ScriptVar->Metadata.GetVariableGuid() == ScriptVarId
```

<a id="sym-389960"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsScriptVarByName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 228 · function

```
UNiagaraScriptVariable * INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsScriptVarByName(const FName & ScriptVarName)
```

AST · строки 228–239

```
230 Перебор — for (UNiagaraParameterDefinitions* ParameterDefinitions : GetSubscribedParameterDefinitions())
232   Объявляет — UNiagaraScriptVariable* const* FoundScriptVarPtr = ParameterDefinitions->GetParametersConst().FindByPredicate([ScriptVarName](const UNiagaraScriptVariable* ScriptVar){ return ScriptVar->Variable.GetName() == ScriptVarName; });
233   Если (FoundScriptVarPtr != nullptr)
235     Возвращает *FoundScriptVarPtr
238 Возвращает nullptr
```

<a id="sym-389961"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsScriptVarByName::__anon906b0f670702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 232 · function

```
INiagaraParameterDefinitionsSubscriberViewModel::FindSubscribedParameterDefinitionsScriptVarByName::__anon906b0f670702(const UNiagaraScriptVariable* ScriptVar)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [ScriptVarName]
232 Возвращает ScriptVar->Variable.GetName() == ScriptVarName
```

<a id="sym-389962"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetOnSubscribedParameterDefinitionsChangedDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 241 · function

```
FOnSubscribedParameterDefinitionsChanged & INiagaraParameterDefinitionsSubscriberViewModel::GetOnSubscribedParameterDefinitionsChangedDelegate()
```

Границы Ctags · строки 241–244

```
243 Возвращает GetParameterDefinitionsSubscriber()->GetOnSubscribedParameterDefinitionsChangedDelegate()
```

<a id="sym-389963"></a>

## INiagaraParameterDefinitionsSubscriberViewModel::GetSourceObjectPackagePathName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterDefinitionsSubscriberViewModel.cpp, строка 246 · function

```
FString INiagaraParameterDefinitionsSubscriberViewModel::GetSourceObjectPackagePathName()
```

AST · строки 246–249

```
248 Возвращает FPaths::GetPath(GetParameterDefinitionsSubscriber()->GetSourceObjectPathName())
```

<a id="sym-389964"></a>

## FNiagaraSystemToolkitParameterPanelUtilities::CreateDragEventForParameterItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 73 · function

```
FReply FNiagaraSystemToolkitParameterPanelUtilities::CreateDragEventForParameterItem(const FNiagaraParameterPanelItemBase & DraggedItem,const FPointerEvent & MouseEvent,const TArray<FNiagaraGraphParameterReference> & GraphParameterReferencesForItem,const TSharedPtr<TArray<FName>> & ParametersWithNamespaceModifierRenamePending)
```

AST · строки 73–88

```
75 Объявляет — const static FText TooltipFormat = LOCTEXT("Parameters", "Name: {0} \nType: {1}");
78 Объявляет — FNiagaraGraphParameterReferenceCollection ReferenceCollection = FNiagaraGraphParameterReferenceCollection(true);
79 Записывает в ReferenceCollection.ParameterReferences значение GraphParameterReferencesForItem
80 Объявляет — const TArray<FNiagaraGraphParameterReferenceCollection> ReferenceCollectionArray = { ReferenceCollection };
81 Объявляет — const FText Name = FNiagaraParameterUtilities::FormatParameterNameForTextDisplay(DraggedItem.GetVariable().GetName());
82 Объявляет — const FText ToolTip = FText::Format(TooltipFormat, Name, DraggedItem.GetVariable().GetType().GetNameText());
83 Объявляет — TSharedPtr<FEdGraphSchemaAction> ItemDragAction = MakeShared<FNiagaraParameterAction>(DraggedItem.ScriptVariable, FText::GetEmpty(), Name, ToolTip, 0, FText(), 0/*SectionID*/);
84 Объявляет — TSharedPtr<FNiagaraParameterDragOperation> DragOperation = MakeShared<FNiagaraParameterDragOperation>(ItemDragAction);
85 Вызывает DragOperation->SetupDefaults()
86 Вызывает DragOperation->Construct()
87 Возвращает FReply::Handled().BeginDragDrop(DragOperation.ToSharedRef())
```

<a id="sym-389965"></a>

## FNiagaraScriptToolkitParameterPanelUtilities::CreateDragEventForParameterItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 95 · function

```
FReply FNiagaraScriptToolkitParameterPanelUtilities::CreateDragEventForParameterItem(const FNiagaraParameterPanelItemBase & DraggedItem,const FPointerEvent & MouseEvent,const TArray<FNiagaraGraphParameterReference> & GraphParameterReferencesForItem,const TSharedPtr<TArray<FName>> & ParametersWithNamespaceModifierRenamePending)
```

AST · строки 95–110

```
97 Объявляет — const static FText TooltipFormat = LOCTEXT("Parameters", "Name: {0} \nType: {1}");
100 Объявляет — FNiagaraGraphParameterReferenceCollection ReferenceCollection = FNiagaraGraphParameterReferenceCollection(true);
101 Записывает в ReferenceCollection.ParameterReferences значение GraphParameterReferencesForItem
102 Объявляет — const TArray<FNiagaraGraphParameterReferenceCollection> ReferenceCollectionArray = { ReferenceCollection };
103 Объявляет — const FText Name = FNiagaraParameterUtilities::FormatParameterNameForTextDisplay(DraggedItem.GetVariable().GetName());
104 Объявляет — const FText ToolTip = FText::Format(TooltipFormat, Name, DraggedItem.GetVariable().GetType().GetNameText());
105 Объявляет — TSharedPtr<FEdGraphSchemaAction> ItemDragAction = MakeShared<FNiagaraParameterAction>(DraggedItem.ScriptVariable, FText::GetEmpty(), Name, ToolTip, 0, FText(), 0/*SectionID*/);
106 Объявляет — TSharedPtr<FNiagaraParameterGraphDragOperation> DragOperation = FNiagaraParameterGraphDragOperation::New(ItemDragAction);
107 Вызывает DragOperation->SetAltDrag(MouseEvent.IsAltDown())
108 Вызывает DragOperation->SetCtrlDrag(MouseEvent.IsLeftControlDown() || MouseEvent.IsRightControlDown())
109 Возвращает FReply::Handled().BeginDragDrop(DragOperation.ToSharedRef())
```

<a id="sym-389966"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 116 · function

```
bool FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceAndToolTipForScriptOrSystem(const FNiagaraParameterPanelItem & ItemToModify,const FName NewNamespace,FText & OutCanSetParameterNamespaceToolTip)
```

AST · строки 116–129

```
118 Если (ItemToModify.ScriptVariable->GetIsSubscribedToParameterDefinitions())
120   Записывает в OutCanSetParameterNamespaceToolTip значение LOCTEXT("ParameterPanelViewModel_ChangeParameterNamespace_ParameterDefinitions", "Cannot change Parameter namespace: Parameters linked to Parameter Definitions may only have their namespace changed in the source Parameter Definitions asset.")
121   Возвращает false
123 Иначе
123   Если (ItemToModify.bExternallyReferenced)
125     Записывает в OutCanSetParameterNamespaceToolTip значение LOCTEXT("ParameterPanelViewModel_ChangeParameterNamespace_ExternallyReferenced", "Cannot change Parameter namespace: Parameter is from an externally referenced script and can't be directly edited.")
126     Возвращает false
128 Возвращает true
```

<a id="sym-389967"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 131 · function

```
bool FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem(const TArray<FNiagaraParameterPanelItem> & CachedViewedItems,const FNiagaraParameterPanelItem & ItemToModify,const FName NamespaceModifier,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip)
```

AST · строки 131–162

```
133 Если (FNiagaraParameterUtilities::TestCanSetSpecificNamespaceModifierWithMessage(ItemToModify.GetVariable().GetName(), NamespaceModifier, OutCanSetParameterNamespaceModifierToolTip) == false)
135   Возвращает false
138 Если (bDuplicateParameter == false)
140   Если (ItemToModify.ScriptVariable->GetIsSubscribedToParameterDefinitions())
142     Записывает в OutCanSetParameterNamespaceModifierToolTip значение LOCTEXT("ParameterPanelViewModel_ChangeParameterNamespaceModifier_ParameterDefinitions", "Cannot change Parameter namespace modifier: Parameters from Parameter Definitions may only have their namespace modifier changed in the source Parameter Definitions asset.")
143     Возвращает false
145   Иначе
145     Если (ItemToModify.bExternallyReferenced)
147       Записывает в OutCanSetParameterNamespaceModifierToolTip значение LOCTEXT("CantChangeNamespaceModifierExternallyReferenced", "Parameter is from an externally referenced script and can't be directly edited.")
148       Возвращает false
150     Иначе
150       Если (NamespaceModifier != NAME_None)
152         Объявляет — FName NewName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(ItemToModify.GetVariable().GetName(), NamespaceModifier);
153         Если (CachedViewedItems.ContainsByPredicate([NewName](const FNiagaraParameterPanelItem& CachedViewedItem) {return CachedViewedItem.GetVariable().GetName() == NewName; }))
155           Записывает в OutCanSetParameterNamespaceModifierToolTip значение LOCTEXT("CantChangeNamespaceModifierAlreadyExits", "Can't set this namespace modifier because it would create a parameter that already exists.")
156           Возвращает false
161 Возвращает true
```

<a id="sym-389968"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem::__anon9bb559070102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 153 · function

```
FNiagaraParameterPanelUtilities::GetCanSetParameterNamespaceModifierAndToolTipForScriptOrSystem::__anon9bb559070102(const FNiagaraParameterPanelItem& CachedViewedItem)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [NewName]
153 Возвращает CachedViewedItem.GetVariable().GetName() == NewName
```

<a id="sym-389969"></a>

## FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 164 · function

```
bool FNiagaraParameterPanelUtilities::GetCanSetParameterCustomNamespaceModifierAndToolTipForScriptOrSystem(const FNiagaraParameterPanelItem & ItemToModify,bool bDuplicateParameter,FText & OutCanSetParameterNamespaceModifierToolTip)
```

AST · строки 164–186

```
166 Если (FNiagaraParameterUtilities::TestCanSetCustomNamespaceModifierWithMessage(ItemToModify.GetVariable().GetName(), OutCanSetParameterNamespaceModifierToolTip) == false)
168   Возвращает false
171 Если (bDuplicateParameter == false)
173   Если (ItemToModify.bExternallyReferenced)
175     Записывает в OutCanSetParameterNamespaceModifierToolTip значение LOCTEXT("CantChangeNamespaceModifierExternallyReferenced", "Parameter is from an externally referenced script and can't be directly edited.")
176     Возвращает false
178   Иначе
178     Если (ItemToModify.ScriptVariable->GetIsSubscribedToParameterDefinitions())
180       Записывает в OutCanSetParameterNamespaceModifierToolTip значение LOCTEXT("ParameterPanelViewModel_ChangeParameterCustomNamespace_ParameterDefinitions", "Cannot set Parameter custom namespace: Parameters linked to Parameter Definitions may only have a custom namespace set in the source Parameter Definitions asset.")
181       Возвращает false
185 Возвращает true
```

<a id="sym-389970"></a>

## INiagaraImmutableParameterPanelViewModel::RefreshFull

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 192 · function

```
void INiagaraImmutableParameterPanelViewModel::RefreshFull(bool bDoCategoryExpansion) const
```

Передаёт управление OnRequestRefreshDelegate.ExecuteIfBound с аргументами bDoCategoryExpansion. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает OnRequestRefreshDelegate.ExecuteIfBound(bDoCategoryExpansion)
```

<a id="sym-389971"></a>

## INiagaraImmutableParameterPanelViewModel::RefreshFullNextTick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 197 · function

```
void INiagaraImmutableParameterPanelViewModel::RefreshFullNextTick(bool bDoCategoryExpansion) const
```

Передаёт управление OnRequestRefreshNextTickDelegate.ExecuteIfBound с аргументами bDoCategoryExpansion. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает OnRequestRefreshNextTickDelegate.ExecuteIfBound(bDoCategoryExpansion)
```

<a id="sym-389972"></a>

## INiagaraImmutableParameterPanelViewModel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 202 · function

```
void INiagaraImmutableParameterPanelViewModel::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает Refresh()
```

<a id="sym-389973"></a>

## INiagaraImmutableParameterPanelViewModel::CopyParameterReference

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 207 · function

```
void INiagaraImmutableParameterPanelViewModel::CopyParameterReference(const FNiagaraParameterPanelItemBase & ItemToCopy) const
```

AST · строки 207–210

```
209 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ItemToCopy.GetVariable().GetName().ToString())
```

<a id="sym-389974"></a>

## INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterReferenceAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 212 · function

```
bool INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterReferenceAndToolTip(const FNiagaraParameterPanelItemBase & ItemToCopy,FText & OutCanCopyParameterToolTip) const
```

AST · строки 212–216

```
214 Записывает в OutCanCopyParameterToolTip значение LOCTEXT("CopyReferenceToolTip", "Copy a string reference for this parameter to the clipboard.\nThis reference can be used in expressions and custom HLSL nodes.")
215 Возвращает true
```

<a id="sym-389975"></a>

## INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 218 · function

```
void INiagaraImmutableParameterPanelViewModel::CopyParameterMetaData(const FNiagaraParameterPanelItemBase ItemToCopy) const
```

AST · строки 218–227

```
220 Объявляет — const TArray<UNiagaraScriptVariable*> ScriptVariables = GetEditableScriptVariablesWithName(ItemToCopy.GetVariable().GetName());
221 Если (ScriptVariables.Num() > 0 && ScriptVariables[0] != nullptr)
223   Объявляет — UNiagaraClipboardContent* ClipboardContent = UNiagaraClipboardContent::Create();
224   Вызывает ClipboardContent->ScriptVariables.Add({*ScriptVariables[0]})
225   Вызывает FNiagaraEditorModule::Get().GetClipboard().SetClipboardContent(ClipboardContent)
```

<a id="sym-389976"></a>

## INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterMetaDataAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 229 · function

```
bool INiagaraImmutableParameterPanelViewModel::GetCanCopyParameterMetaDataAndToolTip(const FNiagaraParameterPanelItemBase & ItemToCopy,FText & OutCanCopyToolTip) const
```

AST · строки 229–236

```
231 Если (GetEditableScriptVariablesWithName(ItemToCopy.GetVariable().GetName()).Num() > 0)
233   Возвращает true
235 Возвращает false
```

<a id="sym-389977"></a>

## INiagaraParameterPanelViewModel::INiagaraParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 243 · function

```
INiagaraParameterPanelViewModel::INiagaraParameterPanelViewModel()
```

Выполняет присваивание ActiveSectionIndex из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в ActiveSectionIndex значение -1
```

<a id="sym-389978"></a>

## INiagaraParameterPanelViewModel::~INiagaraParameterPanelViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 248 · function

```
INiagaraParameterPanelViewModel::~INiagaraParameterPanelViewModel()
```

AST · строки 248–257

```
251 Цикл — for (auto It = TransientParameterToScriptVarMap.CreateIterator(); It; ++It)
253   Объявляет — UNiagaraScriptVariable* ScriptVar = It.Value();
254   Вызывает ScriptVar->RemoveFromRoot()
255   Записывает в ScriptVar значение nullptr
```

<a id="sym-389979"></a>

## INiagaraParameterPanelViewModel::RefreshFull

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 259 · function

```
void INiagaraParameterPanelViewModel::RefreshFull(bool bDoCategoryExpansion) const
```

AST · строки 259–268

```
261 Вызывает INiagaraImmutableParameterPanelViewModel::RefreshFull(bDoCategoryExpansion)
263 Объявляет — TSharedPtr<INiagaraParameterPanelViewModel> MainVM = MainParameterPanelViewModel.Pin();
264 Если (MainVM.IsValid())
266   Вызывает MainVM->RefreshFull(bDoCategoryExpansion)
```

<a id="sym-389980"></a>

## INiagaraParameterPanelViewModel::CanAddType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 270 · function

```
bool INiagaraParameterPanelViewModel::CanAddType(const FNiagaraTypeDefinition & InType,TOptional<FNiagaraParameterPanelCategory> Category)
```

AST · строки 270–277

```
272 Возвращает !( InType == FNiagaraTypeDefinition::GetParameterMapDef() || InType == FNiagaraTypeDefinition::GetGenericNumericDef() || InType.IsInternalType() )
```

<a id="sym-389981"></a>

## INiagaraParameterPanelViewModel::GetCanDeleteParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 279 · function

```
bool INiagaraParameterPanelViewModel::GetCanDeleteParameterAndToolTip(const FNiagaraParameterPanelItem & ItemToDelete,FText & OutCanDeleteParameterToolTip) const
```

AST · строки 279–289

```
281 Если (ItemToDelete.bExternallyReferenced)
284   Записывает в OutCanDeleteParameterToolTip значение LOCTEXT("CantDeleteSelected_External", "This parameter is referenced in an external script and cannot be deleted.")
285   Возвращает false
287 Записывает в OutCanDeleteParameterToolTip значение LOCTEXT("DeleteSelected", "Delete the selected parameter.")
288 Возвращает true
```

<a id="sym-389982"></a>

## INiagaraParameterPanelViewModel::PasteParameterMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 291 · function

```
void INiagaraParameterPanelViewModel::PasteParameterMetaData(const TArray<FNiagaraParameterPanelItem> SelectedItems)
```

AST · строки 291–316

```
293 Объявляет — const UNiagaraClipboardContent* ClipboardContent = FNiagaraEditorModule::Get().GetClipboard().GetClipboardContent();
294 Если (ClipboardContent == nullptr || ClipboardContent->ScriptVariables.Num() != 1 )
296   Завершает вызов без значения
299 Объявляет — TArray<UNiagaraScriptVariable*> TargetScriptVariables;
300 Перебор — for (const FNiagaraParameterPanelItem& Item : SelectedItems)
303   Вызывает TargetScriptVariables.Append(GetEditableScriptVariablesWithName(Item.GetVariable().GetName()))
306 Если (TargetScriptVariables.Num() > 0)
308   Объявляет — FScopedTransaction PasteMetadataTransaction(LOCTEXT("PasteMetadataTransaction", "Paste parameter metadata"));
309   Перебор — for (UNiagaraScriptVariable* TargetScriptVariable : TargetScriptVariables)
311     Вызывает TargetScriptVariable->Modify()
312     Вызывает TargetScriptVariable->Metadata.CopyUserEditableMetaData(ClipboardContent->ScriptVariables[0].ScriptVariable->Metadata)
313     Вызывает TargetScriptVariable->PostEditChange()
```

<a id="sym-389983"></a>

## INiagaraParameterPanelViewModel::GetCanPasteParameterMetaDataAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 318 · function

```
bool INiagaraParameterPanelViewModel::GetCanPasteParameterMetaDataAndToolTip(FText & OutCanPasteToolTip)
```

AST · строки 318–328

```
320 Объявляет — const UNiagaraClipboardContent* ClipboardContent = FNiagaraEditorModule::Get().GetClipboard().GetClipboardContent();
321 Если (ClipboardContent == nullptr || ClipboardContent->ScriptVariables.Num() != 1)
323   Записывает в OutCanPasteToolTip значение LOCTEXT("CantPasteMetaDataToolTip_Invalid", "Cannot Paste: There is not any parameter metadata to paste in the clipboard.")
324   Возвращает false
326 Записывает в OutCanPasteToolTip значение LOCTEXT("PasteMetaDataToolTip", "Paste the parameter metadata from the system clipboard to the selected parameters.")
327 Возвращает true
```

<a id="sym-389984"></a>

## INiagaraParameterPanelViewModel::DuplicateParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 330 · function

```
void INiagaraParameterPanelViewModel::DuplicateParameters(const TArray<FNiagaraParameterPanelItem> ItemsToDuplicate)
```

AST · строки 330–355

```
332 Объявляет — bool bAnyChange = false;
333 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateParameter(s)Transaction", "Duplicate parameter(s)"));
335 Перебор — for(const FNiagaraParameterPanelItem& ItemToDuplicate : ItemsToDuplicate)
337   Объявляет — TSet<FName> ParameterNames;
338   Перебор — for (const FNiagaraParameterPanelItem& CachedViewedItem : CachedViewedItems)
340     Вызывает ParameterNames.Add(CachedViewedItem.GetVariable().GetName())
343   Объявляет — const FName NewUniqueName = FNiagaraUtilities::GetUniqueName(ItemToDuplicate.GetVariable().GetName(), ParameterNames);
344   Объявляет — const bool bRequestRename = true;
345   Объявляет — const bool bMakeUniqueName = true;
346   Вызывает AddParameter(FNiagaraVariable(ItemToDuplicate.GetVariable().GetType(), NewUniqueName), FNiagaraParameterPanelCategory(ItemToDuplicate.NamespaceMetaData), bRequestRename, bMakeUniqueName)
347   Записывает в bAnyChange значение true
350 Если (!bAnyChange)
352   Вызывает Transaction.Cancel()
```

<a id="sym-389985"></a>

## INiagaraParameterPanelViewModel::GetCanDebugParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 357 · function

```
bool INiagaraParameterPanelViewModel::GetCanDebugParameters(const TArray<FNiagaraParameterPanelItem> & ItemsToDebug) const
```

AST · строки 357–371

```
359 Перебор — for (const FNiagaraParameterPanelItem& ItemToDebug : ItemsToDebug)
361   Объявляет — const FNiagaraVariableBase& Var = ItemToDebug.GetVariable();
362   Если (Var.IsInNameSpace(FNiagaraConstants::UserNamespaceString) || Var.IsInNameSpace(FNiagaraConstants::SystemNamespaceString) || Var.IsInNameSpace(FNiagaraConstants::EmitterNamespaceString) || Var.IsInNameSpace(FNiagaraConstants::ParticleAttributeNamespaceString))
367     Возвращает true
370 Возвращает false
```

<a id="sym-389986"></a>

## INiagaraParameterPanelViewModel::GetCanDuplicateParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 373 · function

```
bool INiagaraParameterPanelViewModel::GetCanDuplicateParameterAndToolTip(const TArray<FNiagaraParameterPanelItem> & ItemsToDuplicate,FText & OutCanDuplicateParameterToolTip) const
```

AST · строки 373–386

```
375 Перебор — for(const FNiagaraParameterPanelItem& ItemToDuplicate : ItemsToDuplicate)
377   Если (ItemToDuplicate.NamespaceMetaData.Options.Contains(ENiagaraNamespaceMetadataOptions::PreventEditingName))
379     Записывает в OutCanDuplicateParameterToolTip значение LOCTEXT("ParameterPanelViewModel_DuplicateParameter_PreventEditingName", "A parameter can not be duplicated because it does not support editing its name.")
380     Возвращает false
384 Записывает в OutCanDuplicateParameterToolTip значение LOCTEXT("ParameterPanellViewModel_DuplicateParameter", "Create new parameters with the same types as the selected parameters.")
385 Возвращает true
```

<a id="sym-389987"></a>

## INiagaraParameterPanelViewModel::GetCanRenameParameterAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 388 · function

```
bool INiagaraParameterPanelViewModel::GetCanRenameParameterAndToolTip(const FNiagaraParameterPanelItem & ItemToRename,const FText & NewVariableNameText,bool bCheckEmptyNameText,FText & OutCanRenameParameterToolTip) const
```

AST · строки 388–429

```
390 Если (ItemToRename.ScriptVariable->GetIsSubscribedToParameterDefinitions())
392   Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_ParameterDefinition", "Cannot rename Parameter: Parameters linked to Parameter Definitions may only be renamed in the source Parameter Definitions asset.")
393   Возвращает false
395 Иначе
395   Если (ItemToRename.bExternallyReferenced)
397     Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_ExternallyReferenced", "Cannot rename Parameter: Parameter is from an externally referenced script and can't be directly edited.")
398     Возвращает false
400   Иначе
400     Если (ItemToRename.NamespaceMetaData.Options.Contains(ENiagaraNamespaceMetadataOptions::PreventEditingName))
402       Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_NamespaceMetaData", "Cannot rename Parameter: The namespace of this Parameter does not allow renaming.")
403       Возвращает false
406 Объявляет — const FString NewVariableNameString = NewVariableNameText.ToString();
407 Если (ItemToRename.GetVariable().GetName().ToString() != NewVariableNameString)
409   Если (CachedViewedItems.ContainsByPredicate([NewVariableNameString](const FNiagaraParameterPanelItem& Item) {return Item.GetVariable().GetName().ToString() == NewVariableNameString; }))
411     Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_NameAlias", "Cannot Rename Parameter: A Parameter with this name already exists.")
412     Возвращает false
416 Если (bCheckEmptyNameText && NewVariableNameText.IsEmptyOrWhitespace())
419   Объявляет — const FNiagaraParameterHandle NewVariableNameHandle = FNiagaraParameterHandle(FName(*NewVariableNameString));
420   Если (NewVariableNameHandle.GetName().IsNone())
422     Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_NameNone", "Parameter must have a name.")
423     Возвращает false
427 Записывает в OutCanRenameParameterToolTip значение LOCTEXT("ParameterPanelViewModel_RenameParameter_CreatedInSystem", "Rename this Parameter and all usages in the System and Emitters.")
428 Возвращает true
```

<a id="sym-389988"></a>

## INiagaraParameterPanelViewModel::GetCanRenameParameterAndToolTip::__anon9bb559070202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 409 · function

```
INiagaraParameterPanelViewModel::GetCanRenameParameterAndToolTip::__anon9bb559070202(const FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 409–409

```
409 Захват лямбды — [NewVariableNameString]
409 Возвращает Item.GetVariable().GetName().ToString() == NewVariableNameString
```

<a id="sym-389989"></a>

## INiagaraParameterPanelViewModel::GetCanSubscribeParameterToLibraryAndToolTip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 431 · function

```
bool INiagaraParameterPanelViewModel::GetCanSubscribeParameterToLibraryAndToolTip(const FNiagaraParameterPanelItem & ItemToModify,const bool bSubscribing,FText & OutCanSubscribeParameterToolTip) const
```

AST · строки 431–469

```
433 Если (ItemToModify.bExternallyReferenced)
435   Записывает в OutCanSubscribeParameterToolTip значение LOCTEXT("ParameterPanelViewModel_CannotSubscribeParameterToDefinition_ExternallyReferenced", "Cannot subscribe Parameter to Parameter Definitions: Parameter is from and externally referenced script and cannot be directly edited.")
436   Возвращает false
438 Иначе
438   Если (ItemToModify.DefinitionMatchState == EParameterDefinitionMatchState::NoMatchingDefinitions)
440     Записывает в OutCanSubscribeParameterToolTip значение LOCTEXT("ParameterPanelViewModel_CannotSubscribeParameterToDefinition_NotNameAliased", "Cannot subscribe Parameter to Parameter Definitions: Parameter name does not match any names in available Parameter Definitions.")
441     Возвращает false
443   Иначе
443     Если (ItemToModify.DefinitionMatchState == EParameterDefinitionMatchState::MatchingDefinitionNameButNotType)
445       Записывает в OutCanSubscribeParameterToolTip значение LOCTEXT("ParameterPanelViewModel_CannotSubscribeParameterToDefinition_TypeMismatch", "Cannot subscribe Parameter to Parameter Definitions: Parameter name matches Parameter Definition, but Parameter type does not match Parameter Definition.")
446       Возвращает false
448     Иначе
448       Если (ItemToModify.DefinitionMatchState == EParameterDefinitionMatchState::MatchingMoreThanOneDefinition)
450         Записывает в OutCanSubscribeParameterToolTip значение LOCTEXT("ParameterPanelViewModel_CannotSubscribeParameterToDefinition_MultipleDefinitions", "Cannot subscribe Parameter to Parameter Definitions: More than one Parameter Definition is specifying a Parameter with this name and type.")
451         Возвращает false
453       Иначе
453         Если (ItemToModify.DefinitionMatchState == EParameterDefinitionMatchState::MatchingOneDefinition)
455           Если (bSubscribing)
457             Записывает в OutCanSubscribeParameterToolTip значение LOCTEXT("ParameterPanelViewModel_SubscribeParameterToDefinition", "Set this Parameter to automatically update its default value and metadata from a Parameter Definition.")
458             Возвращает true
460           Иначе
462             Записывает в OutCanSubscribeParameterToolTip значение LOCTEXT("ParameterPanelViewModel_UnsubscribeParameterFromDefinition", "Unsubscribe this Parameter from the a Parameter Definition and do not synchronize the default value and metadata.")
463             Возвращает true
467 Вызывает ensureMsgf(false, TEXT("Tried to get whether a parameter could be linked to a definition but the parameter name match state was not known!"))
468 Возвращает false
```

<a id="sym-389990"></a>

## INiagaraParameterPanelViewModel::SetParameterNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 471 · function

```
void INiagaraParameterPanelViewModel::SetParameterNamespace(const FNiagaraParameterPanelItem ItemToModify,FNiagaraNamespaceMetadata NewNamespaceMetaData,bool bDuplicateParameter)
```

AST · строки 471–504

```
473 Объявляет — FName NewName = FNiagaraParameterUtilities::ChangeNamespace(ItemToModify.GetVariable().GetName(), NewNamespaceMetaData);
474 Если (NewName != NAME_None)
476   Объявляет — bool bParameterExists = CachedViewedItems.ContainsByPredicate([NewName](const FNiagaraParameterPanelItem& CachedViewedItem) {return CachedViewedItem.GetVariable().GetName() == NewName; });
477   Если (bDuplicateParameter)
479     Объявляет — FName NewUniqueName;
480     Если (bParameterExists)
482       Объявляет — TSet<FName> ParameterNames;
483       Перебор — for (const FNiagaraParameterPanelItem& CachedViewedItem : CachedViewedItems)
485         Вызывает ParameterNames.Add(CachedViewedItem.GetVariable().GetName())
487       Записывает в NewUniqueName значение FNiagaraUtilities::GetUniqueName(NewName, ParameterNames)
489     Иначе
491       Записывает в NewUniqueName значение NewName
493     Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateParameterToNewNamespaceTransaction", "Duplicate parameter to new namespace"));
494     Объявляет — const bool bRequestRename = false;
495     Объявляет — const bool bMakeUniqueName = true;
496     Вызывает AddParameter(FNiagaraVariable(ItemToModify.GetVariable().GetType(), NewUniqueName), FNiagaraParameterPanelCategory(NewNamespaceMetaData), bRequestRename, bMakeUniqueName)
498   Иначе
498     Если (bParameterExists == false)
500       Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeNamespaceTransaction", "Change namespace"));
501       Вызывает RenameParameter(ItemToModify, NewName)
```

<a id="sym-389991"></a>

## INiagaraParameterPanelViewModel::SetParameterNamespace::__anon9bb559070302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 476 · function

```
INiagaraParameterPanelViewModel::SetParameterNamespace::__anon9bb559070302(const FNiagaraParameterPanelItem& CachedViewedItem)
```

Лямбда AST · строки 476–476

```
476 Захват лямбды — [NewName]
476 Возвращает CachedViewedItem.GetVariable().GetName() == NewName
```

<a id="sym-389992"></a>

## INiagaraParameterPanelViewModel::SetParameterNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 506 · function

```
void INiagaraParameterPanelViewModel::SetParameterNamespaceModifier(const FNiagaraParameterPanelItem ItemToModify,const FName NewNamespaceModifier,bool bDuplicateParameter)
```

AST · строки 506–540

```
508 Объявляет — FName NewName = FNiagaraParameterUtilities::SetSpecificNamespaceModifier(ItemToModify.GetVariable().GetName(), NewNamespaceModifier);
509 Если (NewName != NAME_None)
511   Объявляет — TSet<FName> ParameterNames;
512   Перебор — for (const FNiagaraParameterPanelItem& CachedViewedItem : CachedViewedItems)
514     Вызывает ParameterNames.Add(CachedViewedItem.GetVariable().GetName())
517   Объявляет — bool bParameterExists = ParameterNames.Contains(NewName);
518   Если (bDuplicateParameter)
520     Объявляет — FName NewUniqueName;
521     Если (bParameterExists)
523       Записывает в NewUniqueName значение FNiagaraUtilities::GetUniqueName(NewName, ParameterNames)
525     Иначе
527       Записывает в NewUniqueName значение NewName
529     Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateParameterToWithCustomNamespaceModifierTransaction", "Duplicate parameter with custom namespace modifier"));
530     Объявляет — const bool bRequestRename = false;
531     Объявляет — const bool bMakeUniqueName = true;
532     Вызывает AddParameter(FNiagaraVariable(ItemToModify.GetVariable().GetType(), NewUniqueName), FNiagaraParameterPanelCategory(ItemToModify.NamespaceMetaData), bRequestRename, bMakeUniqueName)
534   Иначе
534     Если (bParameterExists == false)
536       Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCustomNamespaceModifierTransaction", "Set custom namespace modifier"));
537       Вызывает RenameParameter(ItemToModify, NewName)
```

<a id="sym-389993"></a>

## INiagaraParameterPanelViewModel::ChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 542 · function

```
void INiagaraParameterPanelViewModel::ChangeParameterType(const TArray<FNiagaraParameterPanelItem> ItemsToModify,const FNiagaraTypeDefinition NewType)
```

AST · строки 542–545

```
544 Вызывает ensureMsgf(false, TEXT("type change not supported for this view"))
```

<a id="sym-389994"></a>

## INiagaraParameterPanelViewModel::GetCanChangeParameterType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 547 · function

```
bool INiagaraParameterPanelViewModel::GetCanChangeParameterType(const TArray<FNiagaraParameterPanelItem> & ItemsToChange,FText & OutTooltip) const
```

AST · строки 547–584

```
549 Перебор — for (const FNiagaraParameterPanelItem& ItemToChange : ItemsToChange)
551   Если (ItemToChange.bExternallyReferenced)
553     Записывает в OutTooltip значение LOCTEXT("CantChangeSelectedType_External", "A parameter is referenced in an external script and its type cannot be changed.")
554     Возвращает false
557   Перебор — for(const UNiagaraGraph* Graph : GetEditableGraphsConst())
559     Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(ItemToChange.GetVariable()))
561       Если (ScriptVariable->GetIsStaticSwitch())
563         Записывает в OutTooltip значение LOCTEXT("CantChangeSelectedType_StaticSwitch", "A parameter is a static switch parameter and its type cannot be changed here.")
564         Возвращает false
567       Если (ItemToChange.GetVariable().GetType().IsStatic())
569         Записывает в OutTooltip значение LOCTEXT("CantChangeSelectedType_StaticParameter", "A parameter is static and its type cannot be changed.")
570         Возвращает false
573       Если (ScriptVariable->GetIsSubscribedToParameterDefinitions())
575         Записывает в OutTooltip значение LOCTEXT("CantChangeSelectedType_SubscribedParameter", "A parameter is subscribed to a parameter definition. The parameter can only be changed in the parameter definition asset.")
576         Возвращает false
582 Записывает в OutTooltip значение LOCTEXT("CanChangeSelectedType", "Change the type of selected parameters.\nPin connections will get fixed up as much as possible while leaving orphaned pins for connections that can't be maintained.")
583 Возвращает true
```

<a id="sym-389995"></a>

## INiagaraParameterPanelViewModel::GetChangeTypeSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 586 · function

```
void INiagaraParameterPanelViewModel::GetChangeTypeSubMenu(FMenuBuilder & MenuBuilder,TArray<FNiagaraParameterPanelItem> Items)
```

AST · строки 586–613

```
588 Объявляет — TArray<FNiagaraTypeDefinition> FilteredTypes;
589 Объявляет — TArray<FNiagaraTypeDefinition> AllowedTypes;
590 Вызывает FNiagaraEditorUtilities::GetAllowedParameterTypes(AllowedTypes)
591 Перебор — for (const FNiagaraTypeDefinition& RegisteredType : AllowedTypes)
594   Если (RegisteredType.IsDataInterface() || RegisteredType.IsEnum() || RegisteredType.IsUObject() || FNiagaraTypeRegistry::GetRegisteredPayloadTypes().Contains(RegisteredType) || RegisteredType.IsInternalType())
596     Переходит к следующей итерации — continue;
598   Вызывает FilteredTypes.Add(RegisteredType)
600 Вызывает FilteredTypes.Sort([](const FNiagaraTypeDefinition& Lhs, const FNiagaraTypeDefinition& Rhs) { return Lhs.GetNameText().CompareTo(Rhs.GetNameText()) < 0; })
605 Перебор — for (const FNiagaraTypeDefinition& Type : FilteredTypes)
607   Вызывает MenuBuilder.AddMenuEntry( Type.GetNameText(), LOCTEXT("ChangeTypeActionTooltip", "Change the type of this variable. Replaced all pins in the graph and metadata with the selected type."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::ChangeParameterType, Items, Type)))
```

<a id="sym-389996"></a>

## INiagaraParameterPanelViewModel::GetChangeTypeSubMenu::__anon9bb559070402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 601 · function

```
INiagaraParameterPanelViewModel::GetChangeTypeSubMenu::__anon9bb559070402(const FNiagaraTypeDefinition& Lhs, const FNiagaraTypeDefinition& Rhs)
```

Лямбда AST · строки 601–603

```
600 Захват лямбды — []
602 Возвращает Lhs.GetNameText().CompareTo(Rhs.GetNameText()) < 0
```

<a id="sym-389997"></a>

## INiagaraParameterPanelViewModel::SetParameterCustomNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 615 · function

```
void INiagaraParameterPanelViewModel::SetParameterCustomNamespaceModifier(const FNiagaraParameterPanelItem ItemToModify,bool bDuplicateParameter)
```

AST · строки 615–660

```
617 Если (bDuplicateParameter == false && ItemToModify.bExternallyReferenced)
619   Завершает вызов без значения
621 Объявляет — TSet<FName> ParameterNames;
622 Перебор — for (const FNiagaraParameterPanelItem& CachedViewedItem : CachedViewedItems)
624   Вызывает ParameterNames.Add(CachedViewedItem.GetVariable().GetName())
626 Объявляет — FName NewName = FNiagaraParameterUtilities::SetCustomNamespaceModifier(ItemToModify.GetVariable().GetName(), ParameterNames);
628 Если (NewName == NAME_None)
630   Завершает вызов без значения
633 Если (bDuplicateParameter)
635   Объявляет — bool bParameterExists = ParameterNames.Contains(NewName);
636   Объявляет — FName NewUniqueName;
637   Если (bParameterExists)
639     Записывает в NewUniqueName значение FNiagaraUtilities::GetUniqueName(NewName, ParameterNames)
641   Иначе
643     Записывает в NewUniqueName значение NewName
645   Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateParameterToWithCustomNamespaceModifierTransaction", "Duplicate parameter with custom namespace modifier"));
646   Объявляет — const bool bRequestRename = false;
647   Объявляет — const bool bMakeUniqueName = true;
648   Вызывает AddParameter(FNiagaraVariable(ItemToModify.GetVariable().GetType(), NewUniqueName), FNiagaraParameterPanelCategory(ItemToModify.NamespaceMetaData), bRequestRename, bMakeUniqueName)
649   Вызывает OnNotifyParameterPendingNamespaceModifierRenameDelegate.ExecuteIfBound(NewUniqueName)
651 Иначе
653   Если (ItemToModify.GetVariable().GetName() != NewName)
655     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCustomNamespaceModifierTransaction", "Set custom namespace modifier"));
656     Вызывает RenameParameter(ItemToModify, NewName)
658   Вызывает OnNotifyParameterPendingNamespaceModifierRenameDelegate.ExecuteIfBound(NewName)
```

<a id="sym-389998"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 663 · function

```
void INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu(FMenuBuilder & MenuBuilder,bool bDuplicateParameter,FNiagaraParameterPanelItem Item)
```

AST · строки 663–697

```
665 Объявляет — TArray<FNiagaraParameterUtilities::FChangeNamespaceMenuData> MenuData;
666 Вызывает FNiagaraParameterUtilities::GetChangeNamespaceMenuData(Item.GetVariable().GetName(), GetParameterContext(), MenuData)
668 Объявляет — FText CanChangeToolTip;
669 Объявляет — bool bCanChange = true;
670 Если (bDuplicateParameter == false)
672   Записывает в bCanChange значение GetCanSetParameterNamespaceAndToolTip(Item, FName(), CanChangeToolTip)
675 Перебор — for (const FNiagaraParameterUtilities::FChangeNamespaceMenuData& MenuDataItem : MenuData)
677   Объявляет — bool bCanChangeThisNamespace = bCanChange && MenuDataItem.bCanChange;
678   Объявляет — FText CanChangeThisNamespaceToolTip = bCanChange ? MenuDataItem.CanChangeToolTip : CanChangeToolTip;
679   Если (bCanChangeThisNamespace && bDuplicateParameter == false)
682     Объявляет — FName NewName = FNiagaraParameterUtilities::ChangeNamespace(Item.GetVariable().GetName(), MenuDataItem.Metadata);
683     Если (CachedViewedItems.ContainsByPredicate([NewName](const FNiagaraParameterPanelItem& Item) {return Item.GetVariable().GetName() == NewName; }))
685       Записывает в bCanChangeThisNamespace значение false
686       Записывает в CanChangeThisNamespaceToolTip значение LOCTEXT("CantMoveAlreadyExits", "Can not move to this namespace because a parameter with this name already exists.")
690   Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateSP(this, &INiagaraParameterPanelViewModel::SetParameterNamespace, Item, MenuDataItem.Metadata, bDuplicateParameter), FCanExecuteAction::CreateLambda([bCanChangeThisNamespace]() { return bCanChangeThisNamespace; }));
694   Объявляет — TSharedRef<SWidget> MenuItemWidget = FNiagaraParameterUtilities::CreateNamespaceMenuItemWidget(MenuDataItem.NamespaceParameterName, CanChangeThisNamespaceToolTip);
695   Вызывает MenuBuilder.AddMenuEntry(Action, MenuItemWidget, NAME_None, CanChangeThisNamespaceToolTip)
```

<a id="sym-389999"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu::__anon9bb559070502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 683 · function

```
INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu::__anon9bb559070502(const FNiagaraParameterPanelItem& Item)
```

Лямбда AST · строки 683–683

```
683 Захват лямбды — [NewName]
683 Возвращает Item.GetVariable().GetName() == NewName
```

<a id="sym-390000"></a>

## INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu::__anon9bb559070602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/ViewModels/NiagaraParameterPanelViewModel.cpp, строка 692 · function

```
INiagaraParameterPanelViewModel::GetChangeNamespaceSubMenu::__anon9bb559070602()
```

Лямбда AST · строки 692–692

```
692 Захват лямбды — [bCanChangeThisNamespace]
692 Возвращает bCanChangeThisNamespace
```

