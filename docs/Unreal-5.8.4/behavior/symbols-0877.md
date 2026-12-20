# Записи 876001–877000

[По модулям](README.md) · [Предыдущий том](symbols-0876.md) · [Следующий том](symbols-0878.md)

<a id="sym-876001"></a>

## UDMMaterialValueTexture::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 168 · function

```
void UDMMaterialValueTexture::ApplyDefaultValue()
```

Передаёт управление SetValue с аргументами DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает SetValue(DefaultValue)
```

<a id="sym-876002"></a>

## UDMMaterialValueTexture::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 173 · function

```
void UDMMaterialValueTexture::ResetDefaultValue()
```

AST · строки 173–181

```
175 Записывает в DefaultValue значение nullptr
177 Если (GetDefaultRGBTexture.IsBound())
179   Записывает в DefaultValue значение GetDefaultRGBTexture.Execute()
```

<a id="sym-876003"></a>

## UDMMaterialValueTexture::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 183 · function

```
UDMMaterialValueDynamic * UDMMaterialValueTexture::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 183–189

```
185 Объявляет — UDMMaterialValueTextureDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueTextureDynamic>(InMaterialModelDynamic, this);
186 Вызывает ValueDynamic->SetValue(Value)
188 Возвращает ValueDynamic
```

<a id="sym-876004"></a>

## UDMMaterialValueTexture::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 191 · function

```
FString UDMMaterialValueTexture::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает TEXT("Texture")
```

<a id="sym-876005"></a>

## UDMMaterialValueTexture::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 196 · function

```
FText UDMMaterialValueTexture::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Texture", "Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает LOCTEXT("Texture", "Texture")
```

<a id="sym-876006"></a>

## UDMMaterialValueTexture::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 201 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueTexture::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876007"></a>

## UDMMaterialValueTexture::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 206 · function

```
bool UDMMaterialValueTexture::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 206–217

```
208 Объявляет — UTexture* ValueJson;
210 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
212   Вызывает SetValue(ValueJson)
213   Возвращает true
216 Возвращает false
```

<a id="sym-876008"></a>

## UDMMaterialValueTexture::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 219 · function

```
void UDMMaterialValueTexture::SetDefaultValue(UTexture * InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-876009"></a>

## UDMMaterialValueTexture::HasAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 224 · function

```
bool UDMMaterialValueTexture::HasAlpha() const
```

Возвращает результат UE::DynamicMaterial::Private::HasAlpha с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает UE::DynamicMaterial::Private::HasAlpha(Value)
```

<a id="sym-876010"></a>

## UDMMaterialValueTexture::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 230 · function

```
void UDMMaterialValueTexture::SetValue(UTexture * InValue)
```

AST · строки 230–245

```
232 Если (!IsComponentValid())
234   Завершает вызов без значения
237 Если (Value == InValue)
239   Завершает вызов без значения
242 Записывает в Value значение InValue
244 Вызывает OnValueChanged(EDMUpdateType::Value | EDMUpdateType::AllowParentUpdate)
```

<a id="sym-876011"></a>

## UDMMaterialValueTexture::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValues/DMMaterialValueTexture.cpp, строка 247 · function

```
void UDMMaterialValueTexture::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 247–257

```
249 Если (!IsComponentValid())
251   Завершает вызов без значения
254 Вызывает check(InMID)
256 Вызывает InMID->SetTextureParameterValue(GetMaterialParameterName(), Value)
```

<a id="sym-876012"></a>

## UDMMaterialValueBoolDynamic::UDMMaterialValueBoolDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 11 · function

```
UDMMaterialValueBoolDynamic::UDMMaterialValueBoolDynamic()
```

AST · строки 11–15

```
12 Инициализирует — : UDMMaterialValueDynamic() , Value(false)
14 Пустое тело функции.
```

<a id="sym-876013"></a>

## UDMMaterialValueBoolDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 18 · function

```
bool UDMMaterialValueBoolDynamic::IsDefaultValue() const
```

AST · строки 18–21

```
20 Возвращает Value == GetDefaultValue()
```

<a id="sym-876014"></a>

## UDMMaterialValueBoolDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 23 · function

```
bool UDMMaterialValueBoolDynamic::GetDefaultValue() const
```

AST · строки 23–31

```
25 Если (UDMMaterialValueBool* ParentValue = Cast<UDMMaterialValueBool>(GetParentValue()))
27   Возвращает ParentValue->GetValue()
30 Возвращает GetDefault<UDMMaterialValueBool>()->GetDefaultValue()
```

<a id="sym-876015"></a>

## UDMMaterialValueBoolDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 33 · function

```
void UDMMaterialValueBoolDynamic::ApplyDefaultValue()
```

AST · строки 33–36

```
35 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876016"></a>

## UDMMaterialValueBoolDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 38 · function

```
void UDMMaterialValueBoolDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 38–44

```
40 Если (UDMMaterialValueBool* DestinationValueBool = Cast<UDMMaterialValueBool>(InDestinationComponent))
42   Вызывает DestinationValueBool->SetValue(GetValue())
```

<a id="sym-876017"></a>

## UDMMaterialValueBoolDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 46 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueBoolDynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876018"></a>

## UDMMaterialValueBoolDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 51 · function

```
bool UDMMaterialValueBoolDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 51–62

```
53 Объявляет — bool ValueJson;
55 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
57   Вызывает SetValue(ValueJson)
58   Возвращает true
61 Возвращает false
```

<a id="sym-876019"></a>

## UDMMaterialValueBoolDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 65 · function

```
void UDMMaterialValueBoolDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 65–69

```
67 Объявляет — UDMMaterialValueBoolDynamic* OtherValue = CastChecked<UDMMaterialValueBoolDynamic>(InOther);
68 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876020"></a>

## UDMMaterialValueBoolDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 71 · function

```
void UDMMaterialValueBoolDynamic::SetValue(bool InValue)
```

AST · строки 71–86

```
73 Если (Value == InValue)
75   Завершает вызов без значения
78 Если (!IsComponentValid())
80   Завершает вызов без значения
83 Записывает в Value значение InValue
85 Вызывает OnValueChanged()
```

<a id="sym-876021"></a>

## UDMMaterialValueBoolDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.cpp, строка 88 · function

```
void UDMMaterialValueBoolDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 88–107

```
90 Если (!IsComponentValid())
92   Завершает вызов без значения
95 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
97 Если (!ParentValue)
99   Завершает вызов без значения
102 Вызывает check(InMID)
106 Вызывает checkNoEntry()
```

<a id="sym-876022"></a>

## UDMMaterialValueColorAtlasDynamic::UDMMaterialValueColorAtlasDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 11 · function

```
UDMMaterialValueColorAtlasDynamic::UDMMaterialValueColorAtlasDynamic()
```

AST · строки 11–15

```
12 Инициализирует — : UDMMaterialValueDynamic() , Value(0.f)
14 Пустое тело функции.
```

<a id="sym-876023"></a>

## UDMMaterialValueColorAtlasDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 18 · function

```
bool UDMMaterialValueColorAtlasDynamic::IsDefaultValue() const
```

AST · строки 18–21

```
20 Возвращает Value == GetDefaultValue()
```

<a id="sym-876024"></a>

## UDMMaterialValueColorAtlasDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 23 · function

```
float UDMMaterialValueColorAtlasDynamic::GetDefaultValue() const
```

AST · строки 23–31

```
25 Если (UDMMaterialValueColorAtlas* ParentValue = Cast<UDMMaterialValueColorAtlas>(GetParentValue()))
27   Возвращает ParentValue->GetValue()
30 Возвращает GetDefault<UDMMaterialValueColorAtlas>()->GetDefaultValue()
```

<a id="sym-876025"></a>

## UDMMaterialValueColorAtlasDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 33 · function

```
void UDMMaterialValueColorAtlasDynamic::ApplyDefaultValue()
```

AST · строки 33–36

```
35 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876026"></a>

## UDMMaterialValueColorAtlasDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 38 · function

```
void UDMMaterialValueColorAtlasDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 38–44

```
40 Если (UDMMaterialValueColorAtlas* DestinationValueColorAtlas = Cast<UDMMaterialValueColorAtlas>(InDestinationComponent))
42   Вызывает DestinationValueColorAtlas->SetValue(GetValue())
```

<a id="sym-876027"></a>

## UDMMaterialValueColorAtlasDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 46 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueColorAtlasDynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876028"></a>

## UDMMaterialValueColorAtlasDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 51 · function

```
bool UDMMaterialValueColorAtlasDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 51–62

```
53 Объявляет — float ValueJson;
55 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
57   Вызывает SetValue(ValueJson)
58   Возвращает true
61 Возвращает false
```

<a id="sym-876029"></a>

## UDMMaterialValueColorAtlasDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 65 · function

```
void UDMMaterialValueColorAtlasDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 65–69

```
67 Объявляет — UDMMaterialValueColorAtlasDynamic* OtherValue = CastChecked<UDMMaterialValueColorAtlasDynamic>(InOther);
68 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876030"></a>

## UDMMaterialValueColorAtlasDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 71 · function

```
void UDMMaterialValueColorAtlasDynamic::SetValue(float InValue)
```

AST · строки 71–86

```
73 Если (!IsComponentValid())
75   Завершает вызов без значения
78 Если (FMath::IsNearlyEqual(Value, InValue))
80   Завершает вызов без значения
83 Записывает в Value значение InValue
85 Вызывает OnValueChanged()
```

<a id="sym-876031"></a>

## UDMMaterialValueColorAtlasDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.cpp, строка 88 · function

```
void UDMMaterialValueColorAtlasDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 88–105

```
90 Если (!IsComponentValid())
92   Завершает вызов без значения
95 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
97 Если (!ParentValue)
99   Завершает вызов без значения
102 Вызывает check(InMID)
104 Вызывает InMID->SetScalarParameterValue(ParentValue->GetMaterialParameterName(), Value)
```

<a id="sym-876032"></a>

## UDMMaterialValueFloat1Dynamic::UDMMaterialValueFloat1Dynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 11 · function

```
UDMMaterialValueFloat1Dynamic::UDMMaterialValueFloat1Dynamic()
```

AST · строки 11–15

```
12 Инициализирует — : UDMMaterialValueDynamic() , Value(0.f)
14 Пустое тело функции.
```

<a id="sym-876033"></a>

## UDMMaterialValueFloat1Dynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 18 · function

```
bool UDMMaterialValueFloat1Dynamic::IsDefaultValue() const
```

AST · строки 18–21

```
20 Возвращает Value == GetDefaultValue()
```

<a id="sym-876034"></a>

## UDMMaterialValueFloat1Dynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 23 · function

```
float UDMMaterialValueFloat1Dynamic::GetDefaultValue() const
```

AST · строки 23–31

```
25 Если (UDMMaterialValueFloat1* ParentValue = Cast<UDMMaterialValueFloat1>(GetParentValue()))
27   Возвращает ParentValue->GetValue()
30 Возвращает GetDefault<UDMMaterialValueFloat1>()->GetDefaultValue()
```

<a id="sym-876035"></a>

## UDMMaterialValueFloat1Dynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 33 · function

```
void UDMMaterialValueFloat1Dynamic::ApplyDefaultValue()
```

AST · строки 33–36

```
35 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876036"></a>

## UDMMaterialValueFloat1Dynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 38 · function

```
void UDMMaterialValueFloat1Dynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 38–44

```
40 Если (UDMMaterialValueFloat1* DestinationValueFloat1 = Cast<UDMMaterialValueFloat1>(InDestinationComponent))
42   Вызывает DestinationValueFloat1->SetValue(GetValue())
```

<a id="sym-876037"></a>

## UDMMaterialValueFloat1Dynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 46 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat1Dynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876038"></a>

## UDMMaterialValueFloat1Dynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 51 · function

```
bool UDMMaterialValueFloat1Dynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 51–62

```
53 Объявляет — float ValueJson;
55 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
57   Вызывает SetValue(ValueJson)
58   Возвращает true
61 Возвращает false
```

<a id="sym-876039"></a>

## UDMMaterialValueFloat1Dynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 65 · function

```
void UDMMaterialValueFloat1Dynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 65–69

```
67 Объявляет — UDMMaterialValueFloat1Dynamic* OtherValue = CastChecked<UDMMaterialValueFloat1Dynamic>(InOther);
68 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876040"></a>

## UDMMaterialValueFloat1Dynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 71 · function

```
void UDMMaterialValueFloat1Dynamic::SetValue(float InValue)
```

AST · строки 71–86

```
73 Если (!IsComponentValid())
75   Завершает вызов без значения
78 Если (FMath::IsNearlyEqual(Value, InValue))
80   Завершает вызов без значения
83 Записывает в Value значение InValue
85 Вызывает OnValueChanged()
```

<a id="sym-876041"></a>

## UDMMaterialValueFloat1Dynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.cpp, строка 88 · function

```
void UDMMaterialValueFloat1Dynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 88–105

```
90 Если (!IsComponentValid())
92   Завершает вызов без значения
95 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
97 Если (!ParentValue)
99   Завершает вызов без значения
102 Вызывает check(InMID)
104 Вызывает InMID->SetScalarParameterValue(ParentValue->GetMaterialParameterName(), Value)
```

<a id="sym-876042"></a>

## UDMMaterialValueFloat2Dynamic::UDMMaterialValueFloat2Dynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 15 · function

```
UDMMaterialValueFloat2Dynamic::UDMMaterialValueFloat2Dynamic()
```

AST · строки 15–19

```
16 Инициализирует — : UDMMaterialValueDynamic() , Value(FVector2D::ZeroVector)
18 Пустое тело функции.
```

<a id="sym-876043"></a>

## UDMMaterialValueFloat2Dynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 22 · function

```
bool UDMMaterialValueFloat2Dynamic::IsDefaultValue() const
```

AST · строки 22–25

```
24 Возвращает Value == GetDefaultValue()
```

<a id="sym-876044"></a>

## UDMMaterialValueFloat2Dynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 27 · function

```
const FVector2D & UDMMaterialValueFloat2Dynamic::GetDefaultValue() const
```

Границы Ctags · строки 27–35

```
29 Если (UDMMaterialValueFloat2* ParentValue = Cast<UDMMaterialValueFloat2>(GetParentValue()))
31   Возвращает ParentValue->GetValue()
34 Возвращает GetDefault<UDMMaterialValueFloat2>()->GetDefaultValue()
```

<a id="sym-876045"></a>

## UDMMaterialValueFloat2Dynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 37 · function

```
void UDMMaterialValueFloat2Dynamic::ApplyDefaultValue()
```

AST · строки 37–40

```
39 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876046"></a>

## UDMMaterialValueFloat2Dynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 42 · function

```
void UDMMaterialValueFloat2Dynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 42–67

```
44 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
45 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
47 Если (IndexOfStructSeparator == INDEX_NONE)
49   Вызывает Super::ResetToDefault(InPropertyHandle)
50   Завершает вызов без значения
53 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
55 Если (LeafName.Equals(TEXT("X")))
57   Объявляет — FVector2D CurrentValue = GetValue();
58   Записывает в CurrentValue.X значение GetDefaultValue().X
59   Вызывает SetValue(CurrentValue)
61 Иначе
61   Если (LeafName.Equals(TEXT("Y")))
63     Объявляет — FVector2D CurrentValue = GetValue();
64     Записывает в CurrentValue.Y значение GetDefaultValue().Y
65     Вызывает SetValue(CurrentValue)
```

<a id="sym-876047"></a>

## UDMMaterialValueFloat2Dynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 69 · function

```
void UDMMaterialValueFloat2Dynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 69–75

```
71 Если (UDMMaterialValueFloat2* DestinationValueFloat2 = Cast<UDMMaterialValueFloat2>(InDestinationComponent))
73   Вызывает DestinationValueFloat2->SetValue(GetValue())
```

<a id="sym-876048"></a>

## UDMMaterialValueFloat2Dynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 77 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat2Dynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876049"></a>

## UDMMaterialValueFloat2Dynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 82 · function

```
bool UDMMaterialValueFloat2Dynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 82–93

```
84 Объявляет — FVector2D ValueJson;
86 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
88   Вызывает SetValue(ValueJson)
89   Возвращает true
92 Возвращает false
```

<a id="sym-876050"></a>

## UDMMaterialValueFloat2Dynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 96 · function

```
void UDMMaterialValueFloat2Dynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 96–100

```
98 Объявляет — UDMMaterialValueFloat2Dynamic* OtherValue = CastChecked<UDMMaterialValueFloat2Dynamic>(InOther);
99 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876051"></a>

## UDMMaterialValueFloat2Dynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 102 · function

```
void UDMMaterialValueFloat2Dynamic::SetValue(const FVector2D & InValue)
```

AST · строки 102–117

```
104 Если (!IsComponentValid())
106   Завершает вызов без значения
109 Если (Value.Equals(InValue))
111   Завершает вызов без значения
114 Записывает в Value значение InValue
116 Вызывает OnValueChanged()
```

<a id="sym-876052"></a>

## UDMMaterialValueFloat2Dynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.cpp, строка 119 · function

```
void UDMMaterialValueFloat2Dynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 119–139

```
121 Если (!IsComponentValid())
123   Завершает вызов без значения
126 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
128 Если (!ParentValue)
130   Завершает вызов без значения
133 Вызывает check(InMID)
135 Вызывает InMID->SetVectorParameterValue( ParentValue->GetMaterialParameterName(), FLinearColor(Value.X, Value.Y, 0.f, 0.f) )
```

<a id="sym-876053"></a>

## UDMMaterialValueFloat3RGBDynamic::UDMMaterialValueFloat3RGBDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 15 · function

```
UDMMaterialValueFloat3RGBDynamic::UDMMaterialValueFloat3RGBDynamic()
```

AST · строки 15–19

```
16 Инициализирует — : UDMMaterialValueDynamic() , Value(FLinearColor::Black)
18 Пустое тело функции.
```

<a id="sym-876054"></a>

## UDMMaterialValueFloat3RGBDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 22 · function

```
bool UDMMaterialValueFloat3RGBDynamic::IsDefaultValue() const
```

AST · строки 22–25

```
24 Возвращает Value == GetDefaultValue()
```

<a id="sym-876055"></a>

## UDMMaterialValueFloat3RGBDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 27 · function

```
const FLinearColor & UDMMaterialValueFloat3RGBDynamic::GetDefaultValue() const
```

Границы Ctags · строки 27–35

```
29 Если (UDMMaterialValueFloat3RGB* ParentValue = Cast<UDMMaterialValueFloat3RGB>(GetParentValue()))
31   Возвращает ParentValue->GetValue()
34 Возвращает GetDefault<UDMMaterialValueFloat3RGB>()->GetDefaultValue()
```

<a id="sym-876056"></a>

## UDMMaterialValueFloat3RGBDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 37 · function

```
void UDMMaterialValueFloat3RGBDynamic::ApplyDefaultValue()
```

AST · строки 37–40

```
39 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876057"></a>

## UDMMaterialValueFloat3RGBDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 42 · function

```
void UDMMaterialValueFloat3RGBDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 42–73

```
44 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
45 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
47 Если (IndexOfStructSeparator == INDEX_NONE)
49   Вызывает Super::ResetToDefault(InPropertyHandle)
50   Завершает вызов без значения
53 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
55 Если (LeafName.Equals(TEXT("R")))
57   Объявляет — FLinearColor CurrentValue = GetValue();
58   Записывает в CurrentValue.R значение GetDefaultValue().R
59   Вызывает SetValue(CurrentValue)
61 Иначе
61   Если (LeafName.Equals(TEXT("G")))
63     Объявляет — FLinearColor CurrentValue = GetValue();
64     Записывает в CurrentValue.G значение GetDefaultValue().G
65     Вызывает SetValue(CurrentValue)
67   Иначе
67     Если (LeafName.Equals(TEXT("B")))
69       Объявляет — FLinearColor CurrentValue = GetValue();
70       Записывает в CurrentValue.B значение GetDefaultValue().B
71       Вызывает SetValue(CurrentValue)
```

<a id="sym-876058"></a>

## UDMMaterialValueFloat3RGBDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 75 · function

```
void UDMMaterialValueFloat3RGBDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 75–81

```
77 Если (UDMMaterialValueFloat3RGB* DestinationValueFloat3RGB = Cast<UDMMaterialValueFloat3RGB>(InDestinationComponent))
79   Вызывает DestinationValueFloat3RGB->SetValue(GetValue())
```

<a id="sym-876059"></a>

## UDMMaterialValueFloat3RGBDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 83 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RGBDynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876060"></a>

## UDMMaterialValueFloat3RGBDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 88 · function

```
bool UDMMaterialValueFloat3RGBDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 88–99

```
90 Объявляет — FLinearColor ValueJson;
92 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
94   Вызывает SetValue(ValueJson)
95   Возвращает true
98 Возвращает false
```

<a id="sym-876061"></a>

## UDMMaterialValueFloat3RGBDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 102 · function

```
void UDMMaterialValueFloat3RGBDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 102–106

```
104 Объявляет — UDMMaterialValueFloat3RGBDynamic* OtherValue = CastChecked<UDMMaterialValueFloat3RGBDynamic>(InOther);
105 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876062"></a>

## UDMMaterialValueFloat3RGBDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 108 · function

```
void UDMMaterialValueFloat3RGBDynamic::SetValue(const FLinearColor & InValue)
```

AST · строки 108–123

```
110 Если (!IsComponentValid())
112   Завершает вызов без значения
115 Если (Value.Equals(InValue))
117   Завершает вызов без значения
120 Записывает в Value значение InValue
122 Вызывает OnValueChanged()
```

<a id="sym-876063"></a>

## UDMMaterialValueFloat3RGBDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.cpp, строка 125 · function

```
void UDMMaterialValueFloat3RGBDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 125–142

```
127 Если (!IsComponentValid())
129   Завершает вызов без значения
132 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
134 Если (!ParentValue)
136   Завершает вызов без значения
139 Вызывает check(InMID)
141 Вызывает InMID->SetVectorParameterValue(ParentValue->GetMaterialParameterName(), Value)
```

<a id="sym-876064"></a>

## UDMMaterialValueFloat3RPYDynamic::UDMMaterialValueFloat3RPYDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 15 · function

```
UDMMaterialValueFloat3RPYDynamic::UDMMaterialValueFloat3RPYDynamic()
```

AST · строки 15–19

```
16 Инициализирует — : UDMMaterialValueDynamic() , Value(FRotator::ZeroRotator)
18 Пустое тело функции.
```

<a id="sym-876065"></a>

## UDMMaterialValueFloat3RPYDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 22 · function

```
bool UDMMaterialValueFloat3RPYDynamic::IsDefaultValue() const
```

AST · строки 22–25

```
24 Возвращает Value == GetDefaultValue()
```

<a id="sym-876066"></a>

## UDMMaterialValueFloat3RPYDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 27 · function

```
const FRotator & UDMMaterialValueFloat3RPYDynamic::GetDefaultValue() const
```

Границы Ctags · строки 27–35

```
29 Если (UDMMaterialValueFloat3RPY* ParentValue = Cast<UDMMaterialValueFloat3RPY>(GetParentValue()))
31   Возвращает ParentValue->GetValue()
34 Возвращает GetDefault<UDMMaterialValueFloat3RPY>()->GetDefaultValue()
```

<a id="sym-876067"></a>

## UDMMaterialValueFloat3RPYDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 37 · function

```
void UDMMaterialValueFloat3RPYDynamic::ApplyDefaultValue()
```

AST · строки 37–40

```
39 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876068"></a>

## UDMMaterialValueFloat3RPYDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 42 · function

```
void UDMMaterialValueFloat3RPYDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 42–73

```
44 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
45 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
47 Если (IndexOfStructSeparator == INDEX_NONE)
49   Вызывает Super::ResetToDefault(InPropertyHandle)
50   Завершает вызов без значения
53 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
55 Если (LeafName.Equals(TEXT("Roll")))
57   Объявляет — FRotator CurrentValue = GetValue();
58   Записывает в CurrentValue.Roll значение GetDefaultValue().Roll
59   Вызывает SetValue(CurrentValue)
61 Иначе
61   Если (LeafName.Equals(TEXT("Pitch")))
63     Объявляет — FRotator CurrentValue = GetValue();
64     Записывает в CurrentValue.Pitch значение GetDefaultValue().Pitch
65     Вызывает SetValue(CurrentValue)
67   Иначе
67     Если (LeafName.Equals(TEXT("Yaw")))
69       Объявляет — FRotator CurrentValue = GetValue();
70       Записывает в CurrentValue.Yaw значение GetDefaultValue().Yaw
71       Вызывает SetValue(CurrentValue)
```

<a id="sym-876069"></a>

## UDMMaterialValueFloat3RPYDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 75 · function

```
void UDMMaterialValueFloat3RPYDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 75–81

```
77 Если (UDMMaterialValueFloat3RPY* DestinationValueFloat3RPY = Cast<UDMMaterialValueFloat3RPY>(InDestinationComponent))
79   Вызывает DestinationValueFloat3RPY->SetValue(GetValue())
```

<a id="sym-876070"></a>

## UDMMaterialValueFloat3RPYDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 83 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RPYDynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876071"></a>

## UDMMaterialValueFloat3RPYDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 88 · function

```
bool UDMMaterialValueFloat3RPYDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 88–99

```
90 Объявляет — FRotator ValueJson;
92 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
94   Вызывает SetValue(ValueJson)
95   Возвращает true
98 Возвращает false
```

<a id="sym-876072"></a>

## UDMMaterialValueFloat3RPYDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 102 · function

```
void UDMMaterialValueFloat3RPYDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 102–106

```
104 Объявляет — UDMMaterialValueFloat3RPYDynamic* OtherValue = CastChecked<UDMMaterialValueFloat3RPYDynamic>(InOther);
105 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876073"></a>

## UDMMaterialValueFloat3RPYDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 108 · function

```
void UDMMaterialValueFloat3RPYDynamic::SetValue(const FRotator & InValue)
```

AST · строки 108–123

```
110 Если (!IsComponentValid())
112   Завершает вызов без значения
115 Если (Value.Equals(InValue))
117   Завершает вызов без значения
120 Записывает в Value значение InValue
122 Вызывает OnValueChanged()
```

<a id="sym-876074"></a>

## UDMMaterialValueFloat3RPYDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.cpp, строка 125 · function

```
void UDMMaterialValueFloat3RPYDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 125–145

```
127 Если (!IsComponentValid())
129   Завершает вызов без значения
132 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
134 Если (!ParentValue)
136   Завершает вызов без значения
139 Вызывает check(InMID)
141 Вызывает InMID->SetVectorParameterValue( ParentValue->GetMaterialParameterName(), FLinearColor(Value.Roll, Value.Pitch, Value.Yaw, 0.f) )
```

<a id="sym-876075"></a>

## UDMMaterialValueFloat3XYZDynamic::UDMMaterialValueFloat3XYZDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 15 · function

```
UDMMaterialValueFloat3XYZDynamic::UDMMaterialValueFloat3XYZDynamic()
```

AST · строки 15–19

```
16 Инициализирует — : UDMMaterialValueDynamic() , Value(FVector::ZeroVector)
18 Пустое тело функции.
```

<a id="sym-876076"></a>

## UDMMaterialValueFloat3XYZDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 22 · function

```
bool UDMMaterialValueFloat3XYZDynamic::IsDefaultValue() const
```

AST · строки 22–25

```
24 Возвращает Value == GetDefaultValue()
```

<a id="sym-876077"></a>

## UDMMaterialValueFloat3XYZDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 27 · function

```
const FVector & UDMMaterialValueFloat3XYZDynamic::GetDefaultValue() const
```

Границы Ctags · строки 27–35

```
29 Если (UDMMaterialValueFloat3XYZ* ParentValue = Cast<UDMMaterialValueFloat3XYZ>(GetParentValue()))
31   Возвращает ParentValue->GetValue()
34 Возвращает GetDefault<UDMMaterialValueFloat3XYZ>()->GetDefaultValue()
```

<a id="sym-876078"></a>

## UDMMaterialValueFloat3XYZDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 37 · function

```
void UDMMaterialValueFloat3XYZDynamic::ApplyDefaultValue()
```

AST · строки 37–40

```
39 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876079"></a>

## UDMMaterialValueFloat3XYZDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 42 · function

```
void UDMMaterialValueFloat3XYZDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 42–73

```
44 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
45 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
47 Если (IndexOfStructSeparator == INDEX_NONE)
49   Вызывает Super::ResetToDefault(InPropertyHandle)
50   Завершает вызов без значения
53 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
55 Если (LeafName.Equals(TEXT("X")))
57   Объявляет — FVector CurrentValue = GetValue();
58   Записывает в CurrentValue.X значение GetDefaultValue().X
59   Вызывает SetValue(CurrentValue)
61 Иначе
61   Если (LeafName.Equals(TEXT("Y")))
63     Объявляет — FVector CurrentValue = GetValue();
64     Записывает в CurrentValue.Y значение GetDefaultValue().Y
65     Вызывает SetValue(CurrentValue)
67   Иначе
67     Если (LeafName.Equals(TEXT("Z")))
69       Объявляет — FVector CurrentValue = GetValue();
70       Записывает в CurrentValue.Z значение GetDefaultValue().Z
71       Вызывает SetValue(CurrentValue)
```

<a id="sym-876080"></a>

## UDMMaterialValueFloat3XYZDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 75 · function

```
void UDMMaterialValueFloat3XYZDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 75–81

```
77 Если (UDMMaterialValueFloat3XYZ* DestinationValueFloat3XYZ = Cast<UDMMaterialValueFloat3XYZ>(InDestinationComponent))
79   Вызывает DestinationValueFloat3XYZ->SetValue(GetValue())
```

<a id="sym-876081"></a>

## UDMMaterialValueFloat3XYZDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 83 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3XYZDynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876082"></a>

## UDMMaterialValueFloat3XYZDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 88 · function

```
bool UDMMaterialValueFloat3XYZDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 88–99

```
90 Объявляет — FVector ValueJson;
92 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
94   Вызывает SetValue(ValueJson)
95   Возвращает true
98 Возвращает false
```

<a id="sym-876083"></a>

## UDMMaterialValueFloat3XYZDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 102 · function

```
void UDMMaterialValueFloat3XYZDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 102–106

```
104 Объявляет — UDMMaterialValueFloat3XYZDynamic* OtherValue = CastChecked<UDMMaterialValueFloat3XYZDynamic>(InOther);
105 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876084"></a>

## UDMMaterialValueFloat3XYZDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 108 · function

```
void UDMMaterialValueFloat3XYZDynamic::SetValue(const FVector & InValue)
```

AST · строки 108–123

```
110 Если (!IsComponentValid())
112   Завершает вызов без значения
115 Если (Value.Equals(InValue))
117   Завершает вызов без значения
120 Записывает в Value значение InValue
122 Вызывает OnValueChanged()
```

<a id="sym-876085"></a>

## UDMMaterialValueFloat3XYZDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.cpp, строка 125 · function

```
void UDMMaterialValueFloat3XYZDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 125–145

```
127 Если (!IsComponentValid())
129   Завершает вызов без значения
132 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
134 Если (!ParentValue)
136   Завершает вызов без значения
139 Вызывает check(InMID)
141 Вызывает InMID->SetVectorParameterValue( ParentValue->GetMaterialParameterName(), FLinearColor(Value.X, Value.Y, Value.Z, 0.f) )
```

<a id="sym-876086"></a>

## UDMMaterialValueFloat4Dynamic::UDMMaterialValueFloat4Dynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 15 · function

```
UDMMaterialValueFloat4Dynamic::UDMMaterialValueFloat4Dynamic()
```

AST · строки 15–19

```
16 Инициализирует — : UDMMaterialValueDynamic() , Value(FLinearColor::Black)
18 Пустое тело функции.
```

<a id="sym-876087"></a>

## UDMMaterialValueFloat4Dynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 22 · function

```
bool UDMMaterialValueFloat4Dynamic::IsDefaultValue() const
```

AST · строки 22–25

```
24 Возвращает Value == GetDefaultValue()
```

<a id="sym-876088"></a>

## UDMMaterialValueFloat4Dynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 27 · function

```
const FLinearColor & UDMMaterialValueFloat4Dynamic::GetDefaultValue() const
```

Границы Ctags · строки 27–35

```
29 Если (UDMMaterialValueFloat4* ParentValue = Cast<UDMMaterialValueFloat4>(GetParentValue()))
31   Возвращает ParentValue->GetValue()
34 Возвращает GetDefault<UDMMaterialValueFloat4>()->GetDefaultValue()
```

<a id="sym-876089"></a>

## UDMMaterialValueFloat4Dynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 37 · function

```
void UDMMaterialValueFloat4Dynamic::ApplyDefaultValue()
```

AST · строки 37–40

```
39 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876090"></a>

## UDMMaterialValueFloat4Dynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 42 · function

```
void UDMMaterialValueFloat4Dynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 42–79

```
44 Объявляет — const FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
45 Объявляет — const int32 IndexOfStructSeparator = PropertyPath.Find(TEXT("->"));
47 Если (IndexOfStructSeparator == INDEX_NONE)
49   Вызывает Super::ResetToDefault(InPropertyHandle)
50   Завершает вызов без значения
53 Объявляет — FStringView LeafName = PropertyPath.RightChop(IndexOfStructSeparator + 2);
55 Если (LeafName.Equals(TEXT("R")))
57   Объявляет — FLinearColor CurrentValue = GetValue();
58   Записывает в CurrentValue.R значение GetDefaultValue().R
59   Вызывает SetValue(CurrentValue)
61 Иначе
61   Если (LeafName.Equals(TEXT("G")))
63     Объявляет — FLinearColor CurrentValue = GetValue();
64     Записывает в CurrentValue.G значение GetDefaultValue().G
65     Вызывает SetValue(CurrentValue)
67   Иначе
67     Если (LeafName.Equals(TEXT("B")))
69       Объявляет — FLinearColor CurrentValue = GetValue();
70       Записывает в CurrentValue.B значение GetDefaultValue().B
71       Вызывает SetValue(CurrentValue)
73     Иначе
73       Если (LeafName.Equals(TEXT("A")))
75         Объявляет — FLinearColor CurrentValue = GetValue();
76         Записывает в CurrentValue.A значение GetDefaultValue().A
77         Вызывает SetValue(CurrentValue)
```

<a id="sym-876091"></a>

## UDMMaterialValueFloat4Dynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 81 · function

```
void UDMMaterialValueFloat4Dynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 81–87

```
83 Если (UDMMaterialValueFloat4* DestinationValueFloat4 = Cast<UDMMaterialValueFloat4>(InDestinationComponent))
85   Вызывает DestinationValueFloat4->SetValue(GetValue())
```

<a id="sym-876092"></a>

## UDMMaterialValueFloat4Dynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 89 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat4Dynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876093"></a>

## UDMMaterialValueFloat4Dynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 94 · function

```
bool UDMMaterialValueFloat4Dynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 94–105

```
96 Объявляет — FLinearColor ValueJson;
98 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
100   Вызывает SetValue(ValueJson)
101   Возвращает true
104 Возвращает false
```

<a id="sym-876094"></a>

## UDMMaterialValueFloat4Dynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 108 · function

```
void UDMMaterialValueFloat4Dynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 108–112

```
110 Объявляет — UDMMaterialValueFloat4Dynamic* OtherValue = CastChecked<UDMMaterialValueFloat4Dynamic>(InOther);
111 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876095"></a>

## UDMMaterialValueFloat4Dynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 114 · function

```
void UDMMaterialValueFloat4Dynamic::SetValue(const FLinearColor & InValue)
```

AST · строки 114–129

```
116 Если (!IsComponentValid())
118   Завершает вызов без значения
121 Если (Value.Equals(InValue))
123   Завершает вызов без значения
126 Записывает в Value значение InValue
128 Вызывает OnValueChanged()
```

<a id="sym-876096"></a>

## UDMMaterialValueFloat4Dynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.cpp, строка 131 · function

```
void UDMMaterialValueFloat4Dynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 131–148

```
133 Если (!IsComponentValid())
135   Завершает вызов без значения
138 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
140 Если (!ParentValue)
142   Завершает вызов без значения
145 Вызывает check(InMID)
147 Вызывает InMID->SetVectorParameterValue(ParentValue->GetMaterialParameterName(), Value)
```

<a id="sym-876097"></a>

## UDMMaterialValueRenderTargetDynamic::UDMMaterialValueRenderTargetDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 7 · function

```
UDMMaterialValueRenderTargetDynamic::UDMMaterialValueRenderTargetDynamic()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-876098"></a>

## UDMMaterialValueRenderTargetDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 12 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueRenderTargetDynamic::JsonSerialize() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 12–15

```
14 Возвращает nullptr
```

<a id="sym-876099"></a>

## UDMMaterialValueRenderTargetDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 17 · function

```
bool UDMMaterialValueRenderTargetDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-876100"></a>

## UDMMaterialValueRenderTargetDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 22 · function

```
bool UDMMaterialValueRenderTargetDynamic::IsDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-876101"></a>

## UDMMaterialValueRenderTargetDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 27 · function

```
void UDMMaterialValueRenderTargetDynamic::ApplyDefaultValue()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-876102"></a>

## UDMMaterialValueRenderTargetDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 31 · function

```
void UDMMaterialValueRenderTargetDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-876103"></a>

## UDMMaterialValueRenderTargetDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 36 · function

```
void UDMMaterialValueRenderTargetDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 36–40

```
37 Пустое тело функции.
```

<a id="sym-876104"></a>

## UDMMaterialValueRenderTargetDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.cpp, строка 42 · function

```
void UDMMaterialValueRenderTargetDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-876105"></a>

## UDMMaterialValueTextureDynamic::UDMMaterialValueTextureDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 15 · function

```
UDMMaterialValueTextureDynamic::UDMMaterialValueTextureDynamic()
```

AST · строки 15–19

```
16 Инициализирует — : UDMMaterialValueDynamic() , Value(nullptr)
18 Пустое тело функции.
```

<a id="sym-876106"></a>

## UDMMaterialValueTextureDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 22 · function

```
bool UDMMaterialValueTextureDynamic::IsDefaultValue() const
```

AST · строки 22–25

```
24 Возвращает Value == GetDefaultValue()
```

<a id="sym-876107"></a>

## UDMMaterialValueTextureDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 27 · function

```
UTexture * UDMMaterialValueTextureDynamic::GetDefaultValue() const
```

AST · строки 27–35

```
29 Если (UDMMaterialValueTexture* ParentValue = Cast<UDMMaterialValueTexture>(GetParentValue()))
31   Возвращает ParentValue->GetValue()
34 Возвращает GetDefault<UDMMaterialValueTexture>()->GetDefaultValue()
```

<a id="sym-876108"></a>

## UDMMaterialValueTextureDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 37 · function

```
void UDMMaterialValueTextureDynamic::ApplyDefaultValue()
```

AST · строки 37–40

```
39 Вызывает SetValue(GetDefaultValue())
```

<a id="sym-876109"></a>

## UDMMaterialValueTextureDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 42 · function

```
void UDMMaterialValueTextureDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

AST · строки 42–48

```
44 Если (UDMMaterialValueTexture* DestinationValueTexture = Cast<UDMMaterialValueTexture>(InDestinationComponent))
46   Вызывает DestinationValueTexture->SetValue(GetValue())
```

<a id="sym-876110"></a>

## UDMMaterialValueTextureDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 50 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueTextureDynamic::JsonSerialize() const
```

Возвращает результат FDMJsonUtils::Serialize с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FDMJsonUtils::Serialize(Value)
```

<a id="sym-876111"></a>

## UDMMaterialValueTextureDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 55 · function

```
bool UDMMaterialValueTextureDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 55–66

```
57 Объявляет — UTexture* ValueJson;
59 Если (FDMJsonUtils::Deserialize(InJsonValue, ValueJson))
61   Вызывает SetValue(ValueJson)
62   Возвращает true
65 Возвращает false
```

<a id="sym-876112"></a>

## UDMMaterialValueTextureDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 69 · function

```
void UDMMaterialValueTextureDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 69–73

```
71 Объявляет — UDMMaterialValueTextureDynamic* OtherValue = CastChecked<UDMMaterialValueTextureDynamic>(InOther);
72 Вызывает OtherValue->SetValue(GetValue())
```

<a id="sym-876113"></a>

## UDMMaterialValueTextureDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 75 · function

```
void UDMMaterialValueTextureDynamic::SetValue(UTexture * InValue)
```

AST · строки 75–90

```
77 Если (!IsComponentValid())
79   Завершает вызов без значения
82 Если (Value == InValue)
84   Завершает вызов без значения
87 Записывает в Value значение InValue
89 Вызывает OnValueChanged()
```

<a id="sym-876114"></a>

## UDMMaterialValueTextureDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.cpp, строка 92 · function

```
void UDMMaterialValueTextureDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

AST · строки 92–109

```
94 Если (!IsComponentValid())
96   Завершает вызов без значения
99 Объявляет — UDMMaterialValue* ParentValue = GetParentValue();
101 Если (!ParentValue)
103   Завершает вызов без значения
106 Вызывает check(InMID)
108 Вызывает InMID->SetTextureParameterValue(ParentValue->GetMaterialParameterName(), Value)
```

<a id="sym-876115"></a>

## UE::DynamicMaterial::Private::GetDefaultFont

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 26 · function

```
UFont * UE::DynamicMaterial::Private::GetDefaultFont()
```

AST · строки 26–30

```
28 Объявляет — static TSoftObjectPtr<UFont> DefaultFont = TSoftObjectPtr<UFont>(FSoftObjectPath(TEXT("/Script/Engine.Font'/Engine/EngineFonts/Roboto.Roboto'")));
29 Возвращает DefaultFont.LoadSynchronous()
```

<a id="sym-876116"></a>

## UDMRenderTargetTextRenderer::UDMRenderTargetTextRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 76 · function

```
UDMRenderTargetTextRenderer::UDMRenderTargetTextRenderer()
```

AST · строки 76–84

```
78 Записывает в FontInfo.FontObject значение UE::DynamicMaterial::Private::GetDefaultFont()
79 Записывает в Text значение LOCTEXT("Text", "Text")
81 Ветка препроцессора — #if WITH_EDITOR
82   Вызывает EditableProperties.Append(FDMRenderTargetTextRenderer::PropertyNames.Array())
```

<a id="sym-876117"></a>

## UDMRenderTargetTextRenderer::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 87 · function

```
void UDMRenderTargetTextRenderer::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 87–114

```
89 Объявляет — UDMRenderTargetTextRenderer* OtherTextRenderer = CastChecked<UDMRenderTargetTextRenderer>(InOther);
90 Вызывает OtherTextRenderer->SetFontInfo(FontInfo)
91 Вызывает OtherTextRenderer->SetText(Text)
92 Вызывает OtherTextRenderer->SetTextColor(TextColor)
93 Вызывает OtherTextRenderer->SetBackgroundColor(GetBackgroundColor())
94 Вызывает OtherTextRenderer->SetHasHighlight(bHasHighlight)
95 Вызывает OtherTextRenderer->SetHighlightColor(HighlightColor)
96 Вызывает OtherTextRenderer->SetHasShadow(bHasShadow)
97 Вызывает OtherTextRenderer->SetShadowColor(ShadowColor)
98 Вызывает OtherTextRenderer->SetShadowOffset(ShadowOffset)
99 Вызывает OtherTextRenderer->SetAutoWrapText(bAutoWrapText)
100 Вызывает OtherTextRenderer->SetWrapTextAt(WrapTextAt)
101 Вызывает OtherTextRenderer->SetWrappingPolicy(WrappingPolicy)
102 Вызывает OtherTextRenderer->SetJustify(Justify)
103 Вызывает OtherTextRenderer->SetTransformPolicy(TransformPolicy)
104 Вызывает OtherTextRenderer->SetFlowDirection(FlowDirection)
105 Вызывает OtherTextRenderer->SetShapingMethod(ShapingMethod)
106 Вызывает OtherTextRenderer->SetStrikeBrush(StrikeBrush)
107 Вызывает OtherTextRenderer->SetLineHeight(LineHeight)
108 Вызывает OtherTextRenderer->SetPaddingLeft(PaddingLeft)
109 Вызывает OtherTextRenderer->SetPaddingRight(PaddingRight)
110 Вызывает OtherTextRenderer->SetPaddingTop(PaddingTop)
111 Вызывает OtherTextRenderer->SetPaddingBottom(PaddingBottom)
112 Вызывает OtherTextRenderer->SetOverrideRenderTargetSize(bOverrideRenderTargetSize)
113 Вызывает OtherTextRenderer->SetStrikeBrush(StrikeBrush)
```

<a id="sym-876118"></a>

## UDMRenderTargetTextRenderer::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 116 · function

```
TSharedPtr<FJsonValue> UDMRenderTargetTextRenderer::JsonSerialize() const
```

AST · строки 116–152

```
118 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
120 Вызывает Object->SetField(FDMRenderTargetTextRenderer::FontInfoName.GetPlainNameString(), FDMJsonUtils::Serialize<FSlateFontInfo>(FontInfo))
121 Вызывает Object->SetField(FDMRenderTargetTextRenderer::TextName.GetPlainNameString(), FDMJsonUtils::Serialize(Text))
122 Вызывает Object->SetField(FDMRenderTargetTextRenderer::TextColorName.GetPlainNameString(), FDMJsonUtils::Serialize(TextColor))
123 Вызывает Object->SetField(FDMRenderTargetTextRenderer::HasHighlightName.GetPlainNameString(), FDMJsonUtils::Serialize(bHasHighlight))
124 Вызывает Object->SetField(FDMRenderTargetTextRenderer::HighlightColorName.GetPlainNameString(), FDMJsonUtils::Serialize(HighlightColor))
125 Вызывает Object->SetField(FDMRenderTargetTextRenderer::HasShadowName.GetPlainNameString(), FDMJsonUtils::Serialize(bHasShadow))
126 Вызывает Object->SetField(FDMRenderTargetTextRenderer::ShadowColorName.GetPlainNameString(), FDMJsonUtils::Serialize(ShadowColor))
127 Вызывает Object->SetField(FDMRenderTargetTextRenderer::ShadowOffsetName.GetPlainNameString(), FDMJsonUtils::Serialize(ShadowOffset))
128 Вызывает Object->SetField(FDMRenderTargetTextRenderer::AutoWrapTextName.GetPlainNameString(), FDMJsonUtils::Serialize(bAutoWrapText))
129 Вызывает Object->SetField(FDMRenderTargetTextRenderer::WrapTextAtName.GetPlainNameString(), FDMJsonUtils::Serialize(WrapTextAt))
130 Вызывает Object->SetField(FDMRenderTargetTextRenderer::WrappingPolicyName.GetPlainNameString(), FDMJsonUtils::Serialize(WrappingPolicy))
131 Вызывает Object->SetField(FDMRenderTargetTextRenderer::JustifyName.GetPlainNameString(), FDMJsonUtils::Serialize(Justify.GetValue()))
132 Вызывает Object->SetField(FDMRenderTargetTextRenderer::TransformPolicyName.GetPlainNameString(), FDMJsonUtils::Serialize(TransformPolicy))
133 Вызывает Object->SetField(FDMRenderTargetTextRenderer::FlowDirectionName.GetPlainNameString(), FDMJsonUtils::Serialize(FlowDirection))
134 Вызывает Object->SetField(FDMRenderTargetTextRenderer::ShapingMethodName.GetPlainNameString(), FDMJsonUtils::Serialize(ShapingMethod))
135 Вызывает Object->SetField(FDMRenderTargetTextRenderer::LineHeightName.GetPlainNameString(), FDMJsonUtils::Serialize(LineHeight))
136 Вызывает Object->SetField(FDMRenderTargetTextRenderer::PaddingLeftName.GetPlainNameString(), FDMJsonUtils::Serialize(PaddingLeft))
137 Вызывает Object->SetField(FDMRenderTargetTextRenderer::PaddingRightName.GetPlainNameString(), FDMJsonUtils::Serialize(PaddingRight))
138 Вызывает Object->SetField(FDMRenderTargetTextRenderer::PaddingTopName.GetPlainNameString(), FDMJsonUtils::Serialize(PaddingTop))
139 Вызывает Object->SetField(FDMRenderTargetTextRenderer::PaddingBottomName.GetPlainNameString(), FDMJsonUtils::Serialize(PaddingBottom))
140 Вызывает Object->SetField(FDMRenderTargetTextRenderer::OverrideRenderTargetSizeName.GetPlainNameString(), FDMJsonUtils::Serialize(bOverrideRenderTargetSize))
142 Если (StrikeBrush.IsValid())
144   Вызывает Object->SetField(FDMRenderTargetTextRenderer::StrikeBrushName.GetPlainNameString(), FDMJsonUtils::Serialize<FSlateBrush>(StrikeBrush.Get<FSlateBrush>()))
146 Иначе
148   Вызывает Object->SetField(FDMRenderTargetTextRenderer::StrikeBrushName.GetPlainNameString(), MakeShared<FJsonValueNull>())
151 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-876119"></a>

## UDMRenderTargetTextRenderer::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 154 · function

```
bool UDMRenderTargetTextRenderer::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 154–279

```
156 Объявляет — TSharedPtr<FJsonObject> Object = InJsonValue->AsObject();
158 Если (!Object.IsValid())
160   Возвращает false
163 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::FontInfoName.GetPlainNameSharedString()); JsonValue.IsValid())
165   Вызывает FDMJsonUtils::Deserialize<FSlateFontInfo>(JsonValue, FontInfo)
168 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::TextName.GetPlainNameSharedString()); JsonValue.IsValid())
170   Вызывает FDMJsonUtils::Deserialize(JsonValue, Text)
173 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::TextColorName.GetPlainNameSharedString()); JsonValue.IsValid())
175   Вызывает FDMJsonUtils::Deserialize(JsonValue, TextColor)
178 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::HasHighlightName.GetPlainNameSharedString()); JsonValue.IsValid())
180   Вызывает FDMJsonUtils::Deserialize(JsonValue, bHasHighlight)
183 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::HighlightColorName.GetPlainNameSharedString()); JsonValue.IsValid())
185   Вызывает FDMJsonUtils::Deserialize(JsonValue, HighlightColor)
188 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::HasShadowName.GetPlainNameSharedString()); JsonValue.IsValid())
190   Вызывает FDMJsonUtils::Deserialize(JsonValue, bHasShadow)
193 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::ShadowColorName.GetPlainNameSharedString()); JsonValue.IsValid())
195   Вызывает FDMJsonUtils::Deserialize(JsonValue, ShadowColor)
198 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::ShadowOffsetName.GetPlainNameSharedString()); JsonValue.IsValid())
200   Вызывает FDMJsonUtils::Deserialize(JsonValue, ShadowOffset)
203 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::AutoWrapTextName.GetPlainNameSharedString()); JsonValue.IsValid())
205   Вызывает FDMJsonUtils::Deserialize(JsonValue, bAutoWrapText)
208 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::WrapTextAtName.GetPlainNameSharedString()); JsonValue.IsValid())
210   Вызывает FDMJsonUtils::Deserialize(JsonValue, WrapTextAt)
213 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::WrappingPolicyName.GetPlainNameSharedString()); JsonValue.IsValid())
215   Вызывает FDMJsonUtils::Deserialize(JsonValue, WrappingPolicy)
218 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::JustifyName.GetPlainNameSharedString()); JsonValue.IsValid())
220   Объявляет — ETextJustify::Type EnumValue = ETextJustify::Left;
221   Вызывает FDMJsonUtils::Deserialize(JsonValue, EnumValue)
222   Записывает в Justify значение EnumValue
225 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::TransformPolicyName.GetPlainNameSharedString()); JsonValue.IsValid())
227   Вызывает FDMJsonUtils::Deserialize(JsonValue, TransformPolicy)
230 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::FlowDirectionName.GetPlainNameSharedString()); JsonValue.IsValid())
232   Вызывает FDMJsonUtils::Deserialize(JsonValue, FlowDirection)
235 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::ShapingMethodName.GetPlainNameSharedString()); JsonValue.IsValid())
237   Вызывает FDMJsonUtils::Deserialize(JsonValue, ShapingMethod)
240 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::LineHeightName.GetPlainNameSharedString()); JsonValue.IsValid())
242   Вызывает FDMJsonUtils::Deserialize(JsonValue, LineHeight)
245 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::PaddingLeftName.GetPlainNameSharedString()); JsonValue.IsValid())
247   Вызывает FDMJsonUtils::Deserialize(JsonValue, PaddingLeft)
250 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::PaddingRightName.GetPlainNameSharedString()); JsonValue.IsValid())
252   Вызывает FDMJsonUtils::Deserialize(JsonValue, PaddingRight)
255 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::PaddingTopName.GetPlainNameSharedString()); JsonValue.IsValid())
257   Вызывает FDMJsonUtils::Deserialize(JsonValue, PaddingTop)
260 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::PaddingBottomName.GetPlainNameSharedString()); JsonValue.IsValid())
262   Вызывает FDMJsonUtils::Deserialize(JsonValue, PaddingBottom)
265 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::OverrideRenderTargetSizeName.GetPlainNameSharedString()); JsonValue.IsValid())
267   Вызывает FDMJsonUtils::Deserialize(JsonValue, bOverrideRenderTargetSize)
270 Если (const TSharedPtr<FJsonValue> JsonValue = Object->GetFieldUntyped(FDMRenderTargetTextRenderer::StrikeBrushName.GetPlainNameSharedString()); JsonValue.IsValid())
272   Если (!(JsonValue)->IsNull())
274     Вызывает FDMJsonUtils::Deserialize<FSlateBrush>(JsonValue, *StrikeBrush.GetMutablePtr<FSlateBrush>())
278 Возвращает true
```

<a id="sym-876120"></a>

## UDMRenderTargetTextRenderer::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 281 · function

```
FText UDMRenderTargetTextRenderer::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Text", "Text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает LOCTEXT("Text", "Text")
```

<a id="sym-876121"></a>

## UDMRenderTargetTextRenderer::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 286 · function

```
void UDMRenderTargetTextRenderer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 286–310

```
288 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
290 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
292 Если (PropertyName == FDMRenderTargetTextRenderer::HasHighlightName || PropertyName == FDMRenderTargetTextRenderer::HasShadowName || PropertyName == FDMRenderTargetTextRenderer::AutoWrapTextName)
297   Вызывает Update(this, EDMUpdateType::Value | EDMUpdateType::RefreshDetailView)
299 Иначе
301   Вызывает Update(this, EDMUpdateType::Value)
304 Если (FDMRenderTargetTextRenderer::PropertyNames.Contains(PropertyName))
306   Вызывает Widget.Reset()
307   Записывает в bRecalculateTextSize значение true
308   Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876122"></a>

## UDMRenderTargetTextRenderer::GetFontInfo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 313 · function

```
const FSlateFontInfo & UDMRenderTargetTextRenderer::GetFontInfo() const
```

Границы Ctags · строки 313–316

```
315 Возвращает FontInfo
```

<a id="sym-876123"></a>

## UDMRenderTargetTextRenderer::SetFontInfo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 318 · function

```
void UDMRenderTargetTextRenderer::SetFontInfo(const FSlateFontInfo & InFontInfo)
```

AST · строки 318–329

```
320 Если (FontInfo == InFontInfo)
322   Завершает вызов без значения
325 Записывает в FontInfo значение InFontInfo
327 Записывает в bRecalculateTextSize значение true
328 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876124"></a>

## UDMRenderTargetTextRenderer::GetText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 331 · function

```
const FText & UDMRenderTargetTextRenderer::GetText() const
```

Границы Ctags · строки 331–334

```
333 Возвращает Text
```

<a id="sym-876125"></a>

## UDMRenderTargetTextRenderer::SetText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 336 · function

```
void UDMRenderTargetTextRenderer::SetText(const FText & InText)
```

AST · строки 336–348

```
338 Если (Text.EqualTo(InText, ETextComparisonLevel::Default))
340   Завершает вызов без значения
343 Записывает в Text значение InText
345 Записывает в bRecalculateTextSize значение true
346 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876126"></a>

## UDMRenderTargetTextRenderer::GetTextColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 350 · function

```
const FLinearColor & UDMRenderTargetTextRenderer::GetTextColor() const
```

Границы Ctags · строки 350–353

```
352 Возвращает TextColor
```

<a id="sym-876127"></a>

## UDMRenderTargetTextRenderer::SetTextColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 355 · function

```
void UDMRenderTargetTextRenderer::SetTextColor(const FLinearColor & InColor)
```

AST · строки 355–365

```
357 Если (TextColor == InColor)
359   Завершает вызов без значения
362 Записывает в TextColor значение InColor
364 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876128"></a>

## UDMRenderTargetTextRenderer::GetBackgroundColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 367 · function

```
const FLinearColor & UDMRenderTargetTextRenderer::GetBackgroundColor() const
```

Границы Ctags · строки 367–375

```
369 Если (UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue())
371   Возвращает RenderTargetValue->GetClearColor()
374 Возвращает FLinearColor::Black
```

<a id="sym-876129"></a>

## UDMRenderTargetTextRenderer::SetBackgroundColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 377 · function

```
void UDMRenderTargetTextRenderer::SetBackgroundColor(const FLinearColor & InBackgroundColor)
```

AST · строки 377–383

```
379 Если (UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue())
381   Вызывает RenderTargetValue->SetClearColor(InBackgroundColor)
```

<a id="sym-876130"></a>

## UDMRenderTargetTextRenderer::GetHasHighlight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 385 · function

```
bool UDMRenderTargetTextRenderer::GetHasHighlight() const
```

AST · строки 385–388

```
387 Возвращает bHasHighlight
```

<a id="sym-876131"></a>

## UDMRenderTargetTextRenderer::SetHasHighlight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 390 · function

```
void UDMRenderTargetTextRenderer::SetHasHighlight(bool bInHasHighlight)
```

AST · строки 390–402

```
392 Если (bHasHighlight == bInHasHighlight)
394   Завершает вызов без значения
397 Записывает в bHasHighlight значение bInHasHighlight
399 Записывает в bRecalculateTextSize значение true
400 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876132"></a>

## UDMRenderTargetTextRenderer::GetHighlightColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 404 · function

```
const FLinearColor & UDMRenderTargetTextRenderer::GetHighlightColor() const
```

Границы Ctags · строки 404–412

```
406 Если (UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue())
408   Возвращает RenderTargetValue->GetClearColor()
411 Возвращает FLinearColor::Black
```

<a id="sym-876133"></a>

## UDMRenderTargetTextRenderer::SetHighlightColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 414 · function

```
void UDMRenderTargetTextRenderer::SetHighlightColor(const FLinearColor & InHighlightColor)
```

AST · строки 414–420

```
416 Если (UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue())
418   Вызывает RenderTargetValue->SetClearColor(InHighlightColor)
```

<a id="sym-876134"></a>

## UDMRenderTargetTextRenderer::GetJustify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 422 · function

```
ETextJustify::Type UDMRenderTargetTextRenderer::GetJustify() const
```

AST · строки 422–425

```
424 Возвращает Justify
```

<a id="sym-876135"></a>

## UDMRenderTargetTextRenderer::SetJustify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 427 · function

```
void UDMRenderTargetTextRenderer::SetJustify(ETextJustify::Type InJustify)
```

AST · строки 427–437

```
429 Если (Justify == InJustify)
431   Завершает вызов без значения
434 Записывает в Justify значение InJustify
436 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876136"></a>

## UDMRenderTargetTextRenderer::GetLineHeight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 439 · function

```
float UDMRenderTargetTextRenderer::GetLineHeight() const
```

AST · строки 439–442

```
441 Возвращает LineHeight
```

<a id="sym-876137"></a>

## UDMRenderTargetTextRenderer::SetLineHeight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 444 · function

```
void UDMRenderTargetTextRenderer::SetLineHeight(float InLineHeight)
```

AST · строки 444–456

```
446 Если (LineHeight == InLineHeight)
448   Завершает вызов без значения
451 Записывает в LineHeight значение InLineHeight
453 Записывает в bRecalculateTextSize значение true
454 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876138"></a>

## UDMRenderTargetTextRenderer::GetPaddingLeft

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 458 · function

```
float UDMRenderTargetTextRenderer::GetPaddingLeft() const
```

AST · строки 458–461

```
460 Возвращает PaddingLeft
```

<a id="sym-876139"></a>

## UDMRenderTargetTextRenderer::SetPaddingLeft

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 463 · function

```
void UDMRenderTargetTextRenderer::SetPaddingLeft(float InPaddingLeft)
```

AST · строки 463–474

```
465 Если (PaddingLeft == InPaddingLeft)
467   Завершает вызов без значения
470 Записывает в PaddingLeft значение InPaddingLeft
472 Записывает в bRecalculateTextSize значение true
473 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876140"></a>

## UDMRenderTargetTextRenderer::GetPaddingRight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 476 · function

```
float UDMRenderTargetTextRenderer::GetPaddingRight() const
```

AST · строки 476–479

```
478 Возвращает PaddingRight
```

<a id="sym-876141"></a>

## UDMRenderTargetTextRenderer::SetPaddingRight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 481 · function

```
void UDMRenderTargetTextRenderer::SetPaddingRight(float InPaddingRight)
```

AST · строки 481–492

```
483 Если (PaddingRight == InPaddingRight)
485   Завершает вызов без значения
488 Записывает в PaddingRight значение InPaddingRight
490 Записывает в bRecalculateTextSize значение true
491 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876142"></a>

## UDMRenderTargetTextRenderer::GetPaddingTop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 494 · function

```
float UDMRenderTargetTextRenderer::GetPaddingTop() const
```

AST · строки 494–497

```
496 Возвращает PaddingTop
```

<a id="sym-876143"></a>

## UDMRenderTargetTextRenderer::SetPaddingTop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 499 · function

```
void UDMRenderTargetTextRenderer::SetPaddingTop(float InPaddingTop)
```

AST · строки 499–510

```
501 Если (PaddingTop == InPaddingTop)
503   Завершает вызов без значения
506 Записывает в PaddingTop значение InPaddingTop
508 Записывает в bRecalculateTextSize значение true
509 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876144"></a>

## UDMRenderTargetTextRenderer::GetPaddingBottom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 512 · function

```
float UDMRenderTargetTextRenderer::GetPaddingBottom() const
```

AST · строки 512–515

```
514 Возвращает PaddingBottom
```

<a id="sym-876145"></a>

## UDMRenderTargetTextRenderer::SetPaddingBottom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 517 · function

```
void UDMRenderTargetTextRenderer::SetPaddingBottom(float InPaddingBottom)
```

AST · строки 517–528

```
519 Если (PaddingBottom == InPaddingBottom)
521   Завершает вызов без значения
524 Записывает в PaddingBottom значение InPaddingBottom
526 Записывает в bRecalculateTextSize значение true
527 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876146"></a>

## UDMRenderTargetTextRenderer::IsOverridingRenderTargetSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 530 · function

```
bool UDMRenderTargetTextRenderer::IsOverridingRenderTargetSize() const
```

AST · строки 530–533

```
532 Возвращает bOverrideRenderTargetSize
```

<a id="sym-876147"></a>

## UDMRenderTargetTextRenderer::SetOverrideRenderTargetSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 535 · function

```
void UDMRenderTargetTextRenderer::SetOverrideRenderTargetSize(bool bInOverride)
```

AST · строки 535–546

```
537 Если (bOverrideRenderTargetSize == bInOverride)
539   Завершает вызов без значения
542 Записывает в bOverrideRenderTargetSize значение bInOverride
544 Записывает в bRecalculateTextSize значение true
545 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876148"></a>

## UDMRenderTargetTextRenderer::GetHasShadow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 548 · function

```
bool UDMRenderTargetTextRenderer::GetHasShadow() const
```

AST · строки 548–551

```
550 Возвращает bHasShadow
```

<a id="sym-876149"></a>

## UDMRenderTargetTextRenderer::SetHasShadow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 553 · function

```
void UDMRenderTargetTextRenderer::SetHasShadow(bool bInHasShadow)
```

AST · строки 553–564

```
555 Если (bHasShadow == bInHasShadow)
557   Завершает вызов без значения
560 Записывает в bHasShadow значение bInHasShadow
562 Записывает в bRecalculateTextSize значение true
563 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876150"></a>

## UDMRenderTargetTextRenderer::GetShadowColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 566 · function

```
const FLinearColor & UDMRenderTargetTextRenderer::GetShadowColor() const
```

Границы Ctags · строки 566–569

```
568 Возвращает ShadowColor
```

<a id="sym-876151"></a>

## UDMRenderTargetTextRenderer::SetShadowColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 571 · function

```
void UDMRenderTargetTextRenderer::SetShadowColor(const FLinearColor & InShadowColor)
```

AST · строки 571–581

```
573 Если (ShadowColor == InShadowColor)
575   Завершает вызов без значения
578 Записывает в ShadowColor значение InShadowColor
580 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876152"></a>

## UDMRenderTargetTextRenderer::GetShadowOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 583 · function

```
const FVector2D & UDMRenderTargetTextRenderer::GetShadowOffset() const
```

Границы Ctags · строки 583–586

```
585 Возвращает ShadowOffset
```

<a id="sym-876153"></a>

## UDMRenderTargetTextRenderer::SetShadowOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 588 · function

```
void UDMRenderTargetTextRenderer::SetShadowOffset(const FVector2D & InShadowOffset)
```

AST · строки 588–599

```
590 Если (ShadowOffset == InShadowOffset)
592   Завершает вызов без значения
595 Записывает в ShadowOffset значение InShadowOffset
597 Записывает в bRecalculateTextSize значение true
598 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876154"></a>

## UDMRenderTargetTextRenderer::GetAutoWrapText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 601 · function

```
bool UDMRenderTargetTextRenderer::GetAutoWrapText() const
```

AST · строки 601–604

```
603 Возвращает bAutoWrapText
```

<a id="sym-876155"></a>

## UDMRenderTargetTextRenderer::SetAutoWrapText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 606 · function

```
void UDMRenderTargetTextRenderer::SetAutoWrapText(bool bInAutoWrap)
```

AST · строки 606–617

```
608 Если (bAutoWrapText == bInAutoWrap)
610   Завершает вызов без значения
613 Записывает в bAutoWrapText значение bInAutoWrap
615 Записывает в bRecalculateTextSize значение true
616 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876156"></a>

## UDMRenderTargetTextRenderer::GetWrapTextAt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 619 · function

```
float UDMRenderTargetTextRenderer::GetWrapTextAt() const
```

AST · строки 619–622

```
621 Возвращает WrapTextAt
```

<a id="sym-876157"></a>

## UDMRenderTargetTextRenderer::SetWrapTextAt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 624 · function

```
void UDMRenderTargetTextRenderer::SetWrapTextAt(float InWrapAt)
```

AST · строки 624–635

```
626 Если (WrapTextAt == InWrapAt)
628   Завершает вызов без значения
631 Записывает в WrapTextAt значение InWrapAt
633 Записывает в bRecalculateTextSize значение true
634 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876158"></a>

## UDMRenderTargetTextRenderer::GetWrappingPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 637 · function

```
ETextWrappingPolicy UDMRenderTargetTextRenderer::GetWrappingPolicy() const
```

AST · строки 637–640

```
639 Возвращает WrappingPolicy
```

<a id="sym-876159"></a>

## UDMRenderTargetTextRenderer::SetWrappingPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 642 · function

```
void UDMRenderTargetTextRenderer::SetWrappingPolicy(ETextWrappingPolicy InWrappingPolicy)
```

AST · строки 642–653

```
644 Если (WrappingPolicy == InWrappingPolicy)
646   Завершает вызов без значения
649 Записывает в WrappingPolicy значение InWrappingPolicy
651 Записывает в bRecalculateTextSize значение true
652 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876160"></a>

## UDMRenderTargetTextRenderer::GetTransformPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 655 · function

```
ETextTransformPolicy UDMRenderTargetTextRenderer::GetTransformPolicy() const
```

AST · строки 655–658

```
657 Возвращает TransformPolicy
```

<a id="sym-876161"></a>

## UDMRenderTargetTextRenderer::SetTransformPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 660 · function

```
void UDMRenderTargetTextRenderer::SetTransformPolicy(ETextTransformPolicy InTransformPolicy)
```

AST · строки 660–671

```
662 Если (TransformPolicy == InTransformPolicy)
664   Завершает вызов без значения
667 Записывает в TransformPolicy значение InTransformPolicy
669 Записывает в bRecalculateTextSize значение true
670 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876162"></a>

## UDMRenderTargetTextRenderer::GetFlowDirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 673 · function

```
ETextFlowDirection UDMRenderTargetTextRenderer::GetFlowDirection() const
```

AST · строки 673–676

```
675 Возвращает FlowDirection
```

<a id="sym-876163"></a>

## UDMRenderTargetTextRenderer::SetFlowDirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 678 · function

```
void UDMRenderTargetTextRenderer::SetFlowDirection(ETextFlowDirection InFlowDirection)
```

AST · строки 678–688

```
680 Если (FlowDirection == InFlowDirection)
682   Завершает вызов без значения
685 Записывает в FlowDirection значение InFlowDirection
687 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876164"></a>

## UDMRenderTargetTextRenderer::GetShapingMethod

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 690 · function

```
ETextShapingMethod UDMRenderTargetTextRenderer::GetShapingMethod() const
```

AST · строки 690–693

```
692 Возвращает ShapingMethod
```

<a id="sym-876165"></a>

## UDMRenderTargetTextRenderer::SetShapingMethod

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 695 · function

```
void UDMRenderTargetTextRenderer::SetShapingMethod(ETextShapingMethod InShapingMethod)
```

AST · строки 695–705

```
697 Если (ShapingMethod == InShapingMethod)
699   Завершает вызов без значения
702 Записывает в ShapingMethod значение InShapingMethod
704 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876166"></a>

## UDMRenderTargetTextRenderer::GetStrikeBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 707 · function

```
const TInstancedStruct<FSlateBrush> & UDMRenderTargetTextRenderer::GetStrikeBrush() const
```

Границы Ctags · строки 707–710

```
709 Возвращает StrikeBrush
```

<a id="sym-876167"></a>

## UDMRenderTargetTextRenderer::SetStrikeBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 712 · function

```
void UDMRenderTargetTextRenderer::SetStrikeBrush(const TInstancedStruct<FSlateBrush> & InStrikeBrush)
```

AST · строки 712–722

```
714 Если (StrikeBrush == InStrikeBrush)
716   Завершает вызов без значения
719 Записывает в StrikeBrush значение InStrikeBrush
721 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876168"></a>

## UDMRenderTargetTextRenderer::UpdateTextLines

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 724 · function

```
void UDMRenderTargetTextRenderer::UpdateTextLines()
```

AST · строки 724–750

```
726 Объявляет — const FString TextStr = Text.ToString();
727 Объявляет — TArray<FString> NewLines;
728 Вызывает TextStr.ParseIntoArray(NewLines, TEXT("\n"), /* Cull empty */ false)
730 Перебор — for (FString& NewLine : NewLines)
732   Если (NewLine.EndsWith(TEXT("\r")))
734     Вызывает NewLine.LeftChopInline(1, EAllowShrinking::No)
738 Вызывает Lines.Empty()
739 Вызывает Lines.Reserve(NewLines.Num())
741 Перебор — for (const FString& NewLine : NewLines)
743   Объявляет — FDMTextLine& Line = Lines.AddDefaulted_GetRef();
744   Записывает в Line.Line значение NewLine
745   Записывает в Line.Widget значение CreateTextWidget(FText::FromString(NewLine))
748 Записывает в bRecalculateTextSize значение true
749 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876169"></a>

## UDMRenderTargetTextRenderer::CreateTextWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 752 · function

```
TSharedRef<STextBlock> UDMRenderTargetTextRenderer::CreateTextWidget(const FText & InText) const
```

AST · строки 752–771

```
754 Возвращает SNew(STextBlock) .Font(FontInfo) .Text(InText) .LineHeightPercentage(LineHeight) .ColorAndOpacity(TextColor) .HighlightColor(bHasHighlight ? HighlightColor : TAttribute<FLinearColor>()) .ShadowColorAndOpacity(bHasShadow ? ShadowColor : TAttribute<FLinearColor>()) .ShadowOffset(bHasShadow ? ShadowOffset : TAttribute<FVector2D>()) .Justification(Justify) .TransformPolicy(TransformPolicy) .TextFlowDirection(FlowDirection) .TextShapingMethod(ShapingMethod) .StrikeBrush(StrikeBrush.GetPtr<FSlateBrush>()) .Margin(FMargin(PaddingLeft, PaddingTop, PaddingRight, PaddingBottom)) .AutoWrapText(bAutoWrapText) .WrappingPolicy(bAutoWrapText ? WrappingPolicy : TAttribute<ETextWrappingPolicy>()) .WrapTextAt(bAutoWrapText ? WrapTextAt : TAttribute<float>())
```

<a id="sym-876170"></a>

## UDMRenderTargetTextRenderer::CreateWidgetInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 773 · function

```
void UDMRenderTargetTextRenderer::CreateWidgetInstance()
```

AST · строки 773–792

```
775 Объявляет — TSharedRef<SVerticalBox> NewWidget = SNew(SVerticalBox);
777 Перебор — for (FDMTextLine& Line : Lines)
779   Если (!Line.Widget.IsValid())
781     Записывает в Line.Widget значение CreateTextWidget(FText::FromString(Line.Line))
784   Операция — NewWidget->AddSlot() .AutoHeight() [ Line.Widget.ToSharedRef() ]
791 Записывает в Widget значение NewWidget
```

<a id="sym-876171"></a>

## UDMRenderTargetTextRenderer::SetCustomTextureSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 794 · function

```
void UDMRenderTargetTextRenderer::SetCustomTextureSize()
```

AST · строки 794–813

```
796 Объявляет — UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue();
798 Если (!RenderTargetValue)
800   Завершает вызов без значения
803 Если (!Widget.IsValid())
805   Завершает вызов без значения
808 Вызывает Widget->SlatePrepass(1.f)
809 Объявляет — const FVector2D Size = Widget->GetDesiredSize();
811 Вызывает RenderTargetValue->SetTextureSize(FIntPoint(FMath::CeilToInt32(Size.X), FMath::CeilToInt32(Size.Y)))
812 Вызывает RenderTargetValue->FlushCreateRenderTarget()
```

<a id="sym-876172"></a>

## UDMRenderTargetTextRenderer::UpdateRenderTarget_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.cpp, строка 815 · function

```
void UDMRenderTargetTextRenderer::UpdateRenderTarget_Internal()
```

AST · строки 815–831

```
817 Если (Text.IsEmpty())
819   Завершает вызов без значения
822 Вызывает UpdateTextLines()
823 Вызывает CreateWidgetInstance()
825 Если (bOverrideRenderTargetSize && bRecalculateTextSize)
827   Вызывает SetCustomTextureSize()
830 Вызывает Super::UpdateRenderTarget_Internal()
```

<a id="sym-876173"></a>

## UDMRenderTargetUMGWidgetRenderer::UDMRenderTargetUMGWidgetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 14 · function

```
UDMRenderTargetUMGWidgetRenderer::UDMRenderTargetUMGWidgetRenderer()
```

AST · строки 14–19

```
16 Ветка препроцессора — #if WITH_EDITOR
17   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMRenderTargetUMGWidgetRenderer, WidgetClass))
```

<a id="sym-876174"></a>

## UDMRenderTargetUMGWidgetRenderer::SetWidgetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 21 · function

```
void UDMRenderTargetUMGWidgetRenderer::SetWidgetClass(TSubclassOf<UWidget> InWidgetClass)
```

AST · строки 21–31

```
23 Если (InWidgetClass == WidgetClass)
25   Завершает вызов без значения
28 Записывает в WidgetClass значение InWidgetClass
29 Вызывает CreateWidgetInstance()
30 Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876175"></a>

## UDMRenderTargetUMGWidgetRenderer::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 34 · function

```
void UDMRenderTargetUMGWidgetRenderer::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 34–38

```
36 Объявляет — UDMRenderTargetUMGWidgetRenderer* OtherUMGRenderer = CastChecked<UDMRenderTargetUMGWidgetRenderer>(InOther);
37 Вызывает SetWidgetClass(OtherUMGRenderer->GetWidgetClass())
```

<a id="sym-876176"></a>

## UDMRenderTargetUMGWidgetRenderer::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 40 · function

```
TSharedPtr<FJsonValue> UDMRenderTargetUMGWidgetRenderer::JsonSerialize() const
```

AST · строки 40–43

```
42 Возвращает FDMJsonUtils::Serialize(WidgetClass.Get())
```

<a id="sym-876177"></a>

## UDMRenderTargetUMGWidgetRenderer::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 45 · function

```
bool UDMRenderTargetUMGWidgetRenderer::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 45–56

```
47 Объявляет — TSubclassOf<UWidget> WidgetClassJson;
49 Если (FDMJsonUtils::Deserialize(InJsonValue, WidgetClassJson))
51   Вызывает SetWidgetClass(WidgetClassJson)
52   Возвращает true
55 Возвращает false
```

<a id="sym-876178"></a>

## UDMRenderTargetUMGWidgetRenderer::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 58 · function

```
FText UDMRenderTargetUMGWidgetRenderer::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "UMGWidget", "UMG Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("UMGWidget", "UMG Widget")
```

<a id="sym-876179"></a>

## UDMRenderTargetUMGWidgetRenderer::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 63 · function

```
void UDMRenderTargetUMGWidgetRenderer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 63–74

```
65 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
67 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetMemberPropertyName();
69 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMRenderTargetUMGWidgetRenderer, WidgetClass))
71   Вызывает CreateWidgetInstance()
72   Вызывает AsyncUpdateRenderTarget()
```

<a id="sym-876180"></a>

## UDMRenderTargetUMGWidgetRenderer::CreateWidgetInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.cpp, строка 77 · function

```
void UDMRenderTargetUMGWidgetRenderer::CreateWidgetInstance()
```

AST · строки 77–88

```
79 Объявляет — UClass* WidgetClassLocal = WidgetClass.Get();
81 Если (!WidgetClassLocal)
83   Завершает вызов без значения
86 Записывает в WidgetInstance значение NewObject<UWidget>(this, WidgetClassLocal, NAME_None, RF_Transient)
87 Записывает в Widget значение WidgetInstance->TakeWidget()
```

<a id="sym-876181"></a>

## UDMRenderTargetWidgetRendererBase::UDMRenderTargetWidgetRendererBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.cpp, строка 14 · function

```
UDMRenderTargetWidgetRendererBase::UDMRenderTargetWidgetRendererBase()
```

AST · строки 14–19

```
16 Записывает в WidgetRenderer значение MakeShared<FWidgetRenderer>(/* Gamma correction */ false)
17 Вызывает WidgetRenderer->SetIsPrepassNeeded(true)
18 Вызывает WidgetRenderer->SetShouldClearTarget(true)
```

<a id="sym-876182"></a>

## UDMRenderTargetWidgetRendererBase::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.cpp, строка 22 · function

```
FText UDMRenderTargetWidgetRendererBase::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "Widget", "Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("Widget", "Widget")
```

<a id="sym-876183"></a>

## UDMRenderTargetWidgetRendererBase::UpdateRenderTarget_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.cpp, строка 28 · function

```
void UDMRenderTargetWidgetRendererBase::UpdateRenderTarget_Internal()
```

AST · строки 28–62

```
30 Объявляет — UDMMaterialValueRenderTarget* RenderTargetValue = GetRenderTargetValue();
32 Если (!RenderTargetValue)
34   Завершает вызов без значения
37 Вызывает RenderTargetValue->EnsureRenderTarget(/* Async */ false)
39 Объявляет — UTextureRenderTarget2D* RenderTarget = RenderTargetValue->GetRenderTarget();
41 Если (!RenderTarget)
43   Завершает вызов без значения
46 Если (!Widget.IsValid())
48   Вызывает CreateWidgetInstance()
50   Если (!Widget.IsValid())
52     Завершает вызов без значения
56 Вызывает WidgetRenderer->DrawWidget( RenderTarget, Widget.ToSharedRef(), {(double)RenderTarget->SizeX, (double)RenderTarget->SizeY}, /* Delta Time */ 0.f )
```

<a id="sym-876184"></a>

## FDMComponentPath::FDMComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 6 · function

```
FDMComponentPath::FDMComponentPath(FStringView InPath)
```

Выполняет присваивание Path из InPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6–9

```
8 Записывает в Path значение InPath
```

<a id="sym-876185"></a>

## FDMComponentPath::FDMComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 11 · function

```
FDMComponentPath::FDMComponentPath(const FString & InPathString)
```

AST · строки 11–14

```
12 Инициализирует — : FDMComponentPath(FStringView(InPathString))
13 Пустое тело функции.
```

<a id="sym-876186"></a>

## FDMComponentPath::GetFirstSegment

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 16 · function

```
FDMComponentPathSegment FDMComponentPath::GetFirstSegment()
```

AST · строки 16–64

```
18 Объявляет — FStringView PathSegment = Path;
19 Объявляет — FDMComponentPathSegment Segment(/* Token */ PathSegment, /* Parameter */ PathSegment.Left(0));
21 Объявляет — int32 TokenLength = INDEX_NONE;
23 Если (PathSegment.FindChar(Separator, TokenLength))
25   Вызывает PathSegment.LeftInline(TokenLength)
26   Вызывает Path.RightChopInline(TokenLength + 1)
28 Иначе
30   Вызывает Path.LeftInline(0)
33 Записывает в Segment.Token значение PathSegment
35 Если (Segment.Token[Segment.Token.Len() - 1] != ParameterClose)
37   Возвращает Segment
40 Вызывает Segment.Token.LeftChopInline(1)
42 Объявляет — int32 OpenPosition = INDEX_NONE;
44 Если (!Segment.Token.FindChar(ParameterOpen, OpenPosition))
46   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Malformed component path: %ls", PathSegment.GetData())
47   Возвращает Segment
50 Записывает в Segment.Parameter значение Segment.Token.Mid(OpenPosition + 1)
51 Вызывает Segment.Token.LeftInline(OpenPosition)
53 Если (Segment.Token.IsEmpty())
55   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Malformed component path token: %ls", PathSegment.GetData())
58 Если (Segment.Parameter.IsEmpty())
60   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Malformed component path parameter: %ls", PathSegment.GetData())
63 Возвращает Segment
```

<a id="sym-876187"></a>

## FDMComponentPathSegment::FDMComponentPathSegment

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 66 · function

```
FDMComponentPathSegment::FDMComponentPathSegment(FStringView InToken,FStringView InParameter)
```

AST · строки 66–70

```
67 Инициализирует — : Token(InToken) , Parameter(InParameter)
69 Пустое тело функции.
```

<a id="sym-876188"></a>

## FDMComponentPath::IsLeaf

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 72 · function

```
bool FDMComponentPath::IsLeaf() const
```

Возвращает результат Path.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Path.IsEmpty()
```

<a id="sym-876189"></a>

## FDMComponentPathSegment::HasParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 77 · function

```
bool FDMComponentPathSegment::HasParameter() const
```

AST · строки 77–80

```
79 Возвращает Parameter.Len() > 0
```

<a id="sym-876190"></a>

## FDMComponentPathSegment::GetParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 82 · function

```
bool FDMComponentPathSegment::GetParameter(int32 & OutParameter) const
```

AST · строки 82–120

```
84 Если (Parameter.IsEmpty())
86   Возвращает false
101 Объявляет — constexpr TCHAR Zero = '0';
102 Объявляет — constexpr TCHAR Nine = '9';
103 Объявляет — int32 Multiplier = 1;
104 Объявляет — int32 Value = 0;
106 Цикл — for (int32 Index = Parameter.Len() - 1; Index >= 0; --Index)
108   Если (Parameter[Index] < Zero || Parameter[Index] > Nine)
110     Возвращает false
113   Обновляет Value операцией += с static_cast<int32>(Parameter[Index] - Zero) * Multiplier
114   Обновляет Multiplier операцией *= с 10
117 Записывает в OutParameter значение Value
119 Возвращает true
```

<a id="sym-876191"></a>

## FDMComponentPathSegment::GetParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMComponentPath.cpp, строка 122 · function

```
bool FDMComponentPathSegment::GetParameter(FString & OutParameter) const
```

AST · строки 122–131

```
124 Если (Parameter.IsEmpty())
126   Возвращает false
129 Записывает в OutParameter значение FString::ConstructFromPtrSize(Parameter.GetData(), Parameter.Len())
130 Возвращает true
```

<a id="sym-876192"></a>

## UE::DynamicMaterial::ForEachMaterialPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMDefs.cpp, строка 10 · function

```
void UE::DynamicMaterial::ForEachMaterialPropertyType(TFunctionRef<EDMIterationResult (EDMMaterialPropertyType InType)> InCallable,EDMMaterialPropertyType InStart,EDMMaterialPropertyType InEnd)
```

Границы Ctags · строки 10–22

```
13 Цикл — for (uint8 PropertyIndex = static_cast<uint8>(InStart); PropertyIndex <= static_cast<uint8>(InEnd); ++PropertyIndex)
15   Объявляет — const EDMMaterialPropertyType Property = static_cast<EDMMaterialPropertyType>(PropertyIndex);
17   Если (InCallable(Property) == EDMIterationResult::Break)
19     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-876193"></a>

## UDMValueDefinitionLibrary::GetTypeForFloatCount

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 132 · function

```
const FDMValueDefinition & UDMValueDefinitionLibrary::GetTypeForFloatCount(uint8 Enum)
```

Границы Ctags · строки 132–154

```
134 Объявляет — using namespace UE::MaterialDesigner::Private;
136 Выбор ветви — switch (Enum)
138   Ветка 1
139     Возвращает TypeDefinitions[EDMValueType::VT_Float1]
141   Ветка 2
142     Возвращает TypeDefinitions[EDMValueType::VT_Float2]
144   Ветка 3
145     Возвращает TypeDefinitions[EDMValueType::VT_Float3_RGB]
147   Ветка 4
148     Возвращает TypeDefinitions[EDMValueType::VT_Float4_RGBA]
150   Ветка default
151     Вызывает checkNoEntry()
152     Возвращает TypeDefinitions[EDMValueType::VT_None]
```

<a id="sym-876194"></a>

## UDMValueDefinitionLibrary::GetTypeForFloatCount

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 156 · function

```
const FDMValueDefinition & UDMValueDefinitionLibrary::GetTypeForFloatCount(int32 Enum)
```

Границы Ctags · строки 156–159

```
158 Возвращает GetTypeForFloatCount(static_cast<uint8>(Enum))
```

<a id="sym-876195"></a>

## UDMValueDefinitionLibrary::AreTypesCompatible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 161 · function

```
bool UDMValueDefinitionLibrary::AreTypesCompatible(EDMValueType InA,EDMValueType InB,int32 InAChannel,int32 BChannel)
```

AST · строки 161–237

```
163 Объявляет — using namespace UE::MaterialDesigner::Private;
166 Объявляет — const FDMValueDefinition* TypeA = &TypeDefinitions[InA];
167 Объявляет — const FDMValueDefinition* TypeB = &TypeDefinitions[InB];
169 Если (InAChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
171   Объявляет — const int32 Count = !!(InAChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL) + !!(InAChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL) + !!(InAChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL) + !!(InAChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL);
177   Выбор ветви — switch (Count)
179     Ветка default
180       Выходит из ближайшего цикла или switch — break;
182     Ветка 1
183       Записывает в TypeA значение &TypeDefinitions[EDMValueType::VT_Float1]
184       Выходит из ближайшего цикла или switch — break;
186     Ветка 2
187       Записывает в TypeA значение &TypeDefinitions[EDMValueType::VT_Float2]
188       Выходит из ближайшего цикла или switch — break;
190     Ветка 3
191       Записывает в TypeA значение &TypeDefinitions[EDMValueType::VT_Float3_RGB]
192       Выходит из ближайшего цикла или switch — break;
194     Ветка 4
195       Записывает в TypeA значение &TypeDefinitions[EDMValueType::VT_Float4_RGBA]
196       Выходит из ближайшего цикла или switch — break;
200 Если (BChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
202   Объявляет — const int32 Count = !!(BChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL) + !!(BChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL) + !!(BChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL) + !!(BChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL);
208   Выбор ветви — switch (Count)
210     Ветка default
211       Выходит из ближайшего цикла или switch — break;
213     Ветка 1
214       Записывает в TypeB значение &TypeDefinitions[EDMValueType::VT_Float1]
215       Выходит из ближайшего цикла или switch — break;
217     Ветка 2
218       Записывает в TypeB значение &TypeDefinitions[EDMValueType::VT_Float2]
219       Выходит из ближайшего цикла или switch — break;
221     Ветка 3
222       Записывает в TypeB значение &TypeDefinitions[EDMValueType::VT_Float3_RGB]
223       Выходит из ближайшего цикла или switch — break;
225     Ветка 4
226       Записывает в TypeB значение &TypeDefinitions[EDMValueType::VT_Float4_RGBA]
227       Выходит из ближайшего цикла или switch — break;
231 Если (TypeA->IsFloatType() && TypeB->IsFloatType())
233   Возвращает true
236 Возвращает TypeA->GetType() == TypeB->GetType()
```

<a id="sym-876196"></a>

## FDMValueDefinition::IsFloatType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 239 · function

```
bool FDMValueDefinition::IsFloatType() const
```

AST · строки 239–242

```
241 Возвращает FloatCount > 0 || Type == EDMValueType::VT_Float_Any
```

<a id="sym-876197"></a>

## FDMValueDefinition::IsFloat3Type

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 244 · function

```
bool FDMValueDefinition::IsFloat3Type() const
```

Результат определяет оператор == для левого операнда FloatCount и правого операнда 3.

AST · строки 244–247

```
246 Возвращает FloatCount == 3
```

<a id="sym-876198"></a>

## FDMValueDefinition::GetChannelName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 249 · function

```
const FText & FDMValueDefinition::GetChannelName(int32 InChannel) const
```

Границы Ctags · строки 249–266

```
251 Если (InChannel == FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
253   Объявляет — static const FText WholeChannel = LOCTEXT("WholeChannel", "Whole");
254   Возвращает WholeChannel
257 Обновляет InChannel операцией -= с FDMMaterialStageConnectorChannel::FIRST_CHANNEL
259 Если (ChannelNames.IsValidIndex(InChannel))
261   Возвращает ChannelNames[InChannel]
264 Объявляет — static const FText Error = LOCTEXT("Error", "Error");
265 Возвращает Error
```

<a id="sym-876199"></a>

## UDMValueDefinitionLibrary::GetValueTypes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 268 · function

```
const TArray<EDMValueType> & UDMValueDefinitionLibrary::GetValueTypes()
```

Границы Ctags · строки 268–273

```
270 Объявляет — using namespace UE::MaterialDesigner::Private;
272 Возвращает TypeList
```

<a id="sym-876200"></a>

## UDMValueDefinitionLibrary::GetValueDefinition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 275 · function

```
const FDMValueDefinition & UDMValueDefinitionLibrary::GetValueDefinition(EDMValueType InValueType)
```

Границы Ctags · строки 275–280

```
277 Объявляет — using namespace UE::MaterialDesigner::Private;
279 Возвращает TypeDefinitions[InValueType]
```

<a id="sym-876201"></a>

## UDMValueDefinitionLibrary::GetValueIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DMValueDefinition.cpp, строка 283 · function

```
FSlateIcon UDMValueDefinitionLibrary::GetValueIcon(EDMValueType InType)
```

AST · строки 283–296

```
285 Объявляет — using namespace UE::MaterialDesigner::Private;
287 Если (UClass* ValueClass = TypeDefinitions[InType].GetValueClass())
289   Если (UDMMaterialValue* ValueCDO = ValueClass->GetDefaultObject<UDMMaterialValue>())
291     Возвращает ValueCDO->GetComponentIcon()
295 Возвращает GetDefault<UDMMaterialComponent>()->GetComponentIcon()
```

<a id="sym-876202"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DynamicMaterialModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogDynamicMaterial)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-876203"></a>

## FDynamicMaterialModule::IsMaterialExportEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DynamicMaterialModule.cpp, строка 19 · function

```
bool FDynamicMaterialModule::IsMaterialExportEnabled()
```

Возвращает результат CVarExportMaterials.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает CVarExportMaterials.GetValueOnAnyThread()
```

<a id="sym-876204"></a>

## FDynamicMaterialModule::AreUObjectsSafe

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DynamicMaterialModule.cpp, строка 24 · function

```
bool FDynamicMaterialModule::AreUObjectsSafe()
```

AST · строки 24–27

```
26 Возвращает UObjectInitialized() && !IsEngineExitRequested()
```

<a id="sym-876205"></a>

## FDynamicMaterialModule::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/DynamicMaterialModule.cpp, строка 29 · function

```
FDynamicMaterialModule & FDynamicMaterialModule::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked<FDynamicMaterialModule>("DynamicMaterial")
```

<a id="sym-876206"></a>

## UDynamicMaterialInstance::GetMaterialTypeTag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 29 · function

```
FString UDynamicMaterialInstance::GetMaterialTypeTag(const FAssetData & InAssetData)
```

AST · строки 29–44

```
31 Объявляет — using namespace UE::DynamicMaterial::Private;
33 Если (InAssetData.GetClass(EResolveClass::Yes) != UDynamicMaterialInstance::StaticClass())
35   Возвращает TEXT("")
38 Если (!InAssetData.TagsAndValues.Contains(ModelType))
40   Возвращает TEXT("")
43 Возвращает InAssetData.TagsAndValues.FindTag(ModelType).AsString()
```

<a id="sym-876207"></a>

## UDynamicMaterialInstance::UDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 47 · function

```
UDynamicMaterialInstance::UDynamicMaterialInstance()
```

AST · строки 47–52

```
49 Записывает в MaterialModelBase значение nullptr
51 Записывает в bOutputTranslucentVelocity значение true
```

<a id="sym-876208"></a>

## UDynamicMaterialInstance::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 54 · function

```
UDynamicMaterialModelBase * UDynamicMaterialInstance::GetMaterialModelBase() const
```

AST · строки 54–57

```
56 Возвращает MaterialModelBase
```

<a id="sym-876209"></a>

## UDynamicMaterialInstance::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 59 · function

```
UDynamicMaterialModel * UDynamicMaterialInstance::GetMaterialModel() const
```

AST · строки 59–67

```
61 Если (IsValid(MaterialModelBase))
63   Возвращает MaterialModelBase->ResolveMaterialModel()
66 Возвращает nullptr
```

<a id="sym-876210"></a>

## UDynamicMaterialInstance::GetAssetRegistryTags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 69 · function

```
void UDynamicMaterialInstance::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 69–94

```
71 Вызывает Super::GetAssetRegistryTags(Context)
73 Объявляет — using namespace UE::DynamicMaterial::Private;
75 Если (MaterialModelBase)
77   Если (MaterialModelBase->IsA<UDynamicMaterialModel>())
79     Вызывает Context.AddTag(FAssetRegistryTag( ModelType, ModelTypeTag_Material, FAssetRegistryTag::TT_Alphabetical ))
85   Иначе
85     Если (MaterialModelBase->IsA<UDynamicMaterialModelDynamic>())
87       Вызывает Context.AddTag(FAssetRegistryTag( ModelType, ModelTypeTag_Instance, FAssetRegistryTag::TT_Alphabetical ))
```

<a id="sym-876211"></a>

## UDynamicMaterialInstance::GetAssetRegistryTagMetadata

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 97 · function

```
void UDynamicMaterialInstance::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 97–110

```
99 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
101 Объявляет — using namespace UE::DynamicMaterial::Private;
103 Вызывает OutMetadata.Add( ModelType, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("ModelType", "Model Type")) .SetTooltip(LOCTEXT("ModelTypeToolTip", "The type of Model used in this Material")) .SetImportantValue(TEXT("0")) )
```

<a id="sym-876212"></a>

## UDynamicMaterialInstance::SetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 112 · function

```
void UDynamicMaterialInstance::SetMaterialModel(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 112–120

```
114 Записывает в MaterialModelBase значение InMaterialModel
116 Если (InMaterialModel)
118   Вызывает InMaterialModel->Rename(*InMaterialModel->GetName(), this, UE::DynamicMaterial::RenameFlags)
```

<a id="sym-876213"></a>

## UDynamicMaterialInstance::InitializeMIDPublic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 122 · function

```
void UDynamicMaterialInstance::InitializeMIDPublic()
```

AST · строки 122–132

```
124 Вызывает check(MaterialModelBase)
126 Объявляет — UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel();
127 Вызывает check(MaterialModel)
129 Вызывает SetParentInternal(MaterialModel->GetGeneratedMaterial(), false)
130 Вызывает ClearParameterValues()
131 Вызывает UpdateCachedData()
```

<a id="sym-876214"></a>

## UDynamicMaterialInstance::PostDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 134 · function

```
void UDynamicMaterialInstance::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 134–154

```
136 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
138 Если (MaterialModelBase)
140   Вызывает MaterialModelBase->SetDynamicMaterialInstance(this)
142   Если (UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel())
144     Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = MaterialModel->GetEditorOnlyData())
146       Вызывает ModelEditorOnlyData->RequestMaterialBuild( bInDuplicateForPIE ? EDMBuildRequestType::Immediate : EDMBuildRequestType::Async )
```

<a id="sym-876215"></a>

## UDynamicMaterialInstance::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 156 · function

```
void UDynamicMaterialInstance::PostEditImport()
```

AST · строки 156–172

```
158 Вызывает Super::PostEditImport()
160 Если (MaterialModelBase)
162   Вызывает MaterialModelBase->SetDynamicMaterialInstance(this)
164   Если (UDynamicMaterialModel* MaterialModel = MaterialModelBase->ResolveMaterialModel())
166     Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = MaterialModel->GetEditorOnlyData())
168       Вызывает ModelEditorOnlyData->RequestMaterialBuild()
```

<a id="sym-876216"></a>

## UDynamicMaterialInstance::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Material/DynamicMaterialInstance.cpp, строка 174 · function

```
void UDynamicMaterialInstance::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 174–182

```
176 Если (MaterialModelBase != InMaterialModel)
178   Завершает вызов без значения
181 Вызывает InitializeMIDPublic()
```

<a id="sym-876217"></a>

## UDynamicMaterialModel::UDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 86 · function

```
UDynamicMaterialModel::UDynamicMaterialModel()
```

AST · строки 86–157

```
88 Записывает в DynamicMaterialInstance значение nullptr
90 Ветка препроцессора — #if WITH_EDITOR
91   Записывает в EditorOnlyDataSI значение nullptr
94 Объявляет — auto AddFloatParameter = [this](TObjectPtr<UDMMaterialValue>& InValuePtr, FName InPropertyName, FName InParameterName, float InDefaultValue = 1.f, bool bInSetRange = false) { UDMMaterialValueFloat1* Property = CreateDefaultSubobject<UDMMaterialValueFloat1>(InPropertyName); Property->CachedParameterName = InParameterName; InValuePtr = Property; #if WITH_EDITOR Property->SetDefaultValue(InDefaultValue); Property->ApplyDefaultValue(); if (bInSetRange) { Property->SetValueRange({0.f, 1.f}); } #endif UDMMaterialParameter* Parameter = CreateDefaultSubobject<UDMMaterialParameter>(FName(*(InParameterName.GetPlainNameString() + TEXT("Parameter")))); Parameter->ParameterName = InParameterName; Property->Parameter = Parameter; ParameterMap.Add(InParameterName, Parameter); };
117 Объявляет — auto AddVector2Parameter = [this](TObjectPtr<UDMMaterialValue>& InValuePtr, FName InPropertyName, FName InParameterName, const FVector2D& InDefaultValue) { UDMMaterialValueFloat2* Property = CreateDefaultSubobject<UDMMaterialValueFloat2>(InPropertyName); Property->CachedParameterName = InParameterName; InValuePtr = Property; #if WITH_EDITOR Property->SetDefaultValue(InDefaultValue); Property->ApplyDefaultValue(); #endif UDMMaterialParameter* Parameter = CreateDefaultSubobject<UDMMaterialParameter>(FName(*(InParameterName.GetPlainNameString() + TEXT("Parameter")))); Parameter->ParameterName = InParameterName; Property->Parameter = Parameter; ParameterMap.Add(InParameterName, Parameter); };
135 Объявляет — FDMUpdateGuard Guard;
137 Вызывает AddFloatParameter(GlobalBaseColorParameterValue, GlobalBaseColorValueName, GlobalBaseColorParameterName)
138 Вызывает AddFloatParameter(GlobalEmissiveColorParameterValue, GlobalEmissiveColorValueName, GlobalEmissiveColorParameterName)
139 Вызывает AddFloatParameter(GlobalOpacityParameterValue, GlobalOpacityValueName, GlobalOpacityParameterName, 1.f, /* Set Range */ true)
140 Вызывает AddFloatParameter(GlobalMetallicParameterValue, GlobalMetallicValueName, GlobalMetallicParameterName)
141 Вызывает AddFloatParameter(GlobalSpecularParameterValue, GlobalSpecularValueName, GlobalSpecularParameterName)
142 Вызывает AddFloatParameter(GlobalRoughnessParameterValue, GlobalRoughnessValueName, GlobalRoughnessParameterName)
143 Вызывает AddFloatParameter(GlobalNormalParameterValue, GlobalNormalValueName, GlobalNormalParameterName)
144 Вызывает AddFloatParameter(GlobalAnisotropyParameterValue, GlobalAnisotropyValueName, GlobalAnisotropyParameterName)
145 Вызывает AddFloatParameter(GlobalWorldPositionOffsetParameterValue, GlobalWorldPositionOffsetValueName, GlobalWorldPositionOffsetParameterName)
146 Вызывает AddFloatParameter(GlobalAmbientOcclusionParameterValue, GlobalAmbientOcclusionValueName, GlobalAmbientOcclusionParameterName)
147 Вызывает AddFloatParameter(GlobalTangentParameterValue, GlobalTangentValueName, GlobalTangentParameterName)
148 Вызывает AddFloatParameter(GlobalRefractionParameterValue, GlobalRefractionValueName, GlobalRefractionParameterName)
149 Вызывает AddFloatParameter(GlobalPixelDepthOffsetParameterValue, GlobalPixelDepthOffsetValueName, GlobalPixelDepthOffsetParameterName)
150 Вызывает AddFloatParameter(GlobalDisplacementParameterValue, GlobalDisplacementValueName, GlobalDisplacementParameterName)
151 Вызывает AddFloatParameter(GlobalSubsurfaceColorParameterValue, GlobalSubsurfaceColorValueName, GlobalSubsurfaceColorParameterName)
152 Вызывает AddFloatParameter(GlobalSurfaceThicknessParameterValue, GlobalSurfaceThicknessValueName, GlobalSurfaceThicknessParameterName)
154 Вызывает AddVector2Parameter(GlobalOffsetParameterValue, GlobalOffsetValueName, GlobalOffsetParameterName, FVector2D::ZeroVector)
155 Вызывает AddVector2Parameter(GlobalTilingParameterValue, GlobalTilingValueName, GlobalTilingParameterName, FVector2D::UnitVector)
156 Вызывает AddFloatParameter(GlobalRotationParameterValue, GlobalRotationValueName, GlobalRotationParameterName, /* Default Value */ 0.f)
```

<a id="sym-876218"></a>

## UDynamicMaterialModel::UDynamicMaterialModel::__anon697fdb590102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 95 · function

```
UDynamicMaterialModel::UDynamicMaterialModel::__anon697fdb590102(TObjectPtr<UDMMaterialValue>& InValuePtr, FName InPropertyName, FName InParameterName, float InDefaultValue = 1.f, bool bInSetRange = false)
```

Лямбда AST · строки 95–115

```
94 Захват лямбды — [this]
96 Объявляет — UDMMaterialValueFloat1* Property = CreateDefaultSubobject<UDMMaterialValueFloat1>(InPropertyName);
97 Записывает в Property->CachedParameterName значение InParameterName
98 Записывает в InValuePtr значение Property
100 Ветка препроцессора — #if WITH_EDITOR
101   Вызывает Property->SetDefaultValue(InDefaultValue)
102   Вызывает Property->ApplyDefaultValue()
104   Если (bInSetRange)
106     Вызывает Property->SetValueRange({0.f, 1.f})
110 Объявляет — UDMMaterialParameter* Parameter = CreateDefaultSubobject<UDMMaterialParameter>(FName(*(InParameterName.GetPlainNameString() + TEXT("Parameter"))));
111 Записывает в Parameter->ParameterName значение InParameterName
112 Записывает в Property->Parameter значение Parameter
114 Вызывает ParameterMap.Add(InParameterName, Parameter)
```

<a id="sym-876219"></a>

## UDynamicMaterialModel::UDynamicMaterialModel::__anon697fdb590202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 118 · function

```
UDynamicMaterialModel::UDynamicMaterialModel::__anon697fdb590202(TObjectPtr<UDMMaterialValue>& InValuePtr, FName InPropertyName, FName InParameterName, const FVector2D& InDefaultValue)
```

Лямбда AST · строки 118–133

```
117 Захват лямбды — [this]
119 Объявляет — UDMMaterialValueFloat2* Property = CreateDefaultSubobject<UDMMaterialValueFloat2>(InPropertyName);
120 Записывает в Property->CachedParameterName значение InParameterName
121 Записывает в InValuePtr значение Property
123 Ветка препроцессора — #if WITH_EDITOR
124   Вызывает Property->SetDefaultValue(InDefaultValue)
125   Вызывает Property->ApplyDefaultValue()
128 Объявляет — UDMMaterialParameter* Parameter = CreateDefaultSubobject<UDMMaterialParameter>(FName(*(InParameterName.GetPlainNameString() + TEXT("Parameter"))));
129 Записывает в Parameter->ParameterName значение InParameterName
130 Записывает в Property->Parameter значение Parameter
132 Вызывает ParameterMap.Add(InParameterName, Parameter)
```

<a id="sym-876220"></a>

## UDynamicMaterialModel::SetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 159 · function

```
void UDynamicMaterialModel::SetDynamicMaterialInstance(UDynamicMaterialInstance * InDynamicMaterialInstance)
```

AST · строки 159–179

```
161 Если (DynamicMaterialInstance == InDynamicMaterialInstance)
163   Завершает вызов без значения
166 Записывает в DynamicMaterialInstance значение InDynamicMaterialInstance
168 Если (InDynamicMaterialInstance)
170   Вызывает ApplyComponents(InDynamicMaterialInstance)
173 Ветка препроцессора — #if WITH_EDITOR
174   Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
176     Вызывает ModelEditorOnlyData->PostEditorDuplicate()
```

<a id="sym-876221"></a>

## UDynamicMaterialModel::GetGlobalOpacityValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 181 · function

```
UDMMaterialValueFloat1 * UDynamicMaterialModel::GetGlobalOpacityValue() const
```

AST · строки 181–184

```
183 Возвращает GetTypedGlobalParameterValue<UDMMaterialValueFloat1>(GlobalOpacityValueName)
```

<a id="sym-876222"></a>

## UDynamicMaterialModel::GetGlobalParameterValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 186 · function

```
UDMMaterialValue * UDynamicMaterialModel::GetGlobalParameterValue(FName InName) const
```

AST · строки 186–211

```
188 Объявляет — using namespace UE::DynamicMaterial::Private;
190 Если (const EDMMaterialPropertyType* MaterialPropertyPtr = ValueNameToMaterialProperty.Find(InName))
192   Возвращает GetGlobalParameterValueForMaterialProperty(*MaterialPropertyPtr)
195 Если (InName == GlobalOffsetValueName)
197   Возвращает GlobalOffsetParameterValue
200 Если (InName == GlobalTilingValueName)
202   Возвращает GlobalTilingParameterValue
205 Если (InName == GlobalRotationValueName)
207   Возвращает GlobalRotationParameterValue
210 Возвращает nullptr
```

<a id="sym-876223"></a>

## UDynamicMaterialModel::IsModelValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 213 · function

```
bool UDynamicMaterialModel::IsModelValid() const
```

AST · строки 213–216

```
215 Возвращает (!HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed) && IsValidChecked(this))
```

<a id="sym-876224"></a>

## UDynamicMaterialModel::GetGlobalParameterValueForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 218 · function

```
UDMMaterialValue * UDynamicMaterialModel::GetGlobalParameterValueForMaterialProperty(EDMMaterialPropertyType InProperty) const
```

AST · строки 218–273

```
220 Выбор ветви — switch (InProperty)
222   Ветка EDMMaterialPropertyType::BaseColor
223     Возвращает GlobalBaseColorParameterValue
225   Ветка EDMMaterialPropertyType::EmissiveColor
226     Возвращает GlobalEmissiveColorParameterValue
228   Ветка EDMMaterialPropertyType::Opacity
229     Возвращает GlobalOpacityParameterValue
231   Ветка EDMMaterialPropertyType::Metallic
232     Возвращает GlobalMetallicParameterValue
234   Ветка EDMMaterialPropertyType::Specular
235     Возвращает GlobalSpecularParameterValue
237   Ветка EDMMaterialPropertyType::Roughness
238     Возвращает GlobalRoughnessParameterValue
240   Ветка EDMMaterialPropertyType::Anisotropy
241     Возвращает GlobalAnisotropyParameterValue
243   Ветка EDMMaterialPropertyType::Normal
244     Возвращает GlobalNormalParameterValue
246   Ветка EDMMaterialPropertyType::WorldPositionOffset
247     Возвращает GlobalWorldPositionOffsetParameterValue
249   Ветка EDMMaterialPropertyType::AmbientOcclusion
250     Возвращает GlobalAmbientOcclusionParameterValue
252   Ветка EDMMaterialPropertyType::Refraction
253     Возвращает GlobalRefractionParameterValue
255   Ветка EDMMaterialPropertyType::Tangent
256     Возвращает GlobalTangentParameterValue
258   Ветка EDMMaterialPropertyType::PixelDepthOffset
259     Возвращает GlobalPixelDepthOffsetParameterValue
261   Ветка EDMMaterialPropertyType::Displacement
262     Возвращает GlobalDisplacementParameterValue
264   Ветка EDMMaterialPropertyType::SubsurfaceColor
265     Возвращает GlobalSubsurfaceColorParameterValue
267   Ветка EDMMaterialPropertyType::SurfaceThickness
268     Возвращает GlobalSurfaceThicknessParameterValue
270   Ветка default
271     Возвращает nullptr
```

<a id="sym-876225"></a>

## UDynamicMaterialModel::ForEachGlobalParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 275 · function

```
void UDynamicMaterialModel::ForEachGlobalParameter(TFunctionRef<void (UDMMaterialValue * InGlobalParameterValue)> InCallable)
```

AST · строки 275–296

```
277 Вызывает InCallable(GlobalBaseColorParameterValue)
278 Вызывает InCallable(GlobalEmissiveColorParameterValue)
279 Вызывает InCallable(GlobalOpacityParameterValue)
280 Вызывает InCallable(GlobalMetallicParameterValue)
281 Вызывает InCallable(GlobalSpecularParameterValue)
282 Вызывает InCallable(GlobalRoughnessParameterValue)
283 Вызывает InCallable(GlobalAnisotropyParameterValue)
284 Вызывает InCallable(GlobalNormalParameterValue)
285 Вызывает InCallable(GlobalWorldPositionOffsetParameterValue)
286 Вызывает InCallable(GlobalAmbientOcclusionParameterValue)
287 Вызывает InCallable(GlobalRefractionParameterValue)
288 Вызывает InCallable(GlobalTangentParameterValue)
289 Вызывает InCallable(GlobalPixelDepthOffsetParameterValue)
290 Вызывает InCallable(GlobalDisplacementParameterValue)
291 Вызывает InCallable(GlobalSubsurfaceColorParameterValue)
292 Вызывает InCallable(GlobalSurfaceThicknessParameterValue)
293 Вызывает InCallable(GlobalOffsetParameterValue)
294 Вызывает InCallable(GlobalTilingParameterValue)
295 Вызывает InCallable(GlobalRotationParameterValue)
```

<a id="sym-876226"></a>

## UDynamicMaterialModel::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 298 · function

```
UDMMaterialComponent * UDynamicMaterialModel::GetComponentByPath(const FString & InPath) const
```

AST · строки 298–302

```
300 Объявляет — FDMComponentPath Path(InPath);
301 Возвращает GetComponentByPath(Path)
```

<a id="sym-876227"></a>

## UDynamicMaterialModel::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 304 · function

```
UDMMaterialComponent * UDynamicMaterialModel::GetComponentByPath(FDMComponentPath & InPath) const
```

AST · строки 304–353

```
306 Если (InPath.IsLeaf())
308   Возвращает nullptr
311 Объявляет — const FDMComponentPathSegment FirstComponent = InPath.GetFirstSegment();
313 Если (FirstComponent.GetToken() == ValuesPathToken)
315   Объявляет — int32 ValueIndex;
317   Если (FirstComponent.GetParameter(ValueIndex))
319     Если (Values.IsValidIndex(ValueIndex))
321       Возвращает Values[ValueIndex]->GetComponentByPath(InPath)
325   Возвращает nullptr
328 Если (FirstComponent.GetToken() == ParametersPathToken)
330   Объявляет — FString ParameterStr;
332   Если (FirstComponent.GetParameter(ParameterStr))
334     Объявляет — const FName ParameterName = FName(*ParameterStr);
336     Если (const TWeakObjectPtr<UDMMaterialParameter>* ParameterPtr = ParameterMap.Find(ParameterName))
338       Возвращает (*ParameterPtr)->GetComponentByPath(InPath)
342   Возвращает nullptr
345 Ветка препроцессора — #if WITH_EDITOR
346   Если (IDynamicMaterialModelEditorOnlyDataInterface* EditorOnlyData = GetEditorOnlyData())
348     Возвращает EditorOnlyData->GetSubComponentByPath(InPath, FirstComponent)
352 Возвращает nullptr
```

<a id="sym-876228"></a>

## UDynamicMaterialModel::GetValueByName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 355 · function

```
UDMMaterialValue * UDynamicMaterialModel::GetValueByName(FName InName) const
```

AST · строки 355–366

```
357 Перебор — for (UDMMaterialValue* Value : Values)
359   Если (Value->GetParameter() && Value->GetParameter()->GetParameterName() == InName)
361     Возвращает Value
365 Возвращает nullptr
```

<a id="sym-876229"></a>

## UDynamicMaterialModel::BP_GetEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 369 · function

```
TScriptInterface<IDynamicMaterialModelEditorOnlyDataInterface> UDynamicMaterialModel::BP_GetEditorOnlyData() const
```

AST · строки 369–375

```
371 Объявляет — TScriptInterface<IDynamicMaterialModelEditorOnlyDataInterface> Interface;
372 Вызывает Interface.SetObject(EditorOnlyDataSI)
374 Возвращает Interface
```

<a id="sym-876230"></a>

## UDynamicMaterialModel::GetEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 377 · function

```
IDynamicMaterialModelEditorOnlyDataInterface * UDynamicMaterialModel::GetEditorOnlyData() const
```

AST · строки 377–380

```
379 Возвращает Cast<IDynamicMaterialModelEditorOnlyDataInterface>(EditorOnlyDataSI)
```

<a id="sym-876231"></a>

## UDynamicMaterialModel::AddValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 382 · function

```
UDMMaterialValue * UDynamicMaterialModel::AddValue(TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 382–393

```
384 Объявляет — UDMMaterialValue* NewValue = UDMMaterialValue::CreateMaterialValue(this, TEXT(""), InValueClass, false);
385 Вызывает Values.Add(NewValue)
387 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
389   Вызывает ModelEditorOnlyData->OnValueListUpdate()
392 Возвращает NewValue
```

<a id="sym-876232"></a>

## UDynamicMaterialModel::AddRuntimeComponentReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 395 · function

```
void UDynamicMaterialModel::AddRuntimeComponentReference(UDMMaterialComponent * InValue)
```

Передаёт управление RuntimeComponents.Add с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает RuntimeComponents.Add(InValue)
```

<a id="sym-876233"></a>

## UDynamicMaterialModel::RemoveRuntimeComponentReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 400 · function

```
void UDynamicMaterialModel::RemoveRuntimeComponentReference(UDMMaterialComponent * InValue)
```

Передаёт управление RuntimeComponents.Remove с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает RuntimeComponents.Remove(InValue)
```

<a id="sym-876234"></a>

## UDynamicMaterialModel::RemoveValueByParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 405 · function

```
void UDynamicMaterialModel::RemoveValueByParameterName(FName InName)
```

AST · строки 405–424

```
407 Объявляет — int32 FoundIndex = Values.IndexOfByPredicate([InName](UDMMaterialValue* Value) { return Value->GetParameter() && Value->GetParameter()->GetParameterName() == InName; });
412 Если (FoundIndex == INDEX_NONE)
414   Завершает вызов без значения
417 Вызывает Values.RemoveAt(FoundIndex)
419 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
421   Вызывает ModelEditorOnlyData->RequestMaterialBuild()
422   Вызывает ModelEditorOnlyData->OnValueListUpdate()
```

<a id="sym-876235"></a>

## UDynamicMaterialModel::RemoveValueByParameterName::__anon697fdb590302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 408 · function

```
UDynamicMaterialModel::RemoveValueByParameterName::__anon697fdb590302(UDMMaterialValue* Value)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [InName]
409 Возвращает Value->GetParameter() && Value->GetParameter()->GetParameterName() == InName
```

<a id="sym-876236"></a>

## UDynamicMaterialModel::HasParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 426 · function

```
bool UDynamicMaterialModel::HasParameterName(FName InParameterName) const
```

AST · строки 426–439

```
428 Если (Values.ContainsByPredicate([InParameterName](const UDMMaterialValue* InValue) { return IsValid(InValue) && InValue->GetParameter() && InValue->GetParameter()->GetParameterName() == InParameterName; }))
433   Возвращает true
436 Объявляет — const TWeakObjectPtr<UDMMaterialParameter>* ParameterWeak = ParameterMap.Find(InParameterName);
438 Возвращает (ParameterWeak && ParameterWeak->IsValid())
```

<a id="sym-876237"></a>

## UDynamicMaterialModel::HasParameterName::__anon697fdb590402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 429 · function

```
UDynamicMaterialModel::HasParameterName::__anon697fdb590402(const UDMMaterialValue* InValue)
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [InParameterName]
430 Возвращает IsValid(InValue) && InValue->GetParameter() && InValue->GetParameter()->GetParameterName() == InParameterName
```

<a id="sym-876238"></a>

## UDynamicMaterialModel::CreateUniqueParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 441 · function

```
UDMMaterialParameter * UDynamicMaterialModel::CreateUniqueParameter(FName InBaseName)
```

AST · строки 441–465

```
443 Вызывает check(!InBaseName.IsNone())
445 Объявляет — UDMMaterialParameter* NewParameter = nullptr;
448 Объявляет — const FDMInitializationGuard InitGuard;
450 Записывает в NewParameter значение NewObject<UDMMaterialParameter>(this, NAME_None, RF_Transactional)
451 Вызывает check(NewParameter)
453 Вызывает RenameParameter(NewParameter, InBaseName)
456 Вызывает ParameterMap.Emplace(NewParameter->GetParameterName(), NewParameter)
457 Вызывает NewParameter->SetComponentState(EDMComponentLifetimeState::Added)
459 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
461   Вызывает ModelEditorOnlyData->RequestMaterialBuild()
464 Возвращает NewParameter
```

<a id="sym-876239"></a>

## UDynamicMaterialModel::RenameParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 467 · function

```
void UDynamicMaterialModel::RenameParameter(UDMMaterialParameter * InParameter,FName InBaseName)
```

AST · строки 467–490

```
469 Вызывает check(InParameter)
470 Вызывает check(!InBaseName.IsNone())
472 Если (!InParameter->ParameterName.IsNone())
474   Вызывает FreeParameter(InParameter)
477 Если (GUndo)
479   Вызывает InParameter->Modify()
482 Записывает в InParameter->ParameterName значение CreateUniqueParameterName(InBaseName)
484 Вызывает ParameterMap.Emplace(InParameter->ParameterName, InParameter)
486 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
488   Вызывает ModelEditorOnlyData->RequestMaterialBuild()
```

<a id="sym-876240"></a>

## UDynamicMaterialModel::FreeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 492 · function

```
void UDynamicMaterialModel::FreeParameter(UDMMaterialParameter * InParameter)
```

AST · строки 492–520

```
494 Вызывает check(InParameter)
496 Если (InParameter->ParameterName.IsNone())
498   Завершает вызов без значения
501 Объявляет — const FName ParameterName = InParameter->GetParameterName();
503 Цикл — for (TMap<FName, TWeakObjectPtr<UDMMaterialParameter>>::TIterator It(ParameterMap); It; ++It)
505   Объявляет — UDMMaterialParameter* Parameter = It->Value.Get();
507   Если (!Parameter || Parameter->GetParameterName() == ParameterName)
509     Вызывает It.RemoveCurrent()
513 Если (GUndo)
515   Вызывает InParameter->Modify()
518 Записывает в InParameter->ParameterName значение NAME_None
519 Вызывает InParameter->SetComponentState(EDMComponentLifetimeState::Removed)
```

<a id="sym-876241"></a>

## UDynamicMaterialModel::ConditionalFreeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 522 · function

```
bool UDynamicMaterialModel::ConditionalFreeParameter(UDMMaterialParameter * InParameter)
```

AST · строки 522–542

```
524 Вызывает check(InParameter)
527 Если (InParameter->ParameterName.IsNone())
529   Возвращает true
532 Объявляет — TWeakObjectPtr<UDMMaterialParameter>* ParameterPtr = ParameterMap.Find(InParameter->ParameterName);
535 Если (!ParameterPtr || InParameter != ParameterPtr->Get())
537   Возвращает true
541 Возвращает false
```

<a id="sym-876242"></a>

## UDynamicMaterialModel::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 545 · function

```
void UDynamicMaterialModel::OnValueUpdated(UDMMaterialValue * InValue,EDMUpdateType InUpdateType)
```

AST · строки 545–567

```
547 Вызывает check(InValue)
549 Если (InValue->GetMaterialModel() != this)
551   Завершает вызов без значения
554 Если (!EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure) && IsValid(DynamicMaterialInstance))
556   Вызывает InValue->SetMIDParameter(DynamicMaterialInstance)
559 Вызывает OnValueUpdateDelegate.Broadcast(this, InValue)
561 Ветка препроцессора — #if WITH_EDITOR
562   Если (IDynamicMaterialModelEditorOnlyDataInterface* EditorOnlyData = GetEditorOnlyData())
564     Вызывает EditorOnlyData->OnValueUpdated(InValue, InUpdateType)
```

<a id="sym-876243"></a>

## UDynamicMaterialModel::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 569 · function

```
void UDynamicMaterialModel::OnTextureUVUpdated(UDMTextureUV * InTextureUV)
```

AST с фрагментами · строки 569–593

```
571 Вызывает check(InTextureUV)
573 Если (InTextureUV->GetMaterialModel() != this)
575   Завершает вызов без значения
578 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
585 Вызывает OnTextureUVUpdateDelegate.Broadcast(this, InTextureUV)
587 Ветка препроцессора — #if WITH_EDITOR
588   Если (IDynamicMaterialModelEditorOnlyDataInterface* EditorOnlyData = GetEditorOnlyData())
590     Вызывает EditorOnlyData->OnTextureUVUpdated(InTextureUV)
```

<a id="sym-876244"></a>

## UDynamicMaterialModel::ApplyComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 595 · function

```
void UDynamicMaterialModel::ApplyComponents(UMaterialInstanceDynamic * InMID)
```

AST · строки 595–639

```
597 Вызывает ForEachGlobalParameter( [this, InMID](UDMMaterialValue* InValue) { if (!InValue) { return; } #if WITH_EDITOR if (InValue->IsComponentCreated()) { InValue->SetComponentState(EDMComponentLifetimeState::Added); } #endif InValue->SetMIDParameter(InMID); } )
616 Перебор — for (UDMMaterialValue* Value : Values)
618   Ветка препроцессора — #if WITH_EDITOR
619     Если (Value->IsComponentCreated())
621       Вызывает Value->SetComponentState(EDMComponentLifetimeState::Added)
625   Вызывает Value->SetMIDParameter(InMID)
628 Перебор — for (const TObjectPtr<UDMMaterialComponent>& RuntimeComponent : RuntimeComponents)
630   Если (UDMMaterialValue* Value = Cast<UDMMaterialValue>(RuntimeComponent))
632     Вызывает Value->SetMIDParameter(InMID)
634   Иначе
634     Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(RuntimeComponent))
636       Вызывает TextureUV->SetMIDParameters(InMID)
```

<a id="sym-876245"></a>

## UDynamicMaterialModel::ApplyComponents::__anon697fdb590502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 599 · function

```
UDynamicMaterialModel::ApplyComponents::__anon697fdb590502(UDMMaterialValue* InValue)
```

Лямбда AST · строки 599–613

```
598 Захват лямбды — [this, InMID]
600 Если (!InValue)
602   Завершает вызов без значения
605 Ветка препроцессора — #if WITH_EDITOR
606   Если (InValue->IsComponentCreated())
608     Вызывает InValue->SetComponentState(EDMComponentLifetimeState::Added)
612 Вызывает InValue->SetMIDParameter(InMID)
```

<a id="sym-876246"></a>

## UDynamicMaterialModel::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 641 · function

```
void UDynamicMaterialModel::PostLoad()
```

AST · строки 641–683

```
643 Вызывает Super::PostLoad()
645 Вызывает FixGlobalParameterValues()
647 Ветка препроцессора — #if WITH_EDITOR
648   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
677   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetFlags(RF_Transactional);
681   Вызывает ReinitComponents()
```

<a id="sym-876247"></a>

## UDynamicMaterialModel::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 686 · function

```
void UDynamicMaterialModel::PostEditUndo()
```

AST · строки 686–694

```
688 Вызывает Super::PostEditUndo()
690 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
692   Вызывает ModelEditorOnlyData->RequestMaterialBuild()
```

<a id="sym-876248"></a>

## UDynamicMaterialModel::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 696 · function

```
void UDynamicMaterialModel::PostEditImport()
```

AST · строки 696–708

```
698 Вызывает Super::PostEditImport()
700 Вызывает FixGlobalVars()
701 Вызывает PostEditorDuplicate()
702 Вызывает ReinitComponents()
704 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
706   Вызывает ModelEditorOnlyData->RequestMaterialBuild()
```

<a id="sym-876249"></a>

## UDynamicMaterialModel::PostDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 710 · function

```
void UDynamicMaterialModel::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 710–725

```
712 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
714 Если (!bInDuplicateForPIE)
716   Вызывает FixGlobalVars()
717   Вызывает PostEditorDuplicate()
718   Вызывает ReinitComponents()
720   Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
722     Вызывает ModelEditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Async)
```

<a id="sym-876250"></a>

## UDynamicMaterialModel::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 727 · function

```
void UDynamicMaterialModel::PostEditorDuplicate()
```

AST · строки 727–763

```
729 Вызывает ForEachGlobalParameter( [this](UDMMaterialValue* InValue) { if (!InValue) { return; } if (GUndo) { InValue->Modify(); } InValue->PostEditorDuplicate(this, nullptr); } )
746 Перебор — for (const TPair<FName, TWeakObjectPtr<UDMMaterialParameter>>& ParameterPair : ParameterMap)
748   Если (UDMMaterialParameter* Parameter = ParameterPair.Value.Get())
750     Если (GUndo)
752       Вызывает Parameter->Modify()
755     Вызывает Parameter->PostEditorDuplicate(this, nullptr)
759 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
761   Вызывает ModelEditorOnlyData->PostEditorDuplicate()
```

<a id="sym-876251"></a>

## UDynamicMaterialModel::PostEditorDuplicate::__anon697fdb590602

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 731 · function

```
UDynamicMaterialModel::PostEditorDuplicate::__anon697fdb590602(UDMMaterialValue* InValue)
```

Лямбда AST · строки 731–743

```
730 Захват лямбды — [this]
732 Если (!InValue)
734   Завершает вызов без значения
737 Если (GUndo)
739   Вызывает InValue->Modify()
742 Вызывает InValue->PostEditorDuplicate(this, nullptr)
```

<a id="sym-876252"></a>

## UDynamicMaterialModel::FixGlobalParameterValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 766 · function

```
void UDynamicMaterialModel::FixGlobalParameterValues()
```

AST · строки 766–772

```
768 Если (UDMMaterialValueFloat1* FloatValue = Cast<UDMMaterialValueFloat1>(GlobalOpacityParameterValue))
770   Вызывает FloatValue->SetValueRange({0.f, 1.f})
```

<a id="sym-876253"></a>

## UDynamicMaterialModel::ReinitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 775 · function

```
void UDynamicMaterialModel::ReinitComponents()
```

AST · строки 775–819

```
777 Если (IsValid(DynamicMaterial) && !DynamicMaterial->HasAnyFlags(RF_DuplicateTransient))
779   Если (GUndo)
781     Вызывает DynamicMaterial->Modify()
784   Вызывает DynamicMaterial->SetFlags(RF_DuplicateTransient)
787 Вызывает FixGlobalVars()
790 Вызывает ParameterMap.Empty()
792 Объявляет — TArray<UObject*> Subobjects;
793 Вызывает GetObjectsWithOuter(this, Subobjects, EGetObjectsFlags::None)
795 Перебор — for (UObject* Subobject : Subobjects)
797   Если (UDMMaterialValue* Value = Cast<UDMMaterialValue>(Subobject))
799     Если (UDMMaterialParameter* Parameter = Value->GetParameter())
801       Вызывает ParameterMap.Emplace(Parameter->GetParameterName(), Parameter)
804   Иначе
804     Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(Subobject))
806       Объявляет — TArray<UDMMaterialParameter*> Parameters = TextureUV->GetParameters();
808       Перебор — for (UDMMaterialParameter* Parameter : Parameters)
810         Вызывает ParameterMap.Emplace(Parameter->GetParameterName(), Parameter)
815 Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = GetEditorOnlyData())
817   Вызывает ModelEditorOnlyData->ReinitComponents()
```

<a id="sym-876254"></a>

## UDynamicMaterialModel::FixGlobalVars

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 821 · function

```
void UDynamicMaterialModel::FixGlobalVars()
```

AST · строки 821–862

```
823 Объявляет — auto FixGlobalVar = [this](FName InValueName, FName InParameterName) { UDMMaterialValue* GlobalVar = GetGlobalParameterValue(InValueName); if (!GlobalVar) { return; } GlobalVar->CachedParameterName = InParameterName; UDMMaterialParameter* Parameter = GlobalVar->GetParameter(); if (!Parameter) { GlobalVar->Parameter = NewObject<UDMMaterialParameter>(this, NAME_None, RF_Transactional); Parameter = GlobalVar->Parameter; } if (Parameter->GetParameterName() != InParameterName) { Parameter->ParameterName = InParameterName; } };
848 Вызывает FixGlobalVar(GlobalOpacityValueName, GlobalOpacityParameterName)
849 Вызывает FixGlobalVar(GlobalRoughnessValueName, GlobalRoughnessParameterName)
850 Вызывает FixGlobalVar(GlobalNormalValueName, GlobalNormalParameterName)
851 Вызывает FixGlobalVar(GlobalSpecularValueName, GlobalSpecularParameterName)
852 Вызывает FixGlobalVar(GlobalMetallicValueName, GlobalMetallicParameterName)
853 Вызывает FixGlobalVar(GlobalAnisotropyValueName, GlobalAnisotropyParameterName)
854 Вызывает FixGlobalVar(GlobalWorldPositionOffsetValueName, GlobalWorldPositionOffsetParameterName)
855 Вызывает FixGlobalVar(GlobalAmbientOcclusionValueName, GlobalAmbientOcclusionParameterName)
856 Вызывает FixGlobalVar(GlobalRefractionValueName, GlobalRefractionParameterName)
857 Вызывает FixGlobalVar(GlobalPixelDepthOffsetValueName, GlobalPixelDepthOffsetParameterName)
858 Вызывает FixGlobalVar(GlobalDisplacementValueName, GlobalDisplacementParameterName)
859 Вызывает FixGlobalVar(GlobalOffsetValueName, GlobalOffsetParameterName)
860 Вызывает FixGlobalVar(GlobalTilingValueName, GlobalTilingParameterName)
861 Вызывает FixGlobalVar(GlobalRotationValueName, GlobalRotationParameterName)
```

<a id="sym-876255"></a>

## UDynamicMaterialModel::FixGlobalVars::__anon697fdb590702

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 824 · function

```
UDynamicMaterialModel::FixGlobalVars::__anon697fdb590702(FName InValueName, FName InParameterName)
```

Лямбда AST · строки 824–846

```
823 Захват лямбды — [this]
825 Объявляет — UDMMaterialValue* GlobalVar = GetGlobalParameterValue(InValueName);
827 Если (!GlobalVar)
829   Завершает вызов без значения
832 Записывает в GlobalVar->CachedParameterName значение InParameterName
834 Объявляет — UDMMaterialParameter* Parameter = GlobalVar->GetParameter();
836 Если (!Parameter)
838   Записывает в GlobalVar->Parameter значение NewObject<UDMMaterialParameter>(this, NAME_None, RF_Transactional)
839   Записывает в Parameter значение GlobalVar->Parameter
842 Если (Parameter->GetParameterName() != InParameterName)
844   Записывает в Parameter->ParameterName значение InParameterName
```

<a id="sym-876256"></a>

## UDynamicMaterialModel::CreateUniqueParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 864 · function

```
FName UDynamicMaterialModel::CreateUniqueParameterName(FName InBaseName)
```

AST · строки 864–913

```
866 Объявляет — int32 CurrentTest = 0;
867 Объявляет — FName UniqueName = InBaseName;
869 Объявляет — auto UpdateName = [&InBaseName, &CurrentTest, &UniqueName]() { ++CurrentTest; UniqueName = FName(InBaseName.ToString() + TEXT("_") + FString::FromInt(CurrentTest)); };
875 Объявляет — bool bIsNameUnique = false;
877 Цикл с условием — while (!bIsNameUnique)
879   Записывает в bIsNameUnique значение true
881   Если (Values.ContainsByPredicate([UniqueName](const UDMMaterialValue* Value) { return Value->GetMaterialParameterName() == UniqueName; }))
886     Записывает в bIsNameUnique значение false
887     Вызывает UpdateName()
891 Записывает в bIsNameUnique значение false
893 Цикл с условием — while (!bIsNameUnique)
895   Записывает в bIsNameUnique значение true
897   Если (const TWeakObjectPtr<UDMMaterialParameter>* CurrentParameter = ParameterMap.Find(UniqueName))
899     Если (CurrentParameter->IsValid())
901       Записывает в bIsNameUnique значение false
902       Вызывает UpdateName()
904     Иначе
906       Вызывает ParameterMap.Remove(UniqueName)
907       Выходит из ближайшего цикла или switch — break;
912 Возвращает UniqueName
```

<a id="sym-876257"></a>

## UDynamicMaterialModel::CreateUniqueParameterName::__anon697fdb590802

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 870 · function

```
UDynamicMaterialModel::CreateUniqueParameterName::__anon697fdb590802()
```

Лямбда AST · строки 870–873

```
869 Захват лямбды — [&InBaseName, &CurrentTest, &UniqueName]
871 Операция — ++CurrentTest
872 Записывает в UniqueName значение FName(InBaseName.ToString() + TEXT("_") + FString::FromInt(CurrentTest))
```

<a id="sym-876258"></a>

## UDynamicMaterialModel::CreateUniqueParameterName::__anon697fdb590902

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModel.cpp, строка 882 · function

```
UDynamicMaterialModel::CreateUniqueParameterName::__anon697fdb590902(const UDMMaterialValue* Value)
```

Лямбда AST · строки 882–884

```
881 Захват лямбды — [UniqueName]
883 Возвращает Value->GetMaterialParameterName() == UniqueName
```

<a id="sym-876259"></a>

## UDynamicMaterialModelDynamic::Create

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 22 · function

```
UDynamicMaterialModelDynamic * UDynamicMaterialModelDynamic::Create(UObject * InOuter,UDynamicMaterialModel * InParentModel)
```

AST · строки 22–34

```
24 Вызывает check(InParentModel)
26 Объявляет — const FName ModelName = MakeUniqueObjectName(InOuter, UDynamicMaterialModelDynamic::StaticClass(), TEXT("MaterialDesignerModelInstance"));
28 Объявляет — UDynamicMaterialModelDynamic* NewModelDynamic = NewObject<UDynamicMaterialModelDynamic>(InOuter, ModelName, RF_Transactional);
29 Записывает в NewModelDynamic->ParentModelSoft значение InParentModel
30 Записывает в NewModelDynamic->ParentModel значение InParentModel
31 Вызывает NewModelDynamic->InitComponents()
33 Возвращает NewModelDynamic
```

<a id="sym-876260"></a>

## UDynamicMaterialModelDynamic::UDynamicMaterialModelDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 37 · function

```
UDynamicMaterialModelDynamic::UDynamicMaterialModelDynamic()
```

AST · строки 37–40

```
38 Инициализирует — : ParentModel(nullptr)
39 Пустое тело функции.
```

<a id="sym-876261"></a>

## UDynamicMaterialModelDynamic::GetParentModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 42 · function

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::GetParentModel() const
```

AST · строки 42–45

```
44 Возвращает const_cast<UDynamicMaterialModelDynamic*>(this)->EnsureParentModel()
```

<a id="sym-876262"></a>

## UDynamicMaterialModelDynamic::GetComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 48 · function

```
UDMMaterialComponentDynamic * UDynamicMaterialModelDynamic::GetComponentDynamic(FName InName)
```

Возвращает результат DynamicComponents.FindRef с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает DynamicComponents.FindRef(InName)
```

<a id="sym-876263"></a>

## UDynamicMaterialModelDynamic::AddComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 53 · function

```
bool UDynamicMaterialModelDynamic::AddComponentDynamic(UDMMaterialComponentDynamic * InValueDynamic)
```

AST · строки 53–72

```
55 Если (!InValueDynamic)
57   Возвращает false
60 Объявляет — const FName ParentValueName = InValueDynamic->GetParentComponentName();
62 Если (DynamicComponents.Contains(ParentValueName))
64   Возвращает false
67 Вызывает DynamicComponents.Add(ParentValueName, InValueDynamic)
69 Вызывает InValueDynamic->SetComponentState(EDMComponentLifetimeState::Added)
71 Возвращает true
```

<a id="sym-876264"></a>

## UDynamicMaterialModelDynamic::RemoveComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 74 · function

```
bool UDynamicMaterialModelDynamic::RemoveComponentDynamic(UDMMaterialComponentDynamic * InValueDynamic)
```

AST · строки 74–95

```
76 Если (!InValueDynamic)
78   Возвращает false
81 Объявляет — const FName ParentValueName = InValueDynamic->GetParentComponentName();
83 Объявляет — TObjectPtr<UDMMaterialComponentDynamic>* FoundComponent = DynamicComponents.Find(ParentValueName);
85 Если (!FoundComponent || FoundComponent->Get() != InValueDynamic)
87   Возвращает false
90 Вызывает InValueDynamic->SetComponentState(EDMComponentLifetimeState::Removed)
92 Вызывает DynamicComponents.Remove(ParentValueName)
94 Возвращает true
```

<a id="sym-876265"></a>

## UDynamicMaterialModelDynamic::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 98 · function

```
void UDynamicMaterialModelDynamic::OnValueUpdated(UDMMaterialValueDynamic * InValueDynamic)
```

AST · строки 98–113

```
100 Вызывает check(InValueDynamic)
102 Если (InValueDynamic->GetMaterialModelDynamic() != this)
104   Завершает вызов без значения
107 Если (IsValid(DynamicMaterialInstance))
109   Вызывает InValueDynamic->SetMIDParameter(DynamicMaterialInstance)
112 Вызывает OnValueDynamicUpdateDelegate.Broadcast(this, InValueDynamic)
```

<a id="sym-876266"></a>

## UDynamicMaterialModelDynamic::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 115 · function

```
void UDynamicMaterialModelDynamic::OnTextureUVUpdated(UDMTextureUVDynamic * InTextureUVDynamic)
```

AST · строки 115–130

```
117 Вызывает check(InTextureUVDynamic)
119 Если (InTextureUVDynamic->GetMaterialModelDynamic() != this)
121   Завершает вызов без значения
124 Если (IsValid(DynamicMaterialInstance))
126   Вызывает InTextureUVDynamic->SetMIDParameters(DynamicMaterialInstance)
129 Вызывает OnTextureUVDynamicUpdateDelegate.Broadcast(this, InTextureUVDynamic)
```

<a id="sym-876267"></a>

## UDynamicMaterialModelDynamic::ApplyComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 132 · function

```
void UDynamicMaterialModelDynamic::ApplyComponents(UMaterialInstanceDynamic * InMID)
```

AST · строки 132–145

```
134 Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponentDynamic>>& DynamicComponent : DynamicComponents)
136   Если (UDMMaterialValueDynamic* ValueDynamic = Cast<UDMMaterialValueDynamic>(DynamicComponent.Value))
138     Вызывает ValueDynamic->SetMIDParameter(InMID)
140   Иначе
140     Если (UDMTextureUVDynamic* TextureUVDynamic = Cast<UDMTextureUVDynamic>(DynamicComponent.Value))
142       Вызывает TextureUVDynamic->SetMIDParameters(InMID)
```

<a id="sym-876268"></a>

## UDynamicMaterialModelDynamic::ResolveMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 147 · function

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::ResolveMaterialModel()
```

AST · строки 147–155

```
149 Если (UDynamicMaterialModel* ParentModelLocal = GetParentModel())
151   Возвращает ParentModelLocal
154 Возвращает nullptr
```

<a id="sym-876269"></a>

## UDynamicMaterialModelDynamic::GetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 157 · function

```
UDynamicMaterialInstance * UDynamicMaterialModelDynamic::GetDynamicMaterialInstance() const
```

AST · строки 157–160

```
159 Возвращает DynamicMaterialInstance
```

<a id="sym-876270"></a>

## UDynamicMaterialModelDynamic::SetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 162 · function

```
void UDynamicMaterialModelDynamic::SetDynamicMaterialInstance(UDynamicMaterialInstance * InDynamicMaterialInstance)
```

AST · строки 162–175

```
164 Если (DynamicMaterialInstance == InDynamicMaterialInstance)
166   Завершает вызов без значения
169 Записывает в DynamicMaterialInstance значение InDynamicMaterialInstance
171 Если (InDynamicMaterialInstance)
173   Вызывает ApplyComponents(InDynamicMaterialInstance)
```

<a id="sym-876271"></a>

## UDynamicMaterialModelDynamic::GetGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 177 · function

```
UMaterial * UDynamicMaterialModelDynamic::GetGeneratedMaterial() const
```

AST · строки 177–185

```
179 Если (UDynamicMaterialModel* ParentModelLocal = GetParentModel())
181   Возвращает ParentModelLocal->GetGeneratedMaterial()
184 Возвращает nullptr
```

<a id="sym-876272"></a>

## UDynamicMaterialModelDynamic::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 187 · function

```
void UDynamicMaterialModelDynamic::PostLoad()
```

AST · строки 187–192

```
189 Вызывает UObject::PostLoad()
191 Вызывает EnsureParentModel()
```

<a id="sym-876273"></a>

## UDynamicMaterialModelDynamic::EnsureParentModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 194 · function

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::EnsureParentModel()
```

AST · строки 194–202

```
196 Если (!ParentModel)
198   Записывает в ParentModel значение ParentModelSoft.LoadSynchronous()
201 Возвращает ParentModel
```

<a id="sym-876274"></a>

## UDynamicMaterialModelDynamic::InitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 205 · function

```
void UDynamicMaterialModelDynamic::InitComponents()
```

AST · строки 205–245

```
207 Объявляет — UDynamicMaterialModel* ParentModelLocal = GetParentModel();
209 Если (!ParentModelLocal)
211   Завершает вызов без значения
214 Объявляет — int32 GlobalParamCount = 0;
215 Вызывает ParentModelLocal->ForEachGlobalParameter([&GlobalParamCount](UDMMaterialValue*) { ++GlobalParamCount; })
217 Объявляет — const TArray<UDMMaterialValue*>& ParentValues = ParentModelLocal->GetValues();
218 Объявляет — const TSet<TObjectPtr<UDMMaterialComponent>>& RuntimeComponents = ParentModelLocal->GetRuntimeComponents();
220 Вызывает DynamicComponents.Empty(GlobalParamCount + ParentValues.Num() + RuntimeComponents.Num())
222 Вызывает ParentModelLocal->ForEachGlobalParameter( [this](UDMMaterialValue* InValue) { DynamicComponents.Add(InValue->GetFName(), InValue->ToDynamic(this)); } )
229 Перебор — for (UDMMaterialValue* ParentValue : ParentValues)
231   Вызывает DynamicComponents.Add(ParentValue->GetFName(), ParentValue->ToDynamic(this))
234 Перебор — for (const TObjectPtr<UDMMaterialComponent>& RuntimeComponent : RuntimeComponents)
236   Если (UDMMaterialValue* ParentValue = Cast<UDMMaterialValue>(RuntimeComponent))
238     Вызывает DynamicComponents.Add(ParentValue->GetFName(), ParentValue->ToDynamic(this))
240   Иначе
240     Если (UDMTextureUV* ParentTextureUV = Cast<UDMTextureUV>(RuntimeComponent))
242       Вызывает DynamicComponents.Add(ParentTextureUV->GetFName(), ParentTextureUV->ToDynamic(this))
```

<a id="sym-876275"></a>

## UDynamicMaterialModelDynamic::InitComponents::__anon293e1dfe0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 215 · function

```
UDynamicMaterialModelDynamic::InitComponents::__anon293e1dfe0102(UDMMaterialValue*)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [&GlobalParamCount]
215 Операция — ++GlobalParamCount
```

<a id="sym-876276"></a>

## UDynamicMaterialModelDynamic::InitComponents::__anon293e1dfe0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 224 · function

```
UDynamicMaterialModelDynamic::InitComponents::__anon293e1dfe0202(UDMMaterialValue* InValue)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Вызывает DynamicComponents.Add(InValue->GetFName(), InValue->ToDynamic(this))
```

<a id="sym-876277"></a>

## UDynamicMaterialModelDynamic::EnsureComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 247 · function

```
void UDynamicMaterialModelDynamic::EnsureComponents()
```

AST · строки 247–355

```
249 Объявляет — UDynamicMaterialModel* ParentModelLocal = GetParentModel();
251 Если (!ParentModelLocal)
253   Завершает вызов без значения
256 Объявляет — int32 GlobalParamCount = 0;
257 Вызывает ParentModelLocal->ForEachGlobalParameter([&GlobalParamCount](UDMMaterialValue*) { ++GlobalParamCount; })
259 Объявляет — const TArray<UDMMaterialValue*>& ParentValues = ParentModelLocal->GetValues();
260 Объявляет — const TSet<TObjectPtr<UDMMaterialComponent>>& RuntimeComponents = ParentModelLocal->GetRuntimeComponents();
262 Объявляет — int32 RequiredComponentCount = GlobalParamCount + ParentValues.Num() + RuntimeComponents.Num();
264 Вызывает DynamicComponents.Reserve(RequiredComponentCount)
266 Вызывает ParentModelLocal->ForEachGlobalParameter( [this, &RequiredComponentCount](UDMMaterialValue* InValue) { if (!IsValid(InValue)) { --RequiredComponentCount; return; } const FName ValueName = InValue->GetFName(); if (!DynamicComponents.Contains(ValueName)) { DynamicComponents.Add(ValueName, InValue->ToDynamic(this)); } } )
284 Перебор — for (UDMMaterialValue* ParentValue : ParentValues)
286   Если (!IsValid(ParentValue))
288     Операция — --RequiredComponentCount
289     Переходит к следующей итерации — continue;
292   Объявляет — const FName ParentValueName = ParentValue->GetFName();
294   Если (!DynamicComponents.Contains(ParentValueName))
296     Вызывает DynamicComponents.Add(ParentValueName, ParentValue->ToDynamic(this))
300 Перебор — for (const TObjectPtr<UDMMaterialComponent>& RuntimeComponent : RuntimeComponents)
302   Если (!IsValid(RuntimeComponent))
304     Операция — --RequiredComponentCount
305     Переходит к следующей итерации — continue;
308   Если (UDMMaterialValue* ParentValue = Cast<UDMMaterialValue>(RuntimeComponent))
310     Объявляет — const FName ParentValueName = ParentValue->GetFName();
312     Если (!DynamicComponents.Contains(ParentValueName))
314       Вызывает DynamicComponents.Add(ParentValueName, ParentValue->ToDynamic(this))
317   Иначе
317     Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(RuntimeComponent))
319       Объявляет — const FName ParentValueName = TextureUV->GetFName();
321       Если (!DynamicComponents.Contains(ParentValueName))
323         Вызывает DynamicComponents.Add(ParentValueName, TextureUV->ToDynamic(this))
326     Иначе
328       Операция — --RequiredComponentCount
329       Вызывает UE_LOGF(LogDynamicMaterial, Error, "Invalid Component type while creating Material Designer Instance [%ls]", *RuntimeComponent->GetName())
333 Объявляет — const int32 RemovedComponentCount = DynamicComponents.Num() - RequiredComponentCount;
335 Если (RemovedComponentCount <= 0)
337   Завершает вызов без значения
340 Объявляет — TArray<FName> ValuesToRemove;
341 Вызывает ValuesToRemove.Reserve(RemovedComponentCount)
343 Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponentDynamic>>& DynamicValuePair : DynamicComponents)
345   Если (!DynamicValuePair.Value->GetParentComponent())
347     Вызывает ValuesToRemove.Add(DynamicValuePair.Key)
351 Перебор — for (const FName ParentValueName : ValuesToRemove)
353   Вызывает DynamicComponents.Remove(ParentValueName)
```

<a id="sym-876278"></a>

## UDynamicMaterialModelDynamic::EnsureComponents::__anon293e1dfe0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 257 · function

```
UDynamicMaterialModelDynamic::EnsureComponents::__anon293e1dfe0302(UDMMaterialValue*)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [&GlobalParamCount]
257 Операция — ++GlobalParamCount
```

<a id="sym-876279"></a>

## UDynamicMaterialModelDynamic::EnsureComponents::__anon293e1dfe0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 268 · function

```
UDynamicMaterialModelDynamic::EnsureComponents::__anon293e1dfe0402(UDMMaterialValue* InValue)
```

Лямбда AST · строки 268–281

```
267 Захват лямбды — [this, &RequiredComponentCount]
269 Если (!IsValid(InValue))
271   Операция — --RequiredComponentCount
272   Завершает вызов без значения
275 Объявляет — const FName ValueName = InValue->GetFName();
277 Если (!DynamicComponents.Contains(ValueName))
279   Вызывает DynamicComponents.Add(ValueName, InValue->ToDynamic(this))
```

<a id="sym-876280"></a>

## UDynamicMaterialModelDynamic::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 358 · function

```
UDMMaterialComponent * UDynamicMaterialModelDynamic::GetComponentByPath(const FString & InPath) const
```

AST · строки 358–362

```
360 Объявляет — FDMComponentPath Path(InPath);
361 Возвращает GetComponentByPath(Path)
```

<a id="sym-876281"></a>

## UDynamicMaterialModelDynamic::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 364 · function

```
UDMMaterialComponent * UDynamicMaterialModelDynamic::GetComponentByPath(FDMComponentPath & InPath) const
```

AST · строки 364–401

```
366 Если (InPath.IsLeaf())
368   Возвращает nullptr
371 Объявляет — const FDMComponentPathSegment FirstComponent = InPath.GetFirstSegment();
373 Если (FirstComponent.GetToken() == ParentModelPathToken)
375   Если (UDynamicMaterialModel* ParentModelLocal = GetParentModel())
377     Возвращает ParentModelLocal->GetComponentByPath(InPath)
380   Возвращает nullptr
383 Если (FirstComponent.GetToken() == DynamicComponentsPathToken)
385   Объявляет — FString ParameterStr;
387   Если (FirstComponent.GetParameter(ParameterStr))
389     Объявляет — const FName ParameterName = FName(*ParameterStr);
391     Если (const TObjectPtr<UDMMaterialComponentDynamic>* ComponentPtr = DynamicComponents.Find(ParameterName))
393       Возвращает (*ComponentPtr)->GetComponentByPath(InPath)
397   Возвращает nullptr
400 Возвращает nullptr
```

<a id="sym-876282"></a>

## UDynamicMaterialModelDynamic::GetComponentMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 403 · function

```
const TMap<FName,TObjectPtr<UDMMaterialComponentDynamic>> & UDynamicMaterialModelDynamic::GetComponentMap() const
```

Границы Ctags · строки 403–406

```
405 Возвращает DynamicComponents
```

<a id="sym-876283"></a>

## UDynamicMaterialModelDynamic::ToEditable

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Model/DynamicMaterialModelDynamic.cpp, строка 409 · function

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::ToEditable(UObject * InOuter)
```

AST · строки 409–439

```
411 Объявляет — UDynamicMaterialModel* CurrentModel = ResolveMaterialModel();
413 Если (!CurrentModel)
415   Возвращает nullptr
418 Объявляет — UDynamicMaterialModel* NewModel = Cast<UDynamicMaterialModel>(StaticDuplicateObject(CurrentModel, InOuter));
420 Если (!NewModel)
422   Возвращает nullptr
425 Перебор — for (const TPair<FName, TObjectPtr<UDMMaterialComponentDynamic>>& ComponentPair : DynamicComponents)
427   Объявляет — UObject* NewParentObject = FindObjectFast<UDMMaterialComponent>(NewModel, ComponentPair.Key);
429   Если (UDMMaterialComponent* NewComponent = Cast<UDMMaterialComponent>(NewParentObject))
431     Если (UDMMaterialComponentDynamic* ComponentDynamic = Cast<UDMMaterialComponentDynamic>(ComponentPair.Value))
433       Вызывает ComponentDynamic->CopyDynamicPropertiesTo(NewComponent)
438 Возвращает NewModel
```

<a id="sym-876284"></a>

## FDMJsonUtils::SerializeNumber

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 24 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::SerializeNumber(double InNumber)
```

AST · строки 24–27

```
26 Возвращает MakeShared<FJsonValueNumber>(InNumber)
```

<a id="sym-876285"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 29 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(bool bInValue)
```

AST · строки 29–32

```
31 Возвращает MakeShared<FJsonValueBoolean>(bInValue)
```

<a id="sym-876286"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 34 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FString & InString)
```

AST · строки 34–37

```
36 Возвращает MakeShared<FJsonValueString>(InString)
```

<a id="sym-876287"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 39 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FText & InText)
```

AST · строки 39–42

```
41 Возвращает MakeShared<FJsonValueString>(InText.ToString())
```

<a id="sym-876288"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 44 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FName & InName)
```

AST · строки 44–47

```
46 Возвращает MakeShared<FJsonValueString>(InName.GetPlainNameString())
```

<a id="sym-876289"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 49 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const UClass * InClass)
```

AST · строки 49–57

```
51 Если (IsValid(InClass))
53   Возвращает Serialize(InClass->GetClassPathName().ToString())
56 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-876290"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 59 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const UScriptStruct * InScriptStruct,const void * InData)
```

AST · строки 59–81

```
61 Если (!InData)
63   Возвращает MakeShared<FJsonValueNull>()
66 Если (!IsValid(InScriptStruct))
68   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Invalid script struct.")
69   Возвращает MakeShared<FJsonValueNull>()
72 Объявляет — TSharedRef<FJsonObject> JsonStruct = MakeShared<FJsonObject>();
74 Если (FJsonObjectConverter::UStructToJsonObject(InScriptStruct, InData, JsonStruct))
76   Возвращает MakeShared<FJsonValueObject>(JsonStruct)
79 Вызывает UE_LOGF(LogDynamicMaterial, Error,"Failed to convert struct to json. [%ls]", *InScriptStruct->GetName())
80 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-876291"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 83 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const UObject * InObject)
```

AST · строки 83–126

```
85 Если (!IsValid(InObject))
87   Возвращает MakeShared<FJsonValueNull>()
90 Если (InObject->IsAsset())
92   Возвращает Serialize(InObject->GetPathName())
95 Объявляет — using namespace UE::DynamicMaterial::Private;
97 Если (InObject->Implements<UDMJsonSerializable>())
99   Объявляет — TSharedPtr<FJsonValue> JsonObject = Cast<IDMJsonSerializable>(InObject)->JsonSerialize();
101   Если (JsonObject.IsValid())
103     Возвращает Serialize({ {JsonKey_Class, Serialize(InObject->GetClass())}, {JsonKey_Data, JsonObject} })
109 Иначе
111   Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
113   Если (FJsonObjectConverter::UStructToJsonObject(InObject->GetClass(), InObject, JsonObject))
115     Возвращает Serialize({ {JsonKey_Class, Serialize(InObject->GetClass())}, {JsonKey_Data, MakeShared<FJsonValueObject>(JsonObject)} })
122 Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to convert object to json. [%ls] [%ls]", *InObject->GetClass()->GetName(), *InObject->GetPathName())
125 Возвращает MakeShared<FJsonValueNull>()
```

<a id="sym-876292"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 128 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const FObjectPtr & InObject)
```

AST · строки 128–131

```
130 Возвращает Serialize(InObject.Get())
```

<a id="sym-876293"></a>

## FDMJsonUtils::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 133 · function

```
TSharedPtr<FJsonValue> FDMJsonUtils::Serialize(const TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & InMap)
```

AST · строки 133–139

```
135 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
136 Записывает в JsonObject->Values значение InMap
138 Возвращает MakeShared<FJsonValueObject>(JsonObject)
```

<a id="sym-876294"></a>

## FDMJsonUtils::DeserializeNumber

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 141 · function

```
bool FDMJsonUtils::DeserializeNumber(const TSharedPtr<FJsonValue> & InJsonValue,double & OutNumber)
```

AST · строки 141–150

```
143 Если (InJsonValue->TryGetNumber(OutNumber))
145   Возвращает true
148 Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read number from json.")
149 Возвращает false
```

<a id="sym-876295"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 152 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,bool & bOutValue)
```

AST · строки 152–161

```
154 Если (InJsonValue->TryGetBool(bOutValue))
156   Возвращает true
159 Вызывает UE_LOGF(LogDynamicMaterial, Error,"Failed to read bool from json.")
160 Возвращает false
```

<a id="sym-876296"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 163 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FString & OutString)
```

AST · строки 163–172

```
165 Если (InJsonValue->TryGetString(OutString))
167   Возвращает true
170 Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read string from json.")
171 Возвращает false
```

<a id="sym-876297"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 174 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FText & OutText)
```

AST · строки 174–186

```
176 Объявляет — FString String;
178 Если (InJsonValue->TryGetString(String))
180   Записывает в OutText значение FText::FromString(String)
181   Возвращает true
184 Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read text from json.")
185 Возвращает false
```

<a id="sym-876298"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 188 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FName & OutName)
```

AST · строки 188–200

```
190 Объявляет — FString String;
192 Если (Deserialize(InJsonValue, String))
194   Записывает в OutName значение FName(*String)
195   Возвращает true
198 Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read name from json.")
199 Возвращает false
```

<a id="sym-876299"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 202 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,UClass * & OutClass)
```

AST · строки 202–222

```
204 Объявляет — FString ClassString;
206 Если (Deserialize(InJsonValue, ClassString))
208   Если (UClass* Class = LoadClass<UObject>(nullptr, *ClassString))
210     Записывает в OutClass значение Class
211     Возвращает true
214   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to find class. [%ls]", *ClassString)
216 Иначе
218   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read class path.")
221 Возвращает false
```

<a id="sym-876300"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 224 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,const UScriptStruct * InScriptStruct,void * OutData)
```

AST · строки 224–248

```
226 Если (!IsValid(InScriptStruct))
228   Возвращает false
231 Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
233 Если (InJsonValue->TryGetObject(JsonObject))
235   Если (FJsonObjectConverter::JsonObjectToUStruct((*JsonObject).ToSharedRef(), InScriptStruct, OutData))
237     Возвращает true
240   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to find deserialize struct. [%ls]", *InScriptStruct->GetName())
242 Иначе
244   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read struct data. [%ls]", *InScriptStruct->GetName())
247 Возвращает false
```

<a id="sym-876301"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 250 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,FObjectPtr & OutObject,UObject * InOuter)
```

AST · строки 250–261

```
252 Объявляет — UObject* Object;
254 Если (Deserialize(InJsonValue, Object, InOuter))
256   Записывает в OutObject значение Object
257   Возвращает true
260 Возвращает false
```

<a id="sym-876302"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 263 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,const UEnum * InEnum,int64 & OutValue)
```

AST · строки 263–289

```
265 Если (!InEnum)
267   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Invalid enum.")
268   Возвращает false
271 Объявляет — int64 Value;
273 Если (Deserialize(InJsonValue, Value))
275   Если (InEnum->IsValidEnumValueOrBitfield(Value))
277     Записывает в OutValue значение Value
278     Возвращает true
281   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Invalid enum value. [%ls] [%lli]", *InEnum->GetName(), Value)
283 Иначе
285   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read data from json.")
288 Возвращает false
```

<a id="sym-876303"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 291 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,UObject * & OutObject,UObject * InOuter)
```

AST · строки 291–383

```
293 Если (InJsonValue->IsNull())
295   Записывает в OutObject значение nullptr
296   Возвращает true
299 Объявляет — FString ObjectPath;
301 Если (InJsonValue->TryGetString(ObjectPath))
304   Если (UObject* Object = LoadObject<UObject>(nullptr, *ObjectPath))
306     Записывает в OutObject значение Object
307     Возвращает true
310   Вызывает UE_LOGF(LogDynamicMaterial, Error, "Missing object. [%ls]", *ObjectPath)
311   Возвращает false
314 Тело цикла — do
316   Объявляет — using namespace UE::DynamicMaterial::Private;
318   Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
320   Если (!Deserialize(InJsonValue, Data))
322     Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read data from json.")
323     Выходит из ближайшего цикла или switch — break;
326   Если (!Data.Contains(JsonKey_Class) || !Data.Contains(JsonKey_Data))
328     Вызывает UE_LOGF(LogDynamicMaterial, Error, "Missing data in json.")
329     Выходит из ближайшего цикла или switch — break;
332   Объявляет — UClass* Class = nullptr;
334   Если (!Deserialize(Data[JsonKey_Class], Class))
336     Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read class from json.")
337     Выходит из ближайшего цикла или switch — break;
340   Объявляет — const TSharedPtr<FJsonObject>* ObjectData = nullptr;
342   Если (!Data[JsonKey_Data]->TryGetObject(ObjectData))
344     Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read object data from json.")
345     Выходит из ближайшего цикла или switch — break;
348   Объявляет — UObject* Object = NewObject<UObject>(InOuter, Class, NAME_None, RF_Transactional);
350   Если (!Object)
352     Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to find instantiate class. [%ls]", *Class->GetName())
353     Выходит из ближайшего цикла или switch — break;
356   Если (Object->Implements<UDMJsonSerializable>())
358     Если (!Cast<IDMJsonSerializable>(Object)->JsonDeserialize(Data[JsonKey_Data]))
360       Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to find deserialize object.")
361       Выходит из ближайшего цикла или switch — break;
364   Иначе
366     Если (!FJsonObjectConverter::JsonObjectToUStruct(ObjectData->ToSharedRef(), Class, Object))
368       Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to find deserialize object.")
369       Выходит из ближайшего цикла или switch — break;
373   Если (InOuter)
375     Вызывает Object->Rename(/* New name */ nullptr, InOuter, UE::DynamicMaterial::RenameFlags)
378   Возвращает true
314 Условие продолжения — (false)
382 Возвращает false
```

<a id="sym-876304"></a>

## FDMJsonUtils::Deserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMJsonUtils.cpp, строка 385 · function

```
bool FDMJsonUtils::Deserialize(const TSharedPtr<FJsonValue> & InJsonValue,TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>> & OutMap)
```

AST · строки 385–397

```
387 Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
389 Если (InJsonValue->TryGetObject(JsonObject))
391   Записывает в OutMap значение (*JsonObject)->Values
392   Возвращает true
395 Вызывает UE_LOGF(LogDynamicMaterial, Error, "Failed to read object from json.")
396 Возвращает false
```

<a id="sym-876305"></a>

## FDMUtils::CreateNodeComment

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMUtils.cpp, строка 15 · function

```
FString FDMUtils::CreateNodeComment(const ANSICHAR * InFile,int InLine,const ANSICHAR * InFunction,const FString * InComment)
```

AST · строки 15–27

```
17 Объявляет — FString File = FPaths::GetCleanFilename(ANSI_TO_TCHAR(InFile)).RightChop(2);
19 Если (InComment)
21   Возвращает FString::Printf(TEXT("%s[%d]: %hs: %s"), *File, InLine, InFunction, **InComment)
23 Иначе
25   Возвращает FString::Printf(TEXT("%s[%d]: %hs"), *File, InLine, InFunction)
```

<a id="sym-876306"></a>

## FDMUtils::MaterialPropertyTypeToTextureSetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMUtils.cpp, строка 30 · function

```
EDMTextureSetMaterialProperty FDMUtils::MaterialPropertyTypeToTextureSetMaterialProperty(EDMMaterialPropertyType InPropertyType)
```

AST · строки 30–88

```
32 Выбор ветви — switch (InPropertyType)
34   Ветка EDMMaterialPropertyType::BaseColor
35     Возвращает EDMTextureSetMaterialProperty::BaseColor
37   Ветка EDMMaterialPropertyType::EmissiveColor
38     Возвращает EDMTextureSetMaterialProperty::EmissiveColor
40   Ветка EDMMaterialPropertyType::Opacity
41     Возвращает EDMTextureSetMaterialProperty::Opacity
43   Ветка EDMMaterialPropertyType::OpacityMask
44     Возвращает EDMTextureSetMaterialProperty::OpacityMask
46   Ветка EDMMaterialPropertyType::Roughness
47     Возвращает EDMTextureSetMaterialProperty::Roughness
49   Ветка EDMMaterialPropertyType::Specular
50     Возвращает EDMTextureSetMaterialProperty::Specular
52   Ветка EDMMaterialPropertyType::Metallic
53     Возвращает EDMTextureSetMaterialProperty::Metallic
55   Ветка EDMMaterialPropertyType::Normal
56     Возвращает EDMTextureSetMaterialProperty::Normal
58   Ветка EDMMaterialPropertyType::PixelDepthOffset
59     Возвращает EDMTextureSetMaterialProperty::PixelDepthOffset
61   Ветка EDMMaterialPropertyType::WorldPositionOffset
62     Возвращает EDMTextureSetMaterialProperty::WorldPositionOffset
64   Ветка EDMMaterialPropertyType::AmbientOcclusion
65     Возвращает EDMTextureSetMaterialProperty::AmbientOcclusion
67   Ветка EDMMaterialPropertyType::Anisotropy
68     Возвращает EDMTextureSetMaterialProperty::Anisotropy
70   Ветка EDMMaterialPropertyType::Refraction
71     Возвращает EDMTextureSetMaterialProperty::Refraction
73   Ветка EDMMaterialPropertyType::Tangent
74     Возвращает EDMTextureSetMaterialProperty::Tangent
76   Ветка EDMMaterialPropertyType::Displacement
77     Возвращает EDMTextureSetMaterialProperty::Displacement
79   Ветка EDMMaterialPropertyType::SubsurfaceColor
80     Возвращает EDMTextureSetMaterialProperty::SubsurfaceColor
82   Ветка EDMMaterialPropertyType::SurfaceThickness
83     Возвращает EDMTextureSetMaterialProperty::SurfaceThickness
85   Ветка default
86     Возвращает EDMTextureSetMaterialProperty::None
```

<a id="sym-876307"></a>

## FDMUtils::TextureSetMaterialPropertyToMaterialPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMUtils.cpp, строка 90 · function

```
EDMMaterialPropertyType FDMUtils::TextureSetMaterialPropertyToMaterialPropertyType(EDMTextureSetMaterialProperty InPropertyType)
```

AST · строки 90–148

```
92 Выбор ветви — switch (InPropertyType)
94   Ветка EDMTextureSetMaterialProperty::BaseColor
95     Возвращает EDMMaterialPropertyType::BaseColor
97   Ветка EDMTextureSetMaterialProperty::EmissiveColor
98     Возвращает EDMMaterialPropertyType::EmissiveColor
100   Ветка EDMTextureSetMaterialProperty::Opacity
101     Возвращает EDMMaterialPropertyType::Opacity
103   Ветка EDMTextureSetMaterialProperty::OpacityMask
104     Возвращает EDMMaterialPropertyType::OpacityMask
106   Ветка EDMTextureSetMaterialProperty::Roughness
107     Возвращает EDMMaterialPropertyType::Roughness
109   Ветка EDMTextureSetMaterialProperty::Specular
110     Возвращает EDMMaterialPropertyType::Specular
112   Ветка EDMTextureSetMaterialProperty::Metallic
113     Возвращает EDMMaterialPropertyType::Metallic
115   Ветка EDMTextureSetMaterialProperty::Normal
116     Возвращает EDMMaterialPropertyType::Normal
118   Ветка EDMTextureSetMaterialProperty::PixelDepthOffset
119     Возвращает EDMMaterialPropertyType::PixelDepthOffset
121   Ветка EDMTextureSetMaterialProperty::WorldPositionOffset
122     Возвращает EDMMaterialPropertyType::WorldPositionOffset
124   Ветка EDMTextureSetMaterialProperty::AmbientOcclusion
125     Возвращает EDMMaterialPropertyType::AmbientOcclusion
127   Ветка EDMTextureSetMaterialProperty::Anisotropy
128     Возвращает EDMMaterialPropertyType::Anisotropy
130   Ветка EDMTextureSetMaterialProperty::Refraction
131     Возвращает EDMMaterialPropertyType::Refraction
133   Ветка EDMTextureSetMaterialProperty::Tangent
134     Возвращает EDMMaterialPropertyType::Tangent
136   Ветка EDMTextureSetMaterialProperty::Displacement
137     Возвращает EDMMaterialPropertyType::Displacement
139   Ветка EDMTextureSetMaterialProperty::SubsurfaceColor
140     Возвращает EDMMaterialPropertyType::SubsurfaceColor
142   Ветка EDMTextureSetMaterialProperty::SurfaceThickness
143     Возвращает EDMMaterialPropertyType::SurfaceThickness
145   Ветка default
146     Возвращает EDMMaterialPropertyType::None
```

<a id="sym-876308"></a>

## FDMUtils::MaterialPropertyTypeToMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMUtils.cpp, строка 150 · function

```
EMaterialProperty FDMUtils::MaterialPropertyTypeToMaterialProperty(EDMMaterialPropertyType InPropertyType)
```

AST · строки 150–208

```
152 Выбор ветви — switch (InPropertyType)
154   Ветка EDMMaterialPropertyType::BaseColor
155     Возвращает EMaterialProperty::MP_BaseColor
157   Ветка EDMMaterialPropertyType::EmissiveColor
158     Возвращает EMaterialProperty::MP_EmissiveColor
160   Ветка EDMMaterialPropertyType::Opacity
161     Возвращает EMaterialProperty::MP_Opacity
163   Ветка EDMMaterialPropertyType::OpacityMask
164     Возвращает EMaterialProperty::MP_OpacityMask
166   Ветка EDMMaterialPropertyType::Roughness
167     Возвращает EMaterialProperty::MP_Roughness
169   Ветка EDMMaterialPropertyType::Specular
170     Возвращает EMaterialProperty::MP_Specular
172   Ветка EDMMaterialPropertyType::Metallic
173     Возвращает EMaterialProperty::MP_Metallic
175   Ветка EDMMaterialPropertyType::Normal
176     Возвращает EMaterialProperty::MP_Normal
178   Ветка EDMMaterialPropertyType::PixelDepthOffset
179     Возвращает EMaterialProperty::MP_PixelDepthOffset
181   Ветка EDMMaterialPropertyType::WorldPositionOffset
182     Возвращает EMaterialProperty::MP_WorldPositionOffset
184   Ветка EDMMaterialPropertyType::AmbientOcclusion
185     Возвращает EMaterialProperty::MP_AmbientOcclusion
187   Ветка EDMMaterialPropertyType::Anisotropy
188     Возвращает EMaterialProperty::MP_Anisotropy
190   Ветка EDMMaterialPropertyType::Refraction
191     Возвращает EMaterialProperty::MP_Refraction
193   Ветка EDMMaterialPropertyType::Tangent
194     Возвращает EMaterialProperty::MP_Tangent
196   Ветка EDMMaterialPropertyType::Displacement
197     Возвращает EMaterialProperty::MP_Displacement
199   Ветка EDMMaterialPropertyType::SubsurfaceColor
200     Возвращает EMaterialProperty::MP_SubsurfaceColor
202   Ветка EDMMaterialPropertyType::SurfaceThickness
203     Возвращает EMaterialProperty::MP_SurfaceThickness
205   Ветка default
206     Возвращает EMaterialProperty::MP_MAX
```

<a id="sym-876309"></a>

## FDMUtils::MaterialPropertyToMaterialPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Private/Utils/DMUtils.cpp, строка 210 · function

```
EDMMaterialPropertyType FDMUtils::MaterialPropertyToMaterialPropertyType(EMaterialProperty InPropertyType)
```

AST · строки 210–268

```
212 Выбор ветви — switch (InPropertyType)
214   Ветка EMaterialProperty::MP_BaseColor
215     Возвращает EDMMaterialPropertyType::BaseColor
217   Ветка EMaterialProperty::MP_EmissiveColor
218     Возвращает EDMMaterialPropertyType::EmissiveColor
220   Ветка EMaterialProperty::MP_Opacity
221     Возвращает EDMMaterialPropertyType::Opacity
223   Ветка EMaterialProperty::MP_OpacityMask
224     Возвращает EDMMaterialPropertyType::OpacityMask
226   Ветка EMaterialProperty::MP_Roughness
227     Возвращает EDMMaterialPropertyType::Roughness
229   Ветка EMaterialProperty::MP_Specular
230     Возвращает EDMMaterialPropertyType::Specular
232   Ветка EMaterialProperty::MP_Metallic
233     Возвращает EDMMaterialPropertyType::Metallic
235   Ветка EMaterialProperty::MP_Normal
236     Возвращает EDMMaterialPropertyType::Normal
238   Ветка EMaterialProperty::MP_PixelDepthOffset
239     Возвращает EDMMaterialPropertyType::PixelDepthOffset
241   Ветка EMaterialProperty::MP_WorldPositionOffset
242     Возвращает EDMMaterialPropertyType::WorldPositionOffset
244   Ветка EMaterialProperty::MP_AmbientOcclusion
245     Возвращает EDMMaterialPropertyType::AmbientOcclusion
247   Ветка EMaterialProperty::MP_Anisotropy
248     Возвращает EDMMaterialPropertyType::Anisotropy
250   Ветка EMaterialProperty::MP_Refraction
251     Возвращает EDMMaterialPropertyType::Refraction
253   Ветка EMaterialProperty::MP_Tangent
254     Возвращает EDMMaterialPropertyType::Tangent
256   Ветка EMaterialProperty::MP_Displacement
257     Возвращает EDMMaterialPropertyType::Displacement
259   Ветка EMaterialProperty::MP_SubsurfaceColor
260     Возвращает EDMMaterialPropertyType::SubsurfaceColor
262   Ветка EMaterialProperty::MP_SurfaceThickness
263     Возвращает EDMMaterialPropertyType::SurfaceThickness
265   Ветка default
266     Возвращает EDMMaterialPropertyType::None
```

<a id="sym-876310"></a>

## UDMMaterialComponent::CanClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 37 · prototype

```
bool UDMMaterialComponent::CanClean()
```

[Разбор связанной реализации](symbols-0876.md#sym-875702)

Комментарий исходника

```
Returns true if we can attempt to un-dirty a component.
```

<a id="sym-876311"></a>

## UDMMaterialComponent::PreventClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 40 · prototype

```
void UDMMaterialComponent::PreventClean(double InDelayFor=MinTimeBeforeClean)
```

[Разбор связанной реализации](symbols-0876.md#sym-875703)

Комментарий исходника

```
Called to prevent cleaning for InDelayFor. *
```

<a id="sym-876312"></a>

## UDMMaterialComponent::UDMMaterialComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 43 · prototype

```
UDMMaterialComponent::UDMMaterialComponent()
```

[Разбор связанной реализации](symbols-0876.md#sym-875688)

<a id="sym-876313"></a>

## UDMMaterialComponent::IsComponentValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 47 · prototype

```
bool UDMMaterialComponent::IsComponentValid() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875690)

Комментарий исходника

```
Checks object flags and IsValid()
```

<a id="sym-876314"></a>

## UDMMaterialComponent::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 51 · prototype

```
UDMMaterialComponent * UDMMaterialComponent::GetComponentByPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875691)

Комментарий исходника

```
Searches the component for a specific component based on a path.
```

<a id="sym-876315"></a>

## UDMMaterialComponent::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 54 · prototype

```
UDMMaterialComponent * UDMMaterialComponent::GetComponentByPath(FDMComponentPath & InPath) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875692)

Комментарий исходника

```
Searches the component for a specific component based on a path.
```

<a id="sym-876316"></a>

## UDMMaterialComponent::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 57 · function

```
UDMMaterialComponent * UDMMaterialComponent::GetComponentByPath(FDMComponentPath & InPath) const
```

AST · строки 57–60

```
59 Возвращает Cast<InComponentClass>(GetComponentByPath(InPath))
```

<a id="sym-876317"></a>

## UDMMaterialComponent::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 64 · prototype

```
void UDMMaterialComponent::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875694)

Комментарий исходника

```
Event that is triggered when this component, or a sub-component, changes to trigger other updates in the model.
```

<a id="sym-876318"></a>

## UDMMaterialComponent::GetComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 69 · prototype

```
FString UDMMaterialComponent::GetComponentPath() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875695)

Комментарий исходника

```
Returns the complete path from the model to this component.
```

<a id="sym-876319"></a>

## UDMMaterialComponent::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 73 · prototype

```
UDMMaterialComponent * UDMMaterialComponent::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875698)

Комментарий исходника

```
Returns the component that owns this component in the model hierarchy.
```

<a id="sym-876320"></a>

## UDMMaterialComponent::GetTypedParent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 77 · prototype

```
UDMMaterialComponent * UDMMaterialComponent::GetTypedParent(UClass * InParentClass,bool bInAllowSubclasses) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875699)

Комментарий исходника

```
Returns the first in the model hierarchy above this component of the given type.
```

<a id="sym-876321"></a>

## UDMMaterialComponent::GetTypedParent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 80 · function

```
InParentClass * UDMMaterialComponent::GetTypedParent(bool bInAllowSubclasses) const
```

AST · строки 80–83

```
82 Возвращает Cast<InParentClass>(GetTypedParent(InParentClass::StaticClass(), bInAllowSubclasses))
```

<a id="sym-876322"></a>

## UDMMaterialComponent::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 87 · prototype

```
FText UDMMaterialComponent::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875700)

Комментарий исходника

```
Returns a description of this class/object.
```

<a id="sym-876323"></a>

## UDMMaterialComponent::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 90 · prototype

```
FSlateIcon UDMMaterialComponent::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875701)

Комментарий исходника

```
Returns a brush which indicates this component (type)
```

<a id="sym-876324"></a>

## UDMMaterialComponent::NeedsClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 93 · prototype

```
bool UDMMaterialComponent::NeedsClean()
```

[Разбор связанной реализации](symbols-0876.md#sym-875704)

Комментарий исходника

```
Returns true if this component has been marked dirty.
```

<a id="sym-876325"></a>

## UDMMaterialComponent::DoClean

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 96 · prototype

```
void UDMMaterialComponent::DoClean()
```

[Разбор связанной реализации](symbols-0876.md#sym-875705)

Комментарий исходника

```
Performs whatever operation is involved in cleaning this component.
```

<a id="sym-876326"></a>

## UDMMaterialComponent::GetComponentState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 99 · function

```
EDMComponentLifetimeState UDMMaterialComponent::GetComponentState() const
```

AST · строки 99–99

```
99 Возвращает ComponentState
```

<a id="sym-876327"></a>

## UDMMaterialComponent::IsComponentCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 103 · function

```
bool UDMMaterialComponent::IsComponentCreated() const
```

Результат определяет оператор == для левого операнда ComponentState и правого операнда EDMComponentLifetimeState::Created.

AST · строки 103–103

```
103 Возвращает ComponentState == EDMComponentLifetimeState::Created
```

<a id="sym-876328"></a>

## UDMMaterialComponent::HasComponentBeenCreated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 107 · function

```
bool UDMMaterialComponent::HasComponentBeenCreated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–110

```
109 Возвращает true
```

<a id="sym-876329"></a>

## UDMMaterialComponent::IsComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 114 · function

```
bool UDMMaterialComponent::IsComponentAdded() const
```

Результат определяет оператор == для левого операнда ComponentState и правого операнда EDMComponentLifetimeState::Added.

AST · строки 114–114

```
114 Возвращает ComponentState == EDMComponentLifetimeState::Added
```

<a id="sym-876330"></a>

## UDMMaterialComponent::HasComponentBeenAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 118 · function

```
bool UDMMaterialComponent::HasComponentBeenAdded() const
```

Результат определяет оператор >= для левого операнда ComponentState и правого операнда EDMComponentLifetimeState::Added.

AST · строки 118–118

```
118 Возвращает ComponentState >= EDMComponentLifetimeState::Added
```

<a id="sym-876331"></a>

## UDMMaterialComponent::IsComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 122 · function

```
bool UDMMaterialComponent::IsComponentRemoved() const
```

Результат определяет оператор == для левого операнда ComponentState и правого операнда EDMComponentLifetimeState::Removed.

AST · строки 122–122

```
122 Возвращает ComponentState == EDMComponentLifetimeState::Removed
```

<a id="sym-876332"></a>

## UDMMaterialComponent::HasComponentBeenRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 126 · function

```
bool UDMMaterialComponent::HasComponentBeenRemoved() const
```

Результат определяет оператор >= для левого операнда ComponentState и правого операнда EDMComponentLifetimeState::Removed.

AST · строки 126–126

```
126 Возвращает ComponentState >= EDMComponentLifetimeState::Removed
```

<a id="sym-876333"></a>

## UDMMaterialComponent::SetComponentState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 130 · prototype

```
void UDMMaterialComponent::SetComponentState(EDMComponentLifetimeState InNewState)
```

[Разбор связанной реализации](symbols-0876.md#sym-875706)

Комментарий исходника

```
Changes the component state to a new one. Should not be used to set it back to Created.
```

<a id="sym-876334"></a>

## UDMMaterialComponent::GetEditableProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 134 · function

```
const TArray<FName> & UDMMaterialComponent::GetEditableProperties() const
```

Границы Ctags · строки 134–134

```
134 Возвращает EditableProperties
```

<a id="sym-876335"></a>

## UDMMaterialComponent::IsPropertyVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 138 · function

```
bool UDMMaterialComponent::IsPropertyVisible(FName InProperty) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–138

```
138 Возвращает true
```

<a id="sym-876336"></a>

## UDMMaterialComponent::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 141 · prototype

```
FString UDMMaterialComponent::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875696)

Комментарий исходника

```
Returns the part of the component representing just this object
```

<a id="sym-876337"></a>

## UDMMaterialComponent::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 144 · prototype

```
void UDMMaterialComponent::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875708)

Комментарий исходника

```
Called to ensure that the object hierarchy is correct.
```

<a id="sym-876338"></a>

## UDMMaterialComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 146 · function

```
UDMMaterialComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnUpdate,UDMMaterialComponent *,UDMMaterialComponent *,EDMUpdateType)
```

Границы Ctags · строки 146–154

```
154 Возвращает OnUpdate
```

<a id="sym-876339"></a>

## UDMMaterialComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 156 · function

```
UDMMaterialComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLifetimeStateChanged,UDMMaterialComponent *,EDMComponentLifetimeState)
```

Границы Ctags · строки 156–159

```
159 Возвращает OnAdded
```

<a id="sym-876340"></a>

## UDMMaterialComponent::GetOnRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 162 · function

```
FOnLifetimeStateChanged::RegistrationType & UDMMaterialComponent::GetOnRemoved()
```

Границы Ctags · строки 162–162

```
162 Возвращает OnRemoved
```

<a id="sym-876341"></a>

## UDMMaterialComponent::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 165 · prototype

```
bool UDMMaterialComponent::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0876.md#sym-875709)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876342"></a>

## UDMMaterialComponent::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 166 · prototype

```
void UDMMaterialComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875707)

<a id="sym-876343"></a>

## UDMMaterialComponent::GetOuterSafe

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 191 · prototype

```
UObject * UDMMaterialComponent::GetOuterSafe() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875689)

Комментарий исходника

```
Does some checks to see whether the out is safe to retrieve and retrieves it.
```

<a id="sym-876344"></a>

## UDMMaterialComponent::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 194 · prototype

```
UDMMaterialComponent * UDMMaterialComponent::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875693)

Комментарий исходника

```
Searches the component for a specific component based on a path.
```

<a id="sym-876345"></a>

## UDMMaterialComponent::MarkComponentDirty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 197 · prototype

```
void UDMMaterialComponent::MarkComponentDirty()
```

[Разбор связанной реализации](symbols-0876.md#sym-875713)

Комментарий исходника

```
Marks this component as needed to be cleaned. Preview materials updates, etc.
```

<a id="sym-876346"></a>

## UDMMaterialComponent::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 201 · prototype

```
void UDMMaterialComponent::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875697)

Комментарий исходника

```
Allows this object to modify the child path when generating a path.
```

<a id="sym-876347"></a>

## UDMMaterialComponent::OnComponentStateChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 204 · prototype

```
void UDMMaterialComponent::OnComponentStateChange(EDMComponentLifetimeState InNewState)
```

[Разбор связанной реализации](symbols-0876.md#sym-875710)

Комментарий исходника

```
Called when a component state changes to call the enter state functions.
```

<a id="sym-876348"></a>

## UDMMaterialComponent::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 207 · prototype

```
void UDMMaterialComponent::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0876.md#sym-875711)

Комментарий исходника

```
Called when a component enters the Added state.
```

<a id="sym-876349"></a>

## UDMMaterialComponent::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponent.h, строка 210 · prototype

```
void UDMMaterialComponent::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0876.md#sym-875712)

Комментарий исходника

```
Called when a component enters the Removed state.
```

<a id="sym-876350"></a>

## UDMMaterialComponentDynamic::UDMMaterialComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 25 · prototype

```
UDMMaterialComponentDynamic::UDMMaterialComponentDynamic()
```

[Разбор связанной реализации](symbols-0876.md#sym-875714)

<a id="sym-876351"></a>

## UDMMaterialComponentDynamic::~UDMMaterialComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 27 · prototype

```
UDMMaterialComponentDynamic::~UDMMaterialComponentDynamic()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-876352"></a>

## UDMMaterialComponentDynamic::GetMaterialModelDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 30 · prototype

```
UDynamicMaterialModelDynamic * UDMMaterialComponentDynamic::GetMaterialModelDynamic() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875715)

<a id="sym-876353"></a>

## UDMMaterialComponentDynamic::GetParentComponentName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 33 · prototype

```
FName UDMMaterialComponentDynamic::GetParentComponentName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875716)

<a id="sym-876354"></a>

## UDMMaterialComponentDynamic::GeResolvedParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 37 · prototype

```
UDMMaterialComponent * UDMMaterialComponentDynamic::GeResolvedParentComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875717)

Комментарий исходника

```
Resolves and returns the component this dynamic one is based on.
```

<a id="sym-876355"></a>

## UDMMaterialComponentDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 41 · prototype

```
void UDMMaterialComponentDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876356"></a>

## UDMMaterialComponentDynamic::BeginDestroy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 46 · prototype

```
void UDMMaterialComponentDynamic::BeginDestroy()
```

[Разбор связанной реализации](symbols-0876.md#sym-875719)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876357"></a>

## UDMMaterialComponentDynamic::ResolveParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 57 · prototype

```
void UDMMaterialComponentDynamic::ResolveParentComponent()
```

[Разбор связанной реализации](symbols-0876.md#sym-875720)

<a id="sym-876358"></a>

## UDMMaterialComponentDynamic::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialComponentDynamic.h, строка 60 · prototype

```
UDMMaterialComponent * UDMMaterialComponentDynamic::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875721)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876359"></a>

## UDMMaterialLinkedComponent::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialLinkedComponent.h, строка 17 · prototype

```
UDMMaterialComponent * UDMMaterialLinkedComponent::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875722)

Комментарий исходника

```
Returns the linked parent component.
```

<a id="sym-876360"></a>

## UDMMaterialLinkedComponent::SetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialLinkedComponent.h, строка 21 · prototype

```
void UDMMaterialLinkedComponent::SetParentComponent(UDMMaterialComponent * InParentComponent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875723)

Комментарий исходника

```
Sets the linked parent component.
```

<a id="sym-876361"></a>

## UDMMaterialLinkedComponent::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialLinkedComponent.h, строка 24 · prototype

```
void UDMMaterialLinkedComponent::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875724)

Комментарий исходника

```
Sets the parent component to the InParent parameter.
```

<a id="sym-876362"></a>

## UDMMaterialParameter::UDMMaterialParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 21 · prototype

```
UDMMaterialParameter::UDMMaterialParameter()
```

[Разбор связанной реализации](symbols-0876.md#sym-875725)

<a id="sym-876363"></a>

## UDMMaterialParameter::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 24 · prototype

```
UDynamicMaterialModel * UDMMaterialParameter::GetMaterialModel() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875726)

<a id="sym-876364"></a>

## UDMMaterialParameter::GetParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 27 · function

```
FName UDMMaterialParameter::GetParameterName() const
```

AST · строки 27–27

```
27 Возвращает ParameterName
```

<a id="sym-876365"></a>

## UDMMaterialParameter::RenameParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 32 · prototype

```
void UDMMaterialParameter::RenameParameter(FName InBaseParameterName)
```

[Разбор связанной реализации](symbols-0876.md#sym-875727)

Комментарий исходника

```
Changes the parameter name registered with the Model.
```

<a id="sym-876366"></a>

## UDMMaterialParameter::BeginDestroy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 36 · prototype

```
void UDMMaterialParameter::BeginDestroy()
```

[Разбор связанной реализации](symbols-0876.md#sym-875730)

Комментарий исходника

```
Unregisters the parameter name with the model.
```

<a id="sym-876367"></a>

## UDMMaterialParameter::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 40 · prototype

```
void UDMMaterialParameter::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875728)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876368"></a>

## UDMMaterialParameter::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialParameter.h, строка 52 · prototype

```
void UDMMaterialParameter::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0876.md#sym-875729)

Комментарий исходника

```
Unregisters the parameter name with the model.
```

<a id="sym-876369"></a>

## UDMMaterialValue::CreateMaterialValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 48 · prototype

```
UDMMaterialValue * UDMMaterialValue::CreateMaterialValue(UDynamicMaterialModel * InMaterialModel,const FString & InName,TSubclassOf<UDMMaterialValue> InValueClass,bool bInLocal)
```

[Разбор связанной реализации](symbols-0876.md#sym-875731)

Комментарий исходника

```
Creates a new material value and initializes it with the given material model.
```

<a id="sym-876370"></a>

## UDMMaterialValue::UDMMaterialValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 51 · prototype

```
UDMMaterialValue::UDMMaterialValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875732)

<a id="sym-876371"></a>

## UDMMaterialValue::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 55 · prototype

```
UDynamicMaterialModel * UDMMaterialValue::GetMaterialModel() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875734)

Комментарий исходника

```
Returns the owning material model (this object's Outer).
```

<a id="sym-876372"></a>

## UDMMaterialValue::GetType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 59 · function

```
EDMValueType UDMMaterialValue::GetType() const
```

AST · строки 59–59

```
59 Возвращает Type
```

<a id="sym-876373"></a>

## UDMMaterialValue::GetTypeName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 64 · prototype

```
FText UDMMaterialValue::GetTypeName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875735)

Комментарий исходника

```
Uses the Value Definition Library to get the type name of the base enum type.
```

<a id="sym-876374"></a>

## UDMMaterialValue::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 68 · prototype

```
FText UDMMaterialValue::GetDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875736)

Комментарий исходника

```
Combination of parameter name and type name. May be an automatically generated parameter name.
```

<a id="sym-876375"></a>

## UDMMaterialValue::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 71 · function

```
bool UDMMaterialValue::IsDefaultValue() const
```

Границы Ctags · строки 71–73

```
73 Возвращает !IsDefaultValue()
```

<a id="sym-876376"></a>

## UDMMaterialValue::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 79 · prototype

```
void UDMMaterialValue::ApplyDefaultValue()
```

Явное объявление · строки 79–79

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876377"></a>

## UDMMaterialValue::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 87 · function

```
void UDMMaterialValue::ResetDefaultValue()
```

Границы Ctags · строки 87–92

```
92 Возвращает bLocal
```

<a id="sym-876378"></a>

## UDMMaterialValue::GetParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 96 · function

```
UDMMaterialParameter * UDMMaterialValue::GetParameter() const
```

AST · строки 96–96

```
96 Возвращает Parameter
```

<a id="sym-876379"></a>

## UDMMaterialValue::GetMaterialParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 100 · prototype

```
FName UDMMaterialValue::GetMaterialParameterName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875741)

Комментарий исходника

```
Returns the specifically set parameter name or an automatically generated parameter name.
```

<a id="sym-876380"></a>

## UDMMaterialValue::SetParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 109 · prototype

```
bool UDMMaterialValue::SetParameterName(FName InBaseName)
```

[Разбор связанной реализации](symbols-0876.md#sym-875743)

Комментарий исходника

```
Sets a specific parameter name, overriding the automatic one if a base name is provided, or resetting back to the original
if a base name is not provider (NAME_None). When setting a specific name a parameter component is created and registered
with the Model.
```

<a id="sym-876381"></a>

## UDMMaterialValue::GetParameterGroup

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 112 · prototype

```
EDMMaterialParameterGroup UDMMaterialValue::GetParameterGroup() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875744)

Комментарий исходника

```
Determines the group this value's parameter will be in in the Material.
```

<a id="sym-876382"></a>

## UDMMaterialValue::GetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 115 · function

```
bool UDMMaterialValue::GetShouldExposeParameter() const
```

AST · строки 115–115

```
115 Возвращает bExposeParameter
```

<a id="sym-876383"></a>

## UDMMaterialValue::SetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 118 · prototype

```
void UDMMaterialValue::SetShouldExposeParameter(bool bInExpose)
```

[Разбор связанной реализации](symbols-0876.md#sym-875745)

<a id="sym-876384"></a>

## UDMMaterialValue::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 120 · prototype

```
void UDMMaterialValue::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

Явное объявление · строки 120–120

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876385"></a>

## UDMMaterialValue::IsWholeLayerValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 132 · function

```
bool UDMMaterialValue::IsWholeLayerValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-876386"></a>

## UDMMaterialValue::AllowEditValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 135 · function

```
bool UDMMaterialValue::AllowEditValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–135

```
135 Возвращает true
```

<a id="sym-876387"></a>

## UDMMaterialValue::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 138 · prototype

```
void UDMMaterialValue::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

Явное объявление · строки 138–138

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876388"></a>

## UDMMaterialValue::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 147 · prototype

```
void UDMMaterialValue::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875750)

<a id="sym-876389"></a>

## UDMMaterialValue::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 153 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValue::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875748)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876390"></a>

## UDMMaterialValue::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 154 · prototype

```
bool UDMMaterialValue::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875749)

<a id="sym-876391"></a>

## UDMMaterialValue::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 159 · prototype

```
bool UDMMaterialValue::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0876.md#sym-875751)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876392"></a>

## UDMMaterialValue::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 160 · prototype

```
void UDMMaterialValue::PostEditUndo()
```

[Разбор связанной реализации](symbols-0876.md#sym-875752)

<a id="sym-876393"></a>

## UDMMaterialValue::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 161 · prototype

```
void UDMMaterialValue::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875753)

<a id="sym-876394"></a>

## UDMMaterialValue::PostCDOContruct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 162 · prototype

```
void UDMMaterialValue::PostCDOContruct()
```

[Разбор связанной реализации](symbols-0876.md#sym-875738)

<a id="sym-876395"></a>

## UDMMaterialValue::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 163 · prototype

```
void UDMMaterialValue::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875739)

<a id="sym-876396"></a>

## UDMMaterialValue::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 164 · prototype

```
void UDMMaterialValue::PostEditImport()
```

[Разбор связанной реализации](symbols-0876.md#sym-875740)

<a id="sym-876397"></a>

## UDMMaterialValue::UDMMaterialValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 196 · prototype

```
UDMMaterialValue::UDMMaterialValue(EDMValueType InType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875733)

<a id="sym-876398"></a>

## UDMMaterialValue::OnValueChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 199 · prototype

```
void UDMMaterialValue::OnValueChanged(EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875754)

Комментарий исходника

```
Called when the value changes to call this component's and the parent component's Update if possible.
```

<a id="sym-876399"></a>

## UDMMaterialValue::GenerateAutomaticParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 203 · prototype

```
FName UDMMaterialValue::GenerateAutomaticParameterName() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875755)

Комментарий исходника

```
Generates an automatic path name based on the component hierarchy
```

<a id="sym-876400"></a>

## UDMMaterialValue::UpdateCachedParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 206 · prototype

```
void UDMMaterialValue::UpdateCachedParameterName(bool bInResetName)
```

[Разбор связанной реализации](symbols-0876.md#sym-875756)

Комментарий исходника

```
Updates the cached parameter name based on the Parameter object or the above method.
```

<a id="sym-876401"></a>

## UDMMaterialValue::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 210 · prototype

```
UDMMaterialComponent * UDMMaterialValue::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875742)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876402"></a>

## UDMMaterialValue::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 215 · prototype

```
void UDMMaterialValue::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0876.md#sym-875746)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876403"></a>

## UDMMaterialValue::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValue.h, строка 216 · prototype

```
void UDMMaterialValue::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0876.md#sym-875747)

<a id="sym-876404"></a>

## UDMMaterialValueDynamic::CreateValueDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 29 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueDynamic::CreateValueDynamic(TSubclassOf<UDMMaterialValueDynamic> InInstanceValueClass,UDynamicMaterialModelDynamic * InMaterialModelDynamic,UDMMaterialValue * InParentValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875759)

Комментарий исходника

```
Creates a value dynamic and initializes it with the given Material Designer Model Dyanmic.
```

<a id="sym-876405"></a>

## UDMMaterialValueDynamic::CreateValueDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 33 · function

```
InValueClass * UDMMaterialValueDynamic::CreateValueDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic,UDMMaterialValue * InParentValue)
```

AST · строки 33–36

```
35 Возвращает Cast<InValueClass>(CreateValueDynamic(InValueClass::StaticClass(), InMaterialModelDynamic, InParentValue))
```

<a id="sym-876406"></a>

## UDMMaterialValueDynamic::GetParentValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 41 · prototype

```
UDMMaterialValue * UDMMaterialValueDynamic::GetParentValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875761)

Комментарий исходника

```
Resolves (if necessary) and returns the value this dynamic value is based on.
```

<a id="sym-876407"></a>

## UDMMaterialValueDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 46 · function

```
bool UDMMaterialValueDynamic::IsDefaultValue() const
```

Границы Ctags · строки 46–48

```
48 Возвращает !IsDefaultValue()
```

<a id="sym-876408"></a>

## UDMMaterialValueDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 51 · prototype

```
void UDMMaterialValueDynamic::ApplyDefaultValue()
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876409"></a>

## UDMMaterialValueDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 56 · prototype

```
void UDMMaterialValueDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876410"></a>

## UDMMaterialValueDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 64 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875763)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876411"></a>

## UDMMaterialValueDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 65 · prototype

```
bool UDMMaterialValueDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875764)

<a id="sym-876412"></a>

## UDMMaterialValueDynamic::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 70 · prototype

```
void UDMMaterialValueDynamic::PostEditUndo()
```

[Разбор связанной реализации](symbols-0876.md#sym-875765)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876413"></a>

## UDMMaterialValueDynamic::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 71 · prototype

```
void UDMMaterialValueDynamic::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875766)

<a id="sym-876414"></a>

## UDMMaterialValueDynamic::OnValueChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 77 · prototype

```
void UDMMaterialValueDynamic::OnValueChanged()
```

[Разбор связанной реализации](symbols-0876.md#sym-875767)

Комментарий исходника

```
Call when this value dynamic changes and calls Update.
```

<a id="sym-876415"></a>

## UDMMaterialValueDynamic::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMMaterialValueDynamic.h, строка 81 · prototype

```
void UDMMaterialValueDynamic::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0876.md#sym-875768)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876416"></a>

## UDMRenderTargetRenderer::CreateRenderTargetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 25 · prototype

```
UDMRenderTargetRenderer * UDMRenderTargetRenderer::CreateRenderTargetRenderer(TSubclassOf<UDMRenderTargetRenderer> InRendererClass,UDMMaterialValueRenderTarget * InRenderTargetValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875769)

Комментарий исходника

```
Creates a render of the given class and initializes it.
```

<a id="sym-876417"></a>

## UDMRenderTargetRenderer::CreateRenderTargetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 30 · function

```
InRendererClass * UDMRenderTargetRenderer::CreateRenderTargetRenderer(UDMMaterialValueRenderTarget * InRenderTargetValue)
```

AST · строки 30–33

```
32 Возвращает Cast<InRendererClass>(CreateRenderTargetRenderer(InRendererClass::StaticClass(), InRenderTargetValue))
```

<a id="sym-876418"></a>

## UDMRenderTargetRenderer::GetRenderTargetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 37 · prototype

```
UDMMaterialValueRenderTarget * UDMRenderTargetRenderer::GetRenderTargetValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875770)

Комментарий исходника

```
Returns the render target value (the object's Outer).
```

<a id="sym-876419"></a>

## UDMRenderTargetRenderer::UpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 41 · prototype

```
void UDMRenderTargetRenderer::UpdateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875771)

Комментарий исходника

```
Updates the contents of the render target, redrawing and possibly resizing it.
```

<a id="sym-876420"></a>

## UDMRenderTargetRenderer::AsyncUpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 45 · prototype

```
void UDMRenderTargetRenderer::AsyncUpdateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875772)

Комментарий исходника

```
Updates the contents of the render target, redrawing and possibly resizing it, at the end of the frame.
```

<a id="sym-876421"></a>

## UDMRenderTargetRenderer::FlushUpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 48 · prototype

```
void UDMRenderTargetRenderer::FlushUpdateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875773)

Комментарий исходника

```
Will trigger the end of frame update if it is currently queued.
```

<a id="sym-876422"></a>

## UDMRenderTargetRenderer::IsUpdating

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 52 · function

```
bool UDMRenderTargetRenderer::IsUpdating() const
```

AST · строки 52–52

```
52 Возвращает bUpdating
```

<a id="sym-876423"></a>

## UDMRenderTargetRenderer::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 55 · prototype

```
TSharedPtr<FJsonValue> UDMRenderTargetRenderer::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875774)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876424"></a>

## UDMRenderTargetRenderer::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 56 · prototype

```
bool UDMRenderTargetRenderer::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875775)

<a id="sym-876425"></a>

## UDMRenderTargetRenderer::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 61 · prototype

```
FText UDMRenderTargetRenderer::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875776)

<a id="sym-876426"></a>

## UDMRenderTargetRenderer::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 63 · prototype

```
void UDMRenderTargetRenderer::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875777)

<a id="sym-876427"></a>

## UDMRenderTargetRenderer::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMRenderTargetRenderer.h, строка 67 · prototype

```
void UDMRenderTargetRenderer::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875778)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876428"></a>

## UDMTextureUV::CreateTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 88 · prototype

```
UDMTextureUV * UDMTextureUV::CreateTextureUV(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0876.md#sym-875819)

<a id="sym-876429"></a>

## UDMTextureUV::UDMTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 91 · prototype

```
UDMTextureUV::UDMTextureUV()
```

[Разбор связанной реализации](symbols-0876.md#sym-875779)

<a id="sym-876430"></a>

## UDMTextureUV::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 99 · prototype

```
UDynamicMaterialModel * UDMTextureUV::GetMaterialModel() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875801)

<a id="sym-876431"></a>

## UDMTextureUV::GetUVSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 103 · function

```
EDMUVSource UDMTextureUV::GetUVSource() const
```

AST · строки 103–103

```
103 Возвращает UVSource
```

<a id="sym-876432"></a>

## UDMTextureUV::SetUVSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 106 · prototype

```
void UDMTextureUV::SetUVSource(EDMUVSource InUVSource)
```

[Разбор связанной реализации](symbols-0876.md#sym-875780)

<a id="sym-876433"></a>

## UDMTextureUV::GetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 110 · function

```
const FVector2D & UDMTextureUV::GetOffset() const
```

Границы Ctags · строки 110–110

```
110 Возвращает Offset
```

<a id="sym-876434"></a>

## UDMTextureUV::SetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 113 · prototype

```
void UDMTextureUV::SetOffset(const FVector2D & InOffset)
```

[Разбор связанной реализации](symbols-0876.md#sym-875781)

<a id="sym-876435"></a>

## UDMTextureUV::GetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 116 · function

```
const FVector2D & UDMTextureUV::GetPivot() const
```

Границы Ctags · строки 116–116

```
116 Возвращает Pivot
```

<a id="sym-876436"></a>

## UDMTextureUV::SetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 119 · prototype

```
void UDMTextureUV::SetPivot(const FVector2D & InPivot)
```

[Разбор связанной реализации](symbols-0876.md#sym-875782)

<a id="sym-876437"></a>

## UDMTextureUV::GetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 122 · function

```
float UDMTextureUV::GetRotation() const
```

AST · строки 122–122

```
122 Возвращает Rotation
```

<a id="sym-876438"></a>

## UDMTextureUV::SetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 125 · prototype

```
void UDMTextureUV::SetRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0876.md#sym-875783)

<a id="sym-876439"></a>

## UDMTextureUV::GetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 128 · function

```
const FVector2D & UDMTextureUV::GetTiling() const
```

Границы Ctags · строки 128–128

```
128 Возвращает Tiling
```

<a id="sym-876440"></a>

## UDMTextureUV::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 131 · prototype

```
void UDMTextureUV::SetTiling(const FVector2D & InTiling)
```

[Разбор связанной реализации](symbols-0876.md#sym-875784)

<a id="sym-876441"></a>

## UDMTextureUV::GetMirrorOnX

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 135 · function

```
bool UDMTextureUV::GetMirrorOnX() const
```

AST · строки 135–135

```
135 Возвращает bMirrorOnX
```

<a id="sym-876442"></a>

## UDMTextureUV::SetMirrorOnX

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 138 · prototype

```
void UDMTextureUV::SetMirrorOnX(bool bInMirrorOnX)
```

[Разбор связанной реализации](symbols-0876.md#sym-875785)

<a id="sym-876443"></a>

## UDMTextureUV::GetMirrorOnY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 141 · function

```
bool UDMTextureUV::GetMirrorOnY() const
```

AST · строки 141–141

```
141 Возвращает bMirrorOnY
```

<a id="sym-876444"></a>

## UDMTextureUV::SetMirrorOnY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 144 · prototype

```
void UDMTextureUV::SetMirrorOnY(bool bInMirrorOnY)
```

[Разбор связанной реализации](symbols-0876.md#sym-875786)

<a id="sym-876445"></a>

## UDMTextureUV::GetParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 148 · prototype

```
TArray<UDMMaterialParameter * > UDMTextureUV::GetParameters() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875787)

<a id="sym-876446"></a>

## UDMTextureUV::GetMaterialParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 151 · prototype

```
UDMMaterialParameter * UDMTextureUV::GetMaterialParameter(FName InPropertyName,int32 InComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875788)

<a id="sym-876447"></a>

## UDMTextureUV::GetMaterialParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 154 · prototype

```
FName UDMTextureUV::GetMaterialParameterName(FName InPropertyName,int32 InComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875789)

<a id="sym-876448"></a>

## UDMTextureUV::SetMaterialParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 158 · prototype

```
bool UDMTextureUV::SetMaterialParameterName(FName InPropertyName,int32 InComponent,FName InNewName)
```

[Разбор связанной реализации](symbols-0876.md#sym-875790)

<a id="sym-876449"></a>

## UDMTextureUV::GetParameterGroup

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 160 · prototype

```
EDMMaterialParameterGroup UDMTextureUV::GetParameterGroup(FName InPropertyName,int32 InComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875791)

<a id="sym-876450"></a>

## UDMTextureUV::GetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 163 · prototype

```
bool UDMTextureUV::GetShouldExposeParameter(FName InPropertyName,int32 InComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875792)

<a id="sym-876451"></a>

## UDMTextureUV::SetShouldExposeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 166 · prototype

```
void UDMTextureUV::SetShouldExposeParameter(FName InPropertyName,int32 InComponent,bool bInExpose)
```

[Разбор связанной реализации](symbols-0876.md#sym-875793)

<a id="sym-876452"></a>

## UDMTextureUV::SetMIDParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 169 · prototype

```
void UDMTextureUV::SetMIDParameters(UMaterialInstanceDynamic * InMID)
```

[Разбор связанной реализации](symbols-0876.md#sym-875795)

<a id="sym-876453"></a>

## UDMTextureUV::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 172 · prototype

```
UDMTextureUVDynamic * UDMTextureUV::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875797)

<a id="sym-876454"></a>

## UDMTextureUV::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 177 · prototype

```
bool UDMTextureUV::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0876.md#sym-875798)

<a id="sym-876455"></a>

## UDMTextureUV::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 178 · prototype

```
void UDMTextureUV::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875817)

<a id="sym-876456"></a>

## UDMTextureUV::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 179 · prototype

```
void UDMTextureUV::PostEditImport()
```

[Разбор связанной реализации](symbols-0876.md#sym-875818)

<a id="sym-876457"></a>

## UDMTextureUV::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 180 · prototype

```
void UDMTextureUV::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875814)

<a id="sym-876458"></a>

## UDMTextureUV::PreEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 181 · prototype

```
void UDMTextureUV::PreEditUndo()
```

[Разбор связанной реализации](symbols-0876.md#sym-875815)

<a id="sym-876459"></a>

## UDMTextureUV::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 182 · prototype

```
void UDMTextureUV::PostEditUndo()
```

[Разбор связанной реализации](symbols-0876.md#sym-875816)

<a id="sym-876460"></a>

## UDMTextureUV::Serialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 184 · prototype

```
void UDMTextureUV::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0876.md#sym-875821)

<a id="sym-876461"></a>

## UDMTextureUV::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 189 · prototype

```
FString UDMTextureUV::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875820)

<a id="sym-876462"></a>

## UDMTextureUV::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 190 · prototype

```
void UDMTextureUV::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875794)

<a id="sym-876463"></a>

## UDMTextureUV::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 192 · prototype

```
void UDMTextureUV::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875799)

<a id="sym-876464"></a>

## UDMTextureUV::PropertyComponentToParamId

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 196 · prototype

```
int32 UDMTextureUV::PropertyComponentToParamId(FName InPropertyName,int32 InComponent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875800)

<a id="sym-876465"></a>

## UDMTextureUV::RemoveParameterNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 252 · prototype

```
void UDMTextureUV::RemoveParameterNames()
```

[Разбор связанной реализации](symbols-0876.md#sym-875805)

<a id="sym-876466"></a>

## UDMTextureUV::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 256 · prototype

```
void UDMTextureUV::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875806)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876467"></a>

## UDMTextureUV::OnTextureUVChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 259 · prototype

```
void UDMTextureUV::OnTextureUVChanged(EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875807)

<a id="sym-876468"></a>

## UDMTextureUV::GenerateAutomaticPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 263 · prototype

```
FName UDMTextureUV::GenerateAutomaticPathComponent(FName InPropertyName,int32 InComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875808)

Комментарий исходника

```
Generates an automatic path component based on the property name and component.
```

<a id="sym-876469"></a>

## UDMTextureUV::GenerateAutomaticParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 266 · prototype

```
FName UDMTextureUV::GenerateAutomaticParameterName(FName InPropertyName,int32 InComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875809)

Комментарий исходника

```
Generates an automatic path name based on the component hierarchy
```

<a id="sym-876470"></a>

## UDMTextureUV::UpdateCachedParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 269 · prototype

```
void UDMTextureUV::UpdateCachedParameterName(FName InPropertyName,int32 InComponent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875810)

Комментарий исходника

```
Update an individual cached parameter name.
```

<a id="sym-876471"></a>

## UDMTextureUV::UpdateCachedParameterNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 272 · prototype

```
void UDMTextureUV::UpdateCachedParameterNames(bool bInResetNames)
```

[Разбор связанной реализации](symbols-0876.md#sym-875811)

Комментарий исходника

```
Updates the cached parameter name based on the Parameter object or the above method.
```

<a id="sym-876472"></a>

## UDMTextureUV::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 276 · prototype

```
UDMMaterialComponent * UDMTextureUV::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875802)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876473"></a>

## UDMTextureUV::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 278 · prototype

```
void UDMTextureUV::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875804)

<a id="sym-876474"></a>

## UDMTextureUV::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 279 · prototype

```
void UDMTextureUV::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0876.md#sym-875812)

<a id="sym-876475"></a>

## UDMTextureUV::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUV.h, строка 280 · prototype

```
void UDMTextureUV::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0876.md#sym-875813)

<a id="sym-876476"></a>

## UDMTextureUVDynamic::CreateTextureUVDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 30 · prototype

```
UDMTextureUVDynamic * UDMTextureUVDynamic::CreateTextureUVDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic,UDMTextureUV * InParentTextureUV)
```

[Разбор связанной реализации](symbols-0876.md#sym-875822)

Комментарий исходника

```
Creates a new texture uv dynamic and initializes it with the model dynamic.
```

<a id="sym-876477"></a>

## UDMTextureUVDynamic::GetParentTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 36 · prototype

```
UDMTextureUV * UDMTextureUVDynamic::GetParentTextureUV() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875823)

Комментарий исходника

```
Resolves and returns the parent texture uv from the parent model.
```

<a id="sym-876478"></a>

## UDMTextureUVDynamic::GetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 40 · function

```
const FVector2D & UDMTextureUVDynamic::GetOffset() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Offset
```

<a id="sym-876479"></a>

## UDMTextureUVDynamic::SetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 44 · prototype

```
void UDMTextureUVDynamic::SetOffset(const FVector2D & InOffset)
```

[Разбор связанной реализации](symbols-0876.md#sym-875824)

Комментарий исходника

```
Sets the dynamic value for this property.
```

<a id="sym-876480"></a>

## UDMTextureUVDynamic::GetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 48 · function

```
const FVector2D & UDMTextureUVDynamic::GetPivot() const
```

Границы Ctags · строки 48–48

```
48 Возвращает Pivot
```

<a id="sym-876481"></a>

## UDMTextureUVDynamic::SetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 52 · prototype

```
void UDMTextureUVDynamic::SetPivot(const FVector2D & InPivot)
```

[Разбор связанной реализации](symbols-0876.md#sym-875825)

Комментарий исходника

```
Sets the dynamic value for this property.
```

<a id="sym-876482"></a>

## UDMTextureUVDynamic::GetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 56 · function

```
float UDMTextureUVDynamic::GetRotation() const
```

AST · строки 56–56

```
56 Возвращает Rotation
```

<a id="sym-876483"></a>

## UDMTextureUVDynamic::SetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 60 · prototype

```
void UDMTextureUVDynamic::SetRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0876.md#sym-875826)

Комментарий исходника

```
Sets the dynamic value for this property.
```

<a id="sym-876484"></a>

## UDMTextureUVDynamic::GetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 64 · function

```
const FVector2D & UDMTextureUVDynamic::GetTiling() const
```

Границы Ctags · строки 64–64

```
64 Возвращает Tiling
```

<a id="sym-876485"></a>

## UDMTextureUVDynamic::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 68 · prototype

```
void UDMTextureUVDynamic::SetTiling(const FVector2D & InTiling)
```

[Разбор связанной реализации](symbols-0876.md#sym-875827)

Комментарий исходника

```
Sets the dynamic value for this property.
```

<a id="sym-876486"></a>

## UDMTextureUVDynamic::SetMIDParameters

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 71 · prototype

```
void UDMTextureUVDynamic::SetMIDParameters(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875828)

Комментарий исходника

```
Updates the given MID with the values of this texture uv.
```

<a id="sym-876487"></a>

## UDMTextureUVDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 75 · prototype

```
void UDMTextureUVDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875830)

Комментарий исходника

```
~ Begin UDMMaterialComponentDynamic
```

<a id="sym-876488"></a>

## UDMTextureUVDynamic::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 80 · prototype

```
void UDMTextureUVDynamic::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType=EDMUpdateType::Value)
```

[Разбор связанной реализации](symbols-0876.md#sym-875831)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876489"></a>

## UDMTextureUVDynamic::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 85 · prototype

```
void UDMTextureUVDynamic::PostEditUndo()
```

[Разбор связанной реализации](symbols-0876.md#sym-875832)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876490"></a>

## UDMTextureUVDynamic::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 86 · prototype

```
void UDMTextureUVDynamic::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875833)

<a id="sym-876491"></a>

## UDMTextureUVDynamic::OnTextureUVChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 108 · prototype

```
void UDMTextureUVDynamic::OnTextureUVChanged()
```

[Разбор связанной реализации](symbols-0876.md#sym-875834)

Комментарий исходника

```
Called when any value in this texture uv changes.
```

<a id="sym-876492"></a>

## UDMTextureUVDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 111 · prototype

```
void UDMTextureUVDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875835)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876493"></a>

## UDMTextureUVDynamic::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/DMTextureUVDynamic.h, строка 116 · prototype

```
void UDMTextureUVDynamic::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0876.md#sym-875836)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876494"></a>

## UDMMaterialValueBool::UDMMaterialValueBool

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 17 · prototype

```
UDMMaterialValueBool::UDMMaterialValueBool()
```

[Разбор связанной реализации](symbols-0876.md#sym-875837)

<a id="sym-876495"></a>

## UDMMaterialValueBool::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 20 · function

```
bool UDMMaterialValueBool::GetValue() const
```

AST · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876496"></a>

## UDMMaterialValueBool::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 23 · prototype

```
void UDMMaterialValueBool::SetValue(bool InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875850)

<a id="sym-876497"></a>

## UDMMaterialValueBool::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 27 · function

```
bool UDMMaterialValueBool::GetDefaultValue() const
```

AST · строки 27–27

```
27 Возвращает bDefaultValue
```

<a id="sym-876498"></a>

## UDMMaterialValueBool::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 30 · prototype

```
void UDMMaterialValueBool::SetDefaultValue(bool bInDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875848)

<a id="sym-876499"></a>

## UDMMaterialValueBool::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueBool::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875846)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876500"></a>

## UDMMaterialValueBool::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 36 · prototype

```
bool UDMMaterialValueBool::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875847)

<a id="sym-876501"></a>

## UDMMaterialValueBool::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 41 · prototype

```
void UDMMaterialValueBool::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875839)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876502"></a>

## UDMMaterialValueBool::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 43 · prototype

```
void UDMMaterialValueBool::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875838)

<a id="sym-876503"></a>

## UDMMaterialValueBool::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 44 · prototype

```
bool UDMMaterialValueBool::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875840)

<a id="sym-876504"></a>

## UDMMaterialValueBool::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 45 · prototype

```
void UDMMaterialValueBool::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875841)

<a id="sym-876505"></a>

## UDMMaterialValueBool::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 46 · prototype

```
void UDMMaterialValueBool::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875842)

<a id="sym-876506"></a>

## UDMMaterialValueBool::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 47 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueBool::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875843)

<a id="sym-876507"></a>

## UDMMaterialValueBool::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 53 · prototype

```
FString UDMMaterialValueBool::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875844)

<a id="sym-876508"></a>

## UDMMaterialValueBool::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 54 · prototype

```
FText UDMMaterialValueBool::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875845)

<a id="sym-876509"></a>

## UDMMaterialValueBool::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueBool.h, строка 70 · prototype

```
void UDMMaterialValueBool::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875849)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876510"></a>

## UDMMaterialValueColorAtlas::UDMMaterialValueColorAtlas

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 22 · prototype

```
UDMMaterialValueColorAtlas::UDMMaterialValueColorAtlas()
```

[Разбор связанной реализации](symbols-0876.md#sym-875851)

<a id="sym-876511"></a>

## UDMMaterialValueColorAtlas::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 25 · function

```
float UDMMaterialValueColorAtlas::GetValue() const
```

AST · строки 25–25

```
25 Возвращает Value
```

<a id="sym-876512"></a>

## UDMMaterialValueColorAtlas::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 28 · prototype

```
void UDMMaterialValueColorAtlas::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875852)

<a id="sym-876513"></a>

## UDMMaterialValueColorAtlas::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 32 · function

```
float UDMMaterialValueColorAtlas::GetDefaultValue() const
```

AST · строки 32–32

```
32 Возвращает DefaultValue
```

<a id="sym-876514"></a>

## UDMMaterialValueColorAtlas::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 35 · prototype

```
void UDMMaterialValueColorAtlas::SetDefaultValue(float InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875864)

<a id="sym-876515"></a>

## UDMMaterialValueColorAtlas::GetAtlas

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 38 · function

```
UCurveLinearColorAtlas * UDMMaterialValueColorAtlas::GetAtlas() const
```

AST · строки 38–38

```
38 Возвращает Atlas
```

<a id="sym-876516"></a>

## UDMMaterialValueColorAtlas::SetAtlas

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 41 · prototype

```
void UDMMaterialValueColorAtlas::SetAtlas(UCurveLinearColorAtlas * InAtlas)
```

[Разбор связанной реализации](symbols-0876.md#sym-875854)

<a id="sym-876517"></a>

## UDMMaterialValueColorAtlas::GetCurve

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 44 · function

```
UCurveLinearColor * UDMMaterialValueColorAtlas::GetCurve() const
```

AST · строки 44–44

```
44 Возвращает Curve
```

<a id="sym-876518"></a>

## UDMMaterialValueColorAtlas::SetCurve

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 47 · prototype

```
void UDMMaterialValueColorAtlas::SetCurve(UCurveLinearColor * InCurve)
```

[Разбор связанной реализации](symbols-0876.md#sym-875855)

<a id="sym-876519"></a>

## UDMMaterialValueColorAtlas::IsWholeLayerValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 49 · function

```
bool UDMMaterialValueColorAtlas::IsWholeLayerValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-876520"></a>

## UDMMaterialValueColorAtlas::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 54 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueColorAtlas::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875862)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876521"></a>

## UDMMaterialValueColorAtlas::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 55 · prototype

```
bool UDMMaterialValueColorAtlas::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875863)

<a id="sym-876522"></a>

## UDMMaterialValueColorAtlas::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 60 · prototype

```
void UDMMaterialValueColorAtlas::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875853)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876523"></a>

## UDMMaterialValueColorAtlas::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 62 · prototype

```
void UDMMaterialValueColorAtlas::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875856)

<a id="sym-876524"></a>

## UDMMaterialValueColorAtlas::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 63 · prototype

```
bool UDMMaterialValueColorAtlas::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875865)

<a id="sym-876525"></a>

## UDMMaterialValueColorAtlas::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 64 · prototype

```
void UDMMaterialValueColorAtlas::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875857)

<a id="sym-876526"></a>

## UDMMaterialValueColorAtlas::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 65 · prototype

```
void UDMMaterialValueColorAtlas::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875858)

<a id="sym-876527"></a>

## UDMMaterialValueColorAtlas::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 66 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueColorAtlas::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875859)

<a id="sym-876528"></a>

## UDMMaterialValueColorAtlas::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 72 · prototype

```
FString UDMMaterialValueColorAtlas::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875860)

<a id="sym-876529"></a>

## UDMMaterialValueColorAtlas::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 73 · prototype

```
FText UDMMaterialValueColorAtlas::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875861)

<a id="sym-876530"></a>

## UDMMaterialValueColorAtlas::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueColorAtlas.h, строка 97 · prototype

```
void UDMMaterialValueColorAtlas::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875866)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876531"></a>

## UDMMaterialValueFloat::UDMMaterialValueFloat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat.h, строка 17 · prototype

```
UDMMaterialValueFloat::UDMMaterialValueFloat()
```

[Разбор связанной реализации](symbols-0876.md#sym-875867)

<a id="sym-876532"></a>

## UDMMaterialValueFloat::GetValueRange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat.h, строка 21 · function

```
const FFloatInterval & UDMMaterialValueFloat::GetValueRange() const
```

Границы Ctags · строки 21–21

```
21 Возвращает ValueRange
```

<a id="sym-876533"></a>

## UDMMaterialValueFloat::HasValueRange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat.h, строка 25 · function

```
bool UDMMaterialValueFloat::HasValueRange() const
```

Результат определяет оператор != для левого операнда ValueRange.Min и правого операнда ValueRange.Max.

AST · строки 25–25

```
25 Возвращает ValueRange.Min != ValueRange.Max
```

<a id="sym-876534"></a>

## UDMMaterialValueFloat::SetValueRange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat.h, строка 29 · function

```
void UDMMaterialValueFloat::SetValueRange(const FFloatInterval & InValueRange)
```

Выполняет присваивание ValueRange из InValueRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в ValueRange значение InValueRange
```

<a id="sym-876535"></a>

## UDMMaterialValueFloat::UDMMaterialValueFloat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat.h, строка 36 · prototype

```
UDMMaterialValueFloat::UDMMaterialValueFloat(EDMValueType InValueType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875868)

<a id="sym-876536"></a>

## UDMMaterialValueFloat1::UDMMaterialValueFloat1

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 17 · prototype

```
UDMMaterialValueFloat1::UDMMaterialValueFloat1()
```

[Разбор связанной реализации](symbols-0876.md#sym-875869)

<a id="sym-876537"></a>

## UDMMaterialValueFloat1::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 20 · function

```
float UDMMaterialValueFloat1::GetValue() const
```

AST · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876538"></a>

## UDMMaterialValueFloat1::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 23 · prototype

```
void UDMMaterialValueFloat1::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875880)

<a id="sym-876539"></a>

## UDMMaterialValueFloat1::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 27 · function

```
float UDMMaterialValueFloat1::GetDefaultValue() const
```

AST · строки 27–27

```
27 Возвращает DefaultValue
```

<a id="sym-876540"></a>

## UDMMaterialValueFloat1::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 30 · prototype

```
void UDMMaterialValueFloat1::SetDefaultValue(float InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875878)

<a id="sym-876541"></a>

## UDMMaterialValueFloat1::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat1::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875876)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876542"></a>

## UDMMaterialValueFloat1::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 36 · prototype

```
bool UDMMaterialValueFloat1::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875877)

<a id="sym-876543"></a>

## UDMMaterialValueFloat1::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 41 · prototype

```
void UDMMaterialValueFloat1::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875881)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876544"></a>

## UDMMaterialValueFloat1::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 43 · prototype

```
void UDMMaterialValueFloat1::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875870)

<a id="sym-876545"></a>

## UDMMaterialValueFloat1::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 44 · prototype

```
bool UDMMaterialValueFloat1::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875882)

<a id="sym-876546"></a>

## UDMMaterialValueFloat1::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 45 · prototype

```
void UDMMaterialValueFloat1::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875871)

<a id="sym-876547"></a>

## UDMMaterialValueFloat1::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 46 · prototype

```
void UDMMaterialValueFloat1::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875872)

<a id="sym-876548"></a>

## UDMMaterialValueFloat1::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 47 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueFloat1::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875873)

<a id="sym-876549"></a>

## UDMMaterialValueFloat1::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 53 · prototype

```
FString UDMMaterialValueFloat1::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875874)

<a id="sym-876550"></a>

## UDMMaterialValueFloat1::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 54 · prototype

```
FText UDMMaterialValueFloat1::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875875)

<a id="sym-876551"></a>

## UDMMaterialValueFloat1::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat1.h, строка 70 · prototype

```
void UDMMaterialValueFloat1::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875879)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876552"></a>

## UDMMaterialValueFloat2::UDMMaterialValueFloat2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 17 · prototype

```
UDMMaterialValueFloat2::UDMMaterialValueFloat2()
```

[Разбор связанной реализации](symbols-0876.md#sym-875883)

<a id="sym-876553"></a>

## UDMMaterialValueFloat2::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 20 · function

```
const FVector2D & UDMMaterialValueFloat2::GetValue() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876554"></a>

## UDMMaterialValueFloat2::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 23 · prototype

```
void UDMMaterialValueFloat2::SetValue(const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875896)

<a id="sym-876555"></a>

## UDMMaterialValueFloat2::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 27 · function

```
const FVector2D & UDMMaterialValueFloat2::GetDefaultValue() const
```

Границы Ctags · строки 27–27

```
27 Возвращает DefaultValue
```

<a id="sym-876556"></a>

## UDMMaterialValueFloat2::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 30 · prototype

```
void UDMMaterialValueFloat2::SetDefaultValue(const FVector2D & InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875894)

<a id="sym-876557"></a>

## UDMMaterialValueFloat2::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat2::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875892)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876558"></a>

## UDMMaterialValueFloat2::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 36 · prototype

```
bool UDMMaterialValueFloat2::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875893)

<a id="sym-876559"></a>

## UDMMaterialValueFloat2::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 41 · prototype

```
void UDMMaterialValueFloat2::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875898)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876560"></a>

## UDMMaterialValueFloat2::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 43 · prototype

```
void UDMMaterialValueFloat2::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875884)

<a id="sym-876561"></a>

## UDMMaterialValueFloat2::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 44 · prototype

```
int32 UDMMaterialValueFloat2::GetInnateMaskOutput(int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875897)

<a id="sym-876562"></a>

## UDMMaterialValueFloat2::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 45 · prototype

```
bool UDMMaterialValueFloat2::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875885)

<a id="sym-876563"></a>

## UDMMaterialValueFloat2::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 46 · prototype

```
void UDMMaterialValueFloat2::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875886)

<a id="sym-876564"></a>

## UDMMaterialValueFloat2::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 47 · prototype

```
void UDMMaterialValueFloat2::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875887)

<a id="sym-876565"></a>

## UDMMaterialValueFloat2::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 48 · prototype

```
void UDMMaterialValueFloat2::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875888)

<a id="sym-876566"></a>

## UDMMaterialValueFloat2::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 49 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueFloat2::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875889)

<a id="sym-876567"></a>

## UDMMaterialValueFloat2::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 55 · prototype

```
FString UDMMaterialValueFloat2::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875890)

<a id="sym-876568"></a>

## UDMMaterialValueFloat2::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 56 · prototype

```
FText UDMMaterialValueFloat2::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875891)

<a id="sym-876569"></a>

## UDMMaterialValueFloat2::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat2.h, строка 72 · prototype

```
void UDMMaterialValueFloat2::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875895)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876570"></a>

## UDMMaterialValueFloat3RGB::UDMMaterialValueFloat3RGB

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 17 · prototype

```
UDMMaterialValueFloat3RGB::UDMMaterialValueFloat3RGB()
```

[Разбор связанной реализации](symbols-0876.md#sym-875899)

<a id="sym-876571"></a>

## UDMMaterialValueFloat3RGB::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 20 · function

```
const FLinearColor & UDMMaterialValueFloat3RGB::GetValue() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876572"></a>

## UDMMaterialValueFloat3RGB::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 23 · prototype

```
void UDMMaterialValueFloat3RGB::SetValue(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875912)

<a id="sym-876573"></a>

## UDMMaterialValueFloat3RGB::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 27 · function

```
const FLinearColor & UDMMaterialValueFloat3RGB::GetDefaultValue() const
```

Границы Ctags · строки 27–27

```
27 Возвращает DefaultValue
```

<a id="sym-876574"></a>

## UDMMaterialValueFloat3RGB::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 30 · prototype

```
void UDMMaterialValueFloat3RGB::SetDefaultValue(const FLinearColor & InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875910)

<a id="sym-876575"></a>

## UDMMaterialValueFloat3RGB::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RGB::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875908)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876576"></a>

## UDMMaterialValueFloat3RGB::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 36 · prototype

```
bool UDMMaterialValueFloat3RGB::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875909)

<a id="sym-876577"></a>

## UDMMaterialValueFloat3RGB::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 41 · prototype

```
void UDMMaterialValueFloat3RGB::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875914)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876578"></a>

## UDMMaterialValueFloat3RGB::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 43 · prototype

```
void UDMMaterialValueFloat3RGB::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875900)

<a id="sym-876579"></a>

## UDMMaterialValueFloat3RGB::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 44 · prototype

```
int32 UDMMaterialValueFloat3RGB::GetInnateMaskOutput(int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875913)

<a id="sym-876580"></a>

## UDMMaterialValueFloat3RGB::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 45 · prototype

```
bool UDMMaterialValueFloat3RGB::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875901)

<a id="sym-876581"></a>

## UDMMaterialValueFloat3RGB::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 46 · prototype

```
void UDMMaterialValueFloat3RGB::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875902)

<a id="sym-876582"></a>

## UDMMaterialValueFloat3RGB::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 47 · prototype

```
void UDMMaterialValueFloat3RGB::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875903)

<a id="sym-876583"></a>

## UDMMaterialValueFloat3RGB::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 48 · prototype

```
void UDMMaterialValueFloat3RGB::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875904)

<a id="sym-876584"></a>

## UDMMaterialValueFloat3RGB::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 49 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueFloat3RGB::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875905)

<a id="sym-876585"></a>

## UDMMaterialValueFloat3RGB::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 55 · prototype

```
FString UDMMaterialValueFloat3RGB::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875906)

<a id="sym-876586"></a>

## UDMMaterialValueFloat3RGB::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 56 · prototype

```
FText UDMMaterialValueFloat3RGB::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875907)

<a id="sym-876587"></a>

## UDMMaterialValueFloat3RGB::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RGB.h, строка 72 · prototype

```
void UDMMaterialValueFloat3RGB::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875911)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876588"></a>

## UDMMaterialValueFloat3RPY::UDMMaterialValueFloat3RPY

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 17 · prototype

```
UDMMaterialValueFloat3RPY::UDMMaterialValueFloat3RPY()
```

[Разбор связанной реализации](symbols-0876.md#sym-875915)

<a id="sym-876589"></a>

## UDMMaterialValueFloat3RPY::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 20 · function

```
const FRotator & UDMMaterialValueFloat3RPY::GetValue() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876590"></a>

## UDMMaterialValueFloat3RPY::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 23 · prototype

```
void UDMMaterialValueFloat3RPY::SetValue(const FRotator & InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875928)

<a id="sym-876591"></a>

## UDMMaterialValueFloat3RPY::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 27 · function

```
const FRotator & UDMMaterialValueFloat3RPY::GetDefaultValue() const
```

Границы Ctags · строки 27–27

```
27 Возвращает DefaultValue
```

<a id="sym-876592"></a>

## UDMMaterialValueFloat3RPY::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 30 · prototype

```
void UDMMaterialValueFloat3RPY::SetDefaultValue(const FRotator & InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875926)

<a id="sym-876593"></a>

## UDMMaterialValueFloat3RPY::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RPY::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875924)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876594"></a>

## UDMMaterialValueFloat3RPY::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 36 · prototype

```
bool UDMMaterialValueFloat3RPY::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875925)

<a id="sym-876595"></a>

## UDMMaterialValueFloat3RPY::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 41 · prototype

```
void UDMMaterialValueFloat3RPY::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875930)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876596"></a>

## UDMMaterialValueFloat3RPY::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 43 · prototype

```
void UDMMaterialValueFloat3RPY::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875916)

<a id="sym-876597"></a>

## UDMMaterialValueFloat3RPY::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 44 · prototype

```
int32 UDMMaterialValueFloat3RPY::GetInnateMaskOutput(int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875929)

<a id="sym-876598"></a>

## UDMMaterialValueFloat3RPY::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 45 · prototype

```
bool UDMMaterialValueFloat3RPY::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875917)

<a id="sym-876599"></a>

## UDMMaterialValueFloat3RPY::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 46 · prototype

```
void UDMMaterialValueFloat3RPY::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875918)

<a id="sym-876600"></a>

## UDMMaterialValueFloat3RPY::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 47 · prototype

```
void UDMMaterialValueFloat3RPY::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875919)

<a id="sym-876601"></a>

## UDMMaterialValueFloat3RPY::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 48 · prototype

```
void UDMMaterialValueFloat3RPY::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875920)

<a id="sym-876602"></a>

## UDMMaterialValueFloat3RPY::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 49 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueFloat3RPY::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875921)

<a id="sym-876603"></a>

## UDMMaterialValueFloat3RPY::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 55 · prototype

```
FString UDMMaterialValueFloat3RPY::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875922)

<a id="sym-876604"></a>

## UDMMaterialValueFloat3RPY::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 56 · prototype

```
FText UDMMaterialValueFloat3RPY::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875923)

<a id="sym-876605"></a>

## UDMMaterialValueFloat3RPY::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3RPY.h, строка 72 · prototype

```
void UDMMaterialValueFloat3RPY::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875927)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876606"></a>

## UDMMaterialValueFloat3XYZ::UDMMaterialValueFloat3XYZ

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 17 · prototype

```
UDMMaterialValueFloat3XYZ::UDMMaterialValueFloat3XYZ()
```

[Разбор связанной реализации](symbols-0876.md#sym-875931)

<a id="sym-876607"></a>

## UDMMaterialValueFloat3XYZ::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 20 · function

```
const FVector & UDMMaterialValueFloat3XYZ::GetValue() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876608"></a>

## UDMMaterialValueFloat3XYZ::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 23 · prototype

```
void UDMMaterialValueFloat3XYZ::SetValue(const FVector & InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875944)

<a id="sym-876609"></a>

## UDMMaterialValueFloat3XYZ::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 27 · function

```
const FVector & UDMMaterialValueFloat3XYZ::GetDefaultValue() const
```

Границы Ctags · строки 27–27

```
27 Возвращает DefaultValue
```

<a id="sym-876610"></a>

## UDMMaterialValueFloat3XYZ::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 30 · prototype

```
void UDMMaterialValueFloat3XYZ::SetDefaultValue(const FVector & InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875942)

<a id="sym-876611"></a>

## UDMMaterialValueFloat3XYZ::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3XYZ::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875940)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876612"></a>

## UDMMaterialValueFloat3XYZ::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 36 · prototype

```
bool UDMMaterialValueFloat3XYZ::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875941)

<a id="sym-876613"></a>

## UDMMaterialValueFloat3XYZ::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 41 · prototype

```
void UDMMaterialValueFloat3XYZ::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875946)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876614"></a>

## UDMMaterialValueFloat3XYZ::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 43 · prototype

```
void UDMMaterialValueFloat3XYZ::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875932)

<a id="sym-876615"></a>

## UDMMaterialValueFloat3XYZ::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 44 · prototype

```
int32 UDMMaterialValueFloat3XYZ::GetInnateMaskOutput(int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875945)

<a id="sym-876616"></a>

## UDMMaterialValueFloat3XYZ::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 45 · prototype

```
bool UDMMaterialValueFloat3XYZ::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875933)

<a id="sym-876617"></a>

## UDMMaterialValueFloat3XYZ::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 46 · prototype

```
void UDMMaterialValueFloat3XYZ::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875934)

<a id="sym-876618"></a>

## UDMMaterialValueFloat3XYZ::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 47 · prototype

```
void UDMMaterialValueFloat3XYZ::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875935)

<a id="sym-876619"></a>

## UDMMaterialValueFloat3XYZ::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 48 · prototype

```
void UDMMaterialValueFloat3XYZ::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875936)

<a id="sym-876620"></a>

## UDMMaterialValueFloat3XYZ::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 49 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueFloat3XYZ::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875937)

<a id="sym-876621"></a>

## UDMMaterialValueFloat3XYZ::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 55 · prototype

```
FString UDMMaterialValueFloat3XYZ::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875938)

<a id="sym-876622"></a>

## UDMMaterialValueFloat3XYZ::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 56 · prototype

```
FText UDMMaterialValueFloat3XYZ::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875939)

<a id="sym-876623"></a>

## UDMMaterialValueFloat3XYZ::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat3XYZ.h, строка 72 · prototype

```
void UDMMaterialValueFloat3XYZ::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875943)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876624"></a>

## UDMMaterialValueFloat4::UDMMaterialValueFloat4

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 17 · prototype

```
UDMMaterialValueFloat4::UDMMaterialValueFloat4()
```

[Разбор связанной реализации](symbols-0876.md#sym-875947)

<a id="sym-876625"></a>

## UDMMaterialValueFloat4::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 20 · function

```
const FLinearColor & UDMMaterialValueFloat4::GetValue() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876626"></a>

## UDMMaterialValueFloat4::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 23 · prototype

```
void UDMMaterialValueFloat4::SetValue(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875960)

<a id="sym-876627"></a>

## UDMMaterialValueFloat4::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 27 · function

```
const FLinearColor & UDMMaterialValueFloat4::GetDefaultValue() const
```

Границы Ctags · строки 27–27

```
27 Возвращает DefaultValue
```

<a id="sym-876628"></a>

## UDMMaterialValueFloat4::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 30 · prototype

```
void UDMMaterialValueFloat4::SetDefaultValue(const FLinearColor & InDefaultValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875958)

<a id="sym-876629"></a>

## UDMMaterialValueFloat4::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 35 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat4::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875956)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876630"></a>

## UDMMaterialValueFloat4::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 36 · prototype

```
bool UDMMaterialValueFloat4::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875957)

<a id="sym-876631"></a>

## UDMMaterialValueFloat4::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 41 · prototype

```
void UDMMaterialValueFloat4::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875962)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876632"></a>

## UDMMaterialValueFloat4::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 43 · prototype

```
void UDMMaterialValueFloat4::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875948)

<a id="sym-876633"></a>

## UDMMaterialValueFloat4::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 44 · prototype

```
int32 UDMMaterialValueFloat4::GetInnateMaskOutput(int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875961)

<a id="sym-876634"></a>

## UDMMaterialValueFloat4::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 45 · prototype

```
bool UDMMaterialValueFloat4::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875949)

<a id="sym-876635"></a>

## UDMMaterialValueFloat4::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 46 · prototype

```
void UDMMaterialValueFloat4::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875950)

<a id="sym-876636"></a>

## UDMMaterialValueFloat4::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 47 · prototype

```
void UDMMaterialValueFloat4::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0876.md#sym-875951)

<a id="sym-876637"></a>

## UDMMaterialValueFloat4::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 48 · prototype

```
void UDMMaterialValueFloat4::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0876.md#sym-875952)

<a id="sym-876638"></a>

## UDMMaterialValueFloat4::IsWholeLayerValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 49 · function

```
bool UDMMaterialValueFloat4::IsWholeLayerValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-876639"></a>

## UDMMaterialValueFloat4::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 50 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueFloat4::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875953)

<a id="sym-876640"></a>

## UDMMaterialValueFloat4::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 56 · prototype

```
FString UDMMaterialValueFloat4::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875954)

<a id="sym-876641"></a>

## UDMMaterialValueFloat4::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 57 · prototype

```
FText UDMMaterialValueFloat4::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875955)

<a id="sym-876642"></a>

## UDMMaterialValueFloat4::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueFloat4.h, строка 73 · prototype

```
void UDMMaterialValueFloat4::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875959)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876643"></a>

## UDMMaterialValueRenderTarget::UDMMaterialValueRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 25 · prototype

```
UDMMaterialValueRenderTarget::UDMMaterialValueRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875963)

<a id="sym-876644"></a>

## UDMMaterialValueRenderTarget::GetRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 30 · prototype

```
UTextureRenderTarget2D * UDMMaterialValueRenderTarget::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875965)

<a id="sym-876645"></a>

## UDMMaterialValueRenderTarget::GetTextureSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 33 · prototype

```
const FIntPoint & UDMMaterialValueRenderTarget::GetTextureSize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875966)

<a id="sym-876646"></a>

## UDMMaterialValueRenderTarget::SetTextureSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 36 · prototype

```
void UDMMaterialValueRenderTarget::SetTextureSize(const FIntPoint & InTextureSize)
```

[Разбор связанной реализации](symbols-0876.md#sym-875967)

<a id="sym-876647"></a>

## UDMMaterialValueRenderTarget::GetTextureFormat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 39 · prototype

```
ETextureRenderTargetFormat UDMMaterialValueRenderTarget::GetTextureFormat() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875968)

<a id="sym-876648"></a>

## UDMMaterialValueRenderTarget::SetTextureFormat

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 42 · prototype

```
void UDMMaterialValueRenderTarget::SetTextureFormat(ETextureRenderTargetFormat InTextureFormat)
```

[Разбор связанной реализации](symbols-0876.md#sym-875969)

<a id="sym-876649"></a>

## UDMMaterialValueRenderTarget::GetClearColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 45 · prototype

```
const FLinearColor & UDMMaterialValueRenderTarget::GetClearColor() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875970)

<a id="sym-876650"></a>

## UDMMaterialValueRenderTarget::SetClearColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 48 · prototype

```
void UDMMaterialValueRenderTarget::SetClearColor(const FLinearColor & InClearColor)
```

[Разбор связанной реализации](symbols-0876.md#sym-875971)

<a id="sym-876651"></a>

## UDMMaterialValueRenderTarget::GetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 51 · prototype

```
UDMRenderTargetRenderer * UDMMaterialValueRenderTarget::GetRenderer() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875972)

<a id="sym-876652"></a>

## UDMMaterialValueRenderTarget::SetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 54 · prototype

```
void UDMMaterialValueRenderTarget::SetRenderer(UDMRenderTargetRenderer * InRenderer)
```

[Разбор связанной реализации](symbols-0876.md#sym-875973)

<a id="sym-876653"></a>

## UDMMaterialValueRenderTarget::EnsureRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 60 · prototype

```
void UDMMaterialValueRenderTarget::EnsureRenderTarget(bool bInAsync=false)
```

[Разбор связанной реализации](symbols-0876.md#sym-875974)

Комментарий исходника

```
Allows outside objects to ensure our render target is valid.
@param bInAsync If true, will create the render target on end of frame.
```

<a id="sym-876654"></a>

## UDMMaterialValueRenderTarget::FlushCreateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 63 · prototype

```
void UDMMaterialValueRenderTarget::FlushCreateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875975)

Комментарий исходника

```
Will trigger the end of frame update if it is currently queued or is invalid
```

<a id="sym-876655"></a>

## UDMMaterialValueRenderTarget::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 67 · prototype

```
void UDMMaterialValueRenderTarget::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-875977)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876656"></a>

## UDMMaterialValueRenderTarget::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 71 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueRenderTarget::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875981)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876657"></a>

## UDMMaterialValueRenderTarget::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 72 · prototype

```
bool UDMMaterialValueRenderTarget::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0876.md#sym-875982)

<a id="sym-876658"></a>

## UDMMaterialValueRenderTarget::AllowEditValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 77 · function

```
bool UDMMaterialValueRenderTarget::AllowEditValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-876659"></a>

## UDMMaterialValueRenderTarget::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 78 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueRenderTarget::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0876.md#sym-875978)

<a id="sym-876660"></a>

## UDMMaterialValueRenderTarget::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 83 · prototype

```
void UDMMaterialValueRenderTarget::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0876.md#sym-875976)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876661"></a>

## UDMMaterialValueRenderTarget::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 85 · prototype

```
FString UDMMaterialValueRenderTarget::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875979)

<a id="sym-876662"></a>

## UDMMaterialValueRenderTarget::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 86 · prototype

```
FText UDMMaterialValueRenderTarget::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875980)

<a id="sym-876663"></a>

## UDMMaterialValueRenderTarget::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 87 · prototype

```
void UDMMaterialValueRenderTarget::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875983)

<a id="sym-876664"></a>

## UDMMaterialValueRenderTarget::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 93 · prototype

```
void UDMMaterialValueRenderTarget::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875984)

<a id="sym-876665"></a>

## UDMMaterialValueRenderTarget::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 95 · prototype

```
void UDMMaterialValueRenderTarget::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875985)

<a id="sym-876666"></a>

## UDMMaterialValueRenderTarget::AsyncCreateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 118 · prototype

```
void UDMMaterialValueRenderTarget::AsyncCreateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875986)

<a id="sym-876667"></a>

## UDMMaterialValueRenderTarget::CreateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 120 · prototype

```
void UDMMaterialValueRenderTarget::CreateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875987)

<a id="sym-876668"></a>

## UDMMaterialValueRenderTarget::UpdateRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 122 · prototype

```
void UDMMaterialValueRenderTarget::UpdateRenderTarget()
```

[Разбор связанной реализации](symbols-0876.md#sym-875988)

<a id="sym-876669"></a>

## UDMMaterialValueRenderTarget::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 125 · prototype

```
UDMMaterialComponent * UDMMaterialValueRenderTarget::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875989)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876670"></a>

## UDMMaterialValueRenderTarget::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 127 · prototype

```
void UDMMaterialValueRenderTarget::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0876.md#sym-875990)

<a id="sym-876671"></a>

## UDMMaterialValueRenderTarget::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueRenderTarget.h, строка 128 · prototype

```
void UDMMaterialValueRenderTarget::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0876.md#sym-875991)

<a id="sym-876672"></a>

## UE::DynamicMaterial::Private::HasAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 14 · prototype

```
bool UE::DynamicMaterial::Private::HasAlpha(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0876.md#sym-875992)

Комментарий исходника

```
Return true if the texture has an alpha channel.
```

<a id="sym-876673"></a>

## DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal(UTexture *,FDMGetDefaultRGBTexture)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (UTexture *,FDMGetDefaultRGBTexture). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-876674"></a>

## UDMMaterialValueTexture::UDMMaterialValueTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 29 · prototype

```
UDMMaterialValueTexture::UDMMaterialValueTexture()
```

[Разбор связанной реализации](symbols-0876.md#sym-875993)

<a id="sym-876675"></a>

## UDMMaterialValueTexture::CreateMaterialValueTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 35 · prototype

```
UDMMaterialValueTexture * UDMMaterialValueTexture::CreateMaterialValueTexture(UObject * InOuter,UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0876.md#sym-875995)

<a id="sym-876676"></a>

## UDMMaterialValueTexture::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 39 · function

```
UTexture * UDMMaterialValueTexture::GetValue() const
```

AST · строки 39–39

```
39 Возвращает Value
```

<a id="sym-876677"></a>

## UDMMaterialValueTexture::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 42 · prototype

```
void UDMMaterialValueTexture::SetValue(UTexture * InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876010)

<a id="sym-876678"></a>

## UDMMaterialValueTexture::HasAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 47 · prototype

```
bool UDMMaterialValueTexture::HasAlpha() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876009)

Комментарий исходника

```
Return true if the texture value has an alpha channel.
```

<a id="sym-876679"></a>

## UDMMaterialValueTexture::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 50 · function

```
UTexture * UDMMaterialValueTexture::GetDefaultValue() const
```

AST · строки 50–50

```
50 Возвращает DefaultValue
```

<a id="sym-876680"></a>

## UDMMaterialValueTexture::SetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 53 · prototype

```
void UDMMaterialValueTexture::SetDefaultValue(UTexture * InDefaultValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876008)

<a id="sym-876681"></a>

## UDMMaterialValueTexture::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 58 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueTexture::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876006)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876682"></a>

## UDMMaterialValueTexture::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 59 · prototype

```
bool UDMMaterialValueTexture::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876007)

<a id="sym-876683"></a>

## UDMMaterialValueTexture::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 64 · prototype

```
void UDMMaterialValueTexture::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876011)

Комментарий исходника

```
~ Begin UDMMaterialValue
```

<a id="sym-876684"></a>

## UDMMaterialValueTexture::GenerateExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 66 · prototype

```
void UDMMaterialValueTexture::GenerateExpression(const TSharedRef<IDMMaterialBuildStateInterface> & InBuildState) const
```

[Разбор связанной реализации](symbols-0876.md#sym-875994)

<a id="sym-876685"></a>

## UDMMaterialValueTexture::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 67 · prototype

```
bool UDMMaterialValueTexture::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0876.md#sym-875997)

<a id="sym-876686"></a>

## UDMMaterialValueTexture::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 68 · prototype

```
void UDMMaterialValueTexture::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876001)

<a id="sym-876687"></a>

## UDMMaterialValueTexture::ResetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 69 · prototype

```
void UDMMaterialValueTexture::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876002)

<a id="sym-876688"></a>

## UDMMaterialValueTexture::ToDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 70 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueTexture::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0877.md#sym-876003)

<a id="sym-876689"></a>

## UDMMaterialValueTexture::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 76 · prototype

```
FString UDMMaterialValueTexture::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876004)

<a id="sym-876690"></a>

## UDMMaterialValueTexture::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 77 · prototype

```
FText UDMMaterialValueTexture::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876005)

<a id="sym-876691"></a>

## UDMMaterialValueTexture::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 83 · prototype

```
void UDMMaterialValueTexture::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0876.md#sym-875996)

<a id="sym-876692"></a>

## UDMMaterialValueTexture::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 84 · prototype

```
void UDMMaterialValueTexture::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0876.md#sym-875998)

<a id="sym-876693"></a>

## UDMMaterialValueTexture::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 86 · prototype

```
void UDMMaterialValueTexture::PostLoad()
```

[Разбор связанной реализации](symbols-0876.md#sym-875999)

<a id="sym-876694"></a>

## UDMMaterialValueTexture::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValues/DMMaterialValueTexture.h, строка 105 · prototype

```
void UDMMaterialValueTexture::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0876.md#sym-876000)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876695"></a>

## UDMMaterialValueBoolDynamic::UDMMaterialValueBoolDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 17 · prototype

```
UDMMaterialValueBoolDynamic::UDMMaterialValueBoolDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876012)

<a id="sym-876696"></a>

## UDMMaterialValueBoolDynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 20 · function

```
bool UDMMaterialValueBoolDynamic::GetValue() const
```

AST · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876697"></a>

## UDMMaterialValueBoolDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 23 · prototype

```
void UDMMaterialValueBoolDynamic::SetValue(bool InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876020)

<a id="sym-876698"></a>

## UDMMaterialValueBoolDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 27 · prototype

```
bool UDMMaterialValueBoolDynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876014)

<a id="sym-876699"></a>

## UDMMaterialValueBoolDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 30 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueBoolDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876017)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876700"></a>

## UDMMaterialValueBoolDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 31 · prototype

```
bool UDMMaterialValueBoolDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876018)

<a id="sym-876701"></a>

## UDMMaterialValueBoolDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 36 · prototype

```
void UDMMaterialValueBoolDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876021)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876702"></a>

## UDMMaterialValueBoolDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 38 · prototype

```
bool UDMMaterialValueBoolDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876013)

<a id="sym-876703"></a>

## UDMMaterialValueBoolDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 39 · prototype

```
void UDMMaterialValueBoolDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876015)

<a id="sym-876704"></a>

## UDMMaterialValueBoolDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 40 · prototype

```
void UDMMaterialValueBoolDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876016)

<a id="sym-876705"></a>

## UDMMaterialValueBoolDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueBoolDynamic.h, строка 50 · prototype

```
void UDMMaterialValueBoolDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876019)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876706"></a>

## UDMMaterialValueColorAtlasDynamic::UDMMaterialValueColorAtlasDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 17 · prototype

```
UDMMaterialValueColorAtlasDynamic::UDMMaterialValueColorAtlasDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876022)

<a id="sym-876707"></a>

## UDMMaterialValueColorAtlasDynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 20 · function

```
float UDMMaterialValueColorAtlasDynamic::GetValue() const
```

AST · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876708"></a>

## UDMMaterialValueColorAtlasDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 23 · prototype

```
void UDMMaterialValueColorAtlasDynamic::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876030)

<a id="sym-876709"></a>

## UDMMaterialValueColorAtlasDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 27 · prototype

```
float UDMMaterialValueColorAtlasDynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876024)

<a id="sym-876710"></a>

## UDMMaterialValueColorAtlasDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 30 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueColorAtlasDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876027)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876711"></a>

## UDMMaterialValueColorAtlasDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 31 · prototype

```
bool UDMMaterialValueColorAtlasDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876028)

<a id="sym-876712"></a>

## UDMMaterialValueColorAtlasDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 36 · prototype

```
void UDMMaterialValueColorAtlasDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876031)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876713"></a>

## UDMMaterialValueColorAtlasDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 38 · prototype

```
bool UDMMaterialValueColorAtlasDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876023)

<a id="sym-876714"></a>

## UDMMaterialValueColorAtlasDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 39 · prototype

```
void UDMMaterialValueColorAtlasDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876025)

<a id="sym-876715"></a>

## UDMMaterialValueColorAtlasDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 40 · prototype

```
void UDMMaterialValueColorAtlasDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876026)

<a id="sym-876716"></a>

## UDMMaterialValueColorAtlasDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueColorAtlasDynamic.h, строка 50 · prototype

```
void UDMMaterialValueColorAtlasDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876029)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876717"></a>

## UDMMaterialValueFloat1Dynamic::UDMMaterialValueFloat1Dynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 17 · prototype

```
UDMMaterialValueFloat1Dynamic::UDMMaterialValueFloat1Dynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876032)

<a id="sym-876718"></a>

## UDMMaterialValueFloat1Dynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 20 · function

```
float UDMMaterialValueFloat1Dynamic::GetValue() const
```

AST · строки 20–20

```
20 Возвращает Value
```

<a id="sym-876719"></a>

## UDMMaterialValueFloat1Dynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 23 · prototype

```
void UDMMaterialValueFloat1Dynamic::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876040)

<a id="sym-876720"></a>

## UDMMaterialValueFloat1Dynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 27 · prototype

```
float UDMMaterialValueFloat1Dynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876034)

<a id="sym-876721"></a>

## UDMMaterialValueFloat1Dynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 30 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat1Dynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876037)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876722"></a>

## UDMMaterialValueFloat1Dynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 31 · prototype

```
bool UDMMaterialValueFloat1Dynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876038)

<a id="sym-876723"></a>

## UDMMaterialValueFloat1Dynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 36 · prototype

```
void UDMMaterialValueFloat1Dynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876041)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876724"></a>

## UDMMaterialValueFloat1Dynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 38 · prototype

```
bool UDMMaterialValueFloat1Dynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876033)

<a id="sym-876725"></a>

## UDMMaterialValueFloat1Dynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 39 · prototype

```
void UDMMaterialValueFloat1Dynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876035)

<a id="sym-876726"></a>

## UDMMaterialValueFloat1Dynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 40 · prototype

```
void UDMMaterialValueFloat1Dynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876036)

<a id="sym-876727"></a>

## UDMMaterialValueFloat1Dynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat1Dynamic.h, строка 50 · prototype

```
void UDMMaterialValueFloat1Dynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876039)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876728"></a>

## UDMMaterialValueFloat2Dynamic::UDMMaterialValueFloat2Dynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 18 · prototype

```
UDMMaterialValueFloat2Dynamic::UDMMaterialValueFloat2Dynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876042)

<a id="sym-876729"></a>

## UDMMaterialValueFloat2Dynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 21 · function

```
const FVector2D & UDMMaterialValueFloat2Dynamic::GetValue() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Value
```

<a id="sym-876730"></a>

## UDMMaterialValueFloat2Dynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 24 · prototype

```
void UDMMaterialValueFloat2Dynamic::SetValue(const FVector2D & InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876051)

<a id="sym-876731"></a>

## UDMMaterialValueFloat2Dynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 28 · prototype

```
const FVector2D & UDMMaterialValueFloat2Dynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876044)

<a id="sym-876732"></a>

## UDMMaterialValueFloat2Dynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 31 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat2Dynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876048)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876733"></a>

## UDMMaterialValueFloat2Dynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 32 · prototype

```
bool UDMMaterialValueFloat2Dynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876049)

<a id="sym-876734"></a>

## UDMMaterialValueFloat2Dynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 37 · prototype

```
void UDMMaterialValueFloat2Dynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876052)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876735"></a>

## UDMMaterialValueFloat2Dynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 39 · prototype

```
bool UDMMaterialValueFloat2Dynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876043)

<a id="sym-876736"></a>

## UDMMaterialValueFloat2Dynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 40 · prototype

```
void UDMMaterialValueFloat2Dynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876045)

<a id="sym-876737"></a>

## UDMMaterialValueFloat2Dynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 41 · prototype

```
void UDMMaterialValueFloat2Dynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0877.md#sym-876046)

<a id="sym-876738"></a>

## UDMMaterialValueFloat2Dynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 42 · prototype

```
void UDMMaterialValueFloat2Dynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876047)

<a id="sym-876739"></a>

## UDMMaterialValueFloat2Dynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat2Dynamic.h, строка 52 · prototype

```
void UDMMaterialValueFloat2Dynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876050)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876740"></a>

## UDMMaterialValueFloat3RGBDynamic::UDMMaterialValueFloat3RGBDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 18 · prototype

```
UDMMaterialValueFloat3RGBDynamic::UDMMaterialValueFloat3RGBDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876053)

<a id="sym-876741"></a>

## UDMMaterialValueFloat3RGBDynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 21 · function

```
const FLinearColor & UDMMaterialValueFloat3RGBDynamic::GetValue() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Value
```

<a id="sym-876742"></a>

## UDMMaterialValueFloat3RGBDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 24 · prototype

```
void UDMMaterialValueFloat3RGBDynamic::SetValue(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876062)

<a id="sym-876743"></a>

## UDMMaterialValueFloat3RGBDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 28 · prototype

```
const FLinearColor & UDMMaterialValueFloat3RGBDynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876055)

<a id="sym-876744"></a>

## UDMMaterialValueFloat3RGBDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 31 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RGBDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876059)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876745"></a>

## UDMMaterialValueFloat3RGBDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 32 · prototype

```
bool UDMMaterialValueFloat3RGBDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876060)

<a id="sym-876746"></a>

## UDMMaterialValueFloat3RGBDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 37 · prototype

```
void UDMMaterialValueFloat3RGBDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876063)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876747"></a>

## UDMMaterialValueFloat3RGBDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 39 · prototype

```
bool UDMMaterialValueFloat3RGBDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876054)

<a id="sym-876748"></a>

## UDMMaterialValueFloat3RGBDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 40 · prototype

```
void UDMMaterialValueFloat3RGBDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876056)

<a id="sym-876749"></a>

## UDMMaterialValueFloat3RGBDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 41 · prototype

```
void UDMMaterialValueFloat3RGBDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0877.md#sym-876057)

<a id="sym-876750"></a>

## UDMMaterialValueFloat3RGBDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 42 · prototype

```
void UDMMaterialValueFloat3RGBDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876058)

<a id="sym-876751"></a>

## UDMMaterialValueFloat3RGBDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RGBDynamic.h, строка 52 · prototype

```
void UDMMaterialValueFloat3RGBDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876061)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876752"></a>

## UDMMaterialValueFloat3RPYDynamic::UDMMaterialValueFloat3RPYDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 18 · prototype

```
UDMMaterialValueFloat3RPYDynamic::UDMMaterialValueFloat3RPYDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876064)

<a id="sym-876753"></a>

## UDMMaterialValueFloat3RPYDynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 21 · function

```
const FRotator & UDMMaterialValueFloat3RPYDynamic::GetValue() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Value
```

<a id="sym-876754"></a>

## UDMMaterialValueFloat3RPYDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 24 · prototype

```
void UDMMaterialValueFloat3RPYDynamic::SetValue(const FRotator & InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876073)

<a id="sym-876755"></a>

## UDMMaterialValueFloat3RPYDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 28 · prototype

```
const FRotator & UDMMaterialValueFloat3RPYDynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876066)

<a id="sym-876756"></a>

## UDMMaterialValueFloat3RPYDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 31 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3RPYDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876070)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876757"></a>

## UDMMaterialValueFloat3RPYDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 32 · prototype

```
bool UDMMaterialValueFloat3RPYDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876071)

<a id="sym-876758"></a>

## UDMMaterialValueFloat3RPYDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 37 · prototype

```
void UDMMaterialValueFloat3RPYDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876074)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876759"></a>

## UDMMaterialValueFloat3RPYDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 39 · prototype

```
bool UDMMaterialValueFloat3RPYDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876065)

<a id="sym-876760"></a>

## UDMMaterialValueFloat3RPYDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 40 · prototype

```
void UDMMaterialValueFloat3RPYDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876067)

<a id="sym-876761"></a>

## UDMMaterialValueFloat3RPYDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 41 · prototype

```
void UDMMaterialValueFloat3RPYDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0877.md#sym-876068)

<a id="sym-876762"></a>

## UDMMaterialValueFloat3RPYDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 42 · prototype

```
void UDMMaterialValueFloat3RPYDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876069)

<a id="sym-876763"></a>

## UDMMaterialValueFloat3RPYDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3RPYDynamic.h, строка 52 · prototype

```
void UDMMaterialValueFloat3RPYDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876072)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876764"></a>

## UDMMaterialValueFloat3XYZDynamic::UDMMaterialValueFloat3XYZDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 18 · prototype

```
UDMMaterialValueFloat3XYZDynamic::UDMMaterialValueFloat3XYZDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876075)

<a id="sym-876765"></a>

## UDMMaterialValueFloat3XYZDynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 21 · function

```
const FVector & UDMMaterialValueFloat3XYZDynamic::GetValue() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Value
```

<a id="sym-876766"></a>

## UDMMaterialValueFloat3XYZDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 24 · prototype

```
void UDMMaterialValueFloat3XYZDynamic::SetValue(const FVector & InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876084)

<a id="sym-876767"></a>

## UDMMaterialValueFloat3XYZDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 28 · prototype

```
const FVector & UDMMaterialValueFloat3XYZDynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876077)

<a id="sym-876768"></a>

## UDMMaterialValueFloat3XYZDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 31 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat3XYZDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876081)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876769"></a>

## UDMMaterialValueFloat3XYZDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 32 · prototype

```
bool UDMMaterialValueFloat3XYZDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876082)

<a id="sym-876770"></a>

## UDMMaterialValueFloat3XYZDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 37 · prototype

```
void UDMMaterialValueFloat3XYZDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876085)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876771"></a>

## UDMMaterialValueFloat3XYZDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 39 · prototype

```
bool UDMMaterialValueFloat3XYZDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876076)

<a id="sym-876772"></a>

## UDMMaterialValueFloat3XYZDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 40 · prototype

```
void UDMMaterialValueFloat3XYZDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876078)

<a id="sym-876773"></a>

## UDMMaterialValueFloat3XYZDynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 41 · prototype

```
void UDMMaterialValueFloat3XYZDynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0877.md#sym-876079)

<a id="sym-876774"></a>

## UDMMaterialValueFloat3XYZDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 42 · prototype

```
void UDMMaterialValueFloat3XYZDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876080)

<a id="sym-876775"></a>

## UDMMaterialValueFloat3XYZDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat3XYZDynamic.h, строка 52 · prototype

```
void UDMMaterialValueFloat3XYZDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876083)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876776"></a>

## UDMMaterialValueFloat4Dynamic::UDMMaterialValueFloat4Dynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 18 · prototype

```
UDMMaterialValueFloat4Dynamic::UDMMaterialValueFloat4Dynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876086)

<a id="sym-876777"></a>

## UDMMaterialValueFloat4Dynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 21 · function

```
const FLinearColor & UDMMaterialValueFloat4Dynamic::GetValue() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Value
```

<a id="sym-876778"></a>

## UDMMaterialValueFloat4Dynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 24 · prototype

```
void UDMMaterialValueFloat4Dynamic::SetValue(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876095)

<a id="sym-876779"></a>

## UDMMaterialValueFloat4Dynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 28 · prototype

```
const FLinearColor & UDMMaterialValueFloat4Dynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876088)

<a id="sym-876780"></a>

## UDMMaterialValueFloat4Dynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 31 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueFloat4Dynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876092)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876781"></a>

## UDMMaterialValueFloat4Dynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 32 · prototype

```
bool UDMMaterialValueFloat4Dynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876093)

<a id="sym-876782"></a>

## UDMMaterialValueFloat4Dynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 37 · prototype

```
void UDMMaterialValueFloat4Dynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876096)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876783"></a>

## UDMMaterialValueFloat4Dynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 39 · prototype

```
bool UDMMaterialValueFloat4Dynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876087)

<a id="sym-876784"></a>

## UDMMaterialValueFloat4Dynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 40 · prototype

```
void UDMMaterialValueFloat4Dynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876089)

<a id="sym-876785"></a>

## UDMMaterialValueFloat4Dynamic::ResetToDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 41 · prototype

```
void UDMMaterialValueFloat4Dynamic::ResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0877.md#sym-876090)

<a id="sym-876786"></a>

## UDMMaterialValueFloat4Dynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 42 · prototype

```
void UDMMaterialValueFloat4Dynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876091)

<a id="sym-876787"></a>

## UDMMaterialValueFloat4Dynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueFloat4Dynamic.h, строка 52 · prototype

```
void UDMMaterialValueFloat4Dynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876094)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876788"></a>

## UDMMaterialValueRenderTargetDynamic::UDMMaterialValueRenderTargetDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 15 · prototype

```
UDMMaterialValueRenderTargetDynamic::UDMMaterialValueRenderTargetDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876097)

<a id="sym-876789"></a>

## UDMMaterialValueRenderTargetDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 18 · prototype

```
void UDMMaterialValueRenderTargetDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876103)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876790"></a>

## UDMMaterialValueRenderTargetDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 23 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueRenderTargetDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876098)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876791"></a>

## UDMMaterialValueRenderTargetDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 24 · prototype

```
bool UDMMaterialValueRenderTargetDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876099)

<a id="sym-876792"></a>

## UDMMaterialValueRenderTargetDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 29 · prototype

```
void UDMMaterialValueRenderTargetDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876104)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876793"></a>

## UDMMaterialValueRenderTargetDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 31 · prototype

```
bool UDMMaterialValueRenderTargetDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876100)

<a id="sym-876794"></a>

## UDMMaterialValueRenderTargetDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 32 · prototype

```
void UDMMaterialValueRenderTargetDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876101)

<a id="sym-876795"></a>

## UDMMaterialValueRenderTargetDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueRenderTargetDynamic.h, строка 33 · prototype

```
void UDMMaterialValueRenderTargetDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876102)

<a id="sym-876796"></a>

## UDMMaterialValueTextureDynamic::UDMMaterialValueTextureDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 19 · prototype

```
UDMMaterialValueTextureDynamic::UDMMaterialValueTextureDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876105)

<a id="sym-876797"></a>

## UDMMaterialValueTextureDynamic::GetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 22 · function

```
UTexture * UDMMaterialValueTextureDynamic::GetValue() const
```

AST · строки 22–22

```
22 Возвращает Value
```

<a id="sym-876798"></a>

## UDMMaterialValueTextureDynamic::SetValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 25 · prototype

```
void UDMMaterialValueTextureDynamic::SetValue(UTexture * InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876113)

<a id="sym-876799"></a>

## UDMMaterialValueTextureDynamic::GetDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 29 · prototype

```
UTexture * UDMMaterialValueTextureDynamic::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876107)

<a id="sym-876800"></a>

## UDMMaterialValueTextureDynamic::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 32 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueTextureDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876110)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876801"></a>

## UDMMaterialValueTextureDynamic::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 33 · prototype

```
bool UDMMaterialValueTextureDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876111)

<a id="sym-876802"></a>

## UDMMaterialValueTextureDynamic::SetMIDParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 38 · prototype

```
void UDMMaterialValueTextureDynamic::SetMIDParameter(UMaterialInstanceDynamic * InMID) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876114)

Комментарий исходника

```
~ Begin UDMMaterialValueDynamic
```

<a id="sym-876803"></a>

## UDMMaterialValueTextureDynamic::IsDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 40 · prototype

```
bool UDMMaterialValueTextureDynamic::IsDefaultValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876106)

<a id="sym-876804"></a>

## UDMMaterialValueTextureDynamic::ApplyDefaultValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 41 · prototype

```
void UDMMaterialValueTextureDynamic::ApplyDefaultValue()
```

[Разбор связанной реализации](symbols-0877.md#sym-876108)

<a id="sym-876805"></a>

## UDMMaterialValueTextureDynamic::CopyDynamicPropertiesTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 42 · prototype

```
void UDMMaterialValueTextureDynamic::CopyDynamicPropertiesTo(UDMMaterialComponent * InDestinationComponent) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876109)

<a id="sym-876806"></a>

## UDMMaterialValueTextureDynamic::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/MaterialValuesDynamic/DMMaterialValueTextureDynamic.h, строка 52 · prototype

```
void UDMMaterialValueTextureDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876112)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876807"></a>

## UDMRenderTargetTextRenderer::UDMRenderTargetTextRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 45 · prototype

```
UDMRenderTargetTextRenderer::UDMRenderTargetTextRenderer()
```

[Разбор связанной реализации](symbols-0877.md#sym-876116)

<a id="sym-876808"></a>

## UDMRenderTargetTextRenderer::GetFontInfo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 48 · prototype

```
const FSlateFontInfo & UDMRenderTargetTextRenderer::GetFontInfo() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876122)

<a id="sym-876809"></a>

## UDMRenderTargetTextRenderer::SetFontInfo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 51 · prototype

```
void UDMRenderTargetTextRenderer::SetFontInfo(const FSlateFontInfo & InFontInfo)
```

[Разбор связанной реализации](symbols-0877.md#sym-876123)

<a id="sym-876810"></a>

## UDMRenderTargetTextRenderer::GetText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 54 · prototype

```
const FText & UDMRenderTargetTextRenderer::GetText() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876124)

<a id="sym-876811"></a>

## UDMRenderTargetTextRenderer::SetText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 57 · prototype

```
void UDMRenderTargetTextRenderer::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-0877.md#sym-876125)

<a id="sym-876812"></a>

## UDMRenderTargetTextRenderer::GetTextColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 60 · prototype

```
const FLinearColor & UDMRenderTargetTextRenderer::GetTextColor() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876126)

<a id="sym-876813"></a>

## UDMRenderTargetTextRenderer::SetTextColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 63 · prototype

```
void UDMRenderTargetTextRenderer::SetTextColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0877.md#sym-876127)

<a id="sym-876814"></a>

## UDMRenderTargetTextRenderer::GetBackgroundColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 66 · prototype

```
const FLinearColor & UDMRenderTargetTextRenderer::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876128)

<a id="sym-876815"></a>

## UDMRenderTargetTextRenderer::SetBackgroundColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 69 · prototype

```
void UDMRenderTargetTextRenderer::SetBackgroundColor(const FLinearColor & InBackgroundColor)
```

[Разбор связанной реализации](symbols-0877.md#sym-876129)

<a id="sym-876816"></a>

## UDMRenderTargetTextRenderer::GetHasHighlight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 72 · prototype

```
bool UDMRenderTargetTextRenderer::GetHasHighlight() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876130)

<a id="sym-876817"></a>

## UDMRenderTargetTextRenderer::SetHasHighlight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 75 · prototype

```
void UDMRenderTargetTextRenderer::SetHasHighlight(bool bInHasHighlight)
```

[Разбор связанной реализации](symbols-0877.md#sym-876131)

<a id="sym-876818"></a>

## UDMRenderTargetTextRenderer::GetHighlightColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 78 · prototype

```
const FLinearColor & UDMRenderTargetTextRenderer::GetHighlightColor() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876132)

<a id="sym-876819"></a>

## UDMRenderTargetTextRenderer::SetHighlightColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 81 · prototype

```
void UDMRenderTargetTextRenderer::SetHighlightColor(const FLinearColor & InHighlightColor)
```

[Разбор связанной реализации](symbols-0877.md#sym-876133)

<a id="sym-876820"></a>

## UDMRenderTargetTextRenderer::GetHasShadow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 84 · prototype

```
bool UDMRenderTargetTextRenderer::GetHasShadow() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876148)

<a id="sym-876821"></a>

## UDMRenderTargetTextRenderer::SetHasShadow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 87 · prototype

```
void UDMRenderTargetTextRenderer::SetHasShadow(bool bInHasShadow)
```

[Разбор связанной реализации](symbols-0877.md#sym-876149)

<a id="sym-876822"></a>

## UDMRenderTargetTextRenderer::GetShadowColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 90 · prototype

```
const FLinearColor & UDMRenderTargetTextRenderer::GetShadowColor() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876150)

<a id="sym-876823"></a>

## UDMRenderTargetTextRenderer::SetShadowColor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 93 · prototype

```
void UDMRenderTargetTextRenderer::SetShadowColor(const FLinearColor & InShadowColor)
```

[Разбор связанной реализации](symbols-0877.md#sym-876151)

<a id="sym-876824"></a>

## UDMRenderTargetTextRenderer::GetShadowOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 96 · prototype

```
const FVector2D & UDMRenderTargetTextRenderer::GetShadowOffset() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876152)

<a id="sym-876825"></a>

## UDMRenderTargetTextRenderer::SetShadowOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 99 · prototype

```
void UDMRenderTargetTextRenderer::SetShadowOffset(const FVector2D & InShadowOffset)
```

[Разбор связанной реализации](symbols-0877.md#sym-876153)

<a id="sym-876826"></a>

## UDMRenderTargetTextRenderer::GetAutoWrapText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 102 · prototype

```
bool UDMRenderTargetTextRenderer::GetAutoWrapText() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876154)

<a id="sym-876827"></a>

## UDMRenderTargetTextRenderer::SetAutoWrapText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 105 · prototype

```
void UDMRenderTargetTextRenderer::SetAutoWrapText(bool bInAutoWrap)
```

[Разбор связанной реализации](symbols-0877.md#sym-876155)

<a id="sym-876828"></a>

## UDMRenderTargetTextRenderer::GetWrapTextAt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 108 · prototype

```
float UDMRenderTargetTextRenderer::GetWrapTextAt() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876156)

<a id="sym-876829"></a>

## UDMRenderTargetTextRenderer::SetWrapTextAt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 111 · prototype

```
void UDMRenderTargetTextRenderer::SetWrapTextAt(float InWrapAt)
```

[Разбор связанной реализации](symbols-0877.md#sym-876157)

<a id="sym-876830"></a>

## UDMRenderTargetTextRenderer::GetWrappingPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 114 · prototype

```
ETextWrappingPolicy UDMRenderTargetTextRenderer::GetWrappingPolicy() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876158)

<a id="sym-876831"></a>

## UDMRenderTargetTextRenderer::SetWrappingPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 117 · prototype

```
void UDMRenderTargetTextRenderer::SetWrappingPolicy(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-0877.md#sym-876159)

<a id="sym-876832"></a>

## UDMRenderTargetTextRenderer::GetJustify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 120 · prototype

```
ETextJustify::Type UDMRenderTargetTextRenderer::GetJustify() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876134)

<a id="sym-876833"></a>

## UDMRenderTargetTextRenderer::SetJustify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 123 · prototype

```
void UDMRenderTargetTextRenderer::SetJustify(ETextJustify::Type InJustify)
```

[Разбор связанной реализации](symbols-0877.md#sym-876135)

<a id="sym-876834"></a>

## UDMRenderTargetTextRenderer::GetTransformPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 126 · prototype

```
ETextTransformPolicy UDMRenderTargetTextRenderer::GetTransformPolicy() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876160)

<a id="sym-876835"></a>

## UDMRenderTargetTextRenderer::SetTransformPolicy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 129 · prototype

```
void UDMRenderTargetTextRenderer::SetTransformPolicy(ETextTransformPolicy InTransformPolicy)
```

[Разбор связанной реализации](symbols-0877.md#sym-876161)

<a id="sym-876836"></a>

## UDMRenderTargetTextRenderer::GetFlowDirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 132 · prototype

```
ETextFlowDirection UDMRenderTargetTextRenderer::GetFlowDirection() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876162)

<a id="sym-876837"></a>

## UDMRenderTargetTextRenderer::SetFlowDirection

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 135 · prototype

```
void UDMRenderTargetTextRenderer::SetFlowDirection(ETextFlowDirection InFlowDirection)
```

[Разбор связанной реализации](symbols-0877.md#sym-876163)

<a id="sym-876838"></a>

## UDMRenderTargetTextRenderer::GetShapingMethod

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 138 · prototype

```
ETextShapingMethod UDMRenderTargetTextRenderer::GetShapingMethod() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876164)

<a id="sym-876839"></a>

## UDMRenderTargetTextRenderer::SetShapingMethod

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 141 · prototype

```
void UDMRenderTargetTextRenderer::SetShapingMethod(ETextShapingMethod InShapingMethod)
```

[Разбор связанной реализации](symbols-0877.md#sym-876165)

<a id="sym-876840"></a>

## UDMRenderTargetTextRenderer::GetStrikeBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 144 · prototype

```
const TInstancedStruct<FSlateBrush> & UDMRenderTargetTextRenderer::GetStrikeBrush() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876166)

<a id="sym-876841"></a>

## UDMRenderTargetTextRenderer::SetStrikeBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 147 · prototype

```
void UDMRenderTargetTextRenderer::SetStrikeBrush(const TInstancedStruct<FSlateBrush> & InStrikeBrush)
```

[Разбор связанной реализации](symbols-0877.md#sym-876167)

<a id="sym-876842"></a>

## UDMRenderTargetTextRenderer::GetLineHeight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 150 · prototype

```
float UDMRenderTargetTextRenderer::GetLineHeight() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876136)

<a id="sym-876843"></a>

## UDMRenderTargetTextRenderer::SetLineHeight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 153 · prototype

```
void UDMRenderTargetTextRenderer::SetLineHeight(float InLineHeight)
```

[Разбор связанной реализации](symbols-0877.md#sym-876137)

<a id="sym-876844"></a>

## UDMRenderTargetTextRenderer::GetPaddingLeft

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 156 · prototype

```
float UDMRenderTargetTextRenderer::GetPaddingLeft() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876138)

<a id="sym-876845"></a>

## UDMRenderTargetTextRenderer::SetPaddingLeft

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 159 · prototype

```
void UDMRenderTargetTextRenderer::SetPaddingLeft(float InPadding)
```

[Разбор связанной реализации](symbols-0877.md#sym-876139)

<a id="sym-876846"></a>

## UDMRenderTargetTextRenderer::GetPaddingRight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 162 · prototype

```
float UDMRenderTargetTextRenderer::GetPaddingRight() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876140)

<a id="sym-876847"></a>

## UDMRenderTargetTextRenderer::SetPaddingRight

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 165 · prototype

```
void UDMRenderTargetTextRenderer::SetPaddingRight(float InPadding)
```

[Разбор связанной реализации](symbols-0877.md#sym-876141)

<a id="sym-876848"></a>

## UDMRenderTargetTextRenderer::GetPaddingTop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 168 · prototype

```
float UDMRenderTargetTextRenderer::GetPaddingTop() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876142)

<a id="sym-876849"></a>

## UDMRenderTargetTextRenderer::SetPaddingTop

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 171 · prototype

```
void UDMRenderTargetTextRenderer::SetPaddingTop(float InPadding)
```

[Разбор связанной реализации](symbols-0877.md#sym-876143)

<a id="sym-876850"></a>

## UDMRenderTargetTextRenderer::GetPaddingBottom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 174 · prototype

```
float UDMRenderTargetTextRenderer::GetPaddingBottom() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876144)

<a id="sym-876851"></a>

## UDMRenderTargetTextRenderer::SetPaddingBottom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 177 · prototype

```
void UDMRenderTargetTextRenderer::SetPaddingBottom(float InPadding)
```

[Разбор связанной реализации](symbols-0877.md#sym-876145)

<a id="sym-876852"></a>

## UDMRenderTargetTextRenderer::IsOverridingRenderTargetSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 180 · prototype

```
bool UDMRenderTargetTextRenderer::IsOverridingRenderTargetSize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876146)

<a id="sym-876853"></a>

## UDMRenderTargetTextRenderer::SetOverrideRenderTargetSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 183 · prototype

```
void UDMRenderTargetTextRenderer::SetOverrideRenderTargetSize(bool bInOverride)
```

[Разбор связанной реализации](symbols-0877.md#sym-876147)

<a id="sym-876854"></a>

## UDMRenderTargetTextRenderer::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 187 · prototype

```
void UDMRenderTargetTextRenderer::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876117)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876855"></a>

## UDMRenderTargetTextRenderer::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 191 · prototype

```
TSharedPtr<FJsonValue> UDMRenderTargetTextRenderer::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876118)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876856"></a>

## UDMRenderTargetTextRenderer::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 192 · prototype

```
bool UDMRenderTargetTextRenderer::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876119)

<a id="sym-876857"></a>

## UDMRenderTargetTextRenderer::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 196 · prototype

```
FText UDMRenderTargetTextRenderer::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876120)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876858"></a>

## UDMRenderTargetTextRenderer::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 200 · prototype

```
void UDMRenderTargetTextRenderer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0877.md#sym-876121)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876859"></a>

## UDMRenderTargetTextRenderer::UpdateTextLines

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 306 · prototype

```
void UDMRenderTargetTextRenderer::UpdateTextLines()
```

[Разбор связанной реализации](symbols-0877.md#sym-876168)

Комментарий исходника

```
Takes the Text and creates a new TextLines array.
```

<a id="sym-876860"></a>

## UDMRenderTargetTextRenderer::CreateTextWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 309 · prototype

```
TSharedRef<STextBlock> UDMRenderTargetTextRenderer::CreateTextWidget(const FText & InText) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876169)

Комментарий исходника

```
Creates the widget for an individual line.
```

<a id="sym-876861"></a>

## UDMRenderTargetTextRenderer::SetCustomTextureSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 312 · prototype

```
void UDMRenderTargetTextRenderer::SetCustomTextureSize()
```

[Разбор связанной реализации](symbols-0877.md#sym-876171)

Комментарий исходника

```
Updates the texture size, if needed, for the given text.
```

<a id="sym-876862"></a>

## UDMRenderTargetTextRenderer::CreateWidgetInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 315 · prototype

```
void UDMRenderTargetTextRenderer::CreateWidgetInstance()
```

[Разбор связанной реализации](symbols-0877.md#sym-876170)

Комментарий исходника

```
~ Begin UDMRenderTargetWidgetRendererBase
```

<a id="sym-876863"></a>

## UDMRenderTargetTextRenderer::UpdateRenderTarget_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetTextRenderer.h, строка 319 · prototype

```
void UDMRenderTargetTextRenderer::UpdateRenderTarget_Internal()
```

[Разбор связанной реализации](symbols-0877.md#sym-876172)

Комментарий исходника

```
~ Begin UDMRenderTargetRenderer
```

<a id="sym-876864"></a>

## UDMRenderTargetUMGWidgetRenderer::UDMRenderTargetUMGWidgetRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 18 · prototype

```
UDMRenderTargetUMGWidgetRenderer::UDMRenderTargetUMGWidgetRenderer()
```

[Разбор связанной реализации](symbols-0877.md#sym-876173)

<a id="sym-876865"></a>

## UDMRenderTargetUMGWidgetRenderer::GetWidgetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 21 · function

```
TSubclassOf<UWidget> UDMRenderTargetUMGWidgetRenderer::GetWidgetClass() const
```

AST · строки 21–21

```
21 Возвращает WidgetClass
```

<a id="sym-876866"></a>

## UDMRenderTargetUMGWidgetRenderer::SetWidgetClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 24 · prototype

```
void UDMRenderTargetUMGWidgetRenderer::SetWidgetClass(TSubclassOf<UWidget> InWidgetClass)
```

[Разбор связанной реализации](symbols-0877.md#sym-876174)

<a id="sym-876867"></a>

## UDMRenderTargetUMGWidgetRenderer::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 28 · prototype

```
void UDMRenderTargetUMGWidgetRenderer::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0877.md#sym-876175)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-876868"></a>

## UDMRenderTargetUMGWidgetRenderer::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 32 · prototype

```
TSharedPtr<FJsonValue> UDMRenderTargetUMGWidgetRenderer::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876176)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-876869"></a>

## UDMRenderTargetUMGWidgetRenderer::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 33 · prototype

```
bool UDMRenderTargetUMGWidgetRenderer::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876177)

<a id="sym-876870"></a>

## UDMRenderTargetUMGWidgetRenderer::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 37 · prototype

```
FText UDMRenderTargetUMGWidgetRenderer::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876178)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876871"></a>

## UDMRenderTargetUMGWidgetRenderer::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 41 · prototype

```
void UDMRenderTargetUMGWidgetRenderer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0877.md#sym-876179)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876872"></a>

## UDMRenderTargetUMGWidgetRenderer::CreateWidgetInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetUMGWidgetRenderer.h, строка 54 · prototype

```
void UDMRenderTargetUMGWidgetRenderer::CreateWidgetInstance()
```

[Разбор связанной реализации](symbols-0877.md#sym-876180)

Комментарий исходника

```
~ Begin UDMRenderTargetWidgetRendererBase
```

<a id="sym-876873"></a>

## UDMRenderTargetWidgetRendererBase::UDMRenderTargetWidgetRendererBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.h, строка 21 · prototype

```
UDMRenderTargetWidgetRendererBase::UDMRenderTargetWidgetRendererBase()
```

[Разбор связанной реализации](symbols-0877.md#sym-876181)

<a id="sym-876874"></a>

## UDMRenderTargetWidgetRendererBase::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.h, строка 25 · prototype

```
FText UDMRenderTargetWidgetRendererBase::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876182)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-876875"></a>

## UDMRenderTargetWidgetRendererBase::CreateWidgetInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.h, строка 33 · prototype

```
void UDMRenderTargetWidgetRendererBase::CreateWidgetInstance()
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-876876"></a>

## UDMRenderTargetWidgetRendererBase::UpdateRenderTarget_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Components/RenderTargetRenderers/DMRenderTargetWidgetRendererBase.h, строка 36 · prototype

```
void UDMRenderTargetWidgetRendererBase::UpdateRenderTarget_Internal()
```

[Разбор связанной реализации](symbols-0877.md#sym-876183)

Комментарий исходника

```
~ Begin UDMRenderTargetRenderer
```

<a id="sym-876877"></a>

## FDMComponentPath::FDMComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 16 · prototype

```
FDMComponentPath::FDMComponentPath()
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-876878"></a>

## FDMComponentPath::FDMComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 17 · prototype

```
FDMComponentPath::FDMComponentPath(FStringView InPath)
```

[Разбор связанной реализации](symbols-0877.md#sym-876184)

<a id="sym-876879"></a>

## FDMComponentPath::FDMComponentPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 18 · prototype

```
FDMComponentPath::FDMComponentPath(const FString & InPathString)
```

[Разбор связанной реализации](symbols-0877.md#sym-876185)

<a id="sym-876880"></a>

## FDMComponentPath::IsLeaf

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 20 · prototype

```
bool FDMComponentPath::IsLeaf() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876188)

<a id="sym-876881"></a>

## FDMComponentPath::GetFirstSegment

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 25 · prototype

```
FDMComponentPathSegment FDMComponentPath::GetFirstSegment()
```

[Разбор связанной реализации](symbols-0877.md#sym-876186)

Комментарий исходника

```
Extracts the first component and removes it from the path
```

<a id="sym-876882"></a>

## FDMComponentPathSegment::FDMComponentPathSegment

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 36 · prototype

```
FDMComponentPathSegment::FDMComponentPathSegment(FStringView InToken,FStringView InParameter)
```

[Разбор связанной реализации](symbols-0877.md#sym-876187)

<a id="sym-876883"></a>

## FDMComponentPathSegment::GetToken

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 38 · function

```
FStringView FDMComponentPathSegment::GetToken() const
```

AST · строки 38–38

```
38 Возвращает Token
```

<a id="sym-876884"></a>

## FDMComponentPathSegment::HasParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 40 · prototype

```
bool FDMComponentPathSegment::HasParameter() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876189)

<a id="sym-876885"></a>

## FDMComponentPathSegment::GetParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 42 · prototype

```
bool FDMComponentPathSegment::GetParameter(int32 & OutParameter) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876190)

<a id="sym-876886"></a>

## FDMComponentPathSegment::GetParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMComponentPath.h, строка 44 · prototype

```
bool FDMComponentPathSegment::GetParameter(FString & OutParameter) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876191)

<a id="sym-876887"></a>

## UE::DynamicMaterial::ForEachMaterialPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 54 · prototype

```
void UE::DynamicMaterial::ForEachMaterialPropertyType(TFunctionRef<EDMIterationResult (EDMMaterialPropertyType InType)> InCallable,EDMMaterialPropertyType InStart=static_cast<EDMMaterialPropertyType> (static_cast<uint8> (EDMMaterialPropertyType::None)+1),EDMMaterialPropertyType InEnd=static_cast<EDMMaterialPropertyType> (static_cast<uint8> (EDMMaterialPropertyType::Any)-1))
```

[Разбор связанной реализации](symbols-0877.md#sym-876192)

<a id="sym-876888"></a>

## FDMMaterialStageConnectorChannel::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 152 · function

```
bool FDMMaterialStageConnectorChannel::operator ==(const FDMMaterialStageConnectorChannel & InOther) const
```

AST · строки 152–158

```
154 Возвращает MaterialProperty == InOther.MaterialProperty && SourceIndex == InOther.SourceIndex && OutputIndex == InOther.OutputIndex && OutputChannel == InOther.OutputChannel
```

<a id="sym-876889"></a>

## FDMUpdateGuard::FDMUpdateGuard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 164 · function

```
FDMUpdateGuard::FDMUpdateGuard()
```

AST · строки 164–167

```
166 Операция — ++GuardCount
```

<a id="sym-876890"></a>

## FDMUpdateGuard::~FDMUpdateGuard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 169 · function

```
FDMUpdateGuard::~FDMUpdateGuard()
```

AST · строки 169–172

```
171 Операция — --GuardCount
```

<a id="sym-876891"></a>

## FDMUpdateGuard::CanUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 174 · function

```
bool FDMUpdateGuard::CanUpdate()
```

AST · строки 174–177

```
176 Возвращает (GuardCount == 0)
```

<a id="sym-876892"></a>

## FDMInitializationGuard::IsInitializing

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 186 · function

```
bool FDMInitializationGuard::IsInitializing()
```

Результат определяет оператор > для левого операнда GuardCount и правого операнда 0.

AST · строки 186–189

```
188 Возвращает GuardCount > 0
```

<a id="sym-876893"></a>

## FDMInitializationGuard::FDMInitializationGuard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 191 · function

```
FDMInitializationGuard::FDMInitializationGuard()
```

AST · строки 191–195

```
194 Операция — ++GuardCount
```

<a id="sym-876894"></a>

## FDMInitializationGuard::~FDMInitializationGuard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMDefs.h, строка 197 · function

```
FDMInitializationGuard::~FDMInitializationGuard()
```

AST · строки 197–203

```
199 Если (FDMInitializationGuard::GuardCount > 0)
201   Операция — --GuardCount
```

<a id="sym-876895"></a>

## FDMValueDefinition::FDMValueDefinition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 25 · function

```
FDMValueDefinition::FDMValueDefinition()
```

AST · строки 25–28

```
26 Инициализирует — : FDMValueDefinition(EDMValueType::VT_None, 0, FText::GetEmpty(), {}, TSubclassOf<UDMMaterialValue>())
27 Пустое тело функции.
```

<a id="sym-876896"></a>

## FDMValueDefinition::FDMValueDefinition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 30 · function

```
FDMValueDefinition::FDMValueDefinition(EDMValueType InType,uint8 InFloatCount,const FText & InDisplayName,const TArray<FText> & InChannelNames,TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 30–38

```
32 Инициализирует — : Type(InType) , FloatCount(InFloatCount) , DisplayName(InDisplayName) , ChannelNames(InChannelNames) , ValueClass(InValueClass)
37 Пустое тело функции.
```

<a id="sym-876897"></a>

## FDMValueDefinition::FDMValueDefinition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 40 · function

```
FDMValueDefinition::FDMValueDefinition(EDMValueType InType,uint8 InFloatCount,FText && InDisplayName,TArray<FText> && InChannelNames,TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 40–48

```
42 Инициализирует — : Type(InType) , FloatCount(InFloatCount) , DisplayName(MoveTemp(InDisplayName)) , ChannelNames(MoveTemp(InChannelNames)) , ValueClass(InValueClass)
47 Пустое тело функции.
```

<a id="sym-876898"></a>

## FDMValueDefinition::GetType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 50 · function

```
EDMValueType FDMValueDefinition::GetType() const
```

AST · строки 50–50

```
50 Возвращает Type
```

<a id="sym-876899"></a>

## FDMValueDefinition::GetFloatCount

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 53 · function

```
uint8 FDMValueDefinition::GetFloatCount() const
```

AST · строки 53–53

```
53 Возвращает FloatCount
```

<a id="sym-876900"></a>

## FDMValueDefinition::GetDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 55 · function

```
const FText & FDMValueDefinition::GetDisplayName() const
```

Границы Ctags · строки 55–55

```
55 Возвращает DisplayName
```

<a id="sym-876901"></a>

## FDMValueDefinition::GetChannelNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 57 · function

```
const TArray<FText> & FDMValueDefinition::GetChannelNames() const
```

Границы Ctags · строки 57–57

```
57 Возвращает ChannelNames
```

<a id="sym-876902"></a>

## FDMValueDefinition::GetValueClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 60 · function

```
TSubclassOf<UDMMaterialValue> FDMValueDefinition::GetValueClass() const
```

AST · строки 60–60

```
60 Возвращает ValueClass
```

<a id="sym-876903"></a>

## FDMValueDefinition::IsFloatType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 62 · prototype

```
bool FDMValueDefinition::IsFloatType() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876196)

<a id="sym-876904"></a>

## FDMValueDefinition::IsFloat3Type

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 64 · prototype

```
bool FDMValueDefinition::IsFloat3Type() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876197)

<a id="sym-876905"></a>

## FDMValueDefinition::GetChannelName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 67 · prototype

```
const FText & FDMValueDefinition::GetChannelName(int32 InChannel) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876198)

Комментарий исходника

```
To be consistent without OutputChannel, 1 is the first channel, not 0.
```

<a id="sym-876906"></a>

## UDMValueDefinitionLibrary::GetValueTypes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 94 · prototype

```
const TArray<EDMValueType> & UDMValueDefinitionLibrary::GetValueTypes()
```

[Разбор связанной реализации](symbols-0877.md#sym-876199)

Комментарий исходника

```
Returns the array of available Value Types, excluding generics like None or Max.
```

<a id="sym-876907"></a>

## UDMValueDefinitionLibrary::GetValueDefinition

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 98 · prototype

```
const FDMValueDefinition & UDMValueDefinitionLibrary::GetValueDefinition(EDMValueType InValueType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876200)

Комментарий исходника

```
Returns a value definition for the given value type.
```

<a id="sym-876908"></a>

## UDMValueDefinitionLibrary::BP_AreTypesCompatible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 102 · function

```
bool UDMValueDefinitionLibrary::BP_AreTypesCompatible(EDMValueType A,EDMValueType B,int32 AChannel,int32 BChannel)
```

Возвращает результат AreTypesCompatible с аргументами A, B, AChannel, BChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает AreTypesCompatible(A, B, AChannel, BChannel)
```

<a id="sym-876909"></a>

## UDMValueDefinitionLibrary::AreTypesCompatible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 108 · prototype

```
bool UDMValueDefinitionLibrary::AreTypesCompatible(EDMValueType InA,EDMValueType InB,int32 InAChannel=FDMMaterialStageConnectorChannel::WHOLE_CHANNEL,int32 InBChannel=FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
```

[Разбор связанной реализации](symbols-0877.md#sym-876195)

Комментарий исходника

```
Returns whether the given types can be connected together as input/output.
```

<a id="sym-876910"></a>

## UDMValueDefinitionLibrary::GetTypeForFloatCount

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 113 · prototype

```
const FDMValueDefinition & UDMValueDefinitionLibrary::GetTypeForFloatCount(uint8 InFloatCount)
```

[Разбор связанной реализации](symbols-0877.md#sym-876193)

Комментарий исходника

```
Converts a number of floats into the value type
```

<a id="sym-876911"></a>

## UDMValueDefinitionLibrary::GetTypeForFloatCount

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 117 · prototype

```
const FDMValueDefinition & UDMValueDefinitionLibrary::GetTypeForFloatCount(int32 InFloatCount)
```

[Разбор связанной реализации](symbols-0877.md#sym-876194)

Комментарий исходника

```
Converts a number of floats into the value type
```

<a id="sym-876912"></a>

## UDMValueDefinitionLibrary::GetValueIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DMValueDefinition.h, строка 120 · prototype

```
FSlateIcon UDMValueDefinitionLibrary::GetValueIcon(EDMValueType InType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876201)

<a id="sym-876913"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DynamicMaterialModule.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDynamicMaterial,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-876914"></a>

## FDynamicMaterialModule::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DynamicMaterialModule.h, строка 31 · prototype

```
FDynamicMaterialModule & FDynamicMaterialModule::Get()
```

[Разбор связанной реализации](symbols-0877.md#sym-876205)

<a id="sym-876915"></a>

## FDynamicMaterialModule::AreUObjectsSafe

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DynamicMaterialModule.h, строка 34 · prototype

```
bool FDynamicMaterialModule::AreUObjectsSafe()
```

[Разбор связанной реализации](symbols-0877.md#sym-876204)

Комментарий исходника

```
Returns true if UObjects are currently safe to use.
```

<a id="sym-876916"></a>

## FDynamicMaterialModule::IsMaterialExportEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/DynamicMaterialModule.h, строка 37 · prototype

```
bool FDynamicMaterialModule::IsMaterialExportEnabled()
```

[Разбор связанной реализации](symbols-0877.md#sym-876203)

Комментарий исходника

```
Returns true if the material export flag has been enabled. @See DM.ExportMaterials
```

<a id="sym-876917"></a>

## IDMParameterContainer::CopyParametersBetween

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/IDMParameterContainer.h, строка 22 · function

```
void IDMParameterContainer::CopyParametersBetween(UObject * InFrom,UObject * InTo)
```

AST · строки 22–40

```
24 Если (!InFrom || !InFrom->Implements<UDMParameterContainer>())
26   Завершает вызов без значения
29 Если (!InTo)
31   Завершает вызов без значения
34 Если (InFrom->GetClass() != InTo->GetClass())
36   Завершает вызов без значения
39 Вызывает Execute_CopyParametersFrom(InFrom, InTo)
```

<a id="sym-876918"></a>

## IDMParameterContainer::CopyParametersTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/IDMParameterContainer.h, строка 42 · function

```
void IDMParameterContainer::CopyParametersTo(UObject * InOther)
```

AST · строки 42–45

```
44 Вызывает CopyParametersBetween(Cast<UObject>(this), InOther)
```

<a id="sym-876919"></a>

## IDMParameterContainer::CopyParametersFromWrapper

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/IDMParameterContainer.h, строка 47 · function

```
void IDMParameterContainer::CopyParametersFromWrapper(UObject * InOther)
```

AST · строки 47–50

```
49 Вызывает CopyParametersBetween(InOther, Cast<UObject>(this))
```

<a id="sym-876920"></a>

## IDMParameterContainer::CopyParametersFrom

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/IDMParameterContainer.h, строка 54 · prototype

```
void IDMParameterContainer::CopyParametersFrom(UObject * InOther)
```

Явное объявление · строки 54–54

```
54 Событие IDMParameterContainer::CopyParametersFrom допускает переопределение в Blueprint. Нативная точка реализации — CopyParametersFrom_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0877.md#sym-876921)

<a id="sym-876921"></a>

## IDMParameterContainer::CopyParametersFrom_Implementation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/IDMParameterContainer.h, строка 55 · function

```
void IDMParameterContainer::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-876922"></a>

## UDynamicMaterialInstance::GetMaterialTypeTag

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 27 · prototype

```
FString UDynamicMaterialInstance::GetMaterialTypeTag(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0877.md#sym-876206)

<a id="sym-876923"></a>

## UDynamicMaterialInstance::UDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 30 · prototype

```
UDynamicMaterialInstance::UDynamicMaterialInstance()
```

[Разбор связанной реализации](symbols-0877.md#sym-876207)

<a id="sym-876924"></a>

## UDynamicMaterialInstance::GetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 34 · prototype

```
UDynamicMaterialModelBase * UDynamicMaterialInstance::GetMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876208)

Комментарий исходника

```
Returns the Material Model associated with this Material Designer Material.
```

<a id="sym-876925"></a>

## UDynamicMaterialInstance::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 38 · prototype

```
UDynamicMaterialModel * UDynamicMaterialInstance::GetMaterialModel() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876209)

Комментарий исходника

```
Resolves the base Material Model used with this Instance and returns it.
```

<a id="sym-876926"></a>

## UDynamicMaterialInstance::GetAssetRegistryTags

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 41 · prototype

```
void UDynamicMaterialInstance::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876210)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876927"></a>

## UDynamicMaterialInstance::SetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 46 · prototype

```
void UDynamicMaterialInstance::SetMaterialModel(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0877.md#sym-876212)

Комментарий исходника

```
Sets the Material Model used for this Instance.
```

<a id="sym-876928"></a>

## UDynamicMaterialInstance::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 49 · prototype

```
void UDynamicMaterialInstance::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0877.md#sym-876216)

Комментарий исходника

```
Event called when the base material is build.
```

<a id="sym-876929"></a>

## UDynamicMaterialInstance::InitializeMIDPublic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 52 · prototype

```
void UDynamicMaterialInstance::InitializeMIDPublic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876213)

Комментарий исходника

```
Initialises the base MID object with the current Material Model's generated material.
```

<a id="sym-876930"></a>

## UDynamicMaterialInstance::PostDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 55 · prototype

```
void UDynamicMaterialInstance::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0877.md#sym-876214)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876931"></a>

## UDynamicMaterialInstance::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 56 · prototype

```
void UDynamicMaterialInstance::PostEditImport()
```

[Разбор связанной реализации](symbols-0877.md#sym-876215)

<a id="sym-876932"></a>

## UDynamicMaterialInstance::GetAssetRegistryTagMetadata

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Material/DynamicMaterialInstance.h, строка 57 · prototype

```
void UDynamicMaterialInstance::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876211)

<a id="sym-876933"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FDMOnValueUpdated,UDynamicMaterialModel *,UDMMaterialValue *)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnValueUpdated,UDynamicMaterialModel *,UDMMaterialValue *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-876934"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FDMOnTextureUVUpdated,UDynamicMaterialModel *,UDMTextureUV *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnTextureUVUpdated,UDynamicMaterialModel *,UDMTextureUV *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-876935"></a>

## UDynamicMaterialModel::UDynamicMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 88 · prototype

```
UDynamicMaterialModel::UDynamicMaterialModel()
```

[Разбор связанной реализации](symbols-0877.md#sym-876217)

<a id="sym-876936"></a>

## UDynamicMaterialModel::IsModelValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 92 · prototype

```
bool UDynamicMaterialModel::IsModelValid() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876223)

Комментарий исходника

```
Returns this if this is IsValid() and isn't isn't being destroyed.
```

<a id="sym-876937"></a>

## UDynamicMaterialModel::GetGlobalParameterValueForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 96 · prototype

```
UDMMaterialValue * UDynamicMaterialModel::GetGlobalParameterValueForMaterialProperty(EDMMaterialPropertyType InProperty) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876224)

Комментарий исходника

```
Returns a specific global parameter value (such as global opacity) for the given material property or nullptr.
```

<a id="sym-876938"></a>

## UDynamicMaterialModel::GetGlobalParameterValueForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 100 · function

```
InValueClass * UDynamicMaterialModel::GetGlobalParameterValueForMaterialProperty(EDMMaterialPropertyType InProperty) const
```

AST · строки 100–103

```
102 Возвращает Cast<InValueClass>(GetGlobalParameterValueForMaterialProperty(InProperty))
```

<a id="sym-876939"></a>

## UDynamicMaterialModel::GetGlobalParameterValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 107 · prototype

```
UDMMaterialValue * UDynamicMaterialModel::GetGlobalParameterValue(FName InName) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876222)

Комментарий исходника

```
Returns a specific global parameter value (such as global opacity) of the given object name (see global parameter FNames) or nullptr.
```

<a id="sym-876940"></a>

## UDynamicMaterialModel::GetTypedGlobalParameterValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 111 · function

```
InValueClass * UDynamicMaterialModel::GetTypedGlobalParameterValue(FName InName) const
```

AST · строки 111–114

```
113 Возвращает Cast<InValueClass>(GetGlobalParameterValue(InName))
```

<a id="sym-876941"></a>

## UDynamicMaterialModel::ForEachGlobalParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 116 · prototype

```
void UDynamicMaterialModel::ForEachGlobalParameter(TFunctionRef<void (UDMMaterialValue * InGlobalParameterValue)> InCallable)
```

[Разбор связанной реализации](symbols-0877.md#sym-876225)

<a id="sym-876942"></a>

## UDynamicMaterialModel::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 120 · prototype

```
UDMMaterialComponent * UDynamicMaterialModel::GetComponentByPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876226)

Комментарий исходника

```
Searches the model for a specific component based on a path.
```

<a id="sym-876943"></a>

## UDynamicMaterialModel::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 123 · prototype

```
UDMMaterialComponent * UDynamicMaterialModel::GetComponentByPath(FDMComponentPath & InPath) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876227)

Комментарий исходника

```
Searches the model for a specific component based on a path.
```

<a id="sym-876944"></a>

## UDynamicMaterialModel::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 127 · function

```
InComponentClass * UDynamicMaterialModel::GetComponentByPath(FDMComponentPath & InPath) const
```

AST · строки 127–130

```
129 Возвращает Cast<InComponentClass>(GetComponentByPath(InPath))
```

<a id="sym-876945"></a>

## UDynamicMaterialModel::GetValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 134 · function

```
const TArray<UDMMaterialValue * > & UDynamicMaterialModel::GetValues() const
```

Границы Ctags · строки 134–134

```
134 Возвращает Values
```

<a id="sym-876946"></a>

## UDynamicMaterialModel::GetValueByName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 138 · prototype

```
UDMMaterialValue * UDynamicMaterialModel::GetValueByName(FName InName) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876228)

Комментарий исходника

```
Returns a specific (non-global parameter) value of the given object name.
```

<a id="sym-876947"></a>

## UDynamicMaterialModel::GetRuntimeComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 141 · function

```
const TSet<TObjectPtr<UDMMaterialComponent>> & UDynamicMaterialModel::GetRuntimeComponents() const
```

Границы Ctags · строки 141–141

```
141 Возвращает RuntimeComponents
```

<a id="sym-876948"></a>

## UDynamicMaterialModel::BP_GetEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 149 · prototype

```
TScriptInterface<IDynamicMaterialModelEditorOnlyDataInterface> UDynamicMaterialModel::BP_GetEditorOnlyData() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876229)

Комментарий исходника

```
Returns the editor only data for this model.
```

<a id="sym-876949"></a>

## UDynamicMaterialModel::GetEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 152 · prototype

```
IDynamicMaterialModelEditorOnlyDataInterface * UDynamicMaterialModel::GetEditorOnlyData() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876230)

Комментарий исходника

```
Returns the editor only data for this model.
```

<a id="sym-876950"></a>

## UDynamicMaterialModel::AddValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 156 · prototype

```
UDMMaterialValue * UDynamicMaterialModel::AddValue(TSubclassOf<UDMMaterialValue> InValueClass)
```

[Разбор связанной реализации](symbols-0877.md#sym-876231)

Комментарий исходника

```
Creates a new value of the given class and returns it.
```

<a id="sym-876951"></a>

## UDynamicMaterialModel::AddRuntimeComponentReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 159 · prototype

```
void UDynamicMaterialModel::AddRuntimeComponentReference(UDMMaterialComponent * InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876232)

Комментарий исходника

```
Adds a reference to a component so they don't get garbage collected at runtime.
```

<a id="sym-876952"></a>

## UDynamicMaterialModel::RemoveRuntimeComponentReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 162 · prototype

```
void UDynamicMaterialModel::RemoveRuntimeComponentReference(UDMMaterialComponent * InValue)
```

[Разбор связанной реализации](symbols-0877.md#sym-876233)

Комментарий исходника

```
Removes a reference to a component.
```

<a id="sym-876953"></a>

## UDynamicMaterialModel::RemoveValueByParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 165 · prototype

```
void UDynamicMaterialModel::RemoveValueByParameterName(FName InName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876234)

Комментарий исходника

```
Removes a value based on its parameter name.
```

<a id="sym-876954"></a>

## UDynamicMaterialModel::HasParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 172 · prototype

```
bool UDynamicMaterialModel::HasParameterName(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876236)

Комментарий исходника

```
Returns true if a parameter has with the given name exists on this Model.
Will not include automatically generated component parameter names.
```

<a id="sym-876955"></a>

## UDynamicMaterialModel::CreateUniqueParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 175 · prototype

```
UDMMaterialParameter * UDynamicMaterialModel::CreateUniqueParameter(FName InBaseName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876238)

Комментарий исходника

```
Creates a new parameter and assigns it a unique name.
```

<a id="sym-876956"></a>

## UDynamicMaterialModel::RenameParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 178 · prototype

```
void UDynamicMaterialModel::RenameParameter(UDMMaterialParameter * InParameter,FName InBaseName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876239)

Комментарий исходника

```
Updates the name on an existing parameter.
```

<a id="sym-876957"></a>

## UDynamicMaterialModel::FreeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 181 · prototype

```
void UDynamicMaterialModel::FreeParameter(UDMMaterialParameter * InParameter)
```

[Разбор связанной реализации](symbols-0877.md#sym-876240)

Комментарий исходника

```
Removes parameter by the name assigned to this parameter object.
```

<a id="sym-876958"></a>

## UDynamicMaterialModel::ConditionalFreeParameter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 187 · prototype

```
bool UDynamicMaterialModel::ConditionalFreeParameter(UDMMaterialParameter * InParameter)
```

[Разбор связанной реализации](symbols-0877.md#sym-876241)

Комментарий исходника

```
Removes this specific object from the parameter map if the name is in use by a different parameter.
Returns true if, after this call, the object is not in the parameter map.
```

<a id="sym-876959"></a>

## UDynamicMaterialModel::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 191 · prototype

```
void UDynamicMaterialModel::OnValueUpdated(UDMMaterialValue * InValue,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0877.md#sym-876242)

Комментарий исходника

```
Called by the value when it updates. Updates Material Designer Material and triggers the delegate.
```

<a id="sym-876960"></a>

## UDynamicMaterialModel::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 194 · prototype

```
void UDynamicMaterialModel::OnTextureUVUpdated(UDMTextureUV * InTextureUV)
```

[Разбор связанной реализации](symbols-0877.md#sym-876243)

Комментарий исходника

```
Called by the texture uv when it updates. Updates Material Designer Material and triggers the delegate.
```

<a id="sym-876961"></a>

## UDynamicMaterialModel::GetOnValueUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 197 · function

```
FDMOnValueUpdated::RegistrationType & UDynamicMaterialModel::GetOnValueUpdateDelegate()
```

Границы Ctags · строки 197–197

```
197 Возвращает OnValueUpdateDelegate
```

<a id="sym-876962"></a>

## UDynamicMaterialModel::GetOnTextureUVUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 200 · function

```
FDMOnTextureUVUpdated::RegistrationType & UDynamicMaterialModel::GetOnTextureUVUpdateDelegate()
```

Границы Ctags · строки 200–200

```
200 Возвращает OnTextureUVUpdateDelegate
```

<a id="sym-876963"></a>

## UDynamicMaterialModel::ResolveMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 203 · function

```
UDynamicMaterialModel * UDynamicMaterialModel::ResolveMaterialModel()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 203–203

```
203 Возвращает this
```

<a id="sym-876964"></a>

## UDynamicMaterialModel::GetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 204 · function

```
UDynamicMaterialInstance * UDynamicMaterialModel::GetDynamicMaterialInstance() const
```

AST · строки 204–204

```
204 Возвращает DynamicMaterialInstance
```

<a id="sym-876965"></a>

## UDynamicMaterialModel::SetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 205 · prototype

```
void UDynamicMaterialModel::SetDynamicMaterialInstance(UDynamicMaterialInstance * InDynamicMaterialInstance)
```

[Разбор связанной реализации](symbols-0877.md#sym-876220)

<a id="sym-876966"></a>

## UDynamicMaterialModel::GetGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 206 · function

```
UMaterial * UDynamicMaterialModel::GetGeneratedMaterial() const
```

AST · строки 206–206

```
206 Возвращает DynamicMaterial
```

<a id="sym-876967"></a>

## UDynamicMaterialModel::ApplyComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 207 · prototype

```
void UDynamicMaterialModel::ApplyComponents(UMaterialInstanceDynamic * InMID)
```

[Разбор связанной реализации](symbols-0877.md#sym-876244)

<a id="sym-876968"></a>

## UDynamicMaterialModel::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 211 · prototype

```
void UDynamicMaterialModel::PostLoad()
```

[Разбор связанной реализации](symbols-0877.md#sym-876246)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-876969"></a>

## UDynamicMaterialModel::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 213 · prototype

```
void UDynamicMaterialModel::PostEditUndo()
```

[Разбор связанной реализации](symbols-0877.md#sym-876247)

<a id="sym-876970"></a>

## UDynamicMaterialModel::PostEditImport

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 214 · prototype

```
void UDynamicMaterialModel::PostEditImport()
```

[Разбор связанной реализации](symbols-0877.md#sym-876248)

<a id="sym-876971"></a>

## UDynamicMaterialModel::PostDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 215 · prototype

```
void UDynamicMaterialModel::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0877.md#sym-876249)

<a id="sym-876972"></a>

## UDynamicMaterialModel::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 219 · prototype

```
void UDynamicMaterialModel::PostEditorDuplicate()
```

[Разбор связанной реализации](symbols-0877.md#sym-876250)

Комментарий исходника

```
Called to ensure that the object hierarchy is correct.
```

<a id="sym-876973"></a>

## UDynamicMaterialModel::GetGlobalOpacityValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 224 · prototype

```
UDMMaterialValueFloat1 * UDynamicMaterialModel::GetGlobalOpacityValue() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876221)

<a id="sym-876974"></a>

## UDynamicMaterialModel::FixGlobalParameterValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 319 · prototype

```
void UDynamicMaterialModel::FixGlobalParameterValues()
```

[Разбор связанной реализации](symbols-0877.md#sym-876252)

Комментарий исходника

```
Attempts to fix global opacity to give it a range of 0-1.
```

<a id="sym-876975"></a>

## UDynamicMaterialModel::CreateUniqueParameterName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 323 · prototype

```
FName UDynamicMaterialModel::CreateUniqueParameterName(FName InBaseName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876256)

Комментарий исходника

```
Checks the current parameters and returns the first parameter name that is not in used (BaseName1, 2, etc, etc.)
```

<a id="sym-876976"></a>

## UDynamicMaterialModel::ReinitComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 326 · prototype

```
void UDynamicMaterialModel::ReinitComponents()
```

[Разбор связанной реализации](symbols-0877.md#sym-876253)

Комментарий исходника

```
Called to ensure that all components are correctly initialized. Also calls the editor only data version, if applicable.
```

<a id="sym-876977"></a>

## UDynamicMaterialModel::FixGlobalVars

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModel.h, строка 329 · prototype

```
void UDynamicMaterialModel::FixGlobalVars()
```

[Разбор связанной реализации](symbols-0877.md#sym-876254)

Комментарий исходника

```
Makes sure the global parameter values have the correct name.
```

<a id="sym-876978"></a>

## UDynamicMaterialModelBase::ResolveMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelBase.h, строка 29 · function

```
UDynamicMaterialModel * UDynamicMaterialModelBase::ResolveMaterialModel()
```

Границы Ctags · строки 29–46

```
46 Возвращает bPreviewModified
```

<a id="sym-876979"></a>

## UDynamicMaterialModelBase::MarkPreviewModified

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelBase.h, строка 48 · function

```
void UDynamicMaterialModelBase::MarkPreviewModified()
```

Выполняет присваивание bPreviewModified из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bPreviewModified значение true
```

<a id="sym-876980"></a>

## UDynamicMaterialModelBase::MarkOriginalUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelBase.h, строка 50 · function

```
void UDynamicMaterialModelBase::MarkOriginalUpdated()
```

Выполняет присваивание bPreviewModified из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bPreviewModified значение false
```

<a id="sym-876981"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FDMOnValueDynamicUpdated,UDynamicMaterialModelDynamic *,UDMMaterialValueDynamic *)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnValueDynamicUpdated,UDynamicMaterialModelDynamic *,UDMMaterialValueDynamic *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-876982"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FDMOnTextureUVDynamicUpdated,UDynamicMaterialModelDynamic *,UDMTextureUVDynamic *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnTextureUVDynamicUpdated,UDynamicMaterialModelDynamic *,UDMTextureUVDynamic *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-876983"></a>

## UDynamicMaterialModelDynamic::Create

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 41 · prototype

```
UDynamicMaterialModelDynamic * UDynamicMaterialModelDynamic::Create(UObject * InOuter,UDynamicMaterialModel * InParentModel)
```

[Разбор связанной реализации](symbols-0877.md#sym-876259)

Комментарий исходника

```
Create a new Material Designer Model Instance based on a parent Model.
@param InOuter Could be the transient package, an asset package or a Material Designer Material.
@return A new Material Designer Model Instance with its components already initialized.
```

<a id="sym-876984"></a>

## UDynamicMaterialModelDynamic::UDynamicMaterialModelDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 44 · prototype

```
UDynamicMaterialModelDynamic::UDynamicMaterialModelDynamic()
```

[Разбор связанной реализации](symbols-0877.md#sym-876260)

<a id="sym-876985"></a>

## UDynamicMaterialModelDynamic::GetParentModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 48 · prototype

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::GetParentModel() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876261)

Комментарий исходника

```
Resolves and returns the parent model from ParentModelSoft, saving it in the transient ParentModel.
```

<a id="sym-876986"></a>

## UDynamicMaterialModelDynamic::GetComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 53 · prototype

```
UDMMaterialComponentDynamic * UDynamicMaterialModelDynamic::GetComponentDynamic(FName InName)
```

[Разбор связанной реализации](symbols-0877.md#sym-876262)

Комментарий исходника

```
Returns the component with the given name or nullptr.
```

<a id="sym-876987"></a>

## UDynamicMaterialModelDynamic::AddComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 59 · prototype

```
bool UDynamicMaterialModelDynamic::AddComponentDynamic(UDMMaterialComponentDynamic * InValueDynamic)
```

[Разбор связанной реализации](symbols-0877.md#sym-876263)

Комментарий исходника

```
Adds the given component. Won't add if a component with the same name already exists.
@return True if the component was added.
```

<a id="sym-876988"></a>

## UDynamicMaterialModelDynamic::RemoveComponentDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 65 · prototype

```
bool UDynamicMaterialModelDynamic::RemoveComponentDynamic(UDMMaterialComponentDynamic * InValueDynamic)
```

[Разбор связанной реализации](symbols-0877.md#sym-876264)

Комментарий исходника

```
Removes the given component. Won't remove if the name doesn't exist or the components don't match.
@return True if the component was removed.
```

<a id="sym-876989"></a>

## UDynamicMaterialModelDynamic::EnsureComponents

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 71 · prototype

```
void UDynamicMaterialModelDynamic::EnsureComponents()
```

[Разбор связанной реализации](symbols-0877.md#sym-876277)

Комментарий исходника

```
Checks the parent model to make sure that all components that exist on the parent model are added
and that all components that no longer exist on the parent model are removed.
```

<a id="sym-876990"></a>

## UDynamicMaterialModelDynamic::OnValueUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 75 · prototype

```
void UDynamicMaterialModelDynamic::OnValueUpdated(UDMMaterialValueDynamic * InValueDynamic)
```

[Разбор связанной реализации](symbols-0877.md#sym-876265)

Комментарий исходника

```
Called when a value changes so that the Material Designer Material can be updated and the event broadcast
```

<a id="sym-876991"></a>

## UDynamicMaterialModelDynamic::OnTextureUVUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 78 · prototype

```
void UDynamicMaterialModelDynamic::OnTextureUVUpdated(UDMTextureUVDynamic * InTextureUVDynamic)
```

[Разбор связанной реализации](symbols-0877.md#sym-876266)

Комментарий исходника

```
Called when a texture uv changes so that the Material Designer Material can be updated and the event broadcast
```

<a id="sym-876992"></a>

## UDynamicMaterialModelDynamic::GetOnValueDynamicUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 81 · function

```
FDMOnValueDynamicUpdated::RegistrationType & UDynamicMaterialModelDynamic::GetOnValueDynamicUpdateDelegate()
```

Границы Ctags · строки 81–81

```
81 Возвращает OnValueDynamicUpdateDelegate
```

<a id="sym-876993"></a>

## UDynamicMaterialModelDynamic::GetOnTextureUVDynamicUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 84 · function

```
FDMOnTextureUVDynamicUpdated::RegistrationType & UDynamicMaterialModelDynamic::GetOnTextureUVDynamicUpdateDelegate()
```

Границы Ctags · строки 84–84

```
84 Возвращает OnTextureUVDynamicUpdateDelegate
```

<a id="sym-876994"></a>

## UDynamicMaterialModelDynamic::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 88 · prototype

```
UDMMaterialComponent * UDynamicMaterialModelDynamic::GetComponentByPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876280)

Комментарий исходника

```
Finds the component with the given path.
```

<a id="sym-876995"></a>

## UDynamicMaterialModelDynamic::GetComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 91 · prototype

```
UDMMaterialComponent * UDynamicMaterialModelDynamic::GetComponentByPath(FDMComponentPath & InPath) const
```

[Разбор связанной реализации](symbols-0877.md#sym-876281)

Комментарий исходника

```
Finds the component with the given path.
```

<a id="sym-876996"></a>

## UDynamicMaterialModelDynamic::GetComponentMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 94 · prototype

```
const TMap<FName,TObjectPtr<UDMMaterialComponentDynamic>> & UDynamicMaterialModelDynamic::GetComponentMap() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876282)

Комментарий исходника

```
Returns the component map.
```

<a id="sym-876997"></a>

## UDynamicMaterialModelDynamic::ToEditable

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 98 · prototype

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::ToEditable(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0877.md#sym-876283)

Комментарий исходника

```
Converts this model dynamic to a new model and returns it.
```

<a id="sym-876998"></a>

## UDynamicMaterialModelDynamic::ResolveMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 102 · prototype

```
UDynamicMaterialModel * UDynamicMaterialModelDynamic::ResolveMaterialModel()
```

[Разбор связанной реализации](symbols-0877.md#sym-876268)

Комментарий исходника

```
~ Begin UDynamicMaterialModelBase
```

<a id="sym-876999"></a>

## UDynamicMaterialModelDynamic::GetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 103 · prototype

```
UDynamicMaterialInstance * UDynamicMaterialModelDynamic::GetDynamicMaterialInstance() const
```

[Разбор связанной реализации](symbols-0877.md#sym-876269)

<a id="sym-877000"></a>

## UDynamicMaterialModelDynamic::SetDynamicMaterialInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/Public/Model/DynamicMaterialModelDynamic.h, строка 104 · prototype

```
void UDynamicMaterialModelDynamic::SetDynamicMaterialInstance(UDynamicMaterialInstance * InDynamicMaterialInstance)
```

[Разбор связанной реализации](symbols-0877.md#sym-876270)

